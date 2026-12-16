//! Manages the bundled in-game Quality of Life EEex Options module (`M_CBMQOL.lua`)
//! inside a managed BG or IWD installation's `game/override/` folder.
//!
//! Pure runtime Lua (no WeiDU invocation, no TLK edits, no loader `.db` files, no save-baked
//! effects): players with completed installations can add, update, or remove it cleanly from
//! Updates, and fresh installations receive it automatically whenever EEex is present.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use serde::Serialize;

use crate::held_folder::{EntryError, EntryErrorKind, HeldFolder};
use crate::lock::TargetLockNamespace;
use crate::preflight::{PreflightError, PreflightHost, SystemPreflight};

/// Lua startup script synced into `game/override/` (<= 8-char ResRef stem).
pub const LUA_FILE: &str = "M_CBMQOL.lua";
/// Bundled Quality of Life module version (matches `CBMQOL.VERSION` in `M_CBMQOL.lua`).
pub const QOL_VERSION: &str = "1.0.0";
/// Embedded Lua script content.
pub const LUA_SOURCE: &str = include_str!("ingame_qol/M_CBMQOL.lua");

/// State of the bundled in-game Quality of Life module for one managed installation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum IngameQolState {
    UpToDate,
    UpdateAvailable,
    NotInstalled,
    Unavailable,
}

/// Read-only inspection result for the in-game Quality of Life runtime module.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IngameQolStatus {
    pub state: IngameQolState,
    pub available_version: String,
    pub installed: bool,
    pub detail: Option<String>,
}

impl IngameQolStatus {
    fn unavailable(detail: impl Into<String>) -> Self {
        Self {
            state: IngameQolState::Unavailable,
            available_version: QOL_VERSION.to_owned(),
            installed: false,
            detail: Some(detail.into()),
        }
    }
}

/// Inspects `managed_root/game/override/` without modifying any files.
pub fn status(managed_root: &Path) -> IngameQolStatus {
    let managed = match HeldFolder::open(managed_root, []) {
        Ok(folder) => folder,
        Err(EntryError {
            kind: EntryErrorKind::Missing,
            ..
        }) => return IngameQolStatus::unavailable("This installation folder is missing."),
        Err(error) => {
            return IngameQolStatus::unavailable(format!(
                "Could not open installation folder: {:?}",
                error.kind
            ))
        }
    };

    let override_dir = match managed.open_below(["game", "override"]) {
        Ok(folder) => folder,
        Err(EntryError {
            kind: EntryErrorKind::Missing,
            ..
        }) => {
            return IngameQolStatus::unavailable(
                "This installation has no game override folder yet.",
            )
        }
        Err(error) => {
            return IngameQolStatus::unavailable(format!(
                "Could not inspect override folder: {:?}",
                error.kind
            ))
        }
    };

    match override_dir.contains("M___EEex.lua") {
        Ok(true) => {}
        Ok(false) => {
            return IngameQolStatus::unavailable(
                "Requires EEex in this installation (override/M___EEex.lua not found).",
            )
        }
        Err(error) => {
            return IngameQolStatus::unavailable(format!("Could not verify EEex: {error}"))
        }
    }

    let target = override_dir.path().join(LUA_FILE);
    match fs::symlink_metadata(&target) {
        Ok(meta) if meta.is_file() && !crate::reparse::metadata_is_link(&target, &meta) => {
            match fs::read(&target) {
                Ok(bytes) if bytes == LUA_SOURCE.as_bytes() => IngameQolStatus {
                    state: IngameQolState::UpToDate,
                    available_version: QOL_VERSION.to_owned(),
                    installed: true,
                    detail: None,
                },
                Ok(_) => IngameQolStatus {
                    state: IngameQolState::UpdateAvailable,
                    available_version: QOL_VERSION.to_owned(),
                    installed: true,
                    detail: Some(
                        "An older or modified copy of M_CBMQOL.lua is installed.".to_owned(),
                    ),
                },
                Err(error) => {
                    IngameQolStatus::unavailable(format!("Could not read {LUA_FILE}: {error}"))
                }
            }
        }
        Ok(_) => {
            IngameQolStatus::unavailable(format!("{LUA_FILE} in override is not a regular file."))
        }
        Err(error) if error.kind() == ErrorKind::NotFound => IngameQolStatus {
            state: IngameQolState::NotInstalled,
            available_version: QOL_VERSION.to_owned(),
            installed: false,
            detail: None,
        },
        Err(error) => {
            IngameQolStatus::unavailable(format!("Could not inspect {LUA_FILE}: {error}"))
        }
    }
}

/// Installs or updates `override/M_CBMQOL.lua` under the installation target lock,
/// refusing while the game or any patch/update/upgrade operation is active.
pub fn install_locked(
    locks: &TargetLockNamespace,
    managed_root: &Path,
) -> Result<IngameQolStatus, String> {
    install_locked_with(locks, managed_root, &SystemPreflight)
}

pub fn install_locked_with(
    locks: &TargetLockNamespace,
    managed_root: &Path,
    host: &dyn PreflightHost,
) -> Result<IngameQolStatus, String> {
    let _lock = acquire_exclusive_install_lock(locks, managed_root, host)?;
    install(managed_root)
}

/// Removes `override/M_CBMQOL.lua` under the installation target lock,
/// refusing while the game or any patch/update/upgrade operation is active.
pub fn remove_locked(
    locks: &TargetLockNamespace,
    managed_root: &Path,
) -> Result<IngameQolStatus, String> {
    remove_locked_with(locks, managed_root, &SystemPreflight)
}

pub fn remove_locked_with(
    locks: &TargetLockNamespace,
    managed_root: &Path,
    host: &dyn PreflightHost,
) -> Result<IngameQolStatus, String> {
    let _lock = acquire_exclusive_install_lock(locks, managed_root, host)?;
    remove(managed_root)
}

fn acquire_exclusive_install_lock(
    locks: &TargetLockNamespace,
    managed_root: &Path,
    host: &dyn PreflightHost,
) -> Result<crate::lock::TargetLock, String> {
    let lock = locks
        .try_acquire(managed_root)
        .map_err(|error| format!("This installation is in use: {error}"))?;
    crate::patches::launch_guard(managed_root)?;
    crate::mod_upgrades::launch_guard(managed_root)?;
    crate::hotpatch::launch_guard(managed_root)?;
    crate::preflight::check_no_program_running_under(&managed_root.join("game"), host).map_err(
        |error| match error {
            PreflightError::TargetProcessRunning { executable } => format!(
                "Close the game and other programs from this installation first; still running: {}",
                executable.display()
            ),
            error => error.to_string(),
        },
    )?;
    Ok(lock)
}

/// Installs or updates `override/M_CBMQOL.lua` in a completed managed installation with EEex.
pub fn install(managed_root: &Path) -> Result<IngameQolStatus, String> {
    let managed = HeldFolder::open(managed_root, [])
        .map_err(|error| format!("{}: {:?}", error.path.display(), error.kind))?;
    let override_dir = managed
        .open_below(["game", "override"])
        .map_err(|error| format!("{}: {:?}", error.path.display(), error.kind))?;

    if !override_dir
        .contains("M___EEex.lua")
        .map_err(|error| format!("checking EEex in override: {error}"))?
    {
        return Err(
            "In-game Quality of Life requires EEex (override/M___EEex.lua was not found)."
                .to_owned(),
        );
    }

    sync_override_file(&override_dir, LUA_FILE, LUA_SOURCE.as_bytes())?;
    Ok(status(managed_root))
}

/// Removes `override/M_CBMQOL.lua` cleanly from a managed installation.
pub fn remove(managed_root: &Path) -> Result<IngameQolStatus, String> {
    let managed = HeldFolder::open(managed_root, [])
        .map_err(|error| format!("{}: {:?}", error.path.display(), error.kind))?;
    let override_dir = managed
        .open_below(["game", "override"])
        .map_err(|error| format!("{}: {:?}", error.path.display(), error.kind))?;

    let target = override_dir.path().join(LUA_FILE);
    match override_dir.open_removable_file(LUA_FILE) {
        Ok(file) => {
            file.remove()
                .map_err(|error| format!("{}: {error}", target.display()))?;
        }
        Err(EntryError {
            kind: EntryErrorKind::Missing,
            ..
        }) => {}
        Err(error) => {
            return Err(format!(
                "{}: {:?} (left untouched)",
                target.display(),
                error.kind
            ))
        }
    }
    Ok(status(managed_root))
}

/// Provisions `M_CBMQOL.lua` automatically for newly created installations that include EEex.
pub fn sync_for_managed_install(managed_root: &Path) -> Result<bool, String> {
    let managed = match HeldFolder::open(managed_root, []) {
        Ok(folder) => folder,
        Err(EntryError {
            kind: EntryErrorKind::Missing,
            ..
        }) => return Ok(false),
        Err(error) => return Err(format!("{}: {:?}", error.path.display(), error.kind)),
    };
    let override_dir = match managed.open_below(["game", "override"]) {
        Ok(folder) => folder,
        Err(EntryError {
            kind: EntryErrorKind::Missing,
            ..
        }) => return Ok(false),
        Err(error) => return Err(format!("{}: {:?}", error.path.display(), error.kind)),
    };
    if !override_dir
        .contains("M___EEex.lua")
        .map_err(|error| format!("checking EEex in override: {error}"))?
    {
        return Ok(false);
    }
    sync_override_file(&override_dir, LUA_FILE, LUA_SOURCE.as_bytes())?;
    Ok(true)
}

fn sync_override_file(folder: &HeldFolder, name: &str, expected: &[u8]) -> Result<(), String> {
    let target = folder.path().join(name);
    let unchanged = match fs::symlink_metadata(&target) {
        Ok(meta) if meta.is_file() && !crate::reparse::metadata_is_link(&target, &meta) => {
            fs::read(&target).is_ok_and(|bytes| bytes == expected)
        }
        Ok(_) => false,
        Err(error) if error.kind() == ErrorKind::NotFound => false,
        Err(error) => return Err(format!("{}: {error}", target.display())),
    };
    if unchanged {
        return Ok(());
    }
    folder
        .replace_file(name, expected)
        .map_err(|error| format!("{}: {error}", target.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn install_update_and_remove_lifecycle_with_eeex() {
        let dir = tempdir().unwrap();
        let managed = dir.path().join("managed");
        let override_dir = managed.join("game/override");
        fs::create_dir_all(&override_dir).unwrap();

        // Without EEex -> unavailable
        let before = status(&managed);
        assert_eq!(before.state, IngameQolState::Unavailable);
        assert!(!before.installed);
        assert!(install(&managed).is_err());

        // With EEex -> not installed -> install -> up-to-date
        fs::write(override_dir.join("M___EEex.lua"), b"-- eeex\n").unwrap();
        let ready = status(&managed);
        assert_eq!(ready.state, IngameQolState::NotInstalled);
        assert!(!ready.installed);

        let installed = install(&managed).unwrap();
        assert_eq!(installed.state, IngameQolState::UpToDate);
        assert!(installed.installed);
        assert_eq!(
            fs::read(override_dir.join(LUA_FILE)).unwrap(),
            LUA_SOURCE.as_bytes()
        );

        // Older copy -> update-available -> install updates it
        fs::write(override_dir.join(LUA_FILE), b"-- older\n").unwrap();
        assert_eq!(status(&managed).state, IngameQolState::UpdateAvailable);
        let updated = install(&managed).unwrap();
        assert_eq!(updated.state, IngameQolState::UpToDate);

        // Remove -> not-installed
        let removed = remove(&managed).unwrap();
        assert_eq!(removed.state, IngameQolState::NotInstalled);
        assert!(!removed.installed);
        assert!(!override_dir.join(LUA_FILE).exists());
    }
}

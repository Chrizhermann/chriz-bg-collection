//! Explicit, registry-bound deletion of a managed game copy. Saves and cache are not targets; a
//! saved-game profile goes too only when the game never used it.

use std::fs;
use std::hash::{Hash, Hasher};
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::digest::sha256_bytes;
use crate::error::EngineError;
use crate::fs_retry;
use crate::held_folder::{EntryError, EntryErrorKind, HeldFolder};
use crate::lock::TargetLockNamespace;
use crate::preflight::{
    recheck_staging_target_before_mutation_with, PreflightHost, SystemPreflight,
};
use crate::registry::ManagedInstallRegistry;
use crate::session::SessionStore;
use crate::stage::{save_owner_records, DocumentsLocator, SystemDocuments, SAVE_OWNER_MARKER};

/// A freshly validated removal description. The desktop keeps it server-side behind a token.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RemovalPlan {
    pub install_id: String,
    pub display_name: String,
    pub managed_root: PathBuf,
    /// The installation's saved-game profile, which removal keeps.
    pub preserved_save_path: Option<PathBuf>,
    /// The installation's saved-game profile instead, when the game never used it: it holds
    /// nothing but CEBG's ownership marker for this installation, and removal deletes it too.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unused_save_path: Option<PathBuf>,
    pub action: RemovalAction,
    /// Why the folder cannot be deleted, only for [`RemovalAction::Unlist`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    registry_sha256: String,
    directory_identity: Option<u64>,
    protected_paths: Vec<PathBuf>,
}

/// What a removal that succeeded left undone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RemovalOutcome {
    /// The plan's unused saved-game profile when it stays after all: it could not be deleted,
    /// or something else is in it by now.
    pub unused_save_path_kept: Option<PathBuf>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RemovalAction {
    Delete,
    Forget,
    /// The drive is offline or the folder cannot be proven to be this installation.
    /// Remove only the entry from My installs. Leave all files and profiles in place.
    Unlist,
}

#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct RemovalError(String);

fn failure(error: impl std::fmt::Display) -> RemovalError {
    RemovalError(error.to_string())
}
fn io_at(path: &Path, error: io::Error) -> RemovalError {
    failure(format!("{}: {error}", path.display()))
}

/// Does not remove files or registry entries. Unknown ids never confer path authority.
pub fn preview(app_data: &Path, install_id: &str) -> Result<RemovalPlan, RemovalError> {
    preview_with(app_data, install_id, &SystemDocuments)
}

/// `locator` finds the Documents folder that holds an incomplete installation's saves.
fn preview_with(
    app_data: &Path,
    install_id: &str,
    locator: &dyn DocumentsLocator,
) -> Result<RemovalPlan, RemovalError> {
    let registry = ManagedInstallRegistry::open_or_create(app_data).map_err(failure)?;
    let installs = registry.list().map_err(failure)?;
    let campaigns = registry.list_campaigns().map_err(failure)?;
    let install = installs
        .iter()
        .find(|card| card.record.install_id == install_id)
        .map(|card| &card.record);
    let campaign = campaigns
        .iter()
        .find(|card| card.record.install_id == install_id)
        .map(|card| &card.record);
    let root = install
        .map(|record| &record.managed_root)
        .or_else(|| campaign.map(|record| &record.managed_root))
        .ok_or_else(|| failure("Unknown installation. Refresh My installs."))?;
    if campaign.is_some_and(|record| record.managed_root != *root) {
        return Err(failure("Conflicting registered roots."));
    }
    let snapshot = serde_json::to_vec(&(install, campaign)).map_err(failure)?;
    let mut plan = RemovalPlan {
        install_id: install_id.to_owned(),
        display_name: install
            .map(|record| record.display_name.clone())
            .unwrap_or_else(|| "Chriz Easy BG — incomplete installation".to_owned()),
        managed_root: root.clone(),
        preserved_save_path: install.map(|record| record.managed_save_root.clone()),
        unused_save_path: None,
        action: RemovalAction::Forget,
        reason: None,
        registry_sha256: sha256_bytes(&snapshot),
        directory_identity: None,
        protected_paths: vec![app_data.to_path_buf()],
    };
    let other_save_roots: Vec<&Path> = installs
        .iter()
        .filter(|card| card.record.install_id != install_id)
        .map(|card| card.record.managed_save_root.as_path())
        .collect();
    reject_broad_root(root)?;
    #[cfg(windows)]
    if drive_offline(root) {
        // A missing drive says nothing about its contents. Even an apparently unused profile
        // on the system drive must survive this entry-only operation.
        return Ok(unlisted(
            plan,
            None,
            "The drive is disconnected. Reconnect it to delete the installation files.",
        ));
    }
    // Inspect the target path first: a missing root only forgets its entry, and a path that is
    // no longer a plain direct folder (including under a linked/non-dir ancestor) is only unlisted
    // without touching disk.
    match fs::symlink_metadata(root) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(with_unused_profile(plan, &other_save_roots))
        }
        Err(error) if error.kind() == io::ErrorKind::NotADirectory => {
            return Ok(unlisted(
                plan,
                None,
                "Its location is no longer a plain folder.",
            ));
        }
        Err(error) => return Err(io_at(root, error)),
        Ok(metadata) if !metadata.is_dir() || crate::reparse::metadata_is_link(root, &metadata) => {
            return Ok(unlisted(
                plan,
                None,
                "Its location is no longer a plain folder.",
            ));
        }
        Ok(_) => {}
    }
    if direct_ancestors(root.parent().unwrap_or(root)).is_err() {
        return Ok(unlisted(
            plan,
            None,
            "Its location is no longer a plain folder.",
        ));
    }
    let canonical = crate::reparse::canonicalize_flexible(root).map_err(|e| io_at(root, e))?;
    if !crate::reparse::same_windows_path(&canonical, root) {
        return Ok(unlisted(
            plan,
            None,
            "The folder's name changed since it was installed.",
        ));
    }
    let identity = directory_identity(root)?;
    let journal_path = journal_path(app_data, install_id);
    let journal = read_journal(&journal_path)?;
    let interrupted = journal.is_some();
    if let Some(journal) = journal {
        if journal.install_id != plan.install_id
            || journal.managed_root != plan.managed_root
            || journal.registry_sha256 != plan.registry_sha256
            || journal.directory_identity != Some(identity)
            || journal.action != RemovalAction::Delete
        {
            return Ok(unlisted(
                plan,
                Some(identity),
                "An interrupted removal started on a different folder or registration.",
            ));
        }
        plan = journal;
    } else {
        let replay = match SessionStore::open(root).and_then(|store| store.replay_ownership()) {
            Ok(replay) => replay,
            Err(error) if records_unusable(&error, root) => {
                let reason = if matches!(error, EngineError::SessionIdentityMismatch { .. }) {
                    "Its CEBG install records belong to a different installation."
                } else {
                    "Its CEBG install records are missing or damaged."
                };
                return Ok(unlisted(plan, Some(identity), reason));
            }
            Err(error) => {
                return Err(failure(format!(
                    "Cannot read this folder's install records: {error}"
                )))
            }
        };
        let created = replay.created();
        if created.install_id != install_id
            || created.managed_root != *root
            || install.is_some_and(|record| record.recipe_sha256 != created.recipe_payload_sha256)
            || campaign.is_some_and(|record| record.recipe_sha256 != created.recipe_payload_sha256)
        {
            return Ok(unlisted(
                plan,
                Some(identity),
                "Its CEBG install records belong to a different installation.",
            ));
        }
        let sources = serde_json::from_slice::<serde_json::Value>(&created.recipe_payload)
            .ok()
            .map(|payload| {
                // A standalone collection records its game and has one source, `bg2`; an EET
                // payload, which never records a game, must still name both sources.
                let standalone = payload
                    .get("collection")
                    .and_then(|collection| collection.get("game"))
                    .and_then(|game| game.as_str())
                    .is_some_and(|game| game != "eet");
                let roles: &[&str] = if standalone {
                    &["bg2"]
                } else {
                    &["bg1", "bg2"]
                };
                roles
                    .iter()
                    .map(|role| {
                        payload
                            .get(role)
                            .and_then(|source| source.get("root"))
                            .and_then(|root| root.as_str())
                            .map(PathBuf::from)
                    })
                    .collect::<Option<Vec<_>>>()
                    .filter(|_| !standalone || payload.get("bg1").is_none())
                    .map(|sources| (sources, payload))
            });
        let Some(Some((sources, payload))) = sources else {
            return Ok(unlisted(
                plan,
                Some(identity),
                "Its CEBG install records are incomplete.",
            ));
        };
        plan.action = RemovalAction::Delete;
        plan.directory_identity = Some(identity);
        plan.protected_paths.extend(sources);
        plan.protected_paths.push(created.cache_root.clone());
        if let Some(name) = payload.get("display_name").and_then(|value| value.as_str()) {
            if install.is_none() {
                plan.display_name = name.to_owned();
            }
        }
        if plan.preserved_save_path.is_none() {
            if let Ok(documents) = locator.documents_dir() {
                if prospective_path(&documents)?.starts_with(root) {
                    return Err(failure("Refusing the Documents folder or its parent."));
                }
                if let Ok(name) = crate::stage::read_engine_name(root.join("game"))
                    .or_else(|_| crate::stage::read_engine_name(root.join("bg1")))
                {
                    // Treat engine.lua text as untrusted: it must name one Documents child.
                    if Path::new(&name).components().count() != 1 || name.contains(['/', '\\']) {
                        return Err(failure("Invalid saved-game folder name."));
                    }
                    plan.preserved_save_path = Some(documents.join(name));
                }
            }
        }
    }
    for (other_id, other_root) in installs
        .iter()
        .map(|card| (&card.record.install_id, &card.record.managed_root))
        .chain(
            campaigns
                .iter()
                .map(|card| (&card.record.install_id, &card.record.managed_root)),
        )
    {
        if other_id != install_id
            && overlap(root, other_root)
            && !crate::reparse::same_windows_path(root, other_root)
            && !matches!(
                fs::symlink_metadata(other_root),
                Err(error) if error.kind() == io::ErrorKind::NotFound
            )
        {
            return Err(failure("Another installation overlaps this folder."));
        }
    }
    if let Some(save) = &plan.preserved_save_path {
        plan.protected_paths.push(save.clone());
    }
    plan.protected_paths.sort();
    plan.protected_paths.dedup();
    for protected in &plan.protected_paths {
        // Nothing exists of a location such as a cache or source game on a drive that is not
        // connected, so it can neither contain nor be inside this existing folder.
        let Some(protected) = resolvable_path(protected)? else {
            continue;
        };
        if overlap(root, &protected) {
            return Err(failure(format!(
                "Protected source, saves, cache or app-data overlaps {}",
                root.display()
            )));
        }
    }
    // An interrupted removal keeps the profile decision it was confirmed with; deleting an unused
    // profile checks it again anyway.
    Ok(if interrupted {
        plan
    } else {
        with_unused_profile(plan, &other_save_roots)
    })
}

/// Revalidates the preview under the same cross-process lock used by installation.
pub fn execute(
    app_data: &Path,
    locks: &TargetLockNamespace,
    expected: &RemovalPlan,
) -> Result<RemovalOutcome, RemovalError> {
    execute_with(
        app_data,
        locks,
        expected,
        &SystemDocuments,
        &SystemPreflight,
        &mut |_| Ok(()),
    )
}

fn execute_with(
    app_data: &Path,
    locks: &TargetLockNamespace,
    expected: &RemovalPlan,
    locator: &dyn DocumentsLocator,
    host: &dyn PreflightHost,
    before_remove: &mut dyn FnMut(&Path) -> io::Result<()>,
) -> Result<RemovalOutcome, RemovalError> {
    let _lock = removal_lock(locks, expected)?;
    let current = preview_with(app_data, &expected.install_id, locator)?;
    if current != *expected {
        return Err(failure(
            "Installation changed since confirmation. Review removal again.",
        ));
    }
    // Inspected before anything changes, so that cleaning it up below can never follow a link
    // out of application data.
    let journal = journal_path(app_data, &current.install_id);
    journal_present(&journal)?;
    if current.action == RemovalAction::Delete {
        recheck_staging_target_before_mutation_with(&current.managed_root, "en_US", host)
            .map_err(failure)?;
        // From here on the confirmed folder is held: everything below is checked and removed in
        // it, whatever happens to its path meanwhile.
        let root = hold_root(&current)?;
        validate_tree(&root)?;
        // This small durable record is outside the deleted tree. It retains folder file identity,
        // source/cache exclusions and registry binding if deletion is interrupted or files lock.
        persist_journal(app_data, &current)?;
        remove_tree(root, before_remove)?;
    }
    // The installation itself is gone by now. A profile that cannot go after all stays, as
    // every profile did before, and is reported instead of failing the removal.
    let unused_save_path_kept = current
        .unused_save_path
        .clone()
        .filter(|profile| remove_unused_profile(profile, &current).is_err());
    let registry = ManagedInstallRegistry::open_or_create(app_data).map_err(failure)?;
    match current.action {
        RemovalAction::Delete | RemovalAction::Forget => {
            registry.forget_missing(&current.install_id, &current.managed_root)
        }
        // The folder cannot be proven to be this installation, so nothing in it is touched.
        RemovalAction::Unlist => {
            registry.forget_unproven(&current.install_id, &current.managed_root)
        }
    }
    .map_err(failure)?;
    // My installs no longer lists the installation, so the removal has succeeded and must be
    // reported as such. Only a listed installation reads its journal, so a journal that stays
    // behind, for example while another program holds it open, can no longer authorize anything.
    remove_journal_best_effort(&journal);
    Ok(RemovalOutcome {
        unused_save_path_kept,
    })
}

/// Removes a removal journal if it is still a plain file reached without links. It is checked
/// again here because its folder may have changed since it was first inspected, and a link must
/// never be followed out of application data.
fn remove_journal_best_effort(path: &Path) {
    if matches!(journal_present(path), Ok(true)) {
        let _ = fs::remove_file(path);
    }
}

fn removal_lock(
    locks: &TargetLockNamespace,
    plan: &RemovalPlan,
) -> Result<crate::lock::TargetLock, RemovalError> {
    #[cfg(windows)]
    if plan.action == RemovalAction::Unlist && drive_offline(&plan.managed_root) {
        return locks
            .lock_offline_entry(&plan.managed_root)
            .map_err(failure);
    }
    locks.try_acquire(&plan.managed_root).map_err(failure)
}

/// Remove only the entry from My installs when the folder's ownership cannot be proven.
fn unlisted(mut plan: RemovalPlan, directory_identity: Option<u64>, reason: &str) -> RemovalPlan {
    plan.action = RemovalAction::Unlist;
    plan.directory_identity = directory_identity;
    plan.reason = Some(reason.to_owned());
    plan
}

/// Names the plan's saved-game profile as unused instead of kept when the game never used it,
/// so that removal deletes it too.
fn with_unused_profile(mut plan: RemovalPlan, other_save_roots: &[&Path]) -> RemovalPlan {
    if plan
        .preserved_save_path
        .as_deref()
        .is_some_and(|profile| unused_profile(profile, &plan, other_save_roots))
    {
        plan.unused_save_path = plan.preserved_save_path.take();
    }
    plan
}

/// Whether the saved-game profile `profile` holds nothing but CEBG's ownership marker for the
/// installation `plan` removes, or nothing at all, as an interrupted reservation or removal leaves
/// it. The game writes its settings there when it first starts, so it never used such a profile.
/// It is read through handles without following a link; a profile that cannot be read is kept.
fn unused_profile(profile: &Path, plan: &RemovalPlan, other_save_roots: &[&Path]) -> bool {
    if other_save_roots
        .iter()
        .any(|other| crate::reparse::same_windows_path(other, profile))
    {
        return false;
    }
    let Ok(folder) = HeldFolder::open(profile, []) else {
        return false;
    };
    match folder.names().as_deref() {
        Ok([]) => true,
        Ok([name]) if *name == *SAVE_OWNER_MARKER => folder
            .open_file(SAVE_OWNER_MARKER)
            .is_ok_and(|(marker, _)| records_this_installation(&marker, profile, plan)),
        _ => false,
    }
}

/// Whether `marker`, the ownership marker opened from the saved-game profile `profile`, records
/// the installation `plan` removes.
fn records_this_installation(marker: &fs::File, profile: &Path, plan: &RemovalPlan) -> bool {
    // A marker is a few hundred bytes; a much larger file is not one.
    let mut payload = Vec::new();
    marker.take(64 * 1024).read_to_end(&mut payload).is_ok()
        && profile
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|engine_name| {
                save_owner_records(&payload, &plan.install_id, &plan.managed_root, engine_name)
            })
}

/// Deletes the unused saved-game profile `profile` once the installation is gone, after checking
/// again, through the handles that then delete them, that it holds nothing else. Neither the
/// profile nor its marker can be renamed or replaced meanwhile.
fn remove_unused_profile(profile: &Path, plan: &RemovalPlan) -> Result<(), RemovalError> {
    let folder = match HeldFolder::open_for_removal(profile) {
        // Already gone, for example by an interrupted removal.
        Err(EntryError {
            kind: EntryErrorKind::Missing,
            ..
        }) => return Ok(()),
        held => held.map_err(entry_failure)?,
    };
    match folder.names().map_err(|e| io_at(profile, e))?.as_slice() {
        [] => {}
        [name] if *name == *SAVE_OWNER_MARKER => {
            let marker = folder
                .open_removable_file(SAVE_OWNER_MARKER)
                .map_err(entry_failure)?;
            if !records_this_installation(marker.file(), profile, plan) {
                return Err(failure(format!(
                    "{} no longer holds only this installation's marker.",
                    profile.display()
                )));
            }
            let path = marker.path().to_path_buf();
            marker.remove().map_err(|e| io_at(&path, e))?;
        }
        _ => {
            return Err(failure(format!(
                "Something else is in {} by now.",
                profile.display()
            )))
        }
    }
    folder
        .remove_even_if_read_only()
        .map_err(|e| io_at(profile, e))
}

/// Whether reading the install records in `root` failed because they are missing or damaged,
/// rather than being unreadable for the moment, for example locked or denied by a security
/// product, or because something outside the folder is missing. Only the former can turn a
/// deletion into removing the entry from the list.
fn records_unusable(error: &(dyn std::error::Error + 'static), root: &Path) -> bool {
    let mut current = Some(error);
    while let Some(error) = current {
        if let Some(EngineError::Io { path, source }) = error.downcast_ref::<EngineError>() {
            if source.kind() != io::ErrorKind::NotFound || !path.starts_with(root) {
                return false;
            }
        }
        if error
            .downcast_ref::<io::Error>()
            .is_some_and(|io| io.kind() != io::ErrorKind::NotFound)
        {
            return false;
        }
        current = error.source();
    }
    true
}

fn journal_path(app_data: &Path, id: &str) -> PathBuf {
    app_data
        .join("installation-removals")
        .join(format!("{id}.json"))
}

/// Whether a removal journal exists at `path`. A linked or special journal, or one reached
/// through a link, is refused, so that reading or removing it never leaves application data.
fn journal_present(path: &Path) -> Result<bool, RemovalError> {
    direct_ancestors(path)?;
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(io_at(path, error)),
        Ok(metadata)
            if !metadata.is_file() || crate::reparse::metadata_is_link(path, &metadata) =>
        {
            Err(failure("Unsafe removal journal."))
        }
        Ok(_) => Ok(true),
    }
}

fn read_journal(path: &Path) -> Result<Option<RemovalPlan>, RemovalError> {
    if !journal_present(path)? {
        return Ok(None);
    }
    serde_json::from_slice(&fs::read(path).map_err(|e| io_at(path, e))?)
        .map(Some)
        .map_err(failure)
}

fn persist_journal(app_data: &Path, plan: &RemovalPlan) -> Result<(), RemovalError> {
    let path = journal_path(app_data, &plan.install_id);
    if let Some(existing) = read_journal(&path)? {
        if existing != *plan {
            return Err(failure("Removal identity changed."));
        }
        return Ok(());
    }
    let parent = path.parent().unwrap();
    fs::create_dir_all(parent).map_err(|e| io_at(parent, e))?;
    direct_ancestors(parent)?;
    // Publish complete bytes atomically: a crash must never leave a half-written authority record.
    let mut temp = tempfile::NamedTempFile::new_in(parent).map_err(|e| io_at(parent, e))?;
    temp.write_all(&serde_json::to_vec(plan).map_err(failure)?)
        .map_err(|e| io_at(temp.path(), e))?;
    temp.as_file()
        .sync_all()
        .map_err(|e| io_at(temp.path(), e))?;
    // Never replaces a journal; retried while a scanner briefly holds the fresh temporary.
    fs_retry::persist_noclobber(temp, &path).map_err(|e| io_at(&path, e))
}

fn directory_identity(path: &Path) -> Result<u64, RemovalError> {
    let handle = same_file::Handle::from_path(path).map_err(|e| io_at(path, e))?;
    Ok(identity_hash(&handle))
}

fn identity_hash(handle: &same_file::Handle) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    handle.hash(&mut hasher);
    hasher.finish()
}

/// Opens the managed root so that it can be removed, and only if it is still the folder whose
/// identity was confirmed: the path may name another folder by now.
fn hold_root(plan: &RemovalPlan) -> Result<HeldFolder, RemovalError> {
    let root = HeldFolder::open_for_removal(&plan.managed_root).map_err(entry_failure)?;
    let identity = root.identity().map_err(|e| io_at(&plan.managed_root, e))?;
    if plan.directory_identity != Some(identity_hash(&identity)) {
        return Err(failure(
            "Installation changed since confirmation. Review removal again.",
        ));
    }
    Ok(root)
}

fn entry_failure(error: EntryError) -> RemovalError {
    match error.kind {
        EntryErrorKind::Missing => io_at(&error.path, io::ErrorKind::NotFound.into()),
        EntryErrorKind::NotDirect => {
            failure(format!("Refusing linked path {}", error.path.display()))
        }
        EntryErrorKind::Io(source) => io_at(&error.path, source),
    }
}

fn direct_ancestors(path: &Path) -> Result<(), RemovalError> {
    let Some(parent) = path.parent() else {
        return Ok(());
    };
    crate::reparse::ensure_existing_ancestors_are_directories(parent).map_err(|error| {
        failure(format!(
            "Refusing linked/reparse path {}: {error}",
            path.display()
        ))
    })
}

#[cfg(windows)]
fn drive_letter_path(root: &Path) -> bool {
    use std::path::Prefix;
    matches!(root.components().next(), Some(Component::Prefix(prefix))
        if matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)))
}

#[cfg(windows)]
fn drive_offline(root: &Path) -> bool {
    use windows_sys::Win32::Foundation::{
        ERROR_DEVICE_NOT_CONNECTED, ERROR_INVALID_DRIVE, ERROR_NOT_READY,
    };
    drive_letter_path(root)
        && root.ancestors().last().is_some_and(|drive| {
            fs::symlink_metadata(drive).is_err_and(|error| {
                error.kind() == io::ErrorKind::NotFound
                    || matches!(
                        error.raw_os_error().map(|code| code as u32),
                        Some(ERROR_DEVICE_NOT_CONNECTED | ERROR_INVALID_DRIVE | ERROR_NOT_READY)
                    )
            })
        })
}

/// The installer accepts D:\Campaign as a destination. Let a named child of a Windows
/// drive proceed to the same ownership, overlap and held-folder checks as a nested copy.
/// Keep share roots, system folders and other broad destinations out of that exception.
fn allowed_drive_child(root: &Path) -> bool {
    #[cfg(windows)]
    {
        drive_letter_path(root)
            && root
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| {
                    !name.ends_with([' ', '.'])
                        && !name.contains([':', '/', '\\'])
                        && !matches!(
                            name.to_ascii_lowercase().as_str(),
                            "windows"
                                | "users"
                                | "documents and settings"
                                | "programdata"
                                | "program files"
                                | "program files (x86)"
                                | "system volume information"
                                | "$recycle.bin"
                                | "recovery"
                                | "boot"
                                | "efi"
                                | "perflogs"
                                | "windowsapps"
                                | "windows.old"
                        )
                })
    }
    #[cfg(not(windows))]
    {
        let _ = root;
        false
    }
}

fn reject_broad_root(root: &Path) -> Result<(), RemovalError> {
    if !root.is_absolute()
        || root.parent().is_none()
        || root
            .parent()
            .is_some_and(|parent| parent.parent().is_none() && !allowed_drive_child(root))
        || root
            .components()
            .any(|part| matches!(part, Component::ParentDir | Component::CurDir))
    {
        return Err(failure("Refusing broad or non-normalized removal target."));
    }
    for name in [
        "USERPROFILE",
        "HOME",
        "SystemRoot",
        "ProgramFiles",
        "ProgramFiles(x86)",
        "ProgramData",
        "PUBLIC",
        "APPDATA",
        "LOCALAPPDATA",
    ] {
        if let Some(path) = std::env::var_os(name)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
        {
            let path = prospective_path(&path)?;
            if crate::reparse::windows_path_starts_with(&path, root) {
                return Err(failure(
                    "Refusing home, system, or application-data folder.",
                ));
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir().and_then(|p| crate::reparse::canonicalize_flexible(&p))
    {
        if crate::reparse::windows_path_starts_with(&cwd, root) {
            return Err(failure("Refusing current workspace or its parent."));
        }
    }
    #[cfg(windows)]
    {
        if crate::reparse::same_normalized_windows_path(root, Path::new(r"C:\Games"))
            || crate::preflight::is_creator_protected_destination(root)
        {
            return Err(failure("Creator reference directories are read-only."));
        }
    }
    Ok(())
}

fn prospective_path(path: &Path) -> Result<PathBuf, RemovalError> {
    resolvable_path(path)?.ok_or_else(|| failure("Cannot resolve protected path."))
}

/// `path` below its nearest existing ancestor, resolved, or `None` when nothing of it exists,
/// for example on a drive or network share that is not connected.
fn resolvable_path(path: &Path) -> Result<Option<PathBuf>, RemovalError> {
    if !path.is_absolute() {
        return Err(failure("Protected path must be absolute."));
    }
    for ancestor in path.ancestors() {
        if ancestor.exists() {
            let base =
                crate::reparse::canonicalize_flexible(ancestor).map_err(|e| io_at(ancestor, e))?;
            return Ok(Some(
                base.join(path.strip_prefix(ancestor).map_err(failure)?),
            ));
        }
    }
    Ok(None)
}

fn overlap(a: &Path, b: &Path) -> bool {
    crate::reparse::windows_path_starts_with(a, b) || crate::reparse::windows_path_starts_with(b, a)
}

fn is_allowed_managed_radar_link(managed_root: &Path, child: &Path) -> bool {
    let Ok(relative) = child.strip_prefix(managed_root) else {
        return false;
    };
    let Some(relative_str) = relative.to_str() else {
        return false;
    };
    let normalized = relative_str.replace('\\', "/").to_ascii_lowercase();
    normalized
        .strip_prefix("game/")
        .is_some_and(crate::radar::is_native_autostart_link_path)
}

fn validate_tree(root: &HeldFolder) -> Result<(), RemovalError> {
    let managed_root = root.path().to_path_buf();
    if let Some(path) = root
        .find_link_below_except(&|child| is_allowed_managed_radar_link(&managed_root, child))
        .map_err(entry_failure)?
    {
        return Err(failure(format!(
            "Refusing linked or special file {}",
            path.display()
        )));
    }
    Ok(())
}

/// Removes everything in the held `root` through its handles, depth first, and then `root`
/// itself. Links found on the way are refused and never followed, except known BG Radar Overlay
/// autostart file symlinks which are unlinked directly without touching their target.
fn remove_tree(
    root: HeldFolder,
    before_remove: &mut dyn FnMut(&Path) -> io::Result<()>,
) -> Result<(), RemovalError> {
    let managed_root = root.path().to_path_buf();
    // Keep normal ownership evidence until game payload deletion has succeeded.
    root.remove_contents_allowing_file_links(
        &[".chriz"],
        &|child| is_allowed_managed_radar_link(&managed_root, child),
        before_remove,
    )
    .map_err(entry_failure)?;
    let path = root.path().to_path_buf();
    before_remove(&path).map_err(|e| io_at(&path, e))?;
    root.remove_even_if_read_only().map_err(|e| io_at(&path, e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::digest::{plan_digest, selection_digest};
    use crate::preflight::ExclusiveFileError;
    use crate::recipe_view::NormalizedSelection;
    use crate::resolve::InstallPlan;
    use crate::session::{CampaignCreated, SessionEvent, SourceGameFingerprints};
    use std::collections::BTreeMap;
    use std::ffi::OsString;

    #[derive(Default)]
    struct Host {
        running: Vec<PathBuf>,
    }
    impl PreflightHost for Host {
        fn available_space(&self, _: &Path) -> io::Result<u64> {
            Ok(u64::MAX)
        }
        fn volume_key(&self, _: &Path) -> io::Result<OsString> {
            Ok("fixture".into())
        }
        fn probe_directory_writable(&self, _: &Path) -> io::Result<()> {
            Ok(())
        }
        fn running_executable_paths(&self) -> io::Result<Vec<PathBuf>> {
            Ok(self.running.clone())
        }
        fn probe_exclusive_writable_files(&self, _: &[PathBuf]) -> Result<(), ExclusiveFileError> {
            Ok(())
        }
    }
    struct Fixture {
        _temp: tempfile::TempDir,
        app: PathBuf,
        local: PathBuf,
        locks: TargetLockNamespace,
        root: PathBuf,
        cache: PathBuf,
        source: PathBuf,
    }
    fn fixture() -> Fixture {
        let temp = tempfile::tempdir().unwrap();
        let base = fs::canonicalize(temp.path()).unwrap();
        let root = base.join("managed");
        let cache = base.join("cache");
        let source = base.join("source");
        // A registry at a custom path, unrelated to where the target locks live.
        let app = base.join("Vendor").join("Chriz Easy IWD");
        let local = base.join("local");
        let locks = TargetLockNamespace::in_local_application_data(&local).unwrap();
        for path in [&root, &cache, &source, &documents(&app).0] {
            fs::create_dir_all(path).unwrap();
        }
        fs::write(source.join("original.txt"), "source game").unwrap();
        fs::write(cache.join("archive.zip"), "shared cache").unwrap();
        fs::create_dir(root.join("game")).unwrap();
        fs::write(root.join("game/game.exe"), "fixture").unwrap();
        let payload = serde_json::to_vec(&serde_json::json!({"display_name":"Removal fixture", "bg1":{"root":source},"bg2":{"root":source}})).unwrap();
        let selection = NormalizedSelection {
            platform: "windows".into(),
            features: BTreeMap::new(),
            inputs: BTreeMap::new(),
        };
        let created = CampaignCreated {
            install_id: "fixture-removal".into(),
            attempt_id: "attempt-fixture".into(),
            managed_root: root.clone(),
            cache_root: cache.clone(),
            recipe_payload_sha256: sha256_bytes(&payload),
            recipe_payload: payload,
            recipe_envelope: vec![],
            recipe_envelope_sha256: sha256_bytes(&[]),
            selection_sha256: selection_digest(&selection).unwrap(),
            normalized_selection: selection,
            plan_sha256: plan_digest(&InstallPlan { runs: vec![] }).unwrap(),
            source_games: SourceGameFingerprints {
                bg1: Some("11".repeat(32)),
                bg2: "22".repeat(32),
                standalone_role: None,
            },
            artifact_identities: vec![],
            tool_identities: vec![],
            staged_bg1: Some(root.join("bg1")),
            staged_bg2: root.join("game"),
        };
        SessionStore::create(&root, SessionEvent::Created(Box::new(created.clone()))).unwrap();
        ManagedInstallRegistry::open_or_create(&app)
            .unwrap()
            .publish_campaign(&created)
            .unwrap();
        Fixture {
            _temp: temp,
            app,
            local,
            locks,
            root,
            cache,
            source,
        }
    }
    /// Each fixture's stand-in for the Documents folder, beside its app data.
    struct FixtureDocuments(PathBuf);
    impl DocumentsLocator for FixtureDocuments {
        fn documents_dir(&self) -> io::Result<PathBuf> {
            Ok(self.0.clone())
        }
    }
    fn documents(app: &Path) -> FixtureDocuments {
        FixtureDocuments(app.with_file_name("Documents"))
    }
    /// The app's preview, with the fixture's Documents folder instead of the player's.
    fn preview(app: &Path, install_id: &str) -> Result<RemovalPlan, RemovalError> {
        preview_with(app, install_id, &documents(app))
    }
    fn run(f: &Fixture, plan: &RemovalPlan) -> Result<RemovalOutcome, RemovalError> {
        execute_with(
            &f.app,
            &f.locks,
            plan,
            &documents(&f.app),
            &Host::default(),
            &mut |_| Ok(()),
        )
    }
    #[test]
    fn preview_and_cancel_do_not_remove_anything() {
        let f = fixture();
        let plan = preview(&f.app, "fixture-removal").unwrap();
        assert_eq!(plan.action, RemovalAction::Delete);
        assert!(f.root.join("game/game.exe").exists());
        assert!(!journal_path(&f.app, "fixture-removal").exists());
    }
    #[test]
    fn deletes_only_registered_copy_and_preserves_source_cache_and_saves() {
        let f = fixture();
        let saves = f._temp.path().join("Documents/save");
        fs::create_dir_all(&saves).unwrap();
        fs::write(saves.join("saved.gam"), "save").unwrap();
        let registry = ManagedInstallRegistry::open_or_create(&f.app).unwrap();
        let campaign = registry.list_campaigns().unwrap().remove(0).record;
        fs::write(
            f.root.join(".chriz/install-receipt.json"),
            "completed receipt",
        )
        .unwrap();
        registry
            .publish(&crate::registry::ManagedInstallRecord {
                schema_version: crate::registry::REGISTRY_SCHEMA_VERSION,
                install_id: campaign.install_id,
                display_name: "Completed fixture".into(),
                managed_root: f.root.clone(),
                recipe_version: "1.0.0".into(),
                recipe_sha256: campaign.recipe_sha256,
                engine_name: "fixture".into(),
                managed_save_root: saves.canonicalize().unwrap(),
                launch_path: f.root.join("game/game.exe"),
                receipt_sha256: sha256_bytes(b"completed receipt"),
                completed_at_millis: 1,
                recipe_id: None,
            })
            .unwrap();
        assert_eq!(
            preview(&f.app, "fixture-removal")
                .unwrap()
                .preserved_save_path,
            Some(saves.canonicalize().unwrap())
        );
        run(&f, &preview(&f.app, "fixture-removal").unwrap()).unwrap();
        assert!(!f.root.exists());
        assert!(saves.join("saved.gam").exists());
        assert!(f.source.join("original.txt").exists());
        assert!(f.cache.join("archive.zip").exists());
        assert!(ManagedInstallRegistry::open_or_create(&f.app)
            .unwrap()
            .list_campaigns()
            .unwrap()
            .is_empty());
        assert!(registry.list().unwrap().is_empty());
    }
    /// Reserves the fixture's saved-game profile exactly as installing does: a folder in the
    /// fixture's Documents that holds only CEBG's ownership marker. Its name goes into
    /// `engine.lua`, where removal finds it while the installation is incomplete.
    fn reserve_profile(f: &Fixture) -> PathBuf {
        let base = f.root.parent().unwrap();
        let sources = [base.join("bg1-source"), base.join("bg2-source")];
        for source in &sources {
            fs::create_dir(source).unwrap();
        }
        let layout =
            crate::stage::ManagedLayout::prepare(&f.root, &sources[0], &sources[1]).unwrap();
        let identity = crate::stage::reserve_save_identity(
            &documents(&f.app),
            &layout,
            "Removal fixture",
            "fixture-removal",
        )
        .unwrap();
        fs::write(
            f.root.join("game/engine.lua"),
            format!("engine_name = \"{}\"\n", identity.engine_name),
        )
        .unwrap();
        identity.save_root
    }
    /// Lists the fixture as a completed installation whose saved-game profile is `profile`.
    fn complete(f: &Fixture, profile: &Path) {
        let registry = ManagedInstallRegistry::open_or_create(&f.app).unwrap();
        let campaign = registry.list_campaigns().unwrap().remove(0).record;
        fs::write(
            f.root.join(".chriz/install-receipt.json"),
            "completed receipt",
        )
        .unwrap();
        registry
            .publish(&crate::registry::ManagedInstallRecord {
                schema_version: crate::registry::REGISTRY_SCHEMA_VERSION,
                install_id: campaign.install_id,
                display_name: "Completed fixture".into(),
                managed_root: f.root.clone(),
                recipe_version: "1.0.0".into(),
                recipe_sha256: campaign.recipe_sha256,
                engine_name: profile.file_name().unwrap().to_str().unwrap().into(),
                managed_save_root: profile.to_path_buf(),
                launch_path: f.root.join("game/game.exe"),
                receipt_sha256: sha256_bytes(b"completed receipt"),
                completed_at_millis: 1,
                recipe_id: None,
            })
            .unwrap();
    }
    fn assert_unused(plan: &RemovalPlan, profile: &Path) {
        assert_eq!(plan.unused_save_path.as_deref(), Some(profile));
        assert_eq!(plan.preserved_save_path, None);
    }
    fn assert_kept(plan: &RemovalPlan, profile: &Path) {
        assert_eq!(plan.preserved_save_path.as_deref(), Some(profile));
        assert_eq!(plan.unused_save_path, None);
    }
    #[test]
    fn an_unused_profile_of_an_incomplete_installation_is_deleted_with_it() {
        let f = fixture();
        let profile = reserve_profile(&f);

        let plan = preview(&f.app, "fixture-removal").unwrap();
        assert_eq!(plan.action, RemovalAction::Delete);
        assert_unused(&plan, &profile);
        assert_eq!(run(&f, &plan).unwrap(), RemovalOutcome::default());

        assert!(!f.root.exists());
        assert!(!profile.exists());
        assert!(documents(&f.app).0.is_dir());
    }
    #[test]
    fn a_completed_installation_deletes_its_unused_profile_too() {
        let f = fixture();
        let profile = reserve_profile(&f);
        complete(&f, &profile);

        let plan = preview(&f.app, "fixture-removal").unwrap();
        assert_unused(&plan, &profile);
        assert_eq!(run(&f, &plan).unwrap(), RemovalOutcome::default());

        assert!(!f.root.exists());
        assert!(!profile.exists());
    }
    /// The game creates its settings when it first starts with a profile, and saves only later.
    #[test]
    fn a_profile_with_anything_else_in_it_is_kept() {
        type Addition = fn(&Path);
        let additions: [(&str, Addition); 2] = [
            ("settings", |profile| {
                fs::write(profile.join("Baldur.lua"), "-- settings").unwrap()
            }),
            ("an empty folder", |profile| {
                fs::create_dir(profile.join("save")).unwrap()
            }),
        ];
        for (what, add) in additions {
            let f = fixture();
            let profile = reserve_profile(&f);
            add(&profile);

            let plan = preview(&f.app, "fixture-removal").unwrap();
            assert_kept(&plan, &profile);
            assert_eq!(run(&f, &plan).unwrap(), RemovalOutcome::default());

            assert!(!f.root.exists(), "{what}");
            assert!(profile.join(SAVE_OWNER_MARKER).is_file(), "{what}");
            assert_eq!(fs::read_dir(&profile).unwrap().count(), 2, "{what}");
        }
    }
    #[test]
    fn a_profile_whose_marker_records_something_else_is_kept() {
        type Change = fn(&mut serde_json::Value);
        let changes: [(&str, Change); 5] = [
            ("another installation", |owner| {
                owner["install_id"] = "another-install".into()
            }),
            ("another folder", |owner| {
                owner["managed_root"] = "//?/c:/elsewhere".into()
            }),
            ("another profile", |owner| {
                owner["engine_name"] = "Another profile - 0123456789ab".into()
            }),
            ("another format", |owner| owner["schema"] = 2.into()),
            ("nothing", |owner| *owner = serde_json::json!({})),
        ];
        for (what, change) in changes {
            let f = fixture();
            let profile = reserve_profile(&f);
            let marker = profile.join(SAVE_OWNER_MARKER);
            let mut owner = serde_json::from_slice(&fs::read(&marker).unwrap()).unwrap();
            change(&mut owner);
            fs::write(&marker, serde_json::to_vec(&owner).unwrap()).unwrap();

            let plan = preview(&f.app, "fixture-removal").unwrap();
            assert_kept(&plan, &profile);
            run(&f, &plan).unwrap();

            assert!(marker.is_file(), "{what}");
        }
    }
    /// Left by a reservation or a removal that was interrupted between its two steps.
    #[test]
    fn an_empty_profile_is_deleted_too() {
        let f = fixture();
        let profile = reserve_profile(&f);
        fs::remove_file(profile.join(SAVE_OWNER_MARKER)).unwrap();

        let plan = preview(&f.app, "fixture-removal").unwrap();
        assert_unused(&plan, &profile);
        run(&f, &plan).unwrap();

        assert!(!profile.exists());
    }
    /// OneDrive marks every folder it syncs read-only, the player's Documents folder included.
    #[cfg(windows)]
    #[test]
    fn a_read_only_unused_profile_is_deleted() {
        let f = fixture();
        let profile = reserve_profile(&f);
        let mut permissions = fs::metadata(&profile).unwrap().permissions();
        permissions.set_readonly(true);
        fs::set_permissions(&profile, permissions).unwrap();

        let plan = preview(&f.app, "fixture-removal").unwrap();
        assert_unused(&plan, &profile);
        assert_eq!(run(&f, &plan).unwrap(), RemovalOutcome::default());

        assert!(!profile.exists());
    }
    #[test]
    fn forgetting_a_missing_installation_deletes_its_unused_profile() {
        let f = fixture();
        let profile = reserve_profile(&f);
        complete(&f, &profile);
        let moved = f._temp.path().join("moved");
        fs::rename(&f.root, &moved).unwrap();

        let plan = preview(&f.app, "fixture-removal").unwrap();
        assert_eq!(plan.action, RemovalAction::Forget);
        assert_unused(&plan, &profile);
        assert_eq!(run(&f, &plan).unwrap(), RemovalOutcome::default());

        assert!(!profile.exists());
        assert!(moved.join("game/game.exe").exists());
        assert_eq!(registered_campaigns(&f), 0);
    }
    /// Removing only the entry of a folder that cannot be proven deletes nothing at all.
    #[test]
    fn an_installation_that_is_only_unlisted_keeps_even_an_unused_profile() {
        let f = fixture();
        let profile = reserve_profile(&f);
        complete(&f, &profile);
        fs::remove_dir_all(f.root.join(".chriz")).unwrap();

        let plan = preview(&f.app, "fixture-removal").unwrap();
        assert_eq!(plan.action, RemovalAction::Unlist);
        assert_kept(&plan, &profile);
        run(&f, &plan).unwrap();

        assert!(profile.join(SAVE_OWNER_MARKER).is_file());
        assert_eq!(registered_campaigns(&f), 0);
    }
    #[test]
    fn a_profile_used_after_confirmation_invalidates_it() {
        let f = fixture();
        let profile = reserve_profile(&f);
        let plan = preview(&f.app, "fixture-removal").unwrap();
        assert_unused(&plan, &profile);
        fs::write(profile.join("Baldur.lua"), "-- settings").unwrap();

        let error = run(&f, &plan).unwrap_err();

        assert!(
            error.to_string().contains("changed since confirmation"),
            "{error}"
        );
        assert!(f.root.join("game/game.exe").exists());
        assert!(profile.join("Baldur.lua").is_file());
        assert!(profile.join(SAVE_OWNER_MARKER).is_file());
    }
    /// The profile is checked again just before it is deleted. Something that arrives in it
    /// meanwhile keeps it, and the removal of the installation still succeeds.
    #[test]
    fn a_profile_used_during_removal_is_kept_and_reported() {
        let f = fixture();
        let profile = reserve_profile(&f);

        let outcome = delete_with_last_step(&f, &mut || {
            fs::write(profile.join("Baldur.lua"), "-- settings").unwrap();
        })
        .unwrap();

        assert_eq!(outcome.unused_save_path_kept, Some(profile.clone()));
        assert!(!f.root.exists());
        assert_eq!(registered_campaigns(&f), 0);
        assert!(profile.join("Baldur.lua").is_file());
        assert!(profile.join(SAVE_OWNER_MARKER).is_file());
    }
    #[test]
    fn a_profile_swapped_for_a_link_during_removal_is_never_followed() {
        let f = fixture();
        let profile = reserve_profile(&f);
        let elsewhere = f._temp.path().join("elsewhere");

        let outcome = delete_with_last_step(&f, &mut || {
            fs::rename(&profile, &elsewhere).unwrap();
            link_directory(&profile, &elsewhere);
        })
        .unwrap();

        assert_eq!(outcome.unused_save_path_kept, Some(profile.clone()));
        assert!(elsewhere.join(SAVE_OWNER_MARKER).is_file());
        assert!(crate::reparse::metadata_is_link(
            &profile,
            &fs::symlink_metadata(&profile).unwrap()
        ));
    }
    #[test]
    fn a_linked_profile_is_kept_without_following_it() {
        let f = fixture();
        let profile = reserve_profile(&f);
        let elsewhere = f._temp.path().join("elsewhere");
        fs::rename(&profile, &elsewhere).unwrap();
        link_directory(&profile, &elsewhere);

        let plan = preview(&f.app, "fixture-removal").unwrap();
        assert_kept(&plan, &profile);
        run(&f, &plan).unwrap();

        assert!(elsewhere.join(SAVE_OWNER_MARKER).is_file());
        assert!(crate::reparse::metadata_is_link(
            &profile,
            &fs::symlink_metadata(&profile).unwrap()
        ));
    }
    /// Another program, such as a virus scanner or a sync client, holds the marker open. The
    /// installation is still removed, and the profile is reported.
    #[cfg(windows)]
    #[test]
    fn an_unused_profile_held_open_by_another_program_is_kept_and_reported() {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_SHARE_READ: u32 = 1;

        let f = fixture();
        let profile = reserve_profile(&f);
        let mut holder = None;

        let outcome = delete_with_last_step(&f, &mut || {
            holder = Some(
                fs::OpenOptions::new()
                    .read(true)
                    .share_mode(FILE_SHARE_READ)
                    .open(profile.join(SAVE_OWNER_MARKER))
                    .unwrap(),
            );
        })
        .unwrap();

        assert_eq!(outcome.unused_save_path_kept, Some(profile.clone()));
        assert!(!f.root.exists());
        assert_eq!(registered_campaigns(&f), 0);
        drop(holder);
        assert!(profile.join(SAVE_OWNER_MARKER).is_file());
    }
    /// An interrupted removal goes on with the profile decision it was confirmed with.
    #[test]
    fn an_interrupted_removal_still_deletes_the_unused_profile() {
        let f = fixture();
        let profile = reserve_profile(&f);
        let plan = preview(&f.app, "fixture-removal").unwrap();
        execute_with(
            &f.app,
            &f.locks,
            &plan,
            &documents(&f.app),
            &Host::default(),
            &mut |_| Err(io::Error::other("stop")),
        )
        .unwrap_err();
        assert!(profile.join(SAVE_OWNER_MARKER).is_file());

        let retry = preview(&f.app, "fixture-removal").unwrap();
        assert_unused(&retry, &profile);
        assert_eq!(run(&f, &retry).unwrap(), RemovalOutcome::default());

        assert!(!f.root.exists());
        assert!(!profile.exists());
    }
    #[test]
    fn a_documents_folder_inside_the_installation_is_refused() {
        let f = fixture();
        let inside = FixtureDocuments(f.root.join("game/Documents"));
        let error = preview_with(&f.app, "fixture-removal", &inside).unwrap_err();
        assert!(error.to_string().contains("Documents folder"), "{error}");
        assert!(f.root.join("game/game.exe").exists());
    }
    #[test]
    fn unknown_and_forged_identity_are_refused() {
        let f = fixture();
        assert!(preview(&f.app, "../source").is_err());
        let mut plan = preview(&f.app, "fixture-removal").unwrap();
        plan.managed_root = f.source.clone();
        assert!(run(&f, &plan).is_err());
        assert!(f.source.join("original.txt").exists());
    }
    #[test]
    fn missing_root_can_only_forget_and_reappearing_root_invalidates_confirmation() {
        let f = fixture();
        let moved = f._temp.path().join("moved");
        fs::rename(&f.root, &moved).unwrap();
        let plan = preview(&f.app, "fixture-removal").unwrap();
        assert_eq!(plan.action, RemovalAction::Forget);
        fs::create_dir(&f.root).unwrap();
        assert!(run(&f, &plan).is_err());
        fs::remove_dir(&f.root).unwrap();
        run(&f, &plan).unwrap();
        assert!(moved.join("game/game.exe").exists());
    }
    #[test]
    fn replacement_root_is_not_owned() {
        let f = fixture();
        let plan = preview(&f.app, "fixture-removal").unwrap();
        fs::rename(&f.root, f._temp.path().join("moved")).unwrap();
        fs::create_dir(&f.root).unwrap();
        fs::write(f.root.join("personal.txt"), "not ours").unwrap();
        assert!(run(&f, &plan).is_err());
        assert!(f.root.join("personal.txt").exists());
    }
    #[test]
    fn active_target_lock_and_process_refuse_deletion() {
        let f = fixture();
        let plan = preview(&f.app, "fixture-removal").unwrap();
        // Held at the legacy path, as an older build or the CLI would hold it.
        let lock = crate::lock::TargetLock::try_acquire(
            f.local.join("Chriz BG Collection").join("locks"),
            &f.root,
        )
        .unwrap();
        assert!(run(&f, &plan).is_err());
        drop(lock);
        let host = Host {
            running: vec![f.root.join("game/game.exe")],
        };
        assert!(execute_with(
            &f.app,
            &f.locks,
            &plan,
            &documents(&f.app),
            &host,
            &mut |_| Ok(())
        )
        .is_err());
        assert!(f.root.join("game/game.exe").exists());
    }
    #[test]
    fn interrupted_final_metadata_cleanup_is_retryable_without_losing_registry_identity() {
        let f = fixture();
        let plan = preview(&f.app, "fixture-removal").unwrap();
        let error = execute_with(
            &f.app,
            &f.locks,
            &plan,
            &documents(&f.app),
            &Host::default(),
            &mut |path| {
                if path == f.root {
                    Err(io::Error::new(
                        io::ErrorKind::PermissionDenied,
                        "fixture locked folder",
                    ))
                } else {
                    Ok(())
                }
            },
        )
        .unwrap_err();
        assert!(error.to_string().contains("fixture locked folder"));
        assert!(!f.root.join(".chriz").exists());
        assert!(f
            .app
            .join("managed-campaigns/fixture-removal.json")
            .exists());
        let retry = preview(&f.app, "fixture-removal").unwrap();
        run(&f, &retry).unwrap();
        assert!(!f.root.exists());
    }
    #[test]
    fn partial_deletion_journal_cannot_authorize_replacement_folder() {
        let f = fixture();
        let plan = preview(&f.app, "fixture-removal").unwrap();
        execute_with(
            &f.app,
            &f.locks,
            &plan,
            &documents(&f.app),
            &Host::default(),
            &mut |_| Err(io::Error::other("stop")),
        )
        .unwrap_err();
        fs::rename(&f.root, f._temp.path().join("moved")).unwrap();
        fs::create_dir(&f.root).unwrap();
        fs::write(f.root.join("personal.txt"), "not ours").unwrap();
        let replacement = preview(&f.app, "fixture-removal").unwrap();
        assert_eq!(replacement.action, RemovalAction::Unlist);
        run(&f, &replacement).unwrap();
        assert!(f.root.join("personal.txt").exists());
        assert!(!journal_path(&f.app, "fixture-removal").exists());
    }
    fn registered_campaigns(f: &Fixture) -> usize {
        ManagedInstallRegistry::open_or_create(&f.app)
            .unwrap()
            .list_campaigns()
            .unwrap()
            .len()
    }
    /// The reported case: old installation folders were partly deleted by hand, including
    /// their install records. The entry can leave My installs; no remaining file is deleted.
    #[test]
    fn folder_without_install_records_is_only_unlisted_and_keeps_every_file() {
        let f = fixture();
        fs::remove_dir_all(f.root.join(".chriz")).unwrap();
        let plan = preview(&f.app, "fixture-removal").unwrap();
        assert_eq!(plan.action, RemovalAction::Unlist);
        assert_eq!(
            plan.reason.as_deref(),
            Some("Its CEBG install records are missing or damaged.")
        );
        assert_eq!(plan.protected_paths, std::slice::from_ref(&f.app));

        run(&f, &plan).unwrap();

        assert!(f.root.join("game/game.exe").exists());
        assert_eq!(registered_campaigns(&f), 0);
        assert!(preview(&f.app, "fixture-removal").is_err());
    }
    #[test]
    fn damaged_install_records_are_only_unlisted() {
        let f = fixture();
        fs::write(f.root.join(".chriz/ledger/0000000000.json"), b"{ damaged").unwrap();
        let plan = preview(&f.app, "fixture-removal").unwrap();
        assert_eq!(plan.action, RemovalAction::Unlist);
        run(&f, &plan).unwrap();
        assert!(f.root.join("game/game.exe").exists());
        assert!(f.root.join(".chriz/ledger/0000000000.json").exists());
        assert_eq!(registered_campaigns(&f), 0);
    }
    /// Records that cannot be read at the moment, here because access is denied, are not
    /// missing: the preview fails instead of offering to drop a working installation.
    #[cfg(windows)]
    #[test]
    fn unreadable_install_records_are_neither_deleted_nor_unlisted() {
        let f = fixture();
        let ledger = f.root.join(".chriz/ledger");
        let denied = std::process::Command::new("icacls")
            .arg(&ledger)
            .args(["/deny", "*S-1-1-0:(RD)"])
            .output()
            .unwrap();
        assert!(denied.status.success());
        let result = preview(&f.app, "fixture-removal");
        let restored = std::process::Command::new("icacls")
            .arg(&ledger)
            .args(["/remove:d", "*S-1-1-0"])
            .output()
            .unwrap();
        assert!(restored.status.success());

        let error = result.unwrap_err();
        assert!(
            error
                .to_string()
                .contains("Cannot read this folder's install records"),
            "{error}"
        );
        assert_eq!(
            preview(&f.app, "fixture-removal").unwrap().action,
            RemovalAction::Delete
        );
    }
    #[test]
    fn unlisting_holds_the_target_lock_and_restored_records_invalidate_it() {
        let f = fixture();
        let records = f.root.join(".chriz");
        let held = f._temp.path().join("held-records");
        fs::rename(&records, &held).unwrap();
        let plan = preview(&f.app, "fixture-removal").unwrap();
        assert_eq!(plan.action, RemovalAction::Unlist);

        let lock = f.locks.try_acquire(&f.root).unwrap();
        assert!(run(&f, &plan).is_err());
        drop(lock);
        assert_eq!(registered_campaigns(&f), 1);

        fs::rename(&held, &records).unwrap();
        let error = run(&f, &plan).unwrap_err();
        assert!(
            error.to_string().contains("changed since confirmation"),
            "{error}"
        );
        assert_eq!(registered_campaigns(&f), 1);
        assert_eq!(
            preview(&f.app, "fixture-removal").unwrap().action,
            RemovalAction::Delete
        );
    }
    /// Shared downloads are not part of an installation: a user who deleted CEBG's cache folder
    /// can still delete a proven installation, and the recorded cache path stays protected.
    #[test]
    fn deleted_shared_cache_does_not_block_deleting_a_proven_installation() {
        let f = fixture();
        fs::remove_dir_all(&f.cache).unwrap();
        let plan = preview(&f.app, "fixture-removal").unwrap();
        assert_eq!(plan.action, RemovalAction::Delete);
        assert!(plan.protected_paths.contains(&f.cache));
        run(&f, &plan).unwrap();
        assert!(!f.root.exists());
        assert!(f.source.join("original.txt").exists());
        assert_eq!(registered_campaigns(&f), 0);
    }
    /// Replaces one recorded path in the fixture's only ledger record. Record zero has no
    /// successor whose hash binds its bytes, so the edited ledger is otherwise intact.
    fn rewrite_recorded_path(f: &Fixture, field: &str, value: &Path) {
        fn replace(json: &mut serde_json::Value, field: &str, value: &serde_json::Value) -> bool {
            match json {
                serde_json::Value::Object(map) => {
                    if let Some(slot) = map.get_mut(field) {
                        *slot = value.clone();
                        return true;
                    }
                    map.values_mut().any(|child| replace(child, field, value))
                }
                serde_json::Value::Array(items) => {
                    items.iter_mut().any(|child| replace(child, field, value))
                }
                _ => false,
            }
        }
        let record = f.root.join(".chriz/ledger/0000000000.json");
        let mut json: serde_json::Value =
            serde_json::from_slice(&fs::read(&record).unwrap()).unwrap();
        assert!(replace(&mut json, field, &serde_json::json!(value)));
        fs::write(&record, serde_json::to_vec(&json).unwrap()).unwrap();
    }
    /// A cache folder replaced by a file is not part of the installation either; the general
    /// replay, which uses the cache, still refuses it.
    #[test]
    fn a_cache_replaced_by_a_file_does_not_block_deleting_a_proven_installation() {
        let f = fixture();
        fs::remove_dir_all(&f.cache).unwrap();
        fs::write(&f.cache, "not a cache").unwrap();
        assert!(SessionStore::open(&f.root).unwrap().replay().is_err());
        let plan = preview(&f.app, "fixture-removal").unwrap();
        assert_eq!(plan.action, RemovalAction::Delete);
        assert!(plan.protected_paths.contains(&f.cache));
        run(&f, &plan).unwrap();
        assert!(!f.root.exists());
        assert_eq!(fs::read_to_string(&f.cache).unwrap(), "not a cache");
        assert_eq!(registered_campaigns(&f), 0);
    }
    /// Downloads on a drive that is not connected neither prove nor disprove ownership, and
    /// cannot overlap the existing folder.
    #[cfg(windows)]
    #[test]
    fn a_cache_on_a_disconnected_drive_does_not_block_deleting_a_proven_installation() {
        let f = fixture();
        let drive = ('D'..='Z')
            .rev()
            .map(|letter| PathBuf::from(format!("{letter}:\\")))
            .find(|drive| !drive.exists())
            .expect("an unused drive letter");
        let cache = drive.join("cebg-cache");
        rewrite_recorded_path(&f, "cache_root", &cache);
        let plan = preview(&f.app, "fixture-removal").unwrap();
        assert_eq!(plan.action, RemovalAction::Delete);
        assert!(plan.protected_paths.contains(&cache));
        run(&f, &plan).unwrap();
        assert!(!f.root.exists());
        assert!(f.source.join("original.txt").exists());
        assert_eq!(registered_campaigns(&f), 0);
    }
    /// Records made for a folder that no longer exists belong to a different installation. The
    /// entry can leave the list; nothing is deleted.
    #[test]
    fn records_made_for_a_missing_folder_are_only_unlisted() {
        let f = fixture();
        rewrite_recorded_path(&f, "managed_root", &f._temp.path().join("elsewhere"));
        let plan = preview(&f.app, "fixture-removal").unwrap();
        assert_eq!(plan.action, RemovalAction::Unlist);
        assert_eq!(
            plan.reason.as_deref(),
            Some("Its CEBG install records belong to a different installation.")
        );
        run(&f, &plan).unwrap();
        assert!(f.root.join("game/game.exe").exists());
        assert!(f.root.join(".chriz/ledger/0000000000.json").exists());
        assert_eq!(registered_campaigns(&f), 0);
    }
    /// Only missing or damaged records inside the folder justify removing a working entry from
    /// the list; anything unreadable for the moment, or missing outside it, does not.
    #[test]
    fn only_missing_or_damaged_records_inside_the_folder_are_unusable() {
        let root = Path::new(if cfg!(windows) {
            r"C:\games\cebg"
        } else {
            "/games/cebg"
        });
        let failed = |path: &Path, kind: io::ErrorKind| EngineError::Io {
            path: path.to_path_buf(),
            source: io::Error::from(kind),
        };
        let inside = root.join(".chriz/ledger");
        let outside = root.parent().unwrap().join("downloads");
        assert!(records_unusable(
            &failed(&inside, io::ErrorKind::NotFound),
            root
        ));
        assert!(!records_unusable(
            &failed(&inside, io::ErrorKind::PermissionDenied),
            root
        ));
        assert!(!records_unusable(
            &failed(&outside, io::ErrorKind::NotFound),
            root
        ));
        assert!(records_unusable(
            &EngineError::SessionLedger {
                path: inside.clone(),
                message: "damaged".into(),
            },
            root
        ));
    }
    /// A directory junction on Windows and a symbolic link elsewhere; both are disposable.
    fn link_directory(link: &Path, target: &Path) {
        #[cfg(windows)]
        {
            let output = std::process::Command::new("cmd.exe")
                .args(["/c", "mklink", "/J"])
                .arg(link)
                .arg(target)
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
        #[cfg(unix)]
        std::os::unix::fs::symlink(target, link).unwrap();
    }
    /// Cleaning up a journal must never follow a link out of application data. The check runs
    /// before anything changes, so the entry also stays.
    #[test]
    fn a_linked_journal_folder_is_refused_before_anything_changes() {
        let f = fixture();
        let outside = f._temp.path().join("outside");
        fs::create_dir(&outside).unwrap();
        fs::write(outside.join("fixture-removal.json"), "not a journal").unwrap();
        link_directory(&f.app.join("installation-removals"), &outside);
        fs::rename(&f.root, f._temp.path().join("moved")).unwrap();
        let plan = preview(&f.app, "fixture-removal").unwrap();
        assert_eq!(plan.action, RemovalAction::Forget);

        let error = run(&f, &plan).unwrap_err();

        assert!(
            error.to_string().contains("Refusing linked/reparse path"),
            "{error}"
        );
        assert_eq!(
            fs::read_to_string(outside.join("fixture-removal.json")).unwrap(),
            "not a journal"
        );
        assert_eq!(registered_campaigns(&f), 1);
    }
    /// Deletes the installation, calling `last_step` just before its folder itself is removed:
    /// after its journal was written, before My installs is updated and the journal cleaned up.
    fn delete_with_last_step(
        f: &Fixture,
        last_step: &mut dyn FnMut(),
    ) -> Result<RemovalOutcome, RemovalError> {
        let plan = preview(&f.app, "fixture-removal").unwrap();
        assert_eq!(plan.action, RemovalAction::Delete);
        execute_with(
            &f.app,
            &f.locks,
            &plan,
            &documents(&f.app),
            &Host::default(),
            &mut |path| {
                if path == f.root {
                    assert!(journal_path(&f.app, "fixture-removal").is_file());
                    last_step();
                }
                Ok(())
            },
        )
    }
    /// The installation is gone and no longer listed, so the removal succeeded even when its
    /// journal cannot be cleaned up afterwards; the item that took its place is left alone.
    #[test]
    fn a_journal_that_cannot_be_cleaned_up_does_not_fail_a_completed_removal() {
        let f = fixture();
        let journal = journal_path(&f.app, "fixture-removal");

        delete_with_last_step(&f, &mut || {
            fs::remove_file(&journal).unwrap();
            fs::create_dir(&journal).unwrap();
            fs::write(journal.join("kept.txt"), "not a journal").unwrap();
        })
        .unwrap();

        assert!(!f.root.exists());
        assert_eq!(registered_campaigns(&f), 0);
        assert_eq!(
            fs::read_to_string(journal.join("kept.txt")).unwrap(),
            "not a journal"
        );
    }
    /// The reported case: another program, such as a virus scanner, holds the journal open.
    #[cfg(windows)]
    #[test]
    fn a_journal_held_open_by_another_program_does_not_fail_a_completed_removal() {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_SHARE_READ: u32 = 1;

        let f = fixture();
        let journal = journal_path(&f.app, "fixture-removal");
        let mut holder = None;

        delete_with_last_step(&f, &mut || {
            holder = Some(
                fs::OpenOptions::new()
                    .read(true)
                    .share_mode(FILE_SHARE_READ)
                    .open(&journal)
                    .unwrap(),
            );
        })
        .unwrap();

        assert!(holder.is_some());
        assert!(!f.root.exists());
        assert_eq!(registered_campaigns(&f), 0);
        assert!(journal.is_file());
        drop(holder);
    }
    /// Cleaning up must not follow a link that replaced the journal folder after it was first
    /// inspected, and the completed removal still succeeds.
    #[test]
    fn journal_cleanup_never_follows_a_link_that_appeared_during_removal() {
        let f = fixture();
        let outside = f._temp.path().join("outside");
        fs::create_dir(&outside).unwrap();
        fs::write(outside.join("fixture-removal.json"), "not a journal").unwrap();
        let journals = f.app.join("installation-removals");

        delete_with_last_step(&f, &mut || {
            fs::rename(&journals, f._temp.path().join("moved-journals")).unwrap();
            link_directory(&journals, &outside);
        })
        .unwrap();

        assert!(!f.root.exists());
        assert_eq!(registered_campaigns(&f), 0);
        assert_eq!(
            fs::read_to_string(outside.join("fixture-removal.json")).unwrap(),
            "not a journal"
        );
    }
    /// A registered folder replaced by a link is never followed or deleted, but its entry can
    /// leave the list.
    #[test]
    fn a_root_replaced_by_a_link_is_only_unlisted_without_following_it() {
        let f = fixture();
        fs::rename(&f.root, f._temp.path().join("moved")).unwrap();
        link_directory(&f.root, &f.source);
        let plan = preview(&f.app, "fixture-removal").unwrap();
        assert_eq!(plan.action, RemovalAction::Unlist);
        assert_eq!(
            plan.reason.as_deref(),
            Some("Its location is no longer a plain folder.")
        );
        run(&f, &plan).unwrap();
        assert!(f.source.join("original.txt").exists());
        assert!(crate::reparse::metadata_is_link(
            &f.root,
            &fs::symlink_metadata(&f.root).unwrap()
        ));
        assert_eq!(registered_campaigns(&f), 0);
    }
    #[test]
    fn a_path_that_is_no_longer_a_folder_is_only_unlisted() {
        let f = fixture();
        fs::rename(&f.root, f._temp.path().join("moved")).unwrap();
        fs::write(&f.root, "a file now").unwrap();
        let plan = preview(&f.app, "fixture-removal").unwrap();
        assert_eq!(plan.action, RemovalAction::Unlist);
        run(&f, &plan).unwrap();
        assert_eq!(fs::read_to_string(&f.root).unwrap(), "a file now");
        assert_eq!(registered_campaigns(&f), 0);
    }
    #[test]
    fn broad_roots_and_source_overlap_are_rejected() {
        let f = fixture();
        assert!(reject_broad_root(f.root.ancestors().last().unwrap()).is_err());
        let mut plan = preview(&f.app, "fixture-removal").unwrap();
        plan.protected_paths.push(f.root.join("game"));
        persist_journal(&f.app, &plan).unwrap();
        assert!(preview(&f.app, "fixture-removal").is_err());
    }

    #[cfg(windows)]
    #[test]
    fn windows_drive_child_can_reach_ownership_checks_but_broad_paths_cannot() {
        for folder in [r"D:\My BG Campaign", r"\\?\D:\My BG Campaign"] {
            reject_broad_root(Path::new(folder)).unwrap();
        }
        for broad in [
            r"D:\",
            r"\\?\D:\",
            r"D:\..",
            r"D:\Users",
            r"D:\ProgramData",
            r"D:\Windows",
            r"C:\Games",
            r"\\?\C:\Games\",
            r"\\server\share",
            r"\\server\share\folder",
        ] {
            assert!(reject_broad_root(Path::new(broad)).is_err(), "{broad}");
        }
    }

    #[cfg(windows)]
    fn disconnected_campaign(f: &Fixture, child: &str) -> PathBuf {
        let drive = ('D'..='Z')
            .rev()
            .map(|letter| PathBuf::from(format!(r"\\?\{letter}:\")))
            .find(|drive| !drive.exists())
            .unwrap();
        let root = drive.join(child);
        let path = f.app.join("managed-campaigns/fixture-removal.json");
        let mut record: crate::registry::ManagedCampaignRecord =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        record.managed_root = root.clone();
        fs::write(path, serde_json::to_vec(&record).unwrap()).unwrap();
        root
    }

    #[cfg(windows)]
    #[test]
    fn disconnected_drive_only_removes_the_confirmed_entry() {
        for child in [r"My BG Campaign", r"Games\Another Campaign"] {
            let f = fixture();
            let profile = reserve_profile(&f);
            let root = disconnected_campaign(&f, child);
            let plan = preview(&f.app, "fixture-removal").unwrap();
            assert_eq!(plan.managed_root, root);
            assert_eq!(plan.action, RemovalAction::Unlist);
            assert_eq!(plan.unused_save_path, None);
            assert!(f.locks.try_acquire(&root).is_err());
            let held = f.locks.lock_offline_entry(&root).unwrap();
            assert!(run(&f, &plan).is_err());
            assert_eq!(registered_campaigns(&f), 1);
            drop(held);
            run(&f, &plan).unwrap();
            assert_eq!(registered_campaigns(&f), 0);
            assert!(profile.join(SAVE_OWNER_MARKER).is_file());
            assert!(f.root.join("game/game.exe").is_file());
        }
    }

    #[cfg(windows)]
    #[test]
    fn disconnected_completed_drive_child_keeps_local_saves_and_unlists_both_records() {
        let f = fixture();
        let profile = reserve_profile(&f);
        complete(&f, &profile);
        let save = profile.join("save/000000001-Test/BALDUR.GAM");
        fs::create_dir_all(save.parent().unwrap()).unwrap();
        fs::write(&save, "player game").unwrap();
        let root = disconnected_campaign(&f, "My BG Campaign");
        let path = f.app.join("managed-installs/fixture-removal.json");
        let mut record: crate::registry::ManagedInstallRecord =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        record.managed_root = root.clone();
        record.launch_path = root.join("game").join("game.exe");
        fs::write(&path, serde_json::to_vec(&record).unwrap()).unwrap();

        let plan = preview(&f.app, "fixture-removal").unwrap();
        assert_eq!(plan.action, RemovalAction::Unlist);
        assert_kept(&plan, &profile);
        run(&f, &plan).unwrap();
        assert_eq!(registered_campaigns(&f), 0);
        assert!(!path.exists());
        assert_eq!(fs::read_to_string(save).unwrap(), "player game");
    }

    #[cfg(windows)]
    #[test]
    fn recorded_canonical_path_uses_the_same_lock_as_the_mounted_drive() {
        let f = fixture();
        let _lock = f.locks.try_acquire(&f.root).unwrap();
        assert!(matches!(
            f.locks.lock_offline_entry(&f.root),
            Err(crate::lock::LockError::Contended { .. })
        ));
    }

    #[cfg(windows)]
    #[test]
    fn disconnected_drive_confirmation_cannot_remove_a_changed_registration() {
        let f = fixture();
        let original = f.app.join("managed-campaigns/fixture-removal.json");
        let registered = fs::read(&original).unwrap();
        disconnected_campaign(&f, "My BG Campaign");
        let plan = preview(&f.app, "fixture-removal").unwrap();
        fs::write(original, registered).unwrap();
        assert!(run(&f, &plan).is_err());
        assert_eq!(registered_campaigns(&f), 1);
        assert!(f.root.join("game/game.exe").is_file());
    }
    /// Once the root is held, removal stays in the confirmed tree, even when a link above it is
    /// pointed elsewhere midway.
    #[cfg(windows)]
    #[test]
    fn removal_stays_in_the_held_tree_after_a_link_above_is_repointed() {
        let temp = tempfile::tempdir().unwrap();
        let checked = temp.path().join("checked");
        let other = temp.path().join("other");
        for tree in [&checked, &other] {
            for file in [
                "game/game.exe",
                "game/override/a.2da",
                ".chriz/ledger/0.json",
            ] {
                let path = tree.join("managed").join(file);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(&path, "fixture").unwrap();
            }
        }
        let elsewhere = crate::held_folder::tests::tree(&other);
        let link = temp.path().join("link");
        link_directory(&link, &checked);
        let root = HeldFolder::open_for_removal(&link.join("managed")).unwrap();
        validate_tree(&root).unwrap();
        let mut repointed = false;

        remove_tree(root, &mut |_| {
            if !repointed {
                fs::remove_dir(&link)?;
                link_directory(&link, &other);
                repointed = true;
            }
            Ok(())
        })
        .unwrap();

        assert!(repointed);
        assert_eq!(fs::read_dir(&checked).unwrap().count(), 0);
        assert_eq!(crate::held_folder::tests::tree(&other), elsewhere);
    }
    /// A folder being emptied cannot be moved away for a link to take its place, and a folder
    /// that is swapped for a link before it is reached is refused there. Nothing outside is
    /// touched.
    #[cfg(windows)]
    #[test]
    fn folders_swapped_for_links_during_removal_are_never_followed() {
        let f = fixture();
        let outside = f._temp.path().join("outside");
        fs::create_dir(&outside).unwrap();
        fs::write(outside.join("game.exe"), "not ours").unwrap();
        let plan = preview(&f.app, "fixture-removal").unwrap();
        let mut swapped = false;

        let game = f.root.join("game");
        let error = execute_with(
            &f.app,
            &f.locks,
            &plan,
            &documents(&f.app),
            &Host::default(),
            &mut |path| {
                // Neither while its contents are removed nor once it is empty.
                if path == game.join("game.exe") || path == game {
                    let moved = fs::rename(&game, f._temp.path().join("moved"));
                    assert!(moved.is_err(), "{} could be moved", path.display());
                }
                if path == game {
                    // Ownership records are removed last, so they are not reached yet.
                    fs::rename(f.root.join(".chriz"), f._temp.path().join("moved-records"))?;
                    link_directory(&f.root.join(".chriz"), &outside);
                    swapped = true;
                }
                Ok(())
            },
        )
        .unwrap_err();

        assert!(swapped);
        assert!(
            error.to_string().contains("Refusing linked path"),
            "{error}"
        );
        assert_eq!(
            fs::read_to_string(outside.join("game.exe")).unwrap(),
            "not ours"
        );
        assert_eq!(registered_campaigns(&f), 1);
    }
    /// The folder held for removal must be the one whose identity was confirmed: its path may
    /// name another folder by then.
    #[test]
    fn holding_refuses_a_folder_that_replaced_the_confirmed_one() {
        let f = fixture();
        let plan = preview(&f.app, "fixture-removal").unwrap();
        drop(hold_root(&plan).unwrap());
        fs::rename(&f.root, f._temp.path().join("moved")).unwrap();
        fs::create_dir(&f.root).unwrap();

        let error = hold_root(&plan).err().unwrap();

        assert!(
            error.to_string().contains("changed since confirmation"),
            "{error}"
        );
        assert!(f._temp.path().join("moved/game/game.exe").exists());
    }
    #[test]
    fn nested_reparse_point_is_refused_without_touching_its_target() {
        let f = fixture();
        #[cfg(windows)]
        {
            // A directory junction needs no symlink privilege. Both paths are disposable fixtures.
            let output = std::process::Command::new("cmd.exe")
                .args(["/c", "mklink", "/J"])
                .arg(f.root.join("linked-source"))
                .arg(&f.source)
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
        #[cfg(unix)]
        std::os::unix::fs::symlink(&f.source, f.root.join("linked-source")).unwrap();
        let plan = preview(&f.app, "fixture-removal").unwrap();
        assert!(run(&f, &plan).is_err());
        assert!(f.source.join("original.txt").exists());
    }
    #[cfg(windows)]
    #[test]
    fn radar_native_autostart_file_symlink_is_unlinked_without_touching_target() {
        let f = fixture();
        let outside = f._temp.path().join("outside-radar");
        fs::create_dir_all(&outside).unwrap();
        let external_exe = outside.join("BG Radar Overlay.exe");
        fs::write(&external_exe, b"keep my radar exe").unwrap();

        for folder in ["BGRadar", "BG2Radar"] {
            let dir = f.root.join("game").join(folder);
            fs::create_dir_all(&dir).unwrap();
            let link = dir.join("BG Radar Overlay.exe");
            match std::os::windows::fs::symlink_file(&external_exe, &link) {
                Ok(()) => {}
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::PermissionDenied | io::ErrorKind::Unsupported
                    ) =>
                {
                    return;
                }
                Err(error) => panic!("create radar symlink: {error}"),
            }
        }

        let plan = preview(&f.app, "fixture-removal").unwrap();
        assert_eq!(plan.action, RemovalAction::Delete);
        run(&f, &plan).unwrap();

        assert!(!f.root.exists());
        assert_eq!(fs::read(&external_exe).unwrap(), b"keep my radar exe");
        assert_eq!(registered_campaigns(&f), 0);
    }
    #[cfg(windows)]
    #[test]
    fn radar_directory_junction_or_other_file_symlink_stays_refused_during_removal() {
        let f = fixture();
        let outside = f._temp.path().join("outside-radar");
        fs::create_dir_all(&outside).unwrap();
        let external = outside.join("keep.txt");
        fs::write(&external, b"do not touch").unwrap();

        // Directory junction at game/BGRadar must still be refused.
        link_directory(&f.root.join("game/BGRadar"), &outside);
        let plan = preview(&f.app, "fixture-removal").unwrap();
        assert!(run(&f, &plan).is_err());
        assert_eq!(fs::read(&external).unwrap(), b"do not touch");

        // Any other file symlink inside game/ must also stay refused.
        let f2 = fixture();
        let other = f2.root.join("game/other.exe");
        match std::os::windows::fs::symlink_file(&external, &other) {
            Ok(()) => {}
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::PermissionDenied | io::ErrorKind::Unsupported
                ) =>
            {
                return;
            }
            Err(error) => panic!("create file symlink: {error}"),
        }
        let plan2 = preview(&f2.app, "fixture-removal").unwrap();
        assert!(run(&f2, &plan2).is_err());
        assert_eq!(fs::read(&external).unwrap(), b"do not touch");
    }

    fn create_and_publish_campaign(f: &Fixture, install_id: &str, root: &Path) {
        fs::create_dir_all(root.join("game")).unwrap();
        fs::write(root.join("game/game.exe"), format!("fixture-{install_id}")).unwrap();
        let payload = serde_json::to_vec(&serde_json::json!({
            "display_name": format!("Fixture {install_id}"),
            "bg1": {"root": f.source},
            "bg2": {"root": f.source}
        }))
        .unwrap();
        let selection = NormalizedSelection {
            platform: "windows".into(),
            features: BTreeMap::new(),
            inputs: BTreeMap::new(),
        };
        let created = CampaignCreated {
            install_id: install_id.into(),
            attempt_id: format!("attempt-{install_id}"),
            managed_root: root.to_path_buf(),
            cache_root: f.cache.clone(),
            recipe_payload_sha256: sha256_bytes(&payload),
            recipe_payload: payload,
            recipe_envelope: vec![],
            recipe_envelope_sha256: sha256_bytes(&[]),
            selection_sha256: selection_digest(&selection).unwrap(),
            normalized_selection: selection,
            plan_sha256: plan_digest(&InstallPlan { runs: vec![] }).unwrap(),
            source_games: SourceGameFingerprints {
                bg1: Some("11".repeat(32)),
                bg2: "22".repeat(32),
                standalone_role: None,
            },
            artifact_identities: vec![],
            tool_identities: vec![],
            staged_bg1: Some(root.join("bg1")),
            staged_bg2: root.join("game"),
        };
        SessionStore::create(root, SessionEvent::Created(Box::new(created.clone()))).unwrap();
        ManagedInstallRegistry::open_or_create(&f.app)
            .unwrap()
            .publish_campaign(&created)
            .unwrap();
    }

    #[test]
    fn stale_entry_sharing_folder_with_newer_installation_is_unlisted_without_touching_new_install()
    {
        let f = fixture();
        fs::remove_dir_all(&f.root).unwrap();
        create_and_publish_campaign(&f, "new-install", &f.root);

        let old_plan = preview(&f.app, "fixture-removal").unwrap();
        assert_eq!(old_plan.action, RemovalAction::Unlist);
        assert_eq!(
            old_plan.reason.as_deref(),
            Some("Its CEBG install records belong to a different installation.")
        );
        run(&f, &old_plan).unwrap();

        assert!(f.root.join("game/game.exe").is_file());
        assert!(f.root.join(".chriz/ledger/0000000000.json").is_file());
        assert_eq!(registered_campaigns(&f), 1);
        let new_plan = preview(&f.app, "new-install").unwrap();
        assert_eq!(new_plan.action, RemovalAction::Delete);
    }

    #[test]
    fn proven_installation_can_be_deleted_even_when_stale_entry_still_names_same_folder() {
        let f = fixture();
        fs::remove_dir_all(&f.root).unwrap();
        create_and_publish_campaign(&f, "new-install", &f.root);

        let new_plan = preview(&f.app, "new-install").unwrap();
        assert_eq!(new_plan.action, RemovalAction::Delete);
        run(&f, &new_plan).unwrap();
        assert!(!f.root.exists());
        assert_eq!(registered_campaigns(&f), 1);

        let old_plan = preview(&f.app, "fixture-removal").unwrap();
        assert_eq!(old_plan.action, RemovalAction::Forget);
        run(&f, &old_plan).unwrap();
        assert_eq!(registered_campaigns(&f), 0);
    }

    #[test]
    fn multiple_missing_installations_at_same_or_nested_paths_can_all_be_forgotten() {
        let f = fixture();
        let nested = f.root.join("nested");
        create_and_publish_campaign(&f, "nested-install", &nested);
        let shared_app = ManagedInstallRegistry::open_or_create(&f.app).unwrap();
        let copy_record = ManagedInstallRegistry::open_or_create(&f.app)
            .unwrap()
            .list_campaigns()
            .unwrap()
            .into_iter()
            .find(|c| c.record.install_id == "fixture-removal")
            .unwrap()
            .record;
        let mut second_same_root = copy_record;
        second_same_root.install_id = "second-same-root".into();
        let second_path = f.app.join("managed-campaigns/second-same-root.json");
        fs::write(
            &second_path,
            serde_json::to_vec_pretty(&second_same_root).unwrap(),
        )
        .unwrap();
        drop(shared_app);

        fs::remove_dir_all(&f.root).unwrap();
        assert_eq!(registered_campaigns(&f), 3);

        for id in ["fixture-removal", "second-same-root", "nested-install"] {
            let plan = preview(&f.app, id).unwrap();
            assert_eq!(plan.action, RemovalAction::Forget, "{id}");
            run(&f, &plan).unwrap();
        }
        assert_eq!(registered_campaigns(&f), 0);
    }

    #[test]
    fn deleting_proven_parent_or_child_refuses_when_nested_other_installation_folder_exists() {
        let f = fixture();
        let nested = f.root.join("nested");
        create_and_publish_campaign(&f, "nested-install", &nested);

        let err = preview(&f.app, "fixture-removal").unwrap_err();
        assert!(
            err.to_string()
                .contains("Another installation overlaps this folder."),
            "{err}"
        );
        let child_err = preview(&f.app, "nested-install").unwrap_err();
        assert!(
            child_err
                .to_string()
                .contains("Another installation overlaps this folder."),
            "{child_err}"
        );

        // Once the nested folder is gone on disk, deleting the proven parent succeeds.
        fs::remove_dir_all(&nested).unwrap();
        let parent_plan = preview(&f.app, "fixture-removal").unwrap();
        assert_eq!(parent_plan.action, RemovalAction::Delete);
        run(&f, &parent_plan).unwrap();
        assert!(!f.root.exists());

        let forget_nested = preview(&f.app, "nested-install").unwrap();
        assert_eq!(forget_nested.action, RemovalAction::Forget);
        run(&f, &forget_nested).unwrap();
        assert_eq!(registered_campaigns(&f), 0);
    }

    #[cfg(windows)]
    #[test]
    fn read_only_installation_root_and_subfolders_are_deleted() {
        let f = fixture();
        for dir in [&f.root.join("game"), &f.root.join(".chriz"), &f.root] {
            let mut permissions = fs::metadata(dir).unwrap().permissions();
            permissions.set_readonly(true);
            fs::set_permissions(dir, permissions).unwrap();
        }

        let plan = preview(&f.app, "fixture-removal").unwrap();
        assert_eq!(plan.action, RemovalAction::Delete);
        run(&f, &plan).unwrap();

        assert!(!f.root.exists());
        assert_eq!(registered_campaigns(&f), 0);
    }
}

//! Syncs the app-managed in-game Save & Debug ZIP exporter (`M_CZZDBG.lua`, `CZZDBG.menu`)
//! into a managed installation's `game/override/` folder and records `.chriz/debug-export/exporter.json`.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use serde::Serialize;

use crate::held_folder::{EntryError, EntryErrorKind, HeldFolder};

/// Lua startup script synced into `game/override/` (<= 8-char ResRef stem).
pub const LUA_FILE: &str = "M_CZZDBG.lua";
/// UI menu template synced into `game/override/` (<= 8-char ResRef stem).
pub const MENU_FILE: &str = "CZZDBG.menu";
/// Embedded Lua script content.
pub const LUA_SOURCE: &str = include_str!("ingame_debug/M_CZZDBG.lua");
/// Embedded menu template content.
pub const MENU_SOURCE: &str = include_str!("ingame_debug/CZZDBG.menu");

const DEBUG_EXPORT_SCHEMA: u32 = 1;

#[derive(Serialize)]
struct ExporterMetadata<'a> {
    schema: u32,
    managed_root: String,
    launcher_exe: Option<String>,
    product_short_name: &'a str,
}

/// Provisions `M_CZZDBG.lua`, `CZZDBG.menu`, and `.chriz/debug-export/exporter.json` for a
/// managed installation that has `game/override/M___EEex.lua`.
///
/// Returns `Ok(true)` when the in-game exporter is active/synced, `Ok(false)` when EEex is not
/// installed in `managed_root`, or `Err` on an unexpected filesystem error.
pub fn sync_for_managed_install(
    managed_root: &Path,
    launcher_exe: Option<&Path>,
    product_short_name: &str,
) -> Result<bool, String> {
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
    sync_override_file(&override_dir, MENU_FILE, MENU_SOURCE.as_bytes())?;

    let state_dir = managed
        .open_or_create_below([".chriz", "debug-export"])
        .map_err(|error| format!("{}: {:?}", error.path.display(), error.kind))?;

    let canonical_root = crate::reparse::canonicalize_flexible(managed_root)
        .unwrap_or_else(|_| managed_root.to_path_buf());
    let display_root = crate::reparse::display_windows_path(&canonical_root);
    let launcher_str = launcher_exe.map(|path| {
        crate::reparse::display_windows_path(path)
            .to_string_lossy()
            .into_owned()
    });
    let payload = ExporterMetadata {
        schema: DEBUG_EXPORT_SCHEMA,
        managed_root: display_root.to_string_lossy().into_owned(),
        launcher_exe: launcher_str,
        product_short_name,
    };
    let mut json = serde_json::to_vec_pretty(&payload)
        .map_err(|error| format!("serializing exporter metadata: {error}"))?;
    json.push(b'\n');
    sync_override_file(&state_dir, "exporter.json", &json)?;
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

//! Compact, privacy-redacted save + gameplay debug bundles for bug reports.
//!
//! Resolves an installation's isolated `Documents/<engine_name>` profile via
//! [`DocumentsLocator`], discovers saves across `save/`, `mpsave/`, and `bpsave/`,
//! and packages one selected save together with compact mod/version receipts,
//! session logs, and an optional live in-game snapshot into a Discord-friendly ZIP.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Component, Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use crate::diagnostics::{
    canonical_direct_directory, collect_redactions, replace_bounded, resolve_new_output,
    sanitize_evidence, sanitize_text, temporary_sibling, validate_direct_directory,
    validate_direct_file, DiagnosticsError, Redactions, PRIVACY_SENTENCE, STATE_DIRECTORY,
};
use crate::stage::{read_engine_name, DocumentsLocator, SystemDocuments, SAVE_OWNER_MARKER};

const MAX_GAM_PEEK_BYTES: usize = 256 * 1024;
const MAX_GAM_FILE_BYTES: u64 = 64 * 1024 * 1024;
const MAX_SAVE_TOTAL_BYTES: u64 = 64 * 1024 * 1024;
const MAX_WEIDU_LOG_BYTES: u64 = 16 * 1024 * 1024;
const MAX_RECORD_JSON_BYTES: u64 = 1024 * 1024;
const MAX_SESSION_LOG_BYTES: u64 = 2 * 1024 * 1024;
const MAX_CRASH_LOG_BYTES: u64 = 2 * 1024 * 1024;
const MAX_SMALL_DUMP_BYTES: u64 = 4 * 1024 * 1024;
const MAX_BALDUR_LUA_BYTES: u64 = 512 * 1024;
const MAX_LIVE_STATE_BYTES: u64 = 512 * 1024;

/// Save slot category inside `Documents/<engine_name>/`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SaveMode {
    #[serde(rename = "save")]
    SinglePlayer,
    #[serde(rename = "mpsave")]
    Multiplayer,
    #[serde(rename = "bpsave")]
    BlackPits,
}

impl SaveMode {
    /// Directory name inside the isolated profile folder.
    pub fn folder_name(self) -> &'static str {
        match self {
            Self::SinglePlayer => "save",
            Self::Multiplayer => "mpsave",
            Self::BlackPits => "bpsave",
        }
    }

    /// Human-readable mode label.
    pub fn label(self) -> &'static str {
        match self {
            Self::SinglePlayer => "Single Player",
            Self::Multiplayer => "Multiplayer",
            Self::BlackPits => "Black Pits",
        }
    }

    fn all() -> [Self; 3] {
        [Self::SinglePlayer, Self::Multiplayer, Self::BlackPits]
    }
}

/// Metadata for one discovered saved game slot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveSlotSummary {
    pub mode: SaveMode,
    pub folder_name: String,
    pub display_name: String,
    pub area: Option<String>,
    pub modified_at_millis: u64,
    pub created_at_secs: Option<u64>,
    pub size_bytes: u64,
}

/// Which save to include in a save-debug bundle.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum SaveSelection {
    Latest,
    Specific {
        mode: SaveMode,
        folder_name: String,
        #[serde(default)]
        expected_created_secs: Option<u64>,
    },
    None,
}

/// Inputs for one sanitized save + gameplay debug bundle export.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveDebugRequest {
    pub managed_root: PathBuf,
    pub output_path: PathBuf,
    pub selection: SaveSelection,
    pub trigger_source: String,
    pub live_state_path: Option<PathBuf>,
    pub redact_roots: Vec<PathBuf>,
    pub redact_user_names: Vec<String>,
    pub redact_computer_names: Vec<String>,
}

/// Created save-debug bundle metadata.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveDebugBundle {
    pub path: PathBuf,
    pub entries: Vec<String>,
    pub included_save: Option<SaveSlotSummary>,
}

/// Failure to list saves or assemble a save-debug bundle.
#[derive(Debug, Error)]
pub enum SaveDebugError {
    #[error(transparent)]
    Diagnostics(#[from] DiagnosticsError),
    #[error("cannot determine save folder for {path}: {message}")]
    EngineName { path: PathBuf, message: String },
    #[error("{message}")]
    SaveNotFound { message: String },
    #[error("unsafe save-debug path {path}: {message}")]
    UnsafePath { path: PathBuf, message: String },
    #[error("{path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("could not build save-debug ZIP at {path}: {message}")]
    Zip { path: PathBuf, message: String },
}

enum BundlePayload {
    TextFile {
        source: PathBuf,
        max_bytes: u64,
        tail_on_limit: bool,
        tolerate_unreadable: bool,
        contained_in: Option<PathBuf>,
    },
    BinaryFile {
        source: PathBuf,
        max_bytes: u64,
        tolerate_unreadable: bool,
    },
    Bytes(Vec<u8>),
}

#[derive(Deserialize)]
struct ProfileOwnerCheck {
    schema: u32,
    managed_root: String,
    engine_name: String,
}

/// Lists all valid saves for `managed_root` across `save/`, `mpsave/`, and `bpsave/`,
/// sorted newest first by `BALDUR.gam` modification timestamp.
pub fn list_saves(managed_root: &Path) -> Result<Vec<SaveSlotSummary>, SaveDebugError> {
    list_saves_with(managed_root, &SystemDocuments)
}

/// [`list_saves`] using an explicit [`DocumentsLocator`] (for isolated test profiles).
pub fn list_saves_with(
    managed_root: &Path,
    locator: &dyn DocumentsLocator,
) -> Result<Vec<SaveSlotSummary>, SaveDebugError> {
    let managed_root = canonical_direct_directory(managed_root)?;
    let (_, profile_dir) = resolve_profile_dir(&managed_root, locator)?;
    let Some(profile_dir) = profile_dir else {
        return Ok(Vec::new());
    };
    collect_saves(&profile_dir)
}

/// Creates a sanitized save + gameplay debug ZIP bundle for `request`.
pub fn export_save_debug(request: &SaveDebugRequest) -> Result<SaveDebugBundle, SaveDebugError> {
    export_save_debug_with(request, &SystemDocuments)
}

/// [`export_save_debug`] using an explicit [`DocumentsLocator`].
pub fn export_save_debug_with(
    request: &SaveDebugRequest,
    locator: &dyn DocumentsLocator,
) -> Result<SaveDebugBundle, SaveDebugError> {
    let managed_root = canonical_direct_directory(&request.managed_root)?;
    let state_root = managed_root.join(STATE_DIRECTORY);
    validate_direct_directory(&state_root)?;
    let output_path = resolve_new_output(&request.output_path, &managed_root)?;

    let (engine_name, profile_dir) = resolve_profile_dir(&managed_root, locator)?;
    let saves = match &profile_dir {
        Some(dir) => collect_saves(dir)?,
        None => Vec::new(),
    };

    let selected_save = match &request.selection {
        SaveSelection::None => None,
        SaveSelection::Latest => saves.first().cloned(),
        SaveSelection::Specific {
            mode,
            folder_name,
            expected_created_secs,
        } => {
            validate_single_segment(folder_name, &managed_root)?;
            let found = saves
                .into_iter()
                .find(|slot| {
                    slot.mode == *mode && slot.folder_name.eq_ignore_ascii_case(folder_name)
                })
                .ok_or_else(|| SaveDebugError::SaveNotFound {
                    message: format!(
                        "Save \"{}\" in {} was not found.",
                        folder_name,
                        mode.folder_name()
                    ),
                })?;
            if let (Some(expected), Some(actual)) = (expected_created_secs, found.created_at_secs) {
                if actual.abs_diff(*expected) > 2 {
                    return Err(SaveDebugError::SaveNotFound {
                        message: format!(
                            "Save \"{}\" changed or belongs to another slot list.",
                            folder_name
                        ),
                    });
                }
            }
            Some(found)
        }
    };

    let mut redact_roots = request.redact_roots.clone();
    if let Ok(documents) = locator.documents_dir() {
        redact_roots.push(documents);
    }
    let redactions = collect_redactions(
        &redact_roots,
        &request.redact_user_names,
        &request.redact_computer_names,
        true,
    );

    let mut entries = BTreeMap::<String, BundlePayload>::new();
    let save_archive_path = if let (Some(profile), Some(slot)) = (&profile_dir, &selected_save) {
        let folder_path = profile
            .join(slot.mode.folder_name())
            .join(&slot.folder_name);
        let archive_slot =
            sanitize_archive_save_folder(&slot.folder_name, &slot.display_name, &redactions);
        let prefix = format!("save/{}/{}", slot.mode.folder_name(), archive_slot);
        collect_save_files(&folder_path, &prefix, &mut entries)?;
        Some(prefix)
    } else {
        None
    };

    collect_weidu_logs(&managed_root, &mut entries)?;
    collect_compact_receipts(&state_root, &mut entries)?;
    collect_session_logs(&managed_root, &mut entries)?;
    collect_latest_crash(&managed_root, &mut entries)?;
    if let Some(profile) = &profile_dir {
        collect_baldur_lua(profile, &mut entries)?;
    }
    if let Some(live_path) = &request.live_state_path {
        collect_live_state(&state_root, live_path, &mut entries)?;
    }

    let mut archive_names = vec!["START-HERE.txt".to_owned()];
    archive_names.extend(entries.keys().cloned());

    let summary = build_start_here(
        request,
        &engine_name,
        selected_save.as_ref(),
        save_archive_path.as_deref(),
        &archive_names,
    );

    let temporary = temporary_sibling(&output_path)?;
    let result = write_save_debug_zip(&temporary, &summary, &entries, &redactions).and_then(|()| {
        if output_path.exists() {
            let _ = crate::reparse::clear_readonly(&output_path);
        }
        crate::fs_retry::rename(&temporary, &output_path).map_err(|source| SaveDebugError::Io {
            path: output_path.clone(),
            source,
        })
    });
    if let Err(error) = result {
        let _ = fs::remove_file(&temporary);
        return Err(error);
    }

    Ok(SaveDebugBundle {
        path: output_path,
        entries: archive_names,
        included_save: selected_save,
    })
}

/// Resolves and validates `Documents/<engine_name>` for `managed_root`.
/// Returns `(engine_name, Some(profile_dir))` or `(engine_name, None)` when the profile folder
/// has not been created yet.
pub fn resolve_profile_dir(
    managed_root: &Path,
    locator: &dyn DocumentsLocator,
) -> Result<(String, Option<PathBuf>), SaveDebugError> {
    let engine_name = read_engine_name(managed_root.join("game"))
        .or_else(|_| read_engine_name(managed_root.join("bg1")))
        .map_err(|error| SaveDebugError::EngineName {
            path: managed_root.to_path_buf(),
            message: error.to_string(),
        })?;
    validate_single_segment(&engine_name, managed_root)?;
    let documents = locator
        .documents_dir()
        .map_err(|source| SaveDebugError::Io {
            path: managed_root.to_path_buf(),
            source,
        })?;
    let profile_dir = documents.join(&engine_name);
    match fs::symlink_metadata(&profile_dir) {
        Ok(metadata) => {
            if crate::reparse::metadata_is_link(&profile_dir, &metadata) || !metadata.is_dir() {
                return Err(SaveDebugError::UnsafePath {
                    path: profile_dir,
                    message: "saved-game profile must be a direct non-symlink directory".to_owned(),
                });
            }
            verify_profile_owner_if_present(&profile_dir, managed_root, &engine_name)?;
            Ok((engine_name, Some(profile_dir)))
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok((engine_name, None)),
        Err(source) => Err(SaveDebugError::Io {
            path: profile_dir,
            source,
        }),
    }
}

fn verify_profile_owner_if_present(
    profile_dir: &Path,
    managed_root: &Path,
    engine_name: &str,
) -> Result<(), SaveDebugError> {
    let marker = profile_dir.join(SAVE_OWNER_MARKER);
    match fs::symlink_metadata(&marker) {
        Ok(metadata) => {
            if crate::reparse::metadata_is_link(&marker, &metadata) || !metadata.is_file() {
                return Err(SaveDebugError::UnsafePath {
                    path: marker,
                    message: "save ownership marker is not a regular file".to_owned(),
                });
            }
            let bytes = fs::read(&marker).map_err(|source| SaveDebugError::Io {
                path: marker.clone(),
                source,
            })?;
            let owner: ProfileOwnerCheck =
                serde_json::from_slice(&bytes).map_err(|error| SaveDebugError::UnsafePath {
                    path: marker.clone(),
                    message: format!("invalid save ownership marker: {error}"),
                })?;
            let owner_root = PathBuf::from(&owner.managed_root);
            if owner.schema != 1
                || owner.engine_name != engine_name
                || !crate::reparse::same_normalized_windows_path(&owner_root, managed_root)
            {
                return Err(SaveDebugError::UnsafePath {
                    path: marker,
                    message: "saved-game folder belongs to a different installation".to_owned(),
                });
            }
            Ok(())
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(source) => Err(SaveDebugError::Io {
            path: marker,
            source,
        }),
    }
}

fn validate_single_segment(name: &str, context: &Path) -> Result<(), SaveDebugError> {
    if name.is_empty()
        || name == "."
        || name == ".."
        || name.contains(['/', '\\'])
        || Path::new(name).components().count() != 1
        || !matches!(
            Path::new(name).components().next(),
            Some(Component::Normal(_))
        )
    {
        return Err(SaveDebugError::UnsafePath {
            path: context.to_path_buf(),
            message: format!("invalid single-segment folder name {name:?}"),
        });
    }
    Ok(())
}

fn collect_saves(profile_dir: &Path) -> Result<Vec<SaveSlotSummary>, SaveDebugError> {
    let mut saves = Vec::new();
    for mode in SaveMode::all() {
        let mode_dir = profile_dir.join(mode.folder_name());
        match fs::symlink_metadata(&mode_dir) {
            Ok(metadata) => {
                if crate::reparse::metadata_is_link(&mode_dir, &metadata) || !metadata.is_dir() {
                    return Err(SaveDebugError::UnsafePath {
                        path: mode_dir,
                        message: "save root must be a direct non-symlink directory".to_owned(),
                    });
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(source) => {
                return Err(SaveDebugError::Io {
                    path: mode_dir,
                    source,
                })
            }
        }

        let entries = fs::read_dir(&mode_dir).map_err(|source| SaveDebugError::Io {
            path: mode_dir.clone(),
            source,
        })?;
        for entry in entries {
            let entry = entry.map_err(|source| SaveDebugError::Io {
                path: mode_dir.clone(),
                source,
            })?;
            let path = entry.path();
            let metadata = fs::symlink_metadata(&path).map_err(|source| SaveDebugError::Io {
                path: path.clone(),
                source,
            })?;
            if crate::reparse::metadata_is_link(&path, &metadata) {
                return Err(SaveDebugError::UnsafePath {
                    path,
                    message: "links are forbidden inside save directories".to_owned(),
                });
            }
            if !metadata.is_dir() {
                continue;
            }
            let Some(folder_name) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            if let Some(summary) = inspect_save_slot(mode, &folder_name, &path)? {
                saves.push(summary);
            }
        }
    }

    saves.sort_by(|left, right| {
        right
            .modified_at_millis
            .cmp(&left.modified_at_millis)
            .then_with(|| {
                right
                    .created_at_secs
                    .unwrap_or(0)
                    .cmp(&left.created_at_secs.unwrap_or(0))
            })
            .then_with(|| left.mode.cmp(&right.mode))
            .then_with(|| left.folder_name.cmp(&right.folder_name))
    });
    Ok(saves)
}

fn inspect_save_slot(
    mode: SaveMode,
    folder_name: &str,
    slot_dir: &Path,
) -> Result<Option<SaveSlotSummary>, SaveDebugError> {
    let mut gam_path: Option<PathBuf> = None;
    let mut gam_meta: Option<fs::Metadata> = None;
    let mut size_bytes = 0_u64;

    for entry in fs::read_dir(slot_dir).map_err(|source| SaveDebugError::Io {
        path: slot_dir.to_path_buf(),
        source,
    })? {
        let entry = entry.map_err(|source| SaveDebugError::Io {
            path: slot_dir.to_path_buf(),
            source,
        })?;
        let path = entry.path();
        let metadata = fs::symlink_metadata(&path).map_err(|source| SaveDebugError::Io {
            path: path.clone(),
            source,
        })?;
        if crate::reparse::metadata_is_link(&path, &metadata) {
            return Err(SaveDebugError::UnsafePath {
                path,
                message: "links are forbidden inside saved game slots".to_owned(),
            });
        }
        if !metadata.is_file() {
            continue;
        }
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if is_cloud_metadata(&name) {
            continue;
        }
        size_bytes = size_bytes.saturating_add(metadata.len());
        if name.eq_ignore_ascii_case("baldur.gam") {
            gam_path = Some(path);
            gam_meta = Some(metadata);
        }
    }

    let (Some(gam_path), Some(gam_meta)) = (gam_path, gam_meta) else {
        return Ok(None);
    };
    if gam_meta.len() > MAX_GAM_FILE_BYTES {
        return Ok(None);
    }

    let modified_at_millis = gam_meta
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .and_then(|elapsed| u64::try_from(elapsed.as_millis()).ok())
        .unwrap_or(0);
    let created_at_secs = gam_meta
        .created()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|elapsed| elapsed.as_secs());

    let area = read_gam_area(&gam_path);
    let display_name = strip_slot_prefix(folder_name);

    Ok(Some(SaveSlotSummary {
        mode,
        folder_name: folder_name.to_owned(),
        display_name,
        area,
        modified_at_millis,
        created_at_secs,
        size_bytes,
    }))
}

fn strip_slot_prefix(folder_name: &str) -> String {
    if let Some((prefix, rest)) = folder_name.split_once('-') {
        if !prefix.is_empty()
            && prefix.bytes().all(|byte| byte.is_ascii_digit())
            && !rest.is_empty()
        {
            return rest.to_owned();
        }
    }
    folder_name.to_owned()
}

/// Reads the current area resref from the first party PC struct in a `GAM V2.0` file.
pub fn parse_gam_area(bytes: &[u8]) -> Option<String> {
    if bytes.get(0..8) != Some(b"GAMEV2.0") || bytes.len() < 0xB4 {
        return None;
    }
    let party_offset = u32::from_le_bytes(bytes.get(0x20..0x24)?.try_into().ok()?) as usize;
    let party_count = u32::from_le_bytes(bytes.get(0x24..0x28)?.try_into().ok()?) as usize;
    if party_count < 1 || party_offset < 0xB4 {
        return None;
    }
    let end = party_offset.checked_add(0x160)?;
    if end > bytes.len() {
        return None;
    }
    let raw = &bytes[party_offset + 0x18..party_offset + 0x20];
    let until_nul = raw.split(|&byte| byte == 0).next()?;
    let trimmed = until_nul.trim_ascii();
    if trimmed.is_empty()
        || trimmed.len() > 8
        || !trimmed
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
    {
        return None;
    }
    String::from_utf8(trimmed.to_vec())
        .ok()
        .map(|area| area.to_ascii_uppercase())
}

fn read_gam_area(path: &Path) -> Option<String> {
    let file = File::open(path).ok()?;
    let mut buffer = Vec::new();
    file.take(MAX_GAM_PEEK_BYTES as u64)
        .read_to_end(&mut buffer)
        .ok()?;
    parse_gam_area(&buffer)
}

fn sanitize_archive_save_folder(
    raw_folder: &str,
    display_name: &str,
    redactions: &Redactions,
) -> String {
    let prefix = raw_folder.split_once('-').and_then(|(num, rest)| {
        if !num.is_empty() && num.bytes().all(|b| b.is_ascii_digit()) && !rest.is_empty() {
            Some(num)
        } else {
            None
        }
    });
    let mut sanitized_name = sanitize_text(display_name, redactions);
    let word_boundary = |c: Option<char>| c.is_none_or(|ch| !ch.is_alphanumeric() && ch != '_');
    for user in &redactions.user_names {
        sanitized_name =
            replace_bounded(&sanitized_name, user, "redacted-user", |before, after| {
                word_boundary(before) && word_boundary(after)
            });
    }
    let sanitized_name = sanitized_name
        .replace("<redacted-user>", "redacted-user")
        .replace("<redacted-home>", "redacted-home")
        .replace("<redacted-computer>", "redacted-computer");
    let sanitized_name = sanitized_name.trim();
    let mut clean = String::with_capacity(sanitized_name.len());
    for ch in sanitized_name.chars() {
        if matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') || ch.is_control() {
            clean.push('_');
        } else {
            clean.push(ch);
        }
    }
    let clean = clean.trim_matches(|ch: char| ch == ' ' || ch == '.');
    let clean = if clean.is_empty() { "Save" } else { clean };
    match prefix {
        Some(num) => format!("{num}-{clean}"),
        None => clean.to_owned(),
    }
}

fn is_cloud_metadata(filename: &str) -> bool {
    let lower = filename.to_ascii_lowercase();
    lower.starts_with(".cloud") || lower.ends_with(".cloud") || lower.ends_with(".cloud.meta")
}

fn collect_save_files(
    slot_dir: &Path,
    archive_prefix: &str,
    entries: &mut BTreeMap<String, BundlePayload>,
) -> Result<(), SaveDebugError> {
    validate_direct_directory(slot_dir)?;
    let mut total_bytes = 0_u64;
    for entry in fs::read_dir(slot_dir).map_err(|source| SaveDebugError::Io {
        path: slot_dir.to_path_buf(),
        source,
    })? {
        let entry = entry.map_err(|source| SaveDebugError::Io {
            path: slot_dir.to_path_buf(),
            source,
        })?;
        let path = entry.path();
        let metadata = fs::symlink_metadata(&path).map_err(|source| SaveDebugError::Io {
            path: path.clone(),
            source,
        })?;
        if crate::reparse::metadata_is_link(&path, &metadata) {
            return Err(SaveDebugError::UnsafePath {
                path,
                message: "links are forbidden inside saved game folders".to_owned(),
            });
        }
        if !metadata.is_file() {
            continue;
        }
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        let lower = name.to_ascii_lowercase();
        if is_cloud_metadata(&name) || lower.starts_with(".chriz") {
            continue;
        }
        let len = metadata.len();
        total_bytes = total_bytes.saturating_add(len);
        if total_bytes > MAX_SAVE_TOTAL_BYTES {
            return Err(SaveDebugError::UnsafePath {
                path,
                message: "selected saved game exceeds the 64 MiB bundle budget".to_owned(),
            });
        }
        entries.insert(
            format!("{archive_prefix}/{name}"),
            BundlePayload::BinaryFile {
                source: path,
                max_bytes: MAX_SAVE_TOTAL_BYTES,
                tolerate_unreadable: false,
            },
        );
    }
    Ok(())
}

fn collect_weidu_logs(
    managed_root: &Path,
    entries: &mut BTreeMap<String, BundlePayload>,
) -> Result<(), SaveDebugError> {
    for (source_rel, archive_name) in [
        ("game/WeiDU.log", "logs/WeiDU.log"),
        ("bg1/WeiDU.log", "logs/bg1-WeiDU.log"),
    ] {
        let path = managed_root.join(source_rel);
        add_optional_text(
            entries,
            path,
            archive_name,
            MAX_WEIDU_LOG_BYTES,
            false,
            false,
            None,
        )?;
    }
    Ok(())
}

fn collect_compact_receipts(
    state_root: &Path,
    entries: &mut BTreeMap<String, BundlePayload>,
) -> Result<(), SaveDebugError> {
    add_optional_text(
        entries,
        state_root.join("install-receipt.json"),
        "receipt/install-receipt.json",
        MAX_RECORD_JSON_BYTES,
        false,
        true,
        None,
    )?;
    add_optional_text(
        entries,
        state_root.join("recovery-receipt.json"),
        "receipt/recovery-receipt.json",
        MAX_RECORD_JSON_BYTES,
        false,
        true,
        None,
    )?;
    add_optional_text(
        entries,
        state_root.join("recipe/envelope.json"),
        "recipe/envelope.json",
        MAX_RECORD_JSON_BYTES,
        false,
        true,
        None,
    )?;

    let attempts_dir = state_root.join("attempts");
    if let Ok(meta) = fs::symlink_metadata(&attempts_dir) {
        if !crate::reparse::metadata_is_link(&attempts_dir, &meta) && meta.is_dir() {
            let mut best_attempt: Option<(u64, String, PathBuf)> = None;
            if let Ok(read_dir) = fs::read_dir(&attempts_dir) {
                for entry in read_dir.flatten() {
                    let receipt_path = entry.path().join("receipt.json");
                    if let Ok(r_meta) = fs::symlink_metadata(&receipt_path) {
                        if r_meta.is_file()
                            && !crate::reparse::metadata_is_link(&receipt_path, &r_meta)
                        {
                            let mtime = r_meta
                                .modified()
                                .ok()
                                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                                .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(0));
                            let id = entry.file_name().to_string_lossy().into_owned();
                            let replace = match &best_attempt {
                                None => true,
                                Some((best_m, best_id, _)) => (mtime, &id) > (*best_m, best_id),
                            };
                            if replace {
                                best_attempt = Some((mtime, id, receipt_path));
                            }
                        }
                    }
                }
            }
            if let Some((_, _, receipt_path)) = best_attempt {
                add_optional_text(
                    entries,
                    receipt_path,
                    "receipt/attempt-receipt.json",
                    MAX_RECORD_JSON_BYTES,
                    false,
                    true,
                    None,
                )?;
            }
        }
    }

    for (namespace, format) in [
        ("patches", "cebg-v1"),
        ("mod-upgrades", "v1"),
        ("hotpatches", "v1"),
    ] {
        let tx_root = state_root.join(namespace).join(format);
        let Ok(meta) = fs::symlink_metadata(&tx_root) else {
            continue;
        };
        if crate::reparse::metadata_is_link(&tx_root, &meta) || !meta.is_dir() {
            continue;
        }
        let Ok(tx_entries) = fs::read_dir(&tx_root) else {
            continue;
        };
        for tx_entry in tx_entries.flatten() {
            let id = tx_entry.file_name().to_string_lossy().into_owned();
            if id.is_empty() || id.len() > 39 || !id.bytes().all(|b| b.is_ascii_digit()) {
                continue;
            }
            let dir = tx_entry.path();
            let Ok(dir_meta) = fs::symlink_metadata(&dir) else {
                continue;
            };
            if crate::reparse::metadata_is_link(&dir, &dir_meta) || !dir_meta.is_dir() {
                continue;
            }
            for base in [
                "applied.json",
                "restoring.json",
                "restored.json",
                "failure.json",
                "invocation.json",
            ] {
                for name in [base.to_owned(), base.replace(".json", ".pending")] {
                    add_optional_text(
                        entries,
                        dir.join(&name),
                        &format!("{namespace}/{format}/{id}/{name}"),
                        MAX_RECORD_JSON_BYTES,
                        false,
                        true,
                        None,
                    )?;
                }
            }
        }
    }
    Ok(())
}

fn collect_session_logs(
    managed_root: &Path,
    entries: &mut BTreeMap<String, BundlePayload>,
) -> Result<(), SaveDebugError> {
    let game_dir = managed_root.join("game");
    for (filename, archive_name) in [
        (crate::game_log::LOG_FILE, "logs/InfinityLoader.log"),
        (
            crate::game_log::PREVIOUS_LOG_FILE,
            "logs/InfinityLoader-previous.log",
        ),
    ] {
        add_optional_text(
            entries,
            game_dir.join(filename),
            archive_name,
            MAX_SESSION_LOG_BYTES,
            true,
            true,
            None,
        )?;
    }
    Ok(())
}

fn collect_latest_crash(
    managed_root: &Path,
    entries: &mut BTreeMap<String, BundlePayload>,
) -> Result<(), SaveDebugError> {
    let crash_root = managed_root
        .join("game")
        .join(crate::game_log::CRASH_FOLDER);
    match fs::symlink_metadata(&crash_root) {
        Ok(meta) => {
            if crate::reparse::metadata_is_link(&crash_root, &meta) || !meta.is_dir() {
                return Err(SaveDebugError::UnsafePath {
                    path: crash_root,
                    message: "crash folder must be a direct non-symlink directory".to_owned(),
                });
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(source) => {
            return Err(SaveDebugError::Io {
                path: crash_root,
                source,
            })
        }
    }

    // InfinityLoader writes `InfinityLoader_Crash_<number>.log` and `_small.dmp` / `_big.dmp`
    // directly inside `InfinityLoader_Crash/`. Some setups also place per-crash subfolders.
    let mut best_numbered: Option<(u64, u64, PathBuf, Option<PathBuf>)> = None;
    let mut by_number: BTreeMap<u64, (u64, Option<PathBuf>, Option<PathBuf>)> = BTreeMap::new();
    let mut best_subdir: Option<(u64, PathBuf)> = None;

    for entry in fs::read_dir(&crash_root).map_err(|source| SaveDebugError::Io {
        path: crash_root.clone(),
        source,
    })? {
        let entry = entry.map_err(|source| SaveDebugError::Io {
            path: crash_root.clone(),
            source,
        })?;
        let path = entry.path();
        let meta = fs::symlink_metadata(&path).map_err(|source| SaveDebugError::Io {
            path: path.clone(),
            source,
        })?;
        if crate::reparse::metadata_is_link(&path, &meta) {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let mtime = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(0));

        if meta.is_dir() {
            if best_subdir
                .as_ref()
                .is_none_or(|(best_m, _)| mtime > *best_m)
            {
                best_subdir = Some((mtime, path));
            }
            continue;
        }
        if !meta.is_file() {
            continue;
        }
        let lower = name.to_ascii_lowercase();
        if let Some(rest) = lower.strip_prefix("infinityloader_crash_") {
            let digits_len = rest.bytes().take_while(u8::is_ascii_digit).count();
            if digits_len == 0 {
                continue;
            }
            let Ok(num) = rest[..digits_len].parse::<u64>() else {
                continue;
            };
            let suffix = &rest[digits_len..];
            let slot = by_number.entry(num).or_insert((0, None, None));
            slot.0 = slot.0.max(mtime);
            if suffix == ".log" {
                slot.1 = Some(path);
            } else if suffix == "_small.dmp" {
                slot.2 = Some(path);
            }
        }
    }

    for (num, (mtime, log_path, small_dmp)) in by_number {
        if let Some(log) = log_path {
            if best_numbered
                .as_ref()
                .is_none_or(|(best_m, best_n, _, _)| (mtime, num) > (*best_m, *best_n))
            {
                best_numbered = Some((mtime, num, log, small_dmp));
            }
        } else if let Some(dmp) = small_dmp {
            if best_numbered
                .as_ref()
                .is_none_or(|(best_m, best_n, _, _)| (mtime, num) > (*best_m, *best_n))
            {
                best_numbered = Some((mtime, num, dmp.clone(), Some(dmp)));
            }
        }
    }

    if let Some((_, _, primary, small_dmp)) = best_numbered {
        let primary_name = primary
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("crash.log")
            .to_owned();
        if primary_name.to_ascii_lowercase().ends_with(".log") {
            add_optional_text(
                entries,
                primary,
                &format!("logs/crash/{primary_name}"),
                MAX_CRASH_LOG_BYTES,
                true,
                true,
                None,
            )?;
        }
        if let Some(dmp) = small_dmp {
            let dmp_name = dmp
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("crash_small.dmp")
                .to_owned();
            add_optional_binary(
                entries,
                dmp,
                &format!("logs/crash/{dmp_name}"),
                MAX_SMALL_DUMP_BYTES,
                true,
            )?;
        }
        return Ok(());
    }

    if let Some((_, subdir)) = best_subdir {
        if let Ok(sub_entries) = fs::read_dir(&subdir) {
            for entry in sub_entries.flatten() {
                let path = entry.path();
                let Ok(meta) = fs::symlink_metadata(&path) else {
                    continue;
                };
                if !meta.is_file() || crate::reparse::metadata_is_link(&path, &meta) {
                    continue;
                }
                let name = entry.file_name().to_string_lossy().into_owned();
                let lower = name.to_ascii_lowercase();
                if lower.ends_with(".log") {
                    add_optional_text(
                        entries,
                        path,
                        &format!("logs/crash/{name}"),
                        MAX_CRASH_LOG_BYTES,
                        true,
                        true,
                        None,
                    )?;
                } else if lower.ends_with("_small.dmp") {
                    add_optional_binary(
                        entries,
                        path,
                        &format!("logs/crash/{name}"),
                        MAX_SMALL_DUMP_BYTES,
                        true,
                    )?;
                }
            }
        }
    }
    Ok(())
}

fn collect_baldur_lua(
    profile_dir: &Path,
    entries: &mut BTreeMap<String, BundlePayload>,
) -> Result<(), SaveDebugError> {
    let entries_in_profile = fs::read_dir(profile_dir).map_err(|source| SaveDebugError::Io {
        path: profile_dir.to_path_buf(),
        source,
    })?;
    for entry in entries_in_profile {
        let entry = entry.map_err(|source| SaveDebugError::Io {
            path: profile_dir.to_path_buf(),
            source,
        })?;
        if entry
            .file_name()
            .to_string_lossy()
            .eq_ignore_ascii_case("baldur.lua")
        {
            add_optional_text(
                entries,
                entry.path(),
                "profile/Baldur.lua",
                MAX_BALDUR_LUA_BYTES,
                false,
                true,
                None,
            )?;
            break;
        }
    }
    Ok(())
}

fn collect_live_state(
    state_root: &Path,
    live_path: &Path,
    entries: &mut BTreeMap<String, BundlePayload>,
) -> Result<(), SaveDebugError> {
    let debug_export_dir = state_root.join("debug-export");
    validate_direct_directory(&debug_export_dir)?;
    validate_direct_file(live_path)?;
    let bytes = crate::contained::read_inside(live_path, &debug_export_dir)
        .map_err(|source| SaveDebugError::Io {
            path: live_path.to_path_buf(),
            source,
        })?
        .ok_or_else(|| SaveDebugError::UnsafePath {
            path: live_path.to_path_buf(),
            message: "live-state snapshot was not found inside .chriz/debug-export".to_owned(),
        })?;
    if bytes.len() as u64 > MAX_LIVE_STATE_BYTES {
        return Err(SaveDebugError::UnsafePath {
            path: live_path.to_path_buf(),
            message: "live-state snapshot exceeds 512 KiB".to_owned(),
        });
    }
    entries.insert(
        "live/live-state.json".to_owned(),
        BundlePayload::Bytes(bytes),
    );
    Ok(())
}

fn add_optional_text(
    entries: &mut BTreeMap<String, BundlePayload>,
    source: PathBuf,
    archive_name: &str,
    max_bytes: u64,
    tail_on_limit: bool,
    tolerate_unreadable: bool,
    contained_in: Option<PathBuf>,
) -> Result<(), SaveDebugError> {
    match fs::symlink_metadata(&source) {
        Ok(meta) => {
            if crate::reparse::metadata_is_link(&source, &meta) || !meta.is_file() {
                return Err(SaveDebugError::UnsafePath {
                    path: source,
                    message: "expected a direct non-symlink file".to_owned(),
                });
            }
            if !tail_on_limit && meta.len() > max_bytes {
                return Ok(());
            }
            entries.insert(
                archive_name.to_owned(),
                BundlePayload::TextFile {
                    source,
                    max_bytes,
                    tail_on_limit,
                    tolerate_unreadable,
                    contained_in,
                },
            );
            Ok(())
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(source_error) => Err(SaveDebugError::Io {
            path: source,
            source: source_error,
        }),
    }
}

fn add_optional_binary(
    entries: &mut BTreeMap<String, BundlePayload>,
    source: PathBuf,
    archive_name: &str,
    max_bytes: u64,
    tolerate_unreadable: bool,
) -> Result<(), SaveDebugError> {
    match fs::symlink_metadata(&source) {
        Ok(meta) => {
            if crate::reparse::metadata_is_link(&source, &meta) || !meta.is_file() {
                return Err(SaveDebugError::UnsafePath {
                    path: source,
                    message: "expected a direct non-symlink file".to_owned(),
                });
            }
            if meta.len() > max_bytes {
                return Ok(());
            }
            entries.insert(
                archive_name.to_owned(),
                BundlePayload::BinaryFile {
                    source,
                    max_bytes,
                    tolerate_unreadable,
                },
            );
            Ok(())
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(source_error) => Err(SaveDebugError::Io {
            path: source,
            source: source_error,
        }),
    }
}

fn read_text_payload(
    source: &Path,
    max_bytes: u64,
    tail_on_limit: bool,
    contained_in: Option<&Path>,
) -> Result<Vec<u8>, SaveDebugError> {
    validate_direct_file(source)?;
    if let Some(root) = contained_in {
        let bytes = crate::contained::read_inside(source, root)
            .map_err(|source_error| SaveDebugError::Io {
                path: source.to_path_buf(),
                source: source_error,
            })?
            .ok_or_else(|| SaveDebugError::UnsafePath {
                path: source.to_path_buf(),
                message: "file moved outside expected directory".to_owned(),
            })?;
        return Ok(bytes);
    }

    let mut file = File::open(source).map_err(|error| SaveDebugError::Io {
        path: source.to_path_buf(),
        source: error,
    })?;
    let size = file
        .metadata()
        .map_err(|error| SaveDebugError::Io {
            path: source.to_path_buf(),
            source: error,
        })?
        .len();
    let mut content = Vec::new();
    if tail_on_limit && size > max_bytes {
        file.seek(SeekFrom::Start(size - max_bytes))
            .map_err(|error| SaveDebugError::Io {
                path: source.to_path_buf(),
                source: error,
            })?;
        file.take(max_bytes)
            .read_to_end(&mut content)
            .map_err(|error| SaveDebugError::Io {
                path: source.to_path_buf(),
                source: error,
            })?;
        // Advance past the first partial UTF-8 line so logs stay clean.
        if let Some(pos) = content.iter().position(|&b| b == b'\n') {
            content.drain(..=pos);
        }
        let mut prefixed =
            format!("[truncated to last {max_bytes} bytes of {size} bytes]\n").into_bytes();
        prefixed.extend_from_slice(&content);
        return Ok(prefixed);
    }

    file.take(max_bytes + 1)
        .read_to_end(&mut content)
        .map_err(|error| SaveDebugError::Io {
            path: source.to_path_buf(),
            source: error,
        })?;
    Ok(content)
}

fn read_binary_payload(source: &Path, max_bytes: u64) -> Result<Vec<u8>, SaveDebugError> {
    validate_direct_file(source)?;
    let file = File::open(source).map_err(|error| SaveDebugError::Io {
        path: source.to_path_buf(),
        source: error,
    })?;
    let mut content = Vec::new();
    file.take(max_bytes + 1)
        .read_to_end(&mut content)
        .map_err(|error| SaveDebugError::Io {
            path: source.to_path_buf(),
            source: error,
        })?;
    if content.len() as u64 > max_bytes {
        return Err(SaveDebugError::UnsafePath {
            path: source.to_path_buf(),
            message: "binary entry exceeded size limit while reading".to_owned(),
        });
    }
    Ok(content)
}

fn build_start_here(
    request: &SaveDebugRequest,
    engine_name: &str,
    selected_save: Option<&SaveSlotSummary>,
    save_archive_path: Option<&str>,
    archive_names: &[String],
) -> String {
    let mut out = String::from("Save & Gameplay Debug Bundle\n\n");
    let _ = writeln!(out, "Trigger source: {}", request.trigger_source);
    let _ = writeln!(out, "Game save profile: {engine_name}");
    match (selected_save, save_archive_path) {
        (Some(slot), Some(archive_path)) => {
            let _ = writeln!(
                out,
                "Included save: {} ({})",
                slot.display_name,
                slot.mode.label()
            );
            let _ = writeln!(out, "Archive folder: {archive_path}");
            if let Some(area) = &slot.area {
                let _ = writeln!(out, "Party area: {area}");
            }
            let _ = writeln!(
                out,
                "Save modified (Unix ms): {} (size: {} bytes)",
                slot.modified_at_millis, slot.size_bytes
            );
            let _ = writeln!(
                out,
                "To load this save locally, copy `{archive_path}` into `Documents\\{engine_name}\\{}\\`.",
                slot.mode.folder_name()
            );
        }
        _ => {
            let reason = match request.selection {
                SaveSelection::None => "Diagnostics & game log only (no save requested).",
                _ => "No saved games exist yet in this installation's profile.",
            };
            let _ = writeln!(out, "Included save: none ({reason})");
        }
    }
    out.push_str("\nIncluded files\n");
    for name in archive_names {
        let _ = writeln!(out, "- {name}");
    }
    out.push('\n');
    out.push_str(PRIVACY_SENTENCE);
    out
}

fn write_save_debug_zip(
    temporary: &Path,
    summary: &str,
    entries: &BTreeMap<String, BundlePayload>,
    redactions: &Redactions,
) -> Result<(), SaveDebugError> {
    let file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(temporary)
        .map_err(|source| SaveDebugError::Io {
            path: temporary.to_path_buf(),
            source,
        })?;
    let mut writer = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    writer
        .start_file("START-HERE.txt", options)
        .map_err(|source| SaveDebugError::Zip {
            path: temporary.to_path_buf(),
            message: source.to_string(),
        })?;
    writer
        .write_all(sanitize_text(summary, redactions).as_bytes())
        .map_err(|source| SaveDebugError::Io {
            path: temporary.to_path_buf(),
            source,
        })?;

    for (archive_name, payload) in entries {
        writer
            .start_file(archive_name, options)
            .map_err(|source| SaveDebugError::Zip {
                path: temporary.to_path_buf(),
                message: source.to_string(),
            })?;
        match payload {
            BundlePayload::Bytes(raw) => {
                let sanitized = sanitize_evidence(archive_name, raw, redactions);
                writer
                    .write_all(&sanitized)
                    .map_err(|source| SaveDebugError::Io {
                        path: temporary.to_path_buf(),
                        source,
                    })?;
            }
            BundlePayload::TextFile {
                source,
                max_bytes,
                tail_on_limit,
                tolerate_unreadable,
                contained_in,
            } => {
                let bytes = match read_text_payload(
                    source,
                    *max_bytes,
                    *tail_on_limit,
                    contained_in.as_deref(),
                ) {
                    Ok(bytes) => bytes,
                    Err(error) if *tolerate_unreadable && contained_in.is_none() => format!(
                        "This file could not be read while debug info was exported: {error}\n"
                    )
                    .into_bytes(),
                    Err(error) => return Err(error),
                };
                let sanitized = sanitize_evidence(archive_name, &bytes, redactions);
                writer
                    .write_all(&sanitized)
                    .map_err(|source| SaveDebugError::Io {
                        path: temporary.to_path_buf(),
                        source,
                    })?;
            }
            BundlePayload::BinaryFile {
                source,
                max_bytes,
                tolerate_unreadable,
            } => {
                let bytes = match read_binary_payload(source, *max_bytes) {
                    Ok(bytes) => bytes,
                    Err(error) if *tolerate_unreadable => {
                        format!(
                            "This binary file could not be read while debug info was exported: {error}\n"
                        )
                        .into_bytes()
                    }
                    Err(error) => return Err(error),
                };
                writer
                    .write_all(&bytes)
                    .map_err(|source| SaveDebugError::Io {
                        path: temporary.to_path_buf(),
                        source,
                    })?;
            }
        }
    }

    let file = writer.finish().map_err(|source| SaveDebugError::Zip {
        path: temporary.to_path_buf(),
        message: source.to_string(),
    })?;
    file.sync_all().map_err(|source| SaveDebugError::Io {
        path: temporary.to_path_buf(),
        source,
    })
}

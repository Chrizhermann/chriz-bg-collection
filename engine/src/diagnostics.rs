//! Privacy-bounded diagnostics bundles assembled from explicit managed-state paths.

use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::Deserialize;
use thiserror::Error;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

pub(crate) const STATE_DIRECTORY: &str = ".chriz";
const TEMP_SUFFIX: &str = "diagnostics-tmp";
const STEP_EVIDENCE_FILES: [&str; 13] = [
    "weidu.debug.log",
    "process-output.log",
    "stdout.log",
    "stderr.log",
    "prompt-results.jsonl",
    "process-result.json",
    "before.log",
    "after.log",
    "invocation.json",
    "pre-spawn-failure.json",
    "config-files.json",
    "eet-compatibility.json",
    "ui-invocation-compatibility.json",
];
const PATCH_RECORD_FILES: [&str; 6] = [
    "prepared.json",
    "applied.json",
    "restoring.json",
    "restored.json",
    "failure.json",
    "invocation.json",
];
const PATCH_LOG_FILES: [&str; 2] = ["attempt.debug", "output.log"];
const MAX_PATCH_EVIDENCE_BYTES: u64 = 64 * 1024 * 1024;
const HOME_MARKER: &str = "<redacted-home>";
const USER_MARKER: &str = "<redacted-user>";
const COMPUTER_MARKER: &str = "<redacted-computer>";
/// Shortest user name and computer name that are redacted; shorter values would hit ordinary
/// text far too often.
const MIN_USER_NAME_CHARS: usize = 2;
const MIN_COMPUTER_NAME_CHARS: usize = 3;
/// Shared profile folders under `Users` that name no person.
const SHARED_PROFILE_FOLDERS: [&str; 4] = ["Public", "Default", "Default User", "All Users"];
pub(crate) const PRIVACY_SENTENCE: &str = "Diagnostics remain local until you share them. Personal paths, your Windows user name, the computer name and common secrets are redacted, but review the ZIP before sharing.\n";
static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// Inputs for one create-once sanitized diagnostics export.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiagnosticsRequest {
    /// Existing managed installation root.
    pub managed_root: PathBuf,
    /// Terminal attempt whose receipt and logs should be included. `None` exports what the
    /// installation has recorded so far, for an installation without a terminal receipt
    /// (interrupted before its first receipt, or still running).
    pub attempt_id: Option<String>,
    /// New ZIP path; existing output is never replaced.
    pub output_path: PathBuf,
    /// Additional private path prefixes replaced by `<redacted-home>` in text entries.
    pub redact_roots: Vec<PathBuf>,
    /// Additional user names replaced by `<redacted-user>` where they form a path segment.
    pub redact_user_names: Vec<String>,
    /// Additional computer names replaced by `<redacted-computer>` where they form a word.
    pub redact_computer_names: Vec<String>,
    /// Without `attempt_id`: why no receipt summary exists, shown in `START-HERE.txt`.
    pub missing_receipt_reason: Option<String>,
}

/// Published diagnostics bundle and its deterministic entry inventory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiagnosticsBundle {
    /// Canonical create-once ZIP path.
    pub path: PathBuf,
    /// Sorted archive entry names.
    pub entries: Vec<String>,
}

/// Failure to select, sanitize, or publish diagnostics.
#[derive(Debug, Error)]
pub enum DiagnosticsError {
    /// A request or managed path violates the diagnostics boundary.
    #[error("unsafe diagnostics path {path}: {message}")]
    UnsafePath {
        /// Rejected path.
        path: PathBuf,
        /// Validation detail.
        message: String,
    },
    /// A required receipt, ledger, or frozen-recipe file is absent.
    #[error("required diagnostics evidence is missing at {path}")]
    MissingEvidence {
        /// Required allowlisted path.
        path: PathBuf,
    },
    /// The create-once output path already exists.
    #[error("diagnostics output already exists at {path}")]
    OutputExists {
        /// Existing destination.
        path: PathBuf,
    },
    /// Filesystem access failed.
    #[error("{path}: {source}")]
    Io {
        /// Path being inspected or written.
        path: PathBuf,
        /// Underlying error.
        #[source]
        source: std::io::Error,
    },
    /// ZIP encoding failed without publishing a partial final.
    #[error("could not build diagnostics ZIP at {path}: {message}")]
    Zip {
        /// Temporary or final ZIP path.
        path: PathBuf,
        /// ZIP library detail.
        message: String,
    },
    /// Attempt receipt JSON could not be read as an evidence link.
    #[error("could not parse attempt receipt at {path}: {message}")]
    ReceiptJson {
        /// Attempt receipt path.
        path: PathBuf,
        /// JSON parsing detail.
        message: String,
    },
}

#[derive(Clone, Debug)]
struct SelectedEntry {
    source: PathBuf,
    archive_name: String,
    binary: bool,
    /// For evidence that must stay inside the installation: the folder its open handle must
    /// really lie in when it is read.
    contained_in: Option<PathBuf>,
}

#[derive(Deserialize)]
struct ReceiptEvidenceLink {
    #[serde(default)]
    evidence_attempt_id: Option<String>,
}

/// What `START-HERE.txt` explains.
#[derive(Clone, Copy)]
enum StartHere<'a> {
    /// The selected terminal attempt receipt.
    Receipt,
    /// What an installation without a terminal receipt has recorded so far.
    Recorded {
        missing_receipt_reason: Option<&'a str>,
    },
}

/// Private values replaced in text before it leaves the installation.
#[derive(Clone, Debug)]
pub(crate) struct Redactions {
    /// Private path prefixes in every spelling, longest first; replaced by `<redacted-home>`.
    pub(crate) roots: Vec<String>,
    /// User names, replaced by `<redacted-user>` where they form a path segment.
    pub(crate) user_names: Vec<String>,
    /// Computer names, replaced by `<redacted-computer>` where they form a whole word.
    pub(crate) computer_names: Vec<String>,
}

/// Export receipt, ledger, frozen recipe, and attempt logs through a fixed allowlist.
///
/// Archives, game content, credentials, key material, and arbitrary state files are never
/// discovered as candidates. Text candidates are redacted before entering the bundle.
pub fn export_diagnostics(
    request: &DiagnosticsRequest,
) -> Result<DiagnosticsBundle, DiagnosticsError> {
    if let Some(attempt_id) = &request.attempt_id {
        validate_identifier(attempt_id, &request.managed_root)?;
    }
    let managed_root = canonical_direct_directory(&request.managed_root)?;
    let state_root = managed_root.join(STATE_DIRECTORY);
    validate_direct_directory(&state_root)?;

    let output_path = resolve_new_output(&request.output_path, &managed_root)?;
    let (selected, start_here) = match &request.attempt_id {
        Some(attempt_id) => (select_entries(&state_root, attempt_id)?, StartHere::Receipt),
        None => {
            let selected = select_recorded_entries(&state_root)?;
            if selected.is_empty() {
                return Err(DiagnosticsError::MissingEvidence { path: state_root });
            }
            (
                selected,
                StartHere::Recorded {
                    missing_receipt_reason: request.missing_receipt_reason.as_deref(),
                },
            )
        }
    };
    let mut archive_names = vec!["START-HERE.txt".to_owned()];
    archive_names.extend(selected.iter().map(|entry| entry.archive_name.clone()));
    let redactions = collect_redactions(
        &request.redact_roots,
        &request.redact_user_names,
        &request.redact_computer_names,
        true,
    );
    let temporary = temporary_sibling(&output_path)?;

    let result = write_bundle(&temporary, &selected, &redactions, start_here).and_then(|()| {
        if output_path.exists() {
            let _ = crate::reparse::clear_readonly(&output_path);
        }
        crate::fs_retry::rename(&temporary, &output_path).map_err(|source| DiagnosticsError::Io {
            path: output_path.clone(),
            source,
        })
    });
    if let Err(error) = result {
        let _ = fs::remove_file(&temporary);
        return Err(error);
    }

    Ok(DiagnosticsBundle {
        path: output_path,
        entries: archive_names,
    })
}

fn select_entries(
    state_root: &Path,
    attempt_id: &str,
) -> Result<Vec<SelectedEntry>, DiagnosticsError> {
    let mut selected = BTreeMap::<String, SelectedEntry>::new();
    let attempt_root = state_root.join("attempts").join(attempt_id);
    validate_direct_directory(&attempt_root)?;
    let receipt_path = attempt_root.join("receipt.json");
    add_required(
        &mut selected,
        receipt_path.clone(),
        "receipt/attempt-receipt.json",
        false,
    )?;
    let evidence_attempt_id = receipt_evidence_attempt_id(&receipt_path, attempt_id)?;
    validate_identifier(&evidence_attempt_id, &receipt_path)?;
    add_optional(
        &mut selected,
        state_root.join("install-receipt.json"),
        "receipt/install-receipt.json",
        false,
    )?;
    add_required(
        &mut selected,
        state_root.join("recipe/payload.zip"),
        "recipe/payload.zip",
        true,
    )?;
    add_required(
        &mut selected,
        state_root.join("recipe/envelope.json"),
        "recipe/envelope.json",
        false,
    )?;

    let ledger_root = state_root.join("ledger");
    validate_direct_directory(&ledger_root)?;
    if add_ledger_records(&mut selected, &ledger_root)? == 0 {
        return Err(DiagnosticsError::MissingEvidence { path: ledger_root });
    }

    let evidence_attempt_root = state_root.join("attempts").join(evidence_attempt_id);
    validate_direct_directory(&evidence_attempt_root)?;
    let steps_root = evidence_attempt_root.join("steps");
    if steps_root.exists() {
        validate_direct_directory(&steps_root)?;
        add_step_evidence(&mut selected, &steps_root, "logs/steps")?;
    }
    add_shared_evidence(&mut selected, state_root)?;
    Ok(selected.into_values().collect())
}

/// Everything an installation without a terminal receipt has recorded so far; every part is
/// optional, and the result may be empty.
fn select_recorded_entries(state_root: &Path) -> Result<Vec<SelectedEntry>, DiagnosticsError> {
    let mut selected = BTreeMap::<String, SelectedEntry>::new();
    add_optional(
        &mut selected,
        state_root.join("install-receipt.json"),
        "receipt/install-receipt.json",
        false,
    )?;
    let recipe = state_root.join("recipe");
    if is_present(&recipe)? {
        validate_direct_directory(&recipe)?;
        add_optional(
            &mut selected,
            recipe.join("payload.zip"),
            "recipe/payload.zip",
            true,
        )?;
        add_optional(
            &mut selected,
            recipe.join("envelope.json"),
            "recipe/envelope.json",
            false,
        )?;
    }
    let ledger_root = state_root.join("ledger");
    if is_present(&ledger_root)? {
        validate_direct_directory(&ledger_root)?;
        add_ledger_records(&mut selected, &ledger_root)?;
    }

    // Step evidence of every attempt, each under its own attempt id so that attempts never
    // collide. An attempt folder must be a direct folder of the installation.
    let attempts = state_root.join("attempts");
    if is_present(&attempts)? {
        validate_direct_directory(&attempts)?;
        for entry in read_directory(&attempts)? {
            let attempt_root = entry.path();
            let name = entry.file_name();
            let Some(attempt_id) = name.to_str() else {
                continue;
            };
            if validate_identifier(attempt_id, &attempt_root).is_err() {
                continue;
            }
            let metadata =
                fs::symlink_metadata(&attempt_root).map_err(|source| DiagnosticsError::Io {
                    path: attempt_root.clone(),
                    source,
                })?;
            if crate::reparse::metadata_is_link(&attempt_root, &metadata) {
                return Err(unsafe_path(
                    &attempt_root,
                    "links and reparse points are forbidden in diagnostics evidence",
                ));
            }
            if !metadata.is_dir() {
                continue;
            }
            let steps_root = attempt_root.join("steps");
            if is_present(&steps_root)? {
                validate_direct_directory(&steps_root)?;
                add_step_evidence(
                    &mut selected,
                    &steps_root,
                    &format!("logs/attempts/{attempt_id}/steps"),
                )?;
            }
            add_optional(
                &mut selected,
                attempt_root.join("receipt.json"),
                &format!("receipt/attempts/{attempt_id}/attempt-receipt.json"),
                false,
            )?;
        }
    }
    add_shared_evidence(&mut selected, state_root)?;
    Ok(selected.into_values().collect())
}

/// Whether anything, a link included, exists at `path`.
fn is_present(path: &Path) -> Result<bool, DiagnosticsError> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(source) => Err(DiagnosticsError::Io {
            path: path.to_path_buf(),
            source,
        }),
    }
}

/// Adds every ledger record in `ledger_root` and returns how many there are.
fn add_ledger_records(
    selected: &mut BTreeMap<String, SelectedEntry>,
    ledger_root: &Path,
) -> Result<usize, DiagnosticsError> {
    let mut ledger_count = 0_usize;
    for entry in fs::read_dir(ledger_root).map_err(|source| DiagnosticsError::Io {
        path: ledger_root.to_path_buf(),
        source,
    })? {
        let entry = entry.map_err(|source| DiagnosticsError::Io {
            path: ledger_root.to_path_buf(),
            source,
        })?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        if is_ledger_record_name(name) {
            add_required(selected, entry.path(), &format!("ledger/{name}"), false)?;
            ledger_count += 1;
        }
    }
    Ok(ledger_count)
}

/// Patch and mod-upgrade evidence, manual checkpoints and answers to download questions.
fn add_shared_evidence(
    selected: &mut BTreeMap<String, SelectedEntry>,
    state_root: &Path,
) -> Result<(), DiagnosticsError> {
    add_patch_evidence(selected, state_root)?;
    add_upgrade_evidence(selected, state_root, "mod-upgrades", "v1")?;
    let checkpoints = state_root.join("manual-checkpoints");
    if checkpoints.exists() {
        validate_direct_directory(&checkpoints)?;
        for entry in read_directory(&checkpoints)? {
            let id = entry.file_name().to_string_lossy().into_owned();
            if !id.starts_with("manual-") || !id[7..].bytes().all(|byte| byte.is_ascii_digit()) {
                continue;
            }
            validate_direct_directory(&entry.path())?;
            for name in ["baseline.json", "acceptance.json"] {
                add_optional(
                    selected,
                    entry.path().join(name),
                    &format!("manual-checkpoints/{id}/{name}"),
                    false,
                )?;
            }
        }
    }

    // Answers to questions about downloads; the questions themselves are in the ledger.
    // Each folder on the way must be a direct folder of the installation: a link, junction or
    // other reparse point could lead the export to files outside it.
    let evidence = state_root.join("evidence");
    let decisions = evidence.join("decisions");
    let mut present = true;
    for folder in [&evidence, &decisions] {
        match fs::symlink_metadata(folder) {
            Ok(metadata) => {
                if crate::reparse::metadata_is_link(folder, &metadata) {
                    return Err(unsafe_path(
                        folder,
                        "links and reparse points are forbidden in diagnostics evidence",
                    ));
                }
                validate_direct_directory(folder)?;
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                present = false;
                break;
            }
            Err(source) => {
                return Err(DiagnosticsError::Io {
                    path: folder.clone(),
                    source,
                })
            }
        }
    }
    if present {
        for entry in read_directory(&decisions)? {
            let name = entry.file_name().to_string_lossy().into_owned();
            let is_answer = name
                .strip_suffix(".json")
                .is_some_and(crate::decision::is_decision_id);
            if !is_answer {
                continue;
            }
            let archive_name = format!("evidence/decisions/{name}");
            add_optional(selected, entry.path(), &archive_name, false)?;
            if let Some(selected) = selected.get_mut(&archive_name) {
                selected.contained_in = Some(evidence.clone());
            }
        }
    }
    Ok(())
}

fn add_patch_evidence(
    entries: &mut BTreeMap<String, SelectedEntry>,
    state_root: &Path,
) -> Result<(), DiagnosticsError> {
    add_upgrade_evidence(entries, state_root, "patches", "cebg-v1")
}

fn add_upgrade_evidence(
    entries: &mut BTreeMap<String, SelectedEntry>,
    state_root: &Path,
    namespace: &str,
    format: &str,
) -> Result<(), DiagnosticsError> {
    let patches = state_root.join(namespace);
    let transactions = patches.join(format);
    // Validate each parent explicitly; never discover other patch formats or backups.
    for directory in [&patches, &transactions] {
        match fs::symlink_metadata(directory) {
            Ok(_) => validate_direct_directory(directory)?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(source) => {
                return Err(DiagnosticsError::Io {
                    path: directory.clone(),
                    source,
                })
            }
        }
    }
    for transaction in read_directory(&transactions)? {
        let id = transaction.file_name();
        let Some(id) = id.to_str() else {
            continue;
        };
        if id.is_empty() || id.len() > 39 || !id.bytes().all(|byte| byte.is_ascii_digit()) {
            continue;
        }
        let directory = transaction.path();
        validate_direct_directory(&directory)?;
        let names = PATCH_RECORD_FILES
            .iter()
            .flat_map(|name| [(*name).to_owned(), name.replace(".json", ".pending")])
            .chain(PATCH_LOG_FILES.iter().map(|name| (*name).to_owned()));
        for name in names {
            let source = directory.join(&name);
            match fs::symlink_metadata(&source) {
                Ok(metadata) => {
                    if metadata.len() > MAX_PATCH_EVIDENCE_BYTES {
                        return Err(unsafe_path(
                            &source,
                            "patch evidence exceeds its size limit",
                        ));
                    }
                    add_required(
                        entries,
                        source,
                        &format!("{namespace}/{format}/{id}/{name}"),
                        false,
                    )?;
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(source_error) => {
                    return Err(DiagnosticsError::Io {
                        path: source,
                        source: source_error,
                    })
                }
            }
        }
    }
    Ok(())
}

fn receipt_evidence_attempt_id(
    receipt_path: &Path,
    fallback: &str,
) -> Result<String, DiagnosticsError> {
    let bytes = fs::read(receipt_path).map_err(|source| DiagnosticsError::Io {
        path: receipt_path.to_path_buf(),
        source,
    })?;
    let link: ReceiptEvidenceLink =
        serde_json::from_slice(&bytes).map_err(|source| DiagnosticsError::ReceiptJson {
            path: receipt_path.to_path_buf(),
            message: source.to_string(),
        })?;
    Ok(link
        .evidence_attempt_id
        .unwrap_or_else(|| fallback.to_owned()))
}

fn add_required(
    entries: &mut BTreeMap<String, SelectedEntry>,
    source: PathBuf,
    archive_name: &str,
    binary: bool,
) -> Result<(), DiagnosticsError> {
    validate_direct_file(&source).map_err(|error| match error {
        DiagnosticsError::Io {
            ref source,
            path: _,
        } if source.kind() == std::io::ErrorKind::NotFound => DiagnosticsError::MissingEvidence {
            path: source_path(&error),
        },
        other => other,
    })?;
    entries.insert(
        archive_name.to_owned(),
        SelectedEntry {
            source,
            archive_name: archive_name.to_owned(),
            binary,
            contained_in: None,
        },
    );
    Ok(())
}

fn source_path(error: &DiagnosticsError) -> PathBuf {
    match error {
        DiagnosticsError::Io { path, .. }
        | DiagnosticsError::UnsafePath { path, .. }
        | DiagnosticsError::MissingEvidence { path }
        | DiagnosticsError::OutputExists { path }
        | DiagnosticsError::Zip { path, .. }
        | DiagnosticsError::ReceiptJson { path, .. } => path.clone(),
    }
}

/// Adds the fixed step evidence files below `steps_root` as
/// `<archive_prefix>/<step>/<attempt>/<file>`.
fn add_step_evidence(
    entries: &mut BTreeMap<String, SelectedEntry>,
    steps_root: &Path,
    archive_prefix: &str,
) -> Result<(), DiagnosticsError> {
    for step_entry in read_directory(steps_root)? {
        let step_path = step_entry.path();
        let metadata = direct_metadata(&step_path)?;
        if !metadata.is_dir() {
            continue;
        }
        let step_name = step_entry.file_name();
        let Some(step_name) = step_name.to_str() else {
            continue;
        };
        if !is_task13_step_directory(step_name) {
            continue;
        }

        for attempt_entry in read_directory(&step_path)? {
            let attempt_path = attempt_entry.path();
            let metadata = direct_metadata(&attempt_path)?;
            if !metadata.is_dir() {
                continue;
            }
            let attempt_name = attempt_entry.file_name();
            let Some(attempt_name) = attempt_name.to_str() else {
                continue;
            };
            if !is_task13_attempt_directory(attempt_name) {
                continue;
            }

            for evidence_entry in read_directory(&attempt_path)? {
                let evidence_path = evidence_entry.path();
                let metadata = direct_metadata(&evidence_path)?;
                if !metadata.is_file() {
                    continue;
                }
                let evidence_name = evidence_entry.file_name();
                let Some(evidence_name) = evidence_name.to_str() else {
                    continue;
                };
                if !STEP_EVIDENCE_FILES.contains(&evidence_name) {
                    continue;
                }
                let relative = Path::new(step_name).join(attempt_name).join(evidence_name);
                let portable = portable_relative(&relative)?;
                add_required(
                    entries,
                    evidence_path,
                    &format!("{archive_prefix}/{portable}"),
                    false,
                )?;
            }
        }
    }
    Ok(())
}

fn read_directory(path: &Path) -> Result<Vec<fs::DirEntry>, DiagnosticsError> {
    fs::read_dir(path)
        .map_err(|source| DiagnosticsError::Io {
            path: path.to_path_buf(),
            source,
        })?
        .map(|entry| {
            entry.map_err(|source| DiagnosticsError::Io {
                path: path.to_path_buf(),
                source,
            })
        })
        .collect()
}

fn direct_metadata(path: &Path) -> Result<fs::Metadata, DiagnosticsError> {
    let metadata = fs::symlink_metadata(path).map_err(|source| DiagnosticsError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    if crate::reparse::metadata_is_link(path, &metadata) {
        return Err(unsafe_path(path, "links are forbidden in diagnostics logs"));
    }
    Ok(metadata)
}

fn is_task13_step_directory(name: &str) -> bool {
    name.len() == 21
        && name.as_bytes()[..4]
            .iter()
            .all(|byte| byte.is_ascii_digit())
        && name.as_bytes()[4] == b'-'
        && name.as_bytes()[5..]
            .iter()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(byte))
}

fn is_task13_attempt_directory(name: &str) -> bool {
    name.strip_prefix("attempt-").is_some_and(|attempt| {
        attempt.len() == 4 && attempt.bytes().all(|byte| byte.is_ascii_digit())
    })
}

fn add_optional(
    entries: &mut BTreeMap<String, SelectedEntry>,
    source: PathBuf,
    archive_name: &str,
    binary: bool,
) -> Result<(), DiagnosticsError> {
    match fs::symlink_metadata(&source) {
        Ok(_) => add_required(entries, source, archive_name, binary),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(source_error) => Err(DiagnosticsError::Io {
            path: source,
            source: source_error,
        }),
    }
}

fn write_bundle(
    temporary: &Path,
    selected: &[SelectedEntry],
    redactions: &Redactions,
    start_here: StartHere<'_>,
) -> Result<(), DiagnosticsError> {
    let file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(temporary)
        .map_err(|source| DiagnosticsError::Io {
            path: temporary.to_path_buf(),
            source,
        })?;
    let mut writer = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    let summary = match start_here {
        StartHere::Receipt => {
            // Explain the selected immutable receipt without changing it or claiming
            // that missing finalized evidence proves a process was never launched.
            let receipt = selected
                .iter()
                .find(|entry| entry.archive_name == "receipt/attempt-receipt.json")
                .ok_or_else(|| DiagnosticsError::MissingEvidence {
                    path: temporary.to_path_buf(),
                })?;
            let bytes = fs::read(&receipt.source).map_err(|source| DiagnosticsError::Io {
                path: receipt.source.clone(),
                source,
            })?;
            let value: serde_json::Value =
                serde_json::from_slice(&bytes).map_err(|source| DiagnosticsError::ReceiptJson {
                    path: receipt.source.clone(),
                    message: source.to_string(),
                })?;
            receipt_summary(&value)
        }
        StartHere::Recorded {
            missing_receipt_reason,
        } => recorded_summary(missing_receipt_reason),
    };
    // Without a terminal receipt the installation may still be writing its logs: an entry that
    // cannot be read then says so instead of stopping the export. Safety violations still stop it.
    let tolerate_unreadable = matches!(start_here, StartHere::Recorded { .. });
    writer
        .start_file("START-HERE.txt", options)
        .map_err(|source| DiagnosticsError::Zip {
            path: temporary.to_path_buf(),
            message: source.to_string(),
        })?;
    writer
        .write_all(sanitize_text(&summary, redactions).as_bytes())
        .map_err(|source| DiagnosticsError::Io {
            path: temporary.to_path_buf(),
            source,
        })?;
    for entry in selected {
        writer
            .start_file(&entry.archive_name, options)
            .map_err(|source| DiagnosticsError::Zip {
                path: temporary.to_path_buf(),
                message: source.to_string(),
            })?;
        let bytes = match read_selected_entry(entry) {
            Ok(bytes) => bytes,
            // Evidence read through a containment check reports a violation as an I/O error,
            // so it is never tolerated.
            Err(error @ DiagnosticsError::Io { .. })
                if tolerate_unreadable && !entry.binary && entry.contained_in.is_none() =>
            {
                format!("This file could not be read while diagnostics were exported: {error}\n")
                    .into_bytes()
            }
            Err(error) => return Err(error),
        };
        if entry.binary {
            writer
                .write_all(&bytes)
                .map_err(|source| DiagnosticsError::Io {
                    path: temporary.to_path_buf(),
                    source,
                })?;
        } else {
            let sanitized = sanitize_evidence(&entry.archive_name, &bytes, redactions);
            writer
                .write_all(&sanitized)
                .map_err(|source| DiagnosticsError::Io {
                    path: temporary.to_path_buf(),
                    source,
                })?;
        }
    }
    let file = writer.finish().map_err(|source| DiagnosticsError::Zip {
        path: temporary.to_path_buf(),
        message: source.to_string(),
    })?;
    file.sync_all().map_err(|source| DiagnosticsError::Io {
        path: temporary.to_path_buf(),
        source,
    })
}

fn read_selected_entry(entry: &SelectedEntry) -> Result<Vec<u8>, DiagnosticsError> {
    // Recheck the selected file before opening; bound new patch evidence even if it grew
    // after selection. Existing receipt/recipe/log behavior remains unchanged.
    validate_direct_file(&entry.source)?;
    if let Some(root) = &entry.contained_in {
        // Read through a handle whose real path lies inside the installation's evidence, so that
        // a folder replaced after the checks above never leads the export elsewhere.
        return crate::contained::read_inside(&entry.source, root)
            .map_err(|source| DiagnosticsError::Io {
                path: entry.source.clone(),
                source,
            })?
            .ok_or_else(|| DiagnosticsError::MissingEvidence {
                path: entry.source.clone(),
            });
    }
    if !entry.archive_name.starts_with("patches/cebg-v1/")
        && !entry.archive_name.starts_with("mod-upgrades/v1/")
    {
        return fs::read(&entry.source).map_err(|source| DiagnosticsError::Io {
            path: entry.source.clone(),
            source,
        });
    }
    let mut bytes = Vec::new();
    fs::File::open(&entry.source)
        .and_then(|file| {
            file.take(MAX_PATCH_EVIDENCE_BYTES + 1)
                .read_to_end(&mut bytes)
        })
        .map_err(|source| DiagnosticsError::Io {
            path: entry.source.clone(),
            source,
        })?;
    if bytes.len() as u64 > MAX_PATCH_EVIDENCE_BYTES {
        return Err(unsafe_path(
            &entry.source,
            "patch evidence exceeds its size limit",
        ));
    }
    Ok(bytes)
}

fn receipt_summary(receipt: &serde_json::Value) -> String {
    use std::fmt::Write as _;
    let text = |value: &serde_json::Value| value.as_str().unwrap_or("not recorded").to_owned();
    let mut summary = String::from("CEBG installation diagnostics\n\n");
    for (label, value) in [
        ("Install", &receipt["install_id"]),
        ("Receipt attempt", &receipt["attempt_id"]),
        ("Step evidence attempt", &receipt["evidence_attempt_id"]),
        ("Application", &receipt["versions"]["application"]),
        ("Engine", &receipt["versions"]["engine"]),
        ("Recipe", &receipt["versions"]["recipe"]),
    ] {
        let _ = writeln!(summary, "{label}: {}", text(value));
    }
    let outcome = &receipt["outcome"];
    let _ = writeln!(
        summary,
        "Outcome: {}",
        text(if outcome.is_string() {
            outcome
        } else {
            &outcome["status"]
        })
    );
    if let Some(step) = outcome["step_id"].as_str() {
        let _ = writeln!(summary, "Stopped at: {step}");
    }
    if let Some(detail) = outcome["detail"].as_str() {
        let _ = writeln!(summary, "Recorded reason: {detail}");
    }
    if let Some(timestamp) = receipt["completed_at_millis"].as_u64() {
        let _ = writeln!(summary, "Receipt time (Unix milliseconds): {timestamp}");
    }
    let names = |value: &serde_json::Value| {
        value
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .filter_map(serde_json::Value::as_str)
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default()
    };
    if let Some(left_out) = receipt["left_out"]
        .as_array()
        .filter(|items| !items.is_empty())
    {
        summary.push_str("\nMods left out because their downloads could not be used\n");
        for item in left_out {
            let _ = writeln!(
                summary,
                "- {}: {}\n  Runs not installed: {}",
                text(&item["artifact_id"]),
                text(&item["reason"]),
                names(&item["runs"])
            );
            let changed = names(&item["changed_runs"]);
            if !changed.is_empty() {
                let _ = writeln!(summary, "  Runs installed with fewer components: {changed}");
            }
        }
    }
    let describe = |identity: &serde_json::Value| {
        format!(
            "{} ({} bytes, SHA-256 {})",
            identity["filename"].as_str().unwrap_or("unnamed file"),
            identity["length"]
                .as_u64()
                .map_or_else(|| "unknown".to_owned(), |length| length.to_string()),
            text(&identity["sha256"])
        )
    };
    let changed_downloads = receipt["artifacts"]
        .as_array()
        .map(|artifacts| {
            artifacts
                .iter()
                .filter(|artifact| artifact["served_difference"].is_object())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    if !changed_downloads.is_empty() {
        summary.push_str(
            "\nDownloads that differ from their reviewed versions (installed as served)\n",
        );
        for artifact in changed_downloads {
            let difference = &artifact["served_difference"];
            let _ = writeln!(
                summary,
                "- {}: reviewed {}; served {}; final URL {}",
                text(&artifact["id"]),
                describe(&difference["reviewed"]),
                describe(&difference["served"]),
                text(&artifact["final_url"])
            );
            let hosts = names(&difference["unreviewed_hosts"]);
            if !hosts.is_empty() {
                let _ = writeln!(summary, "  Redirected through unreviewed hosts: {hosts}");
            }
        }
    }
    if let Some(tools) = receipt["weidu_tools"].as_array() {
        for tool in tools.iter().filter(|tool| tool["reviewed"].is_object()) {
            let _ = writeln!(
                summary,
                "- Tool {}: reviewed WeiDU {} ({} bytes, SHA-256 {}); used WeiDU {} ({} bytes, SHA-256 {})",
                text(&tool["id"]),
                text(&tool["reviewed"]["version"]),
                tool["reviewed"]["length"].as_u64().unwrap_or_default(),
                text(&tool["reviewed"]["sha256"]),
                text(&tool["version"]),
                tool["length"].as_u64().unwrap_or_default(),
                text(&tool["sha256"])
            );
        }
    }
    summary.push_str("\nPlanned mod runs in installation order\n");
    if let Some(runs) = receipt["runs"].as_array() {
        for run in runs {
            let count = run["components"].as_array().map_or(0, Vec::len);
            let _ = write!(
                summary,
                "- {} [{}]: {count} planned components; ",
                text(&run["run_id"]),
                text(&run["target"])
            );
            match run["attempts"].as_array() {
                Some(attempts) if attempts.is_empty() => {
                    summary.push_str("no finalized attempt recorded\n")
                }
                Some(attempts) => {
                    let added: usize = attempts
                        .iter()
                        .map(|attempt| attempt["log_diff"]["added"].as_array().map_or(0, Vec::len))
                        .sum();
                    let exit = attempts
                        .last()
                        .and_then(|attempt| attempt["exit_code"].as_i64())
                        .map_or_else(|| "not recorded".to_owned(), |code| code.to_string());
                    let _ = writeln!(summary, "{} finalized attempt(s); {added}/{count} log additions recorded; last exit code {exit}", attempts.len());
                }
                None => summary.push_str("attempt records unavailable\n"),
            }
        }
    } else {
        summary.push_str("No per-run records in this receipt.\n");
    }
    summary.push_str("\nHow to read this bundle\n\
This is a snapshot of the selected terminal receipt, not a live progress screen. Later resumes may have newer progress in ledger/.\n\
An empty attempts list does not prove that the process never started: it can also mean a failure or interruption before a finalized run record was written. Check the stopped step and raw evidence.\n\
A zero exit code or copied mod folder alone does not prove installation or in-game activation.\n\
receipt/attempt-receipt.json contains the full outcome, versions, selected options, plan, downloads/cache identities and per-run records. Its left_out, installed_plan and served_difference fields, when present, record mods left out and downloads installed as served instead of the reviewed file.\n\
ledger/ retains durable step transitions. logs/steps/ contains invocation.json, process-result.json, captured output and before/after WeiDU logs where available. Missing files may identify the point where evidence stopped; they do not establish the operating-system cause.\n\
receipt/install-receipt.json is included when present. An older failure receipt may coexist with a later successful installation; inspect the attempt IDs and timestamps.\n\
patches/cebg-v1/ contains optional existing-install patch records and captured logs. The base receipt is unchanged by a patch; check these records separately. Backup contents, mod payloads, executables and saves are not included.\n\
mod-upgrades/v1/ contains whole-mod update and restore history, separate from the original collection receipt. It contains records and logs only, not backup or player-file contents.\n");
    summary.push_str(PRIVACY_SENTENCE);
    summary
}

/// `START-HERE.txt` for an installation without a terminal attempt receipt.
fn recorded_summary(missing_receipt_reason: Option<&str>) -> String {
    let mut summary = String::from(
        "CEBG installation diagnostics\n\n\
No finished attempt is recorded for this installation: it was interrupted or is still running.\n\
This bundle holds what the installation has recorded so far. It is a snapshot, not a live progress screen.\n\
\n\
What this bundle can contain\n\
receipt/install-receipt.json is included when present. It may belong to an earlier installation; inspect the attempt IDs and timestamps.\n\
receipt/attempts/<attempt>/attempt-receipt.json contains the receipt of an individual attempt, when one was written.\n\
recipe/ contains the frozen recipe the installation follows.\n\
ledger/ retains durable step transitions recorded so far.\n\
logs/attempts/<attempt>/steps/ contains invocation.json, process-result.json, captured output and before/after WeiDU logs of each attempt where available. Missing files may identify the point where evidence stopped; they do not establish the operating-system cause.\n\
patches/cebg-v1/ contains optional existing-install patch records and captured logs. Backup contents, mod payloads, executables and saves are not included.\n\
mod-upgrades/v1/ contains whole-mod update and restore history. It contains records and logs only, not backup or player-file contents.\n\
manual-checkpoints/ contains the baseline and acceptance records of manual WeiDU additions.\n\
evidence/decisions/ contains answers to questions about downloads; the questions themselves are in ledger/.\n\
A file that could not be read while diagnostics were exported contains a line saying so instead of its content.\n\
\n",
    );
    if let Some(reason) = missing_receipt_reason {
        summary.push_str("Why no receipt summary: ");
        summary.push_str(reason);
        summary.push_str("\n\n");
    }
    summary.push_str(PRIVACY_SENTENCE);
    summary
}

pub(crate) fn sanitize_evidence(
    archive_name: &str,
    bytes: &[u8],
    redactions: &Redactions,
) -> Vec<u8> {
    if archive_name.ends_with(".json")
        || ((archive_name.starts_with("patches/cebg-v1/")
            || archive_name.starts_with("mod-upgrades/v1/"))
            && archive_name.ends_with(".pending"))
    {
        if let Ok(mut value) = serde_json::from_slice::<serde_json::Value>(bytes) {
            redact_json_value(&mut value, redactions);
            let mut sanitized = serde_json::to_vec_pretty(&value)
                .expect("serializing an in-memory JSON value cannot fail");
            sanitized.push(b'\n');
            return sanitized;
        }
    } else if archive_name.ends_with(".jsonl") {
        if let Some(sanitized) = sanitize_json_lines(bytes, redactions) {
            return sanitized;
        }
    }
    sanitize_text(&String::from_utf8_lossy(bytes), redactions).into_bytes()
}

fn sanitize_json_lines(bytes: &[u8], redactions: &Redactions) -> Option<Vec<u8>> {
    let mut values = Vec::new();
    for line in bytes.split(|byte| *byte == b'\n') {
        if line.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        let mut value = serde_json::from_slice::<serde_json::Value>(line).ok()?;
        redact_json_value(&mut value, redactions);
        values.push(value);
    }
    let mut sanitized = Vec::new();
    for value in values {
        serde_json::to_writer(&mut sanitized, &value)
            .expect("serializing an in-memory JSON value cannot fail");
        sanitized.push(b'\n');
    }
    Some(sanitized)
}

fn redact_json_value(value: &mut serde_json::Value, redactions: &Redactions) {
    match value {
        serde_json::Value::String(text) => {
            *text = sanitize_json_string(text, redactions);
        }
        serde_json::Value::Array(values) => {
            for value in values {
                redact_json_value(value, redactions);
            }
        }
        serde_json::Value::Object(values)
            if values.keys().any(|key| {
                redactions.apply(key) != *key
                    || (!is_sensitive_json_key(key)
                        && sanitize_json_string(key, redactions) != *key)
            }) =>
        {
            // Paths and secrets can also occur in map keys. Redact the object rather
            // than risk leaking a key or merging two keys after redaction.
            *value = serde_json::Value::String("<redacted-sensitive-object>".to_owned());
        }
        serde_json::Value::Object(values) => {
            for (key, value) in values {
                if is_sensitive_json_key(key) {
                    *value = serde_json::Value::String("<redacted-sensitive-value>".to_owned());
                } else {
                    redact_json_value(value, redactions);
                }
            }
        }
        serde_json::Value::Null | serde_json::Value::Bool(_) | serde_json::Value::Number(_) => {}
    }
}

fn sanitize_json_string(value: &str, redactions: &Redactions) -> String {
    let redacted = redactions.apply(value);
    let lowercase = redacted.to_ascii_lowercase();
    if contains_sensitive_marker(&redacted)
        || (lowercase.contains("-----begin ") && lowercase.contains("private key-----"))
    {
        "<redacted-sensitive-value>".to_owned()
    } else {
        redacted
    }
}

fn is_sensitive_json_key(key: &str) -> bool {
    let normalized = key
        .chars()
        .filter(|character| character.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect::<String>();
    [
        "authorization",
        "password",
        "passwd",
        "apikey",
        "clientsecret",
        "privatekey",
        "secrettoken",
        "accesstoken",
        "refreshtoken",
        "cookie",
        "xamzsignature",
    ]
    .iter()
    .any(|marker| normalized.contains(marker))
        || normalized == "token"
        || normalized.ends_with("token")
        || matches!(normalized.as_str(), "signature" | "sig")
}

/// Text as it may be shared: private path prefixes, user names, the computer name and
/// common secrets redacted like text evidence in a diagnostics bundle.
pub fn redact_for_sharing(text: &str, redact_roots: &[PathBuf]) -> String {
    sanitize_text(text, &collect_redactions(redact_roots, &[], &[], true))
}

/// [`redact_for_sharing`] with explicit user and computer names and without any value taken
/// from the environment, so that its result does not depend on the machine.
#[doc(hidden)]
pub fn redact_for_sharing_with_names(
    text: &str,
    redact_roots: &[PathBuf],
    user_names: &[String],
    computer_names: &[String],
) -> String {
    sanitize_text(
        text,
        &collect_redactions(redact_roots, user_names, computer_names, false),
    )
}

pub(crate) fn sanitize_text(text: &str, redactions: &Redactions) -> String {
    let redacted = redactions.apply(text);

    let mut output = String::new();
    let mut private_key = false;
    for line in redacted.split_inclusive('\n') {
        let lowercase = line.to_ascii_lowercase();
        if lowercase.contains("-----begin ") && lowercase.contains("private key-----") {
            private_key = true;
            output.push_str("<redacted-private-key>\n");
            continue;
        }
        if private_key {
            if lowercase.contains("-----end ") && lowercase.contains("private key-----") {
                private_key = false;
            }
            continue;
        }
        if contains_sensitive_marker(line) {
            output.push_str("<redacted-sensitive-line>\n");
        } else {
            output.push_str(line);
        }
    }
    output
}

fn contains_sensitive_marker(line: &str) -> bool {
    let lowercase = line.to_ascii_lowercase();
    let has_marker = [
        "authorization:",
        "bearer ",
        "password",
        "passwd",
        "api_key",
        "api-key",
        "client_secret",
        "clientsecret",
        "private_key",
        "secret-token",
        "access_token",
        "refresh_token",
        "ghp_",
        "gho_",
        "github_pat_",
        "cookie:",
    ]
    .iter()
    .any(|marker| lowercase.contains(marker));
    has_marker || contains_aws_access_key(line) || contains_query_secret(&lowercase)
}

fn contains_aws_access_key(line: &str) -> bool {
    line.as_bytes().windows(20).any(|candidate| {
        matches!(&candidate[..4], b"AKIA" | b"ASIA")
            && candidate[4..]
                .iter()
                .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit())
    })
}

fn contains_query_secret(lowercase: &str) -> bool {
    let Some((_, query)) = lowercase.split_once('?') else {
        return false;
    };
    query.split('&').any(|parameter| {
        let key = parameter.split_once('=').map_or(parameter, |(key, _)| key);
        matches!(
            key,
            "token"
                | "access_token"
                | "refresh_token"
                | "api_key"
                | "api-key"
                | "apikey"
                | "client_secret"
                | "client-secret"
                | "clientsecret"
                | "password"
                | "passwd"
                | "signature"
                | "sig"
                | "x-amz-signature"
                | "cookie"
        )
    })
}

fn replace_ascii_case_insensitive(input: &str, needle: &str, replacement: &str) -> String {
    if needle.is_empty() {
        return input.to_owned();
    }
    let lowercase = input.to_ascii_lowercase();
    let needle_lower = needle.to_ascii_lowercase();
    let mut output = String::with_capacity(input.len());
    let mut cursor = 0_usize;
    while let Some(relative) = lowercase[cursor..].find(&needle_lower) {
        let start = cursor + relative;
        output.push_str(&input[cursor..start]);
        output.push_str(replacement);
        cursor = start + needle.len();
    }
    output.push_str(&input[cursor..]);
    output
}

impl Redactions {
    /// `text` with, in this order, private path prefixes, the profile folder of any user,
    /// known user names as path segments and computer names as whole words replaced.
    fn apply(&self, text: &str) -> String {
        let mut redacted = text.to_owned();
        for root in &self.roots {
            redacted = replace_ascii_case_insensitive(&redacted, root, HOME_MARKER);
        }
        redacted = redact_profile_folders(&redacted);
        for name in &self.user_names {
            redacted = replace_bounded(&redacted, name, USER_MARKER, |before, after| {
                matches!(before, Some('/' | '\\')) && !after.is_some_and(is_word_character)
            });
        }
        for name in &self.computer_names {
            redacted = replace_bounded(&redacted, name, COMPUTER_MARKER, |before, after| {
                !before.is_some_and(is_word_character) && !after.is_some_and(is_word_character)
            });
        }
        redacted
    }
}

fn is_word_character(character: char) -> bool {
    character.is_alphanumeric() || matches!(character, '_' | '-')
}

/// Replaces the folder name after every path segment `Users` (ASCII case-insensitive) by
/// `<redacted-user>`, except the shared profile folders. A separator is `/`, `\` or a run of
/// them, so JSON-escaped `\\` counts as one; the folder name ends at the next separator, `"`,
/// a line break, one of `< > | ? * :` or the end of the text.
fn redact_profile_folders(input: &str) -> String {
    let is_separator = |byte: u8| matches!(byte, b'/' | b'\\');
    let ends_segment = |byte: &u8| {
        matches!(
            byte,
            b'/' | b'\\' | b'"' | b'\n' | b'\r' | b'<' | b'>' | b'|' | b'?' | b'*' | b':'
        )
    };
    let bytes = input.as_bytes();
    let lowercase = input.to_ascii_lowercase();
    let mut output = String::new();
    let mut copied = 0_usize;
    let mut search = 0_usize;
    // Every index below is next to an ASCII byte, so it is a character boundary.
    while let Some(relative) = lowercase[search..].find("users") {
        let start = search + relative;
        let after_users = start + "users".len();
        search = after_users;
        let preceded = start > 0 && is_separator(bytes[start - 1]);
        let followed = bytes
            .get(after_users)
            .is_some_and(|byte| is_separator(*byte));
        if !preceded || !followed {
            continue;
        }
        let mut segment_start = after_users;
        while bytes
            .get(segment_start)
            .is_some_and(|byte| is_separator(*byte))
        {
            segment_start += 1;
        }
        let segment_end = bytes[segment_start..]
            .iter()
            .position(ends_segment)
            .map_or(bytes.len(), |offset| segment_start + offset);
        let segment = &input[segment_start..segment_end];
        if segment.is_empty()
            || SHARED_PROFILE_FOLDERS
                .iter()
                .any(|shared| segment.eq_ignore_ascii_case(shared))
        {
            continue;
        }
        output.push_str(&input[copied..segment_start]);
        output.push_str(USER_MARKER);
        copied = segment_end;
        search = segment_end;
    }
    if copied == 0 {
        return input.to_owned();
    }
    output.push_str(&input[copied..]);
    output
}

/// Replaces every ASCII case-insensitive occurrence of `needle` whose neighbouring characters
/// (`None` at either end of the text) satisfy `accept`.
pub(crate) fn replace_bounded(
    input: &str,
    needle: &str,
    replacement: &str,
    accept: impl Fn(Option<char>, Option<char>) -> bool,
) -> String {
    if needle.is_empty() {
        return input.to_owned();
    }
    let lowercase = input.to_ascii_lowercase();
    let needle_lower = needle.to_ascii_lowercase();
    let mut output = String::new();
    let mut copied = 0_usize;
    let mut search = 0_usize;
    // ASCII lowercasing keeps every byte offset, and a match of a whole string always starts
    // and ends on character boundaries.
    while let Some(relative) = lowercase[search..].find(&needle_lower) {
        let start = search + relative;
        let end = start + needle_lower.len();
        let before = input[..start].chars().next_back();
        let after = input[end..].chars().next();
        if accept(before, after) {
            output.push_str(&input[copied..start]);
            output.push_str(replacement);
            copied = end;
            search = end;
        } else {
            search = start + input[start..].chars().next().map_or(1, char::len_utf8);
        }
    }
    if copied == 0 {
        return input.to_owned();
    }
    output.push_str(&input[copied..]);
    output
}

/// Redaction values from the authored ones and, with `environment`, from `USERPROFILE`, `HOME`,
/// `USERNAME`, `USER`, `COMPUTERNAME` and `HOSTNAME`.
pub(crate) fn collect_redactions(
    authored_roots: &[PathBuf],
    authored_user_names: &[String],
    authored_computer_names: &[String],
    environment: bool,
) -> Redactions {
    let mut values = authored_roots
        .iter()
        .map(|path| path.to_string_lossy().into_owned())
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>();
    let mut user_names = authored_user_names.to_vec();
    let mut computer_names = authored_computer_names.to_vec();
    if environment {
        let variable = |name: &str| {
            std::env::var_os(name)
                .map(|value| value.to_string_lossy().into_owned())
                .filter(|value| !value.is_empty())
        };
        for name in ["USERPROFILE", "HOME"] {
            if let Some(value) = variable(name) {
                if let Some(folder) = Path::new(&value).file_name() {
                    user_names.push(folder.to_string_lossy().into_owned());
                }
                values.push(value);
            }
        }
        user_names.extend(["USERNAME", "USER"].into_iter().filter_map(variable));
        computer_names.extend(
            ["COMPUTERNAME", "HOSTNAME"]
                .into_iter()
                .filter_map(variable),
        );
    }
    values = values
        .into_iter()
        .flat_map(|root| {
            let slash = root.replace('\\', "/");
            let backslash = root.replace('/', "\\");
            [root, slash, backslash]
                .into_iter()
                .flat_map(|variant| {
                    let json_escaped = variant.replace('\\', "\\\\");
                    [variant, json_escaped]
                })
                .collect::<Vec<_>>()
        })
        .filter(|value| !value.is_empty())
        .collect();
    values.sort_by_key(|value| std::cmp::Reverse(value.len()));
    values.dedup_by(|left, right| left.eq_ignore_ascii_case(right));
    Redactions {
        roots: values,
        user_names: distinct_names(user_names, MIN_USER_NAME_CHARS),
        computer_names: distinct_names(computer_names, MIN_COMPUTER_NAME_CHARS),
    }
}

/// Names of at least `min_chars` characters, longest first, without case-insensitive duplicates.
fn distinct_names(mut names: Vec<String>, min_chars: usize) -> Vec<String> {
    names.retain(|name| name.chars().count() >= min_chars);
    names.sort_by_cached_key(|name| (std::cmp::Reverse(name.len()), name.to_ascii_lowercase()));
    names.dedup_by(|left, right| left.eq_ignore_ascii_case(right));
    names
}

fn is_ledger_record_name(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".json") else {
        return false;
    };
    stem.len() == 10 && stem.bytes().all(|byte| byte.is_ascii_digit())
}

fn portable_relative(path: &Path) -> Result<String, DiagnosticsError> {
    let mut parts = Vec::new();
    for component in path.components() {
        let Component::Normal(value) = component else {
            return Err(unsafe_path(path, "log path is not a strict relative path"));
        };
        let value = value
            .to_str()
            .ok_or_else(|| unsafe_path(path, "log path is not valid Unicode"))?;
        if value.is_empty() || value == "." || value == ".." {
            return Err(unsafe_path(path, "log path contains an unsafe component"));
        }
        parts.push(value);
    }
    Ok(parts.join("/"))
}

/// Check a proposed diagnostics destination against the canonical managed root.
/// The native picker uses the same rules as the writer, which rechecks on export.
pub fn resolve_new_output(
    requested: &Path,
    managed_root: &Path,
) -> Result<PathBuf, DiagnosticsError> {
    if !requested.is_absolute() {
        return Err(unsafe_path(requested, "output path must be absolute"));
    }
    let parent = requested
        .parent()
        .ok_or_else(|| unsafe_path(requested, "output has no parent"))?;
    let parent = canonical_direct_directory(parent)?;
    let name = requested
        .file_name()
        .ok_or_else(|| unsafe_path(requested, "output has no filename"))?;
    let output = parent.join(name);
    if crate::reparse::windows_path_starts_with(&output, managed_root) {
        return Err(unsafe_path(
            &output,
            "diagnostics output must be outside the managed installation",
        ));
    }
    match fs::symlink_metadata(&output) {
        Ok(metadata) => {
            if metadata.is_dir() || crate::reparse::metadata_is_link(&output, &metadata) {
                Err(unsafe_path(
                    &output,
                    "diagnostics output must be a regular file path, not a directory or link",
                ))
            } else {
                Ok(output)
            }
        }
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => Ok(output),
        Err(source) => Err(DiagnosticsError::Io {
            path: output,
            source,
        }),
    }
}

pub(crate) fn temporary_sibling(path: &Path) -> Result<PathBuf, DiagnosticsError> {
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| unsafe_path(path, "output filename is not valid Unicode"))?;
    let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    Ok(path.with_file_name(format!(
        ".{name}.{}.{}.{}",
        std::process::id(),
        sequence,
        TEMP_SUFFIX
    )))
}

fn validate_identifier(value: &str, path: &Path) -> Result<(), DiagnosticsError> {
    if value.is_empty()
        || matches!(value, "." | "..")
        || value.len() > 128
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
    {
        return Err(unsafe_path(path, "attempt id is not path-safe"));
    }
    Ok(())
}

pub(crate) fn canonical_direct_directory(path: &Path) -> Result<PathBuf, DiagnosticsError> {
    validate_direct_directory(path)?;
    crate::reparse::canonicalize_flexible(path).map_err(|source| DiagnosticsError::Io {
        path: path.to_path_buf(),
        source,
    })
}

pub(crate) fn validate_direct_directory(path: &Path) -> Result<(), DiagnosticsError> {
    let metadata = fs::symlink_metadata(path).map_err(|source| DiagnosticsError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    if crate::reparse::metadata_is_link(path, &metadata) || !metadata.is_dir() {
        return Err(unsafe_path(path, "expected a direct non-symlink directory"));
    }
    Ok(())
}

pub(crate) fn validate_direct_file(path: &Path) -> Result<(), DiagnosticsError> {
    let metadata = fs::symlink_metadata(path).map_err(|source| DiagnosticsError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    if crate::reparse::metadata_is_link(path, &metadata) || !metadata.is_file() {
        return Err(unsafe_path(path, "expected a direct non-symlink file"));
    }
    Ok(())
}

fn unsafe_path(path: &Path, message: &str) -> DiagnosticsError {
    DiagnosticsError::UnsafePath {
        path: path.to_path_buf(),
        message: message.to_owned(),
    }
}

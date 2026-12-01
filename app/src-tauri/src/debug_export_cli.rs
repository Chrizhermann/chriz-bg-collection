//! Headless `--export-save-debug` invocation used by the in-game EEex exporter.
//!
//! Runs before any Tauri window is created, shares the Rust engine's privacy redaction and
//! save-discovery code, and writes a flat JSON result file for `M_CZZDBG.lua`.

use std::ffi::OsString;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use bg_engine::save_debug::{
    export_save_debug_with, resolve_profile_dir, SaveDebugRequest, SaveMode, SaveSelection,
};
use bg_engine::stage::{DocumentsLocator, SystemDocuments};
use serde::Serialize;

/// Flag that switches the app binary into headless save-debug export mode.
pub const EXPORT_SAVE_DEBUG_FLAG: &str = "--export-save-debug";

struct CliDocuments(Option<PathBuf>);

impl DocumentsLocator for CliDocuments {
    fn documents_dir(&self) -> io::Result<PathBuf> {
        match &self.0 {
            Some(path) => Ok(path.clone()),
            None => SystemDocuments.documents_dir(),
        }
    }
}

#[derive(Serialize)]
struct CliResult<'a> {
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    included_save: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<&'a str>,
}

struct ParsedRequest {
    managed_root: PathBuf,
    trigger: String,
    selection: SaveSelection,
    live_state: Option<PathBuf>,
    output: Option<PathBuf>,
    result_file: Option<PathBuf>,
    documents_dir: Option<PathBuf>,
}

/// Checks `arguments` (including argv[0]) for [`EXPORT_SAVE_DEBUG_FLAG`].
/// Returns `Some(exit_code)` when headless mode ran, or `None` for normal launcher startup.
pub fn export_request(arguments: impl IntoIterator<Item = OsString>) -> Option<i32> {
    let args: Vec<OsString> = arguments.into_iter().skip(1).collect();
    if !args.iter().any(|arg| arg == EXPORT_SAVE_DEBUG_FLAG) {
        return None;
    }
    let parsed = match parse_args(&args) {
        Ok(parsed) => parsed,
        Err((result_file, message)) => {
            if let Some(ref file) = result_file {
                let _ = write_result(
                    file,
                    &CliResult {
                        ok: false,
                        path: None,
                        included_save: None,
                        error: Some(&message),
                    },
                );
            }
            eprintln!("save-debug export failed: {message}");
            return Some(1);
        }
    };
    let result_file = parsed.result_file.clone();
    match execute_export(parsed) {
        Ok((zip_path, included_save)) => {
            if let Some(ref file) = result_file {
                let display = bg_engine::reparse::display_windows_path(&zip_path)
                    .to_string_lossy()
                    .into_owned();
                let _ = write_result(
                    file,
                    &CliResult {
                        ok: true,
                        path: Some(display),
                        included_save,
                        error: None,
                    },
                );
            }
            Some(0)
        }
        Err(message) => {
            if let Some(ref file) = result_file {
                let _ = write_result(
                    file,
                    &CliResult {
                        ok: false,
                        path: None,
                        included_save: None,
                        error: Some(&message),
                    },
                );
            }
            eprintln!("save-debug export failed: {message}");
            Some(1)
        }
    }
}

fn parse_args(args: &[OsString]) -> Result<ParsedRequest, (Option<PathBuf>, String)> {
    let mut managed_root: Option<PathBuf> = None;
    let mut trigger = "ingame".to_owned();
    let mut latest_save = false;
    let mut no_save = false;
    let mut save_mode: Option<String> = None;
    let mut save_folder: Option<String> = None;
    let mut save_time: Option<u64> = None;
    let mut live_state: Option<PathBuf> = None;
    let mut output: Option<PathBuf> = None;
    let mut result_file: Option<PathBuf> = None;
    let mut documents_dir: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        let arg = args[i].to_string_lossy();
        if arg == EXPORT_SAVE_DEBUG_FLAG {
            i += 1;
            continue;
        }
        if arg == "--latest-save" {
            latest_save = true;
            i += 1;
            continue;
        }
        if arg == "--no-save" {
            no_save = true;
            i += 1;
            continue;
        }
        let next = args
            .get(i + 1)
            .ok_or_else(|| (result_file.clone(), format!("missing value for {arg}")))?;
        match arg.as_ref() {
            "--managed-root" => managed_root = Some(PathBuf::from(next)),
            "--trigger" => trigger = next.to_string_lossy().into_owned(),
            "--save-mode" => save_mode = Some(next.to_string_lossy().into_owned()),
            "--save-folder" => save_folder = Some(next.to_string_lossy().into_owned()),
            "--save-time" => {
                let parsed = next
                    .to_string_lossy()
                    .parse::<u64>()
                    .map_err(|_| (result_file.clone(), "invalid --save-time".to_owned()))?;
                save_time = Some(parsed);
            }
            "--live-state" => live_state = Some(PathBuf::from(next)),
            "--output" => output = Some(PathBuf::from(next)),
            "--result-file" => result_file = Some(PathBuf::from(next)),
            "--documents-dir" => documents_dir = Some(PathBuf::from(next)),
            other => {
                return Err((result_file.clone(), format!("unknown argument {other}")));
            }
        }
        i += 2;
    }

    let managed_root =
        managed_root.ok_or_else(|| (result_file.clone(), "missing --managed-root".to_owned()))?;

    let selection = if no_save {
        SaveSelection::None
    } else if let Some(folder_name) = save_folder.filter(|_| !latest_save) {
        let mode_str = save_mode.as_deref().unwrap_or("save");
        let mode = match mode_str {
            "save" => SaveMode::SinglePlayer,
            "mpsave" => SaveMode::Multiplayer,
            "bpsave" => SaveMode::BlackPits,
            other => {
                return Err((result_file.clone(), format!("invalid --save-mode {other}")));
            }
        };
        SaveSelection::Specific {
            mode,
            folder_name,
            expected_created_secs: save_time,
        }
    } else {
        SaveSelection::Latest
    };

    Ok(ParsedRequest {
        managed_root,
        trigger,
        selection,
        live_state,
        output,
        result_file,
        documents_dir,
    })
}

fn execute_export(parsed: ParsedRequest) -> Result<(PathBuf, Option<String>), String> {
    let locator = CliDocuments(parsed.documents_dir.clone());
    let output_path = match parsed.output {
        Some(path) => path,
        None => default_output_path(&parsed.managed_root, &locator)?,
    };
    let redact_roots = std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .into_iter()
        .collect();
    let bundle = export_save_debug_with(
        &SaveDebugRequest {
            managed_root: parsed.managed_root,
            output_path,
            selection: parsed.selection,
            trigger_source: parsed.trigger,
            live_state_path: parsed.live_state,
            redact_roots,
            redact_user_names: Vec::new(),
            redact_computer_names: Vec::new(),
        },
        &locator,
    )
    .map_err(|error| error.to_string())?;
    let included_save = bundle
        .included_save
        .map(|slot| format!("{}/{}", slot.mode.folder_name(), slot.folder_name));
    Ok((bundle.path, included_save))
}

fn default_output_path(
    managed_root: &Path,
    locator: &dyn DocumentsLocator,
) -> Result<PathBuf, String> {
    let (engine_name, existing_profile) =
        resolve_profile_dir(managed_root, locator).map_err(|error| error.to_string())?;
    let profile_dir = match existing_profile {
        Some(dir) => dir,
        None => {
            let docs = locator
                .documents_dir()
                .map_err(|error| format!("Documents folder unavailable: {error}"))?;
            let dir = docs.join(&engine_name);
            fs::create_dir_all(&dir).map_err(|error| format!("{}: {error}", dir.display()))?;
            dir
        }
    };
    let reports_dir = profile_dir.join("Bug Reports");
    fs::create_dir_all(&reports_dir)
        .map_err(|error| format!("{}: {error}", reports_dir.display()))?;

    let prefix = if crate::flavor::CURRENT.key == "iwd" {
        "CEIWD"
    } else {
        "CEBG"
    };
    let now = time::OffsetDateTime::now_utc();
    let base = format!(
        "{prefix}-Debug-{:04}{:02}{:02}-{:02}{:02}{:02}",
        now.year(),
        u8::from(now.month()),
        now.day(),
        now.hour(),
        now.minute(),
        now.second(),
    );
    let first = reports_dir.join(format!("{base}.zip"));
    if !first.exists() {
        return Ok(first);
    }
    for suffix in 2..=999 {
        let candidate = reports_dir.join(format!("{base}-{suffix}.zip"));
        if !candidate.exists() {
            return Ok(candidate);
        }
    }
    Err("too many debug bundles exported in the same second".to_owned())
}

fn write_result(path: &Path, payload: &CliResult<'_>) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("json.tmp");
    let _ = fs::remove_file(&tmp);
    let mut file = OpenOptions::new().create_new(true).write(true).open(&tmp)?;
    let json = serde_json::to_vec(payload)?;
    file.write_all(&json)?;
    file.sync_all()?;
    drop(file);
    let _ = fs::remove_file(path);
    fs::rename(&tmp, path)
}

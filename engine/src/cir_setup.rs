//! Post-install default setup for Chriz Item Randomiser (CIR).
//!
//! When a managed BG/EET installation includes CIR component 0, this module starts
//! the game's installed `cir/cir-configurator.exe` headlessly (`CIR_NO_BROWSER=1`),
//! reads `GET /api/recommended`, builds the default configuration via
//! `POST /api/template` (disabling cursed-item disguises when Modpack component 630
//! is installed), and applies it for the next new game via `POST /api/apply`.
//! Running before `game_files::capture` ensures `final/game-files.json` records
//! the finished, ready-to-play state.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, TcpStream};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::weidu::log::LogEntry;

/// Profile ID persisted inside `%LOCALAPPDATA%\Chriz Item Randomiser\<game>-<hash>\configurations\`.
pub const DEFAULT_PROFILE_ID: &str = "cebg-default";
/// Display name for the default applied CIR profile.
pub const DEFAULT_PROFILE_NAME: &str = "Chriz Easy BG Default";

const READY_TIMEOUT: Duration = Duration::from_secs(180);
const HTTP_TIMEOUT: Duration = Duration::from_secs(120);
const MAX_HTTP_RESPONSE_BYTES: usize = 16 * 1024 * 1024;
const MAX_STDERR_BYTES: u64 = 64 * 1024;
const MAX_STDOUT_LINES: usize = 128;
const MAX_STDOUT_LINE_BYTES: usize = 8 * 1024;
const STDERR_JOIN_TIMEOUT: Duration = Duration::from_secs(2);
const CHILD_KILL_WAIT_TIMEOUT: Duration = Duration::from_secs(5);
const CHILD_KILL_POLL_INTERVAL: Duration = Duration::from_millis(50);
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Metadata returned when the default CIR configuration was applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CirDefaultApplied {
    pub template_id: String,
    pub revision: String,
}

struct ChildGuard(Option<Child>);

impl ChildGuard {
    fn new(child: Child) -> Self {
        Self(Some(child))
    }

    fn take_stdout(&mut self) -> Option<std::process::ChildStdout> {
        self.0.as_mut()?.stdout.take()
    }

    fn take_stderr(&mut self) -> Option<std::process::ChildStderr> {
        self.0.as_mut()?.stderr.take()
    }
}

impl Drop for ChildGuard {
    fn drop(&mut self) {
        if let Some(mut child) = self.0.take() {
            let _ = child.kill();
            let deadline = Instant::now() + CHILD_KILL_WAIT_TIMEOUT;
            loop {
                match child.try_wait() {
                    Ok(Some(_)) | Err(_) => break,
                    Ok(None) => {
                        if Instant::now() >= deadline {
                            break;
                        }
                        thread::sleep(CHILD_KILL_POLL_INTERVAL);
                    }
                }
            }
        }
    }
}

fn is_cir_core_entry(entry: &LogEntry) -> bool {
    entry.component == 0
        && (entry.tp2_key == "cir/cir.tp2"
            || entry.tp2_key == "cir/setup-cir.tp2"
            || entry.tp2_key == "cir.tp2"
            || entry.tp2_key == "setup-cir.tp2")
}

/// Returns `true` when `entry` represents Chriz BG Modpack component 630
/// (*Hide Unidentified Item Appearance*), matching both nested and root-level
/// normalized WeiDU TP2 keys.
pub fn is_modpack_630_entry(entry: &LogEntry) -> bool {
    entry.component == 630
        && (entry.tp2_key == "chriz-bg-modpack.tp2"
            || entry.tp2_key == "setup-chriz-bg-modpack.tp2"
            || entry.tp2_key == "chriz-bg-modpack/chriz-bg-modpack.tp2"
            || entry.tp2_key == "chriz-bg-modpack/setup-chriz-bg-modpack.tp2"
            || entry.tp2_key.ends_with("/chriz-bg-modpack.tp2")
            || entry.tp2_key.ends_with("/setup-chriz-bg-modpack.tp2"))
}

fn require_regular_dir(path: &Path, label: &str) -> Result<(), String> {
    let metadata =
        fs::symlink_metadata(path).map_err(|error| format!("inspect {label}: {error}"))?;
    if !metadata.is_dir() || crate::reparse::metadata_is_link(path, &metadata) {
        return Err(format!("{label} is not a direct regular directory."));
    }
    Ok(())
}

fn require_regular_file(path: &Path, label: &str) -> Result<(), String> {
    let metadata =
        fs::symlink_metadata(path).map_err(|error| format!("inspect {label}: {error}"))?;
    if !metadata.is_file() || crate::reparse::metadata_is_link(path, &metadata) {
        return Err(format!("{label} is not a regular file."));
    }
    Ok(())
}

fn parse_loopback_port(line: &str) -> Option<u16> {
    let prefix = "http://127.0.0.1:";
    let rest = line.split_once(prefix)?.1;
    let digits: String = rest.chars().take_while(|ch| ch.is_ascii_digit()).collect();
    if digits.is_empty() {
        return None;
    }
    digits.parse::<u16>().ok().filter(|port| *port > 0)
}

fn wait_for_port(
    rx: &mpsc::Receiver<String>,
    deadline: Instant,
) -> Result<u16, (Option<String>, Vec<String>)> {
    let mut lines = Vec::new();
    loop {
        let now = Instant::now();
        if now >= deadline {
            return Err((
                Some(
                    "timed out waiting for cir-configurator.exe to announce its local address"
                        .into(),
                ),
                lines,
            ));
        }
        match rx.recv_timeout(deadline - now) {
            Ok(line) => {
                if let Some(port) = parse_loopback_port(&line) {
                    return Ok(port);
                }
                if lines.len() < MAX_STDOUT_LINES {
                    lines.push(line);
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                return Err((
                    Some(
                        "timed out waiting for cir-configurator.exe to announce its local address"
                            .into(),
                    ),
                    lines,
                ));
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                return Err((None, lines));
            }
        }
    }
}

fn remaining_time(deadline: Instant, context: &str) -> Result<Duration, String> {
    let now = Instant::now();
    if now >= deadline {
        return Err(format!("timed out during CIR request ({context})"));
    }
    Ok(deadline - now)
}

fn is_http_2xx(status_line: &str) -> bool {
    let mut parts = status_line.split_whitespace();
    let version = parts.next().unwrap_or_default();
    let code = parts.next().unwrap_or_default();
    (version == "HTTP/1.0" || version == "HTTP/1.1")
        && code.len() == 3
        && code.starts_with('2')
        && code.bytes().all(|byte| byte.is_ascii_digit())
}

fn is_hex_64(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn parse_http_json_response(response: &[u8], method: &str, path: &str) -> Result<Value, String> {
    let text = String::from_utf8_lossy(response);
    let (headers, raw_body) = text
        .split_once("\r\n\r\n")
        .or_else(|| text.split_once("\n\n"))
        .ok_or_else(|| format!("CIR configurator returned malformed HTTP response for {path}"))?;
    let status_line = headers.lines().next().unwrap_or_default();
    if !is_http_2xx(status_line) {
        return Err(format!(
            "CIR configurator returned non-success status for {method} {path}: {status_line}"
        ));
    }
    let parsed: Value = serde_json::from_str(raw_body).map_err(|error| {
        format!("CIR configurator returned invalid JSON for {path} ({status_line}): {error}")
    })?;
    if parsed.get("ok").and_then(Value::as_bool) != Some(true) {
        let message = parsed
            .get("error")
            .and_then(Value::as_str)
            .unwrap_or("unknown error");
        return Err(format!(
            "CIR configurator rejected {method} {path} ({status_line}): {message}"
        ));
    }
    parsed
        .get("result")
        .cloned()
        .ok_or_else(|| format!("CIR configurator response for {path} missed 'result'"))
}

fn write_all_with_deadline(
    stream: &mut TcpStream,
    mut bytes: &[u8],
    deadline: Instant,
    context: &str,
) -> Result<(), String> {
    while !bytes.is_empty() {
        let timeout = remaining_time(deadline, context)?;
        stream
            .set_write_timeout(Some(timeout))
            .map_err(|error| format!("set CIR write timeout ({context}): {error}"))?;
        let written = stream
            .write(bytes)
            .map_err(|error| format!("send CIR request ({context}): {error}"))?;
        if written == 0 {
            return Err(format!("send CIR request ({context}): connection closed"));
        }
        bytes = &bytes[written..];
    }
    Ok(())
}

fn http_json(
    port: u16,
    method: &str,
    path: &str,
    body: Option<&Value>,
    deadline: Instant,
) -> Result<Value, String> {
    let payload = match body {
        Some(value) => serde_json::to_vec(value)
            .map_err(|error| format!("serialize CIR request {path}: {error}"))?,
        None => Vec::new(),
    };
    let addr = SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, port));
    let connect_timeout = remaining_time(deadline, &format!("connect {method} {path}"))?;
    let mut stream = TcpStream::connect_timeout(&addr, connect_timeout)
        .map_err(|error| format!("connect to CIR configurator on 127.0.0.1:{port}: {error}"))?;

    let request = if method == "POST" {
        format!(
            "POST {path} HTTP/1.0\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            payload.len()
        )
    } else {
        format!("GET {path} HTTP/1.0\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n")
    };
    write_all_with_deadline(
        &mut stream,
        request.as_bytes(),
        deadline,
        &format!("write headers {method} {path}"),
    )?;
    if !payload.is_empty() {
        write_all_with_deadline(
            &mut stream,
            &payload,
            deadline,
            &format!("write body {method} {path}"),
        )?;
    }
    let flush_timeout = remaining_time(deadline, &format!("flush {method} {path}"))?;
    stream
        .set_write_timeout(Some(flush_timeout))
        .map_err(|error| format!("set CIR flush timeout for {path}: {error}"))?;
    stream
        .flush()
        .map_err(|error| format!("send CIR request {method} {path}: {error}"))?;

    let mut response = Vec::new();
    let mut chunk = [0u8; 8192];
    loop {
        let read_timeout = remaining_time(deadline, &format!("read {method} {path}"))?;
        stream
            .set_read_timeout(Some(read_timeout))
            .map_err(|error| format!("set CIR read timeout for {path}: {error}"))?;
        let read = stream
            .read(&mut chunk)
            .map_err(|error| format!("read CIR response for {method} {path}: {error}"))?;
        if read == 0 {
            break;
        }
        if response.len().saturating_add(read) > MAX_HTTP_RESPONSE_BYTES {
            return Err(format!(
                "CIR configurator response for {method} {path} exceeded {MAX_HTTP_RESPONSE_BYTES} bytes"
            ));
        }
        response.extend_from_slice(&chunk[..read]);
    }
    parse_http_json_response(&response, method, path)
}

/// Builds the `POST /api/template` payload from CIR's `/api/recommended` result.
///
/// Intentional Chriz Easy BG overrides (only when CIR reports each option available):
/// - `scrolls = true`, `kangaxx = false`, `loss_mode = "none"`, zero loss/unrandomized percents.
/// - `flail_heads = true` when available (respects unavailable states such as missing Glaicus prep).
/// - `totsc_tome = true` for BG1/EET templates (`!bg2-*`) when available.
/// - `more_spell_shield = true` for BG2/EET templates (`!bg1-*`) when available.
/// - `cursed_disguise = true` when available and Modpack component 630 is not installed.
pub fn build_template_body(
    recommended: &Value,
    modpack_630_installed: bool,
) -> Result<(String, Value), String> {
    let template_id = recommended
        .get("id")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| "CIR /api/recommended did not return a template id".to_owned())?
        .to_owned();
    let items_pool = recommended
        .get("items")
        .and_then(Value::as_str)
        .unwrap_or("extended");
    let targets_pool = recommended
        .get("targets")
        .and_then(Value::as_str)
        .unwrap_or("extended");
    let mut options = recommended
        .get("options")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let unavailable = recommended.get("unavailable").and_then(Value::as_object);
    let option_available = |name: &str| {
        unavailable
            .map(|map| !map.contains_key(name))
            .unwrap_or(true)
    };
    options.insert("scrolls".to_owned(), Value::Bool(true));
    options.insert("kangaxx".to_owned(), Value::Bool(false));
    options.insert(
        "flail_heads".to_owned(),
        Value::Bool(option_available("flail_heads")),
    );
    if !option_available("totsc_tome") {
        options.insert("totsc_tome".to_owned(), Value::Bool(false));
    } else {
        options.insert(
            "totsc_tome".to_owned(),
            Value::Bool(!template_id.starts_with("bg2-")),
        );
    }
    if !option_available("more_spell_shield") {
        options.insert("more_spell_shield".to_owned(), Value::Bool(false));
    } else {
        options.insert(
            "more_spell_shield".to_owned(),
            Value::Bool(!template_id.starts_with("bg1-")),
        );
    }
    let want_cursed = !modpack_630_installed && option_available("cursed_disguise");
    options.insert("cursed_disguise".to_owned(), Value::Bool(want_cursed));
    options.insert("loss_mode".to_owned(), Value::String("none".to_owned()));
    options.insert("loss_percent".to_owned(), json!(0));
    options.insert("unrandomized_percent".to_owned(), json!(0));

    let body = json!({
        "id": template_id,
        "items": items_pool,
        "targets": targets_pool,
        "preserve_id": DEFAULT_PROFILE_ID,
        "preserve_name": DEFAULT_PROFILE_NAME,
        "options": options,
    });
    Ok((template_id, body))
}

fn validate_cir_install_paths(
    game_root: &Path,
) -> Result<(std::path::PathBuf, std::path::PathBuf), String> {
    require_regular_dir(game_root, "game root")?;
    let override_dir = game_root.join("override");
    require_regular_dir(&override_dir, "override")?;
    let marker = override_dir.join("flrandomiser3.mrk");
    if !marker.exists() {
        return Err(
            "Chriz Item Randomiser is installed, but override/flrandomiser3.mrk is missing."
                .to_owned(),
        );
    }
    require_regular_file(&marker, "override/flrandomiser3.mrk")?;

    let cir_dir = game_root.join("cir");
    if !cir_dir.exists() {
        return Err(
            "Chriz Item Randomiser is installed, but cir/cir-configurator.exe is missing."
                .to_owned(),
        );
    }
    require_regular_dir(&cir_dir, "cir")?;
    let exe = cir_dir.join("cir-configurator.exe");
    if !exe.exists() {
        return Err(
            "Chriz Item Randomiser is installed, but cir/cir-configurator.exe is missing."
                .to_owned(),
        );
    }
    require_regular_file(&exe, "cir/cir-configurator.exe")?;

    // Validate pre-existing output paths BEFORE spawning so a junction/symlink cannot redirect writes.
    let campaigns_dir = game_root.join("randomiser-campaigns");
    match fs::symlink_metadata(&campaigns_dir) {
        Ok(metadata) => {
            if !metadata.is_dir() || crate::reparse::metadata_is_link(&campaigns_dir, &metadata) {
                return Err("randomiser-campaigns is not a direct regular directory.".to_owned());
            }
            let next_lua = campaigns_dir.join("next.lua");
            match fs::symlink_metadata(&next_lua) {
                Ok(next_meta) => {
                    if !next_meta.is_file()
                        || crate::reparse::metadata_is_link(&next_lua, &next_meta)
                    {
                        return Err(
                            "randomiser-campaigns/next.lua is not a regular file.".to_owned()
                        );
                    }
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(format!("inspect randomiser-campaigns/next.lua: {error}"));
                }
            }
            for receipt_name in [
                "cebg-official-default.json",
                "cebg-official-default.json.tmp",
            ] {
                let receipt_path = campaigns_dir.join(receipt_name);
                match fs::symlink_metadata(&receipt_path) {
                    Ok(meta) => {
                        if !meta.is_file() || crate::reparse::metadata_is_link(&receipt_path, &meta)
                        {
                            return Err(format!(
                                "randomiser-campaigns/{receipt_name} is not a regular file."
                            ));
                        }
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                    Err(error) => {
                        return Err(format!(
                            "inspect randomiser-campaigns/{receipt_name}: {error}"
                        ));
                    }
                }
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("inspect randomiser-campaigns: {error}")),
    }
    Ok((cir_dir, exe))
}

fn write_official_default_receipt(
    game_root: &Path,
    template_id: &str,
    template_body: &Value,
    profile: &Value,
    revision: &str,
) -> Result<(), String> {
    let campaigns_dir = game_root.join("randomiser-campaigns");
    require_regular_dir(&campaigns_dir, "randomiser-campaigns")?;

    let receipt_path = campaigns_dir.join("cebg-official-default.json");
    match fs::symlink_metadata(&receipt_path) {
        Ok(meta) => {
            if !meta.is_file() || crate::reparse::metadata_is_link(&receipt_path, &meta) {
                return Err(
                    "randomiser-campaigns/cebg-official-default.json is not a regular file."
                        .to_owned(),
                );
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(format!(
                "inspect randomiser-campaigns/cebg-official-default.json: {error}"
            ));
        }
    }

    let tmp_path = campaigns_dir.join("cebg-official-default.json.tmp");
    match fs::symlink_metadata(&tmp_path) {
        Ok(meta) => {
            if !meta.is_file() || crate::reparse::metadata_is_link(&tmp_path, &meta) {
                return Err(
                    "randomiser-campaigns/cebg-official-default.json.tmp is not a regular file."
                        .to_owned(),
                );
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(format!(
                "inspect randomiser-campaigns/cebg-official-default.json.tmp: {error}"
            ));
        }
    }

    let resolved_template = profile
        .get("original_template_id")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .unwrap_or(template_id);
    let original_choices = profile.get("original_choices").cloned().unwrap_or_else(|| {
        json!({
            "items": template_body.get("items").cloned().unwrap_or(Value::Null),
            "targets": template_body.get("targets").cloned().unwrap_or(Value::Null),
        })
    });
    let original_options = profile
        .get("original_options")
        .cloned()
        .or_else(|| profile.get("options").cloned())
        .unwrap_or_else(|| {
            template_body
                .get("options")
                .cloned()
                .unwrap_or_else(|| json!({}))
        });

    let mut receipt = json!({
        "template_id": resolved_template,
        "original_choices": original_choices,
        "original_options": original_options,
        "revision": revision,
    });
    if let Some(fit_sha) = profile
        .get("original_fit_sha256")
        .and_then(Value::as_str)
        .filter(|value| is_hex_64(value))
    {
        receipt["original_fit_sha256"] = Value::String(fit_sha.to_owned());
    }

    let bytes = serde_json::to_vec_pretty(&receipt)
        .map_err(|error| format!("serialize cebg-official-default.json: {error}"))?;
    {
        let mut file = fs::File::create(&tmp_path)
            .map_err(|error| format!("create cebg-official-default.json.tmp: {error}"))?;
        file.write_all(&bytes)
            .map_err(|error| format!("write cebg-official-default.json.tmp: {error}"))?;
        file.write_all(b"\n")
            .map_err(|error| format!("write trailing newline to receipt temp file: {error}"))?;
        file.sync_all()
            .map_err(|error| format!("sync cebg-official-default.json.tmp: {error}"))?;
    }
    fs::rename(&tmp_path, &receipt_path).map_err(|error| {
        let _ = fs::remove_file(&tmp_path);
        format!("commit cebg-official-default.json: {error}")
    })?;
    Ok(())
}

fn verify_next_lua_revision(game_root: &Path, expected_revision: &str) -> Result<(), String> {
    let campaigns_dir = game_root.join("randomiser-campaigns");
    require_regular_dir(&campaigns_dir, "randomiser-campaigns")?;
    let next_lua = campaigns_dir.join("next.lua");
    if !next_lua.exists() {
        return Err(
            "CIR default apply reported success, but randomiser-campaigns/next.lua is missing."
                .to_owned(),
        );
    }
    require_regular_file(&next_lua, "randomiser-campaigns/next.lua")?;
    let content = fs::read_to_string(&next_lua)
        .map_err(|error| format!("read randomiser-campaigns/next.lua: {error}"))?;
    // CIR writes a single returned string or a table of campaign starts. Its
    // exporter can quote every byte as a three-digit decimal Lua escape. Match
    // the complete value in either representation without executing next.lua.
    use std::fmt::Write as _;
    let mut escaped = String::with_capacity(expected_revision.len() * 4);
    for byte in expected_revision.bytes() {
        write!(escaped, "\\{byte:03}").expect("writing to a String cannot fail");
    }
    let found = content.lines().any(|line| {
        let code = line.split_once("--").map_or(line, |(code, _)| code);
        code.split('=').any(|part| {
            let part = part.trim_start();
            let value = part.strip_prefix("return ").unwrap_or(part).trim_start();
            ['"', '\''].into_iter().any(|quote| {
                value
                    .strip_prefix(quote)
                    .and_then(|rest| rest.split_once(quote))
                    .is_some_and(|(literal, _)| literal == expected_revision || literal == escaped)
            })
        })
    });
    if !found {
        return Err(format!(
            "randomiser-campaigns/next.lua does not contain the applied revision {expected_revision}."
        ));
    }
    Ok(())
}

fn read_bounded_line<R: BufRead>(reader: &mut R, limit: usize) -> std::io::Result<Option<String>> {
    let mut buf = Vec::new();
    let mut limited = reader.take(limit as u64 + 1);
    let read = limited.read_until(b'\n', &mut buf)?;
    if read == 0 {
        return Ok(None);
    }
    if buf.len() > limit {
        buf.truncate(limit);
    }
    while matches!(buf.last(), Some(b'\n' | b'\r')) {
        buf.pop();
    }
    Ok(Some(String::from_utf8_lossy(&buf).into_owned()))
}

/// Applies the recommended default CIR configuration when CIR component 0 is recorded in
/// `bg2_entries`.
///
/// Requires positive WeiDU installation evidence (`component == 0`), rejects redirected
/// directories/files across the game root chain, enforces end-to-end startup and HTTP
/// deadlines with bounded reads, and verifies the resulting `randomiser-campaigns/next.lua`
/// file and 64-hex revision.
pub fn apply_default_for_finished_game(
    game_root: &Path,
    bg2_entries: &[LogEntry],
    local_app_data_override: Option<&Path>,
) -> Result<Option<CirDefaultApplied>, String> {
    if !bg2_entries.iter().any(is_cir_core_entry) {
        return Ok(None);
    }

    let (cir_dir, exe) = validate_cir_install_paths(game_root)?;
    let modpack_630_installed = bg2_entries.iter().any(is_modpack_630_entry);

    let mut command = Command::new(&exe);
    command
        .current_dir(&cir_dir)
        .env("CIR_NO_BROWSER", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(dir) = local_app_data_override {
        command.env("LOCALAPPDATA", dir);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(CREATE_NO_WINDOW);
    }

    let child = command
        .spawn()
        .map_err(|error| format!("start cir/cir-configurator.exe: {error}"))?;
    let mut guard = ChildGuard::new(child);

    let stdout = guard
        .take_stdout()
        .ok_or_else(|| "cir/cir-configurator.exe stdout pipe unavailable".to_owned())?;
    let stderr = guard.take_stderr();
    let (stderr_tx, stderr_rx) = mpsc::channel::<String>();
    thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(stream) = stderr {
            let _ = stream.take(MAX_STDERR_BYTES).read_to_end(&mut buf);
        }
        let _ = stderr_tx.send(String::from_utf8_lossy(&buf).into_owned());
    });
    let (tx, rx) = mpsc::channel::<String>();
    thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        while let Ok(Some(line)) = read_bounded_line(&mut reader, MAX_STDOUT_LINE_BYTES) {
            if tx.send(line).is_err() {
                break;
            }
        }
    });

    let port = match wait_for_port(&rx, Instant::now() + READY_TIMEOUT) {
        Ok(port) => port,
        Err((timeout_msg, stdout_lines)) => {
            drop(guard);
            let stderr_text = stderr_rx
                .recv_timeout(STDERR_JOIN_TIMEOUT)
                .unwrap_or_default();
            let reason = timeout_msg.unwrap_or_else(|| {
                "cir-configurator.exe exited before announcing its local address".to_owned()
            });
            let detail = stdout_lines.join(" | ");
            let err_tail = stderr_text.trim();
            return Err(format!(
                "Could not apply default Chriz Item Randomiser settings: {reason}. stdout=[{detail}] stderr=[{err_tail}]"
            ));
        }
    };

    let http_deadline = Instant::now() + HTTP_TIMEOUT;
    let recommended = http_json(port, "GET", "/api/recommended", None, http_deadline)?;
    let (template_id, template_body) = build_template_body(&recommended, modpack_630_installed)?;
    let state = http_json(
        port,
        "POST",
        "/api/template",
        Some(&template_body),
        http_deadline,
    )?;
    let profile = state
        .get("profile")
        .cloned()
        .ok_or_else(|| "CIR /api/template response missed 'profile'".to_owned())?;
    let plan = state
        .get("plan")
        .cloned()
        .ok_or_else(|| "CIR /api/template response missed 'plan'".to_owned())?;
    let apply_body = json!({ "profile": profile, "plan": plan });
    let applied = http_json(port, "POST", "/api/apply", Some(&apply_body), http_deadline)?;
    let revision = applied
        .get("revision")
        .and_then(Value::as_str)
        .filter(|value| is_hex_64(value))
        .ok_or_else(|| {
            "CIR /api/apply did not return a valid 64-character hex revision.".to_owned()
        })?
        .to_owned();

    drop(guard);
    let _ = stderr_rx.recv_timeout(STDERR_JOIN_TIMEOUT);

    verify_next_lua_revision(game_root, &revision)?;
    write_official_default_receipt(game_root, &template_id, &template_body, &profile, &revision)?;
    Ok(Some(CirDefaultApplied {
        template_id,
        revision,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::weidu::log::parse_active_entries;
    use std::path::PathBuf;

    #[test]
    fn parses_loopback_port_from_player_announcement() {
        assert_eq!(
            parse_loopback_port("Open http://127.0.0.1:54321 in your browser to use the editor."),
            Some(54321)
        );
        assert_eq!(
            parse_loopback_port("The editor is open in your browser: http://127.0.0.1:8080"),
            Some(8080)
        );
        assert_eq!(parse_loopback_port("http://127.0.0.1:0"), None);
        assert_eq!(parse_loopback_port("no url here"), None);
    }

    #[test]
    fn skips_when_cir_is_not_installed_even_with_leftover_marker() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("override")).unwrap();
        fs::write(dir.path().join("override/flrandomiser3.mrk"), b"").unwrap();
        let entries = parse_active_entries("~BUFFBOT/BUFFBOT.TP2~ #0 #0 // BuffBot\n").unwrap();
        assert_eq!(
            apply_default_for_finished_game(dir.path(), &entries, None).unwrap(),
            None
        );
    }

    #[test]
    fn errors_when_cir_component_zero_lacks_marker_or_exe() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("override")).unwrap();
        let entries = parse_active_entries("~CIR/CIR.TP2~ #0 #0 // CIR\n").unwrap();
        let err = apply_default_for_finished_game(dir.path(), &entries, None).unwrap_err();
        assert!(
            err.contains("override/flrandomiser3.mrk is missing"),
            "{err}"
        );

        fs::write(dir.path().join("override/flrandomiser3.mrk"), b"").unwrap();
        let err = apply_default_for_finished_game(dir.path(), &entries, None).unwrap_err();
        assert!(err.contains("cir/cir-configurator.exe is missing"), "{err}");
    }

    #[test]
    fn detects_root_level_and_nested_modpack_630_entries() {
        for log in [
            "~SETUP-CHRIZ-BG-MODPACK.TP2~ #0 #630 // Hide Unidentified Item Appearance\n",
            "~CHRIZ-BG-MODPACK.TP2~ #0 #630 // Hide Unidentified Item Appearance\n",
            "~CHRIZ-BG-MODPACK/SETUP-CHRIZ-BG-MODPACK.TP2~ #0 #630 // Hide Unidentified Item Appearance\n",
            "~CHRIZ-BG-MODPACK/CHRIZ-BG-MODPACK.TP2~ #0 #630 // Hide Unidentified Item Appearance\n",
        ] {
            let entries = parse_active_entries(log).unwrap();
            assert!(entries.iter().any(is_modpack_630_entry), "{log}");
        }
        let other =
            parse_active_entries("~SETUP-CHRIZ-BG-MODPACK.TP2~ #0 #611 // Other\n").unwrap();
        assert!(!other.iter().any(is_modpack_630_entry));
    }

    #[test]
    fn build_template_body_respects_modpack_630_and_unavailable_options() {
        let recommended = json!({
            "id": "eet-original",
            "items": "extended",
            "targets": "extended",
            "options": {},
            "unavailable": {
                "flail_heads": "Glaicus dialogue unavailable",
                "totsc_tome": "not present"
            }
        });
        let (template_id, with_630) = build_template_body(&recommended, true).unwrap();
        assert_eq!(template_id, "eet-original");
        assert_eq!(with_630["options"]["flail_heads"], Value::Bool(false));
        assert_eq!(with_630["options"]["totsc_tome"], Value::Bool(false));
        assert_eq!(with_630["options"]["more_spell_shield"], Value::Bool(true));
        assert_eq!(with_630["options"]["cursed_disguise"], Value::Bool(false));

        let available_recommended = json!({
            "id": "eet-original",
            "items": "extended",
            "targets": "extended",
            "options": {}
        });
        let (_, without_630) = build_template_body(&available_recommended, false).unwrap();
        assert_eq!(without_630["options"]["flail_heads"], Value::Bool(true));
        assert_eq!(without_630["options"]["totsc_tome"], Value::Bool(true));
        assert_eq!(without_630["options"]["cursed_disguise"], Value::Bool(true));
    }

    #[test]
    fn http_json_response_requires_2xx_ok_and_64_hex_revision() {
        let bad_status = b"HTTP/1.0 500 Internal Server Error\r\n\r\n{\"ok\":true,\"result\":{}}";
        let err = parse_http_json_response(bad_status, "POST", "/api/apply").unwrap_err();
        assert!(err.contains("non-success status"), "{err}");

        let ok_status = b"HTTP/1.1 200 OK\r\n\r\n{\"ok\":true,\"result\":{\"revision\":\"abc\"}}";
        let parsed = parse_http_json_response(ok_status, "POST", "/api/apply").unwrap();
        assert!(!is_hex_64(parsed["revision"].as_str().unwrap()));
        assert!(is_hex_64(&"a".repeat(64)));
        assert!(!is_hex_64(&"z".repeat(64)));
    }

    #[cfg(windows)]
    #[test]
    fn rejects_junction_at_cir_directory() {
        let outer = tempfile::tempdir().unwrap();
        let game = outer.path().join("game");
        let real_cir = outer.path().join("real-cir");
        fs::create_dir_all(game.join("override")).unwrap();
        fs::write(game.join("override/flrandomiser3.mrk"), b"").unwrap();
        fs::create_dir_all(&real_cir).unwrap();
        fs::write(real_cir.join("cir-configurator.exe"), b"fake").unwrap();

        let status = Command::new("cmd")
            .args([
                "/c",
                "mklink",
                "/J",
                &game.join("cir").to_string_lossy(),
                &real_cir.to_string_lossy(),
            ])
            .output()
            .unwrap();
        assert!(status.status.success(), "{status:?}");

        let err = validate_cir_install_paths(&game).unwrap_err();
        assert!(
            err.contains("cir is not a direct regular directory"),
            "{err}"
        );
    }

    #[cfg(windows)]
    #[test]
    fn rejects_junction_at_randomiser_campaigns_before_spawning() {
        let outer = tempfile::tempdir().unwrap();
        let game = outer.path().join("game");
        let external_out = outer.path().join("external-out");
        fs::create_dir_all(game.join("override")).unwrap();
        fs::write(game.join("override/flrandomiser3.mrk"), b"").unwrap();
        fs::create_dir_all(game.join("cir")).unwrap();
        fs::write(game.join("cir/cir-configurator.exe"), b"fake").unwrap();
        fs::create_dir_all(&external_out).unwrap();

        let status = Command::new("cmd")
            .args([
                "/c",
                "mklink",
                "/J",
                &game.join("randomiser-campaigns").to_string_lossy(),
                &external_out.to_string_lossy(),
            ])
            .output()
            .unwrap();
        assert!(status.status.success(), "{status:?}");

        let err = validate_cir_install_paths(&game).unwrap_err();
        assert!(
            err.contains("randomiser-campaigns is not a direct regular directory"),
            "{err}"
        );
    }

    #[test]
    fn verify_next_lua_revision_rejects_stale_output_and_accepts_matching_revision() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("randomiser-campaigns")).unwrap();
        let rev = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        fs::write(
            dir.path().join("randomiser-campaigns/next.lua"),
            format!("return {{ BG1 = \"{}\" }}\n", "f".repeat(64)),
        )
        .unwrap();
        let err = verify_next_lua_revision(dir.path(), rev).unwrap_err();
        assert!(
            err.contains("does not contain the applied revision"),
            "{err}"
        );

        fs::write(
            dir.path().join("randomiser-campaigns/next.lua"),
            format!("return {{ BG1 = \"{rev}\" }}\n"),
        )
        .unwrap();
        verify_next_lua_revision(dir.path(), rev).unwrap();
    }

    #[test]
    fn verifies_decimal_escaped_cir_campaign_and_single_start_revisions() {
        let dir = tempfile::tempdir().unwrap();
        let campaigns = dir.path().join("randomiser-campaigns");
        fs::create_dir(&campaigns).unwrap();
        let next = campaigns.join("next.lua");
        let revision = "0aF9".repeat(16);
        let encoded = r"\048\097\070\057".repeat(16);
        let other = r"\102".repeat(64);
        for pointer in [
            format!(r#"return "{encoded}""#),
            format!("return '{revision}'"),
            format!(
                r#"return {{
  ["\115\116\097\114\116\115"] = {{
    ["\066\071\049"] = "{encoded}",
    ["\083\079\065"] = "{other}",
  }},
}}"#
            ),
        ] {
            fs::write(&next, pointer).unwrap();
            verify_next_lua_revision(dir.path(), &revision).unwrap();
        }
    }

    #[test]
    fn rejects_stale_or_partial_cir_revisions_in_both_encodings() {
        let dir = tempfile::tempdir().unwrap();
        let campaigns = dir.path().join("randomiser-campaigns");
        fs::create_dir(&campaigns).unwrap();
        let next = campaigns.join("next.lua");
        let revision = "a".repeat(64);
        for literal in [
            r"\098".repeat(64),
            r"\097".repeat(65),
            format!("{revision}b"),
            format!(r"{}\09", r"\097".repeat(63)),
        ] {
            fs::write(
                &next,
                format!("return {{ BG1 = \"{literal}\" }} -- \"{revision}\""),
            )
            .unwrap();
            assert!(verify_next_lua_revision(dir.path(), &revision).is_err());
        }
    }

    #[test]
    fn writes_official_default_receipt_matching_cbrrun_schema() {
        let dir = tempfile::tempdir().unwrap();
        let campaigns = dir.path().join("randomiser-campaigns");
        fs::create_dir_all(&campaigns).unwrap();
        let rev = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let fit = "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";
        let template_body = json!({
            "id": "eet-original",
            "items": "extended",
            "targets": "extended",
            "options": { "scrolls": true, "kangaxx": false }
        });
        let profile = json!({
            "options": { "scrolls": true, "kangaxx": false, "loss_mode": "none" },
            "original_fit_sha256": fit
        });
        write_official_default_receipt(dir.path(), "eet-original", &template_body, &profile, rev)
            .unwrap();
        assert!(!campaigns.join("cebg-official-default.json.tmp").exists());
        let saved: Value = serde_json::from_slice(
            &fs::read(campaigns.join("cebg-official-default.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(saved["template_id"], json!("eet-original"));
        assert_eq!(
            saved["original_choices"],
            json!({ "items": "extended", "targets": "extended" })
        );
        assert_eq!(
            saved["original_options"],
            json!({ "scrolls": true, "kangaxx": false, "loss_mode": "none" })
        );
        assert_eq!(saved["revision"], json!(rev));
        assert_eq!(saved["original_fit_sha256"], json!(fit));

        // Without original_fit_sha256, field is omitted cleanly.
        write_official_default_receipt(dir.path(), "eet-original", &template_body, &json!({}), rev)
            .unwrap();
        let saved_no_fit: Value = serde_json::from_slice(
            &fs::read(campaigns.join("cebg-official-default.json")).unwrap(),
        )
        .unwrap();
        assert!(saved_no_fit.get("original_fit_sha256").is_none());
        assert_eq!(saved_no_fit["original_options"], template_body["options"]);
    }

    #[cfg(windows)]
    #[test]
    fn rejects_reparse_point_at_official_default_receipt_and_temp_file() {
        let outer = tempfile::tempdir().unwrap();
        let game = outer.path().join("game");
        let campaigns = game.join("randomiser-campaigns");
        let target_dir = outer.path().join("target-dir");
        fs::create_dir_all(game.join("override")).unwrap();
        fs::write(game.join("override/flrandomiser3.mrk"), b"").unwrap();
        fs::create_dir_all(game.join("cir")).unwrap();
        fs::write(game.join("cir/cir-configurator.exe"), b"fake").unwrap();
        fs::create_dir_all(&campaigns).unwrap();
        fs::create_dir_all(&target_dir).unwrap();

        for name in [
            "cebg-official-default.json",
            "cebg-official-default.json.tmp",
        ] {
            let link = campaigns.join(name);
            let status = Command::new("cmd")
                .args([
                    "/c",
                    "mklink",
                    "/J",
                    &link.to_string_lossy(),
                    &target_dir.to_string_lossy(),
                ])
                .output()
                .unwrap();
            assert!(status.status.success(), "{status:?}");
            let err = validate_cir_install_paths(&game).unwrap_err();
            assert!(
                err.contains(name) && err.contains("not a regular file"),
                "{err}"
            );
            fs::remove_dir(&link).unwrap();
        }
    }

    #[test]
    #[ignore = "Requires CEBG_CIR_LAB_GAME and CEBG_CIR_LAB_LOCALAPPDATA pointing at a disposable CIR-installed EET game"]
    fn live_apply_default_cir_from_env() {
        let game = PathBuf::from(std::env::var_os("CEBG_CIR_LAB_GAME").unwrap());
        let local_app_data = PathBuf::from(std::env::var_os("CEBG_CIR_LAB_LOCALAPPDATA").unwrap());
        let log_text = fs::read_to_string(game.join("WeiDU.log")).unwrap();
        let entries = parse_active_entries(&log_text).unwrap();
        let applied = apply_default_for_finished_game(&game, &entries, Some(&local_app_data))
            .expect("default CIR apply must succeed")
            .expect("CIR must be detected");
        assert!(applied.template_id.ends_with("-original"), "{applied:?}");
        assert_eq!(applied.revision.len(), 64, "{applied:?}");
        println!(
            "CIR_DEFAULT_APPLIED template_id={} revision={}",
            applied.template_id, applied.revision
        );
    }
}

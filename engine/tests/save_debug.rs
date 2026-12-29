use std::collections::BTreeSet;
use std::fs::{self, FileTimes};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use bg_engine::games::GameRole;
use bg_engine::ingame_debug;
use bg_engine::save_debug::{
    export_save_debug_with, list_saves_with, parse_gam_area, SaveDebugError, SaveDebugRequest,
    SaveMode, SaveSelection,
};
use bg_engine::stage::{reserve_save_identity, DocumentsLocator, ManagedLayout};
use tempfile::TempDir;
use zip::ZipArchive;

struct TestDocs(PathBuf);

impl DocumentsLocator for TestDocs {
    fn documents_dir(&self) -> io::Result<PathBuf> {
        Ok(self.0.clone())
    }
}

fn write_bytes(path: &Path, bytes: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, bytes).unwrap();
}

fn make_gam(area: Option<&str>) -> Vec<u8> {
    let party_offset = 0xB4usize;
    let mut data = vec![0_u8; party_offset + 0x160];
    data[0..8].copy_from_slice(b"GAMEV2.0");
    data[0x20..0x24].copy_from_slice(&(party_offset as u32).to_le_bytes());
    data[0x24..0x28].copy_from_slice(&1_u32.to_le_bytes());
    if let Some(area) = area {
        let bytes = area.as_bytes();
        let copy_len = bytes.len().min(8);
        data[party_offset + 0x18..party_offset + 0x18 + copy_len]
            .copy_from_slice(&bytes[..copy_len]);
    }
    data
}

fn set_mtime(path: &Path, secs_since_epoch: u64) {
    let time = UNIX_EPOCH + Duration::from_secs(secs_since_epoch);
    let file = fs::OpenOptions::new().write(true).open(path).unwrap();
    file.set_times(FileTimes::new().set_modified(time)).unwrap();
}

fn setup_managed_install(root: &Path, engine_name: &str) -> PathBuf {
    let managed = root.join("managed");
    write_bytes(
        &managed.join("game/engine.lua"),
        format!("engine_name = \"{engine_name}\"\n").as_bytes(),
    );
    write_bytes(&managed.join("game/override/M___EEex.lua"), b"-- eeex\n");
    write_bytes(
        &managed.join("game/WeiDU.log"),
        b"// WeiDU log\n~EEEX/EEEX.TP2~ #0 #1\n",
    );
    write_bytes(
        &managed.join(".chriz/install-receipt.json"),
        br#"{"outcome":"Succeeded","user_path":"C:\\Users\\Alice\\Secret"}"#,
    );
    write_bytes(
        &managed.join(".chriz/recipe/envelope.json"),
        br#"{"recipe_version":"0.1.9"}"#,
    );
    managed
}

fn zip_entries(zip_path: &Path) -> BTreeSet<String> {
    let file = fs::File::open(zip_path).unwrap();
    let mut archive = ZipArchive::new(file).unwrap();
    (0..archive.len())
        .map(|i| archive.by_index(i).unwrap().name().to_owned())
        .collect()
}

fn zip_entry_text(zip_path: &Path, name: &str) -> String {
    let file = fs::File::open(zip_path).unwrap();
    let mut archive = ZipArchive::new(file).unwrap();
    let mut entry = archive.by_name(name).unwrap();
    let mut text = String::new();
    entry.read_to_string(&mut text).unwrap();
    text
}

#[test]
fn parses_gam_v2_area_and_handles_truncated_bytes() {
    assert_eq!(
        parse_gam_area(&make_gam(Some("ar0700"))),
        Some("AR0700".to_owned())
    );
    assert_eq!(parse_gam_area(&make_gam(None)), None);
    assert_eq!(parse_gam_area(b"GAMEV2.0short"), None);
    assert_eq!(parse_gam_area(b"NOTGAME"), None);
}

#[test]
fn quicksave_rotation_and_cross_mode_sorting_uses_baldur_gam_mtime() {
    let temp = TempDir::new().unwrap();
    let docs = temp.path().join("Documents");
    let engine_name = "Chriz EET - abc123def456";
    let managed = setup_managed_install(temp.path(), engine_name);
    let profile = docs.join(engine_name);

    // Older unsuffixed Quick-Save (t = 1000)
    let qs1 = profile.join("save/000000001-Quick-Save/BALDUR.gam");
    write_bytes(&qs1, &make_gam(Some("AR0602")));
    set_mtime(&qs1, 1_700_001_000);

    // Higher numbered manual save, older than Quick-Save-3 (t = 1500)
    let manual = profile.join("save/000000012-Before-Boss/BALDUR.gam");
    write_bytes(&manual, &make_gam(Some("AR1515")));
    set_mtime(&manual, 1_700_001_500);

    // Newer rotated Quick-Save-3 (t = 2000)
    let qs3 = profile.join("save/000000001-Quick-Save-3/BALDUR.gam");
    write_bytes(&qs3, &make_gam(Some("AR0700")));
    set_mtime(&qs3, 1_700_002_000);

    // Newest save overall is in mpsave (t = 3000)
    let mp = profile.join("mpsave/000000050-Coop-Run/BALDUR.gam");
    write_bytes(&mp, &make_gam(Some("AR2800")));
    set_mtime(&mp, 1_700_003_000);

    let saves = list_saves_with(&managed, &TestDocs(docs)).unwrap();
    let ordered: Vec<_> = saves
        .iter()
        .map(|s| (s.mode, s.folder_name.as_str(), s.area.as_deref()))
        .collect();
    assert_eq!(
        ordered,
        vec![
            (SaveMode::Multiplayer, "000000050-Coop-Run", Some("AR2800")),
            (
                SaveMode::SinglePlayer,
                "000000001-Quick-Save-3",
                Some("AR0700")
            ),
            (
                SaveMode::SinglePlayer,
                "000000012-Before-Boss",
                Some("AR1515")
            ),
            (
                SaveMode::SinglePlayer,
                "000000001-Quick-Save",
                Some("AR0602")
            ),
        ]
    );
}

#[test]
fn export_bundles_latest_save_redacts_secrets_and_omits_big_dumps() {
    let temp = TempDir::new().unwrap();
    let docs = temp.path().join("Documents");
    let engine_name = "Chriz IWD - deadbeef1234";
    let managed = setup_managed_install(temp.path(), engine_name);
    let profile = docs.join(engine_name);

    // Save named after user "Alice" to verify folder name redaction too.
    let save_dir = profile.join("save/000000007-Alice-Chapter2");
    write_bytes(&save_dir.join("BALDUR.gam"), &make_gam(Some("AR4001")));
    write_bytes(&save_dir.join("BALDUR.SAV"), b"SAV V1.0payload");
    write_bytes(&save_dir.join("BALDUR.gam.cloud.meta"), b"cloud");
    set_mtime(&save_dir.join("BALDUR.gam"), 1_700_005_000);

    // Session logs, Baldur.lua, crash reports (small + big), live-state, and large step log (must omit).
    write_bytes(
        &managed.join("game/InfinityLoader.log"),
        b"Loaded C:\\Users\\Alice\\game on WORKSTATION99\npassword=supersecret\n",
    );
    write_bytes(
        &managed.join("game/InfinityLoader-previous.log"),
        b"Prev log line\n",
    );
    write_bytes(
        &profile.join("Baldur.lua"),
        b"SetPrivateProfileString('Program Options','Volume','80')\n",
    );
    write_bytes(
        &managed.join("game/InfinityLoader_Crash/InfinityLoader_Crash_1.log"),
        b"old crash\n",
    );
    write_bytes(
        &managed.join("game/InfinityLoader_Crash/InfinityLoader_Crash_2.log"),
        b"latest crash on WORKSTATION99\n",
    );
    write_bytes(
        &managed.join("game/InfinityLoader_Crash/InfinityLoader_Crash_2_small.dmp"),
        b"MDMP_SMALL",
    );
    write_bytes(
        &managed.join("game/InfinityLoader_Crash/InfinityLoader_Crash_2_big.dmp"),
        b"MDMP_BIG_OMIT",
    );
    write_bytes(
        &managed.join(".chriz/debug-export/live-state.json"),
        br#"{"area":"AR4001","user":"C:\\Users\\Alice"}"#,
    );
    write_bytes(
        &managed.join(".chriz/recipe/payload.zip"),
        b"HUGE_PAYLOAD_OMIT",
    );

    let output = temp.path().join("exports/debug.zip");
    fs::create_dir_all(output.parent().unwrap()).unwrap();
    let bundle = export_save_debug_with(
        &SaveDebugRequest {
            managed_root: managed.clone(),
            output_path: output.clone(),
            selection: SaveSelection::Latest,
            trigger_source: "test".to_owned(),
            live_state_path: Some(managed.join(".chriz/debug-export/live-state.json")),
            redact_roots: vec![PathBuf::from(r"C:\Users\Alice")],
            redact_user_names: vec!["Alice".to_owned()],
            redact_computer_names: vec!["WORKSTATION99".to_owned()],
        },
        &TestDocs(docs),
    )
    .unwrap();

    let names = zip_entries(&bundle.path);
    assert!(names.contains("START-HERE.txt"));
    assert!(names.contains("save/save/000000007-redacted-user-Chapter2/BALDUR.gam"));
    assert!(names.contains("save/save/000000007-redacted-user-Chapter2/BALDUR.SAV"));
    assert!(!names.iter().any(|n| n.contains(".cloud")));
    assert!(names.contains("logs/WeiDU.log"));
    assert!(names.contains("logs/InfinityLoader.log"));
    assert!(names.contains("logs/InfinityLoader-previous.log"));
    assert!(names.contains("logs/crash/InfinityLoader_Crash_2.log"));
    assert!(names.contains("logs/crash/InfinityLoader_Crash_2_small.dmp"));
    assert!(!names.iter().any(|n| n.contains("_big.dmp")));
    assert!(!names.iter().any(|n| n.contains("InfinityLoader_Crash_1")));
    assert!(!names.contains("recipe/payload.zip"));
    assert!(names.contains("profile/Baldur.lua"));
    assert!(names.contains("live/live-state.json"));

    let ilog = zip_entry_text(&bundle.path, "logs/InfinityLoader.log");
    assert!(!ilog.contains("Alice"));
    assert!(!ilog.contains("WORKSTATION99"));
    assert!(!ilog.contains("supersecret"));
    assert!(ilog.contains("<redacted-home>"));
    assert!(ilog.contains("<redacted-computer>"));
    assert!(ilog.contains("<redacted-sensitive-line>"));

    let live = zip_entry_text(&bundle.path, "live/live-state.json");
    assert!(!live.contains("Alice"));
    assert!(live.contains("<redacted-home>"));
}

#[test]
fn export_specific_save_validates_creation_time_and_handles_missing_saves_gracefully() {
    let temp = TempDir::new().unwrap();
    let docs = temp.path().join("Documents");
    let engine_name = "Chriz Empty - 112233445566";
    let managed = setup_managed_install(temp.path(), engine_name);
    let output = temp.path().join("empty-debug.zip");

    let bundle = export_save_debug_with(
        &SaveDebugRequest {
            managed_root: managed.clone(),
            output_path: output,
            selection: SaveSelection::Latest,
            trigger_source: "launcher".to_owned(),
            live_state_path: None,
            redact_roots: Vec::new(),
            redact_user_names: Vec::new(),
            redact_computer_names: Vec::new(),
        },
        &TestDocs(docs.clone()),
    )
    .unwrap();
    assert!(bundle.included_save.is_none());
    assert!(zip_entry_text(&bundle.path, "START-HERE.txt").contains("No saved games exist yet"));

    let save_dir = docs.join(engine_name).join("save/000000003-MySave");
    write_bytes(&save_dir.join("BALDUR.gam"), &make_gam(Some("AR1000")));
    let created_secs = fs::metadata(save_dir.join("BALDUR.gam"))
        .unwrap()
        .created()
        .unwrap()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_secs();

    let mismatch = export_save_debug_with(
        &SaveDebugRequest {
            managed_root: managed.clone(),
            output_path: temp.path().join("mismatch.zip"),
            selection: SaveSelection::Specific {
                mode: SaveMode::SinglePlayer,
                folder_name: "000000003-MySave".to_owned(),
                expected_created_secs: Some(created_secs.saturating_sub(120)),
            },
            trigger_source: "ingame".to_owned(),
            live_state_path: None,
            redact_roots: Vec::new(),
            redact_user_names: Vec::new(),
            redact_computer_names: Vec::new(),
        },
        &TestDocs(docs),
    )
    .unwrap_err();
    assert!(matches!(mismatch, SaveDebugError::SaveNotFound { .. }));
}

#[test]
fn ingame_debug_sync_writes_resref_safe_files_when_eeex_is_present() {
    let temp = TempDir::new().unwrap();
    let managed = setup_managed_install(temp.path(), "Chriz EET - abcdef123456");
    let exe = temp.path().join("Chriz Easy BG.exe");
    write_bytes(&exe, b"MZ");

    let synced = ingame_debug::sync_for_managed_install(&managed, Some(&exe), "CEBG").unwrap();
    assert!(synced);
    assert!(managed.join("game/override/M_CZZDBG.lua").is_file());
    assert!(managed.join("game/override/CZZDBG.menu").is_file());
    let exporter_json =
        fs::read_to_string(managed.join(".chriz/debug-export/exporter.json")).unwrap();
    assert!(exporter_json.contains("Chriz Easy BG.exe"));
    assert!(exporter_json.contains("\"product_short_name\": \"CEBG\""));

    // Idempotent second call succeeds cleanly.
    assert!(ingame_debug::sync_for_managed_install(&managed, Some(&exe), "CEBG").unwrap());

    // Without EEex, sync returns Ok(false) and creates nothing.
    let no_eeex = temp.path().join("no-eeex");
    write_bytes(&no_eeex.join("game/override/something.txt"), b"x");
    assert!(!ingame_debug::sync_for_managed_install(&no_eeex, None, "CEBG").unwrap());
    assert!(!no_eeex.join("game/override/M_CZZDBG.lua").exists());
}

#[test]
fn list_and_export_accept_real_reserved_save_ownership_marker_and_reject_foreign_owner() {
    let temp = TempDir::new().unwrap();
    let docs = temp.path().join("Documents");
    fs::create_dir_all(&docs).unwrap();
    let source = temp.path().join("source-game");
    fs::create_dir_all(&source).unwrap();
    let managed = temp.path().join("BG Original Saga InGame Install");

    let layout = ManagedLayout::prepare_standalone(&managed, GameRole::Iwdee, &source).unwrap();
    let locator = TestDocs(docs.clone());
    let identity = reserve_save_identity(
        &locator,
        &layout,
        "Frank Reynolds",
        "install-ae70e601762e6e8fb410",
    )
    .unwrap();
    assert!(identity.owner_marker().is_file());

    write_bytes(
        &managed.join("game/engine.lua"),
        format!("engine_name = \"{}\"\n", identity.engine_name).as_bytes(),
    );
    write_bytes(
        &managed.join("game/WeiDU.log"),
        b"// WeiDU log\n~EEEX/EEEX.TP2~ #0 #1\n",
    );
    write_bytes(
        &identity.save_root.join("Baldur.lua"),
        b"SetPrivateProfileString('Program Options','Maximum Frame Rate','30')\n",
    );
    write_bytes(
        &identity
            .save_root
            .join("save/000000001-Quick-Save/BALDUR.gam"),
        &make_gam(Some("BG2600")),
    );

    // Listing saves and exporting a Save & Debug ZIP must accept the real `.chriz-managed-install.json`
    // written by `reserve_save_identity` (which stores forward-slash `//?/...` on Windows).
    let saves = list_saves_with(&managed, &locator).unwrap();
    assert_eq!(saves.len(), 1);
    assert_eq!(saves[0].folder_name, "000000001-Quick-Save");
    assert_eq!(saves[0].area.as_deref(), Some("BG2600"));

    let bundle = export_save_debug_with(
        &SaveDebugRequest {
            managed_root: managed.clone(),
            output_path: temp.path().join("save-debug.zip"),
            selection: SaveSelection::Latest,
            trigger_source: "launcher".to_owned(),
            live_state_path: None,
            redact_roots: Vec::new(),
            redact_user_names: Vec::new(),
            redact_computer_names: Vec::new(),
        },
        &locator,
    )
    .unwrap();
    let entries = zip_entries(&bundle.path);
    assert!(entries.contains("profile/Baldur.lua"));
    assert!(entries.contains("save/save/000000001-Quick-Save/BALDUR.gam"));

    // A marker pointing to a genuinely different managed root must still be refused.
    let foreign_marker = format!(
        "{{\n  \"schema\": 1,\n  \"install_id\": \"install-other\",\n  \"managed_root\": \"//?/d:/some-other-install\",\n  \"engine_name\": \"{}\"\n}}\n",
        identity.engine_name
    );
    fs::write(identity.owner_marker(), foreign_marker).unwrap();
    let err = list_saves_with(&managed, &locator).unwrap_err();
    match err {
        SaveDebugError::UnsafePath { message, .. } => {
            assert!(
                message.contains("belongs to a different installation"),
                "unexpected error message: {message}"
            );
        }
        other => panic!("expected UnsafePath for foreign owner, got {other:?}"),
    }
}

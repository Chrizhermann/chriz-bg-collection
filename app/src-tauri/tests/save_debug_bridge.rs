use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use bg_engine::digest::sha256_bytes;
use bg_engine::games::{GameCandidate, GameRole};
use bg_engine::registry::{ManagedInstallRecord, ManagedInstallRegistry, REGISTRY_SCHEMA_VERSION};
use bg_engine::save_debug::{
    export_save_debug_with, list_saves_with, SaveDebugRequest, SaveSelection, SaveSlotSummary,
};
use bg_engine::stage::DocumentsLocator;
use chriz_bg_app_lib::bridge::{
    BridgeEngine, BridgeSystem, NativeBridge, RadarProcessOutcome, SaveSelectionInput,
    SequencedEventSink,
};
use chriz_bg_app_lib::debug_export_cli;
use chriz_bg_app_lib::shortcut::ShortcutRequest;
use tempfile::TempDir;
use zip::ZipArchive;

struct FixedDocs(PathBuf);

impl DocumentsLocator for FixedDocs {
    fn documents_dir(&self) -> std::io::Result<PathBuf> {
        Ok(self.0.clone())
    }
}

struct StubEngine;

impl BridgeEngine for StubEngine {
    fn discover(&self, _recipe: &Path) -> Result<Vec<GameCandidate>, bg_engine::cli::CliError> {
        Ok(Vec::new())
    }
    fn inspect_explicit(
        &self,
        _recipe: &Path,
        _role: GameRole,
        _path: &Path,
    ) -> Result<GameCandidate, bg_engine::cli::CliError> {
        unreachable!()
    }
    fn reinspect(
        &self,
        _recipe: &Path,
        candidate: &GameCandidate,
    ) -> Result<GameCandidate, bg_engine::cli::CliError> {
        Ok(candidate.clone())
    }
    fn review(
        &self,
        _request: &bg_engine::cli::InstallCommandRequest,
    ) -> Result<bg_engine::cli::InstallReviewIdentity, bg_engine::cli::CliError> {
        unreachable!()
    }
    fn install(
        &self,
        _request: &bg_engine::cli::InstallCommandRequest,
        _expected: &bg_engine::cli::InstallReviewIdentity,
        _sink: &SequencedEventSink,
        _controls: &bg_engine::weidu::runner::RunnerControlHandle,
    ) -> Result<bg_engine::cli::CampaignReport, bg_engine::cli::CliError> {
        unreachable!()
    }
    fn resume(
        &self,
        _managed_root: &Path,
        _expected_install_id: &str,
        _sink: &SequencedEventSink,
        _controls: &bg_engine::weidu::runner::RunnerControlHandle,
    ) -> Result<bg_engine::cli::CampaignReport, bg_engine::cli::CliError> {
        unreachable!()
    }
    fn repair_profile_settings(&self, _record: &ManagedInstallRecord) -> Result<bool, String> {
        Ok(false)
    }
    fn prepare_profile_folder(&self, record: &ManagedInstallRecord) -> Result<PathBuf, String> {
        Ok(record.managed_save_root.clone())
    }
}

struct IsolatedSaveSystem {
    docs: PathBuf,
    exe: PathBuf,
    opened_folders: Mutex<Vec<PathBuf>>,
    launched: Mutex<Vec<PathBuf>>,
}

impl BridgeSystem for IsolatedSaveSystem {
    fn launch(&self, executable: &Path, _working_directory: &Path) -> Result<(), String> {
        self.launched.lock().unwrap().push(executable.to_path_buf());
        Ok(())
    }
    fn launch_radar(
        &self,
        _executable: &Path,
        _working_directory: &Path,
    ) -> Result<RadarProcessOutcome, String> {
        Ok(RadarProcessOutcome::Started)
    }
    fn open_folder(&self, path: &Path) -> Result<(), String> {
        self.opened_folders.lock().unwrap().push(path.to_path_buf());
        Ok(())
    }
    fn open_https(&self, _url: &str) -> Result<(), String> {
        Ok(())
    }
    fn export_diagnostics(&self, _managed_root: &Path, output: &Path) -> Result<PathBuf, String> {
        Ok(output.to_path_buf())
    }
    fn list_saves(&self, managed_root: &Path) -> Result<Vec<SaveSlotSummary>, String> {
        list_saves_with(managed_root, &FixedDocs(self.docs.clone())).map_err(|e| e.to_string())
    }
    fn export_save_debug(
        &self,
        managed_root: &Path,
        output: &Path,
        selection: SaveSelection,
    ) -> Result<PathBuf, String> {
        export_save_debug_with(
            &SaveDebugRequest {
                managed_root: managed_root.to_path_buf(),
                output_path: output.to_path_buf(),
                selection,
                trigger_source: "launcher-test".to_owned(),
                live_state_path: None,
                redact_roots: Vec::new(),
                redact_user_names: Vec::new(),
                redact_computer_names: Vec::new(),
            },
            &FixedDocs(self.docs.clone()),
        )
        .map(|bundle| bundle.path)
        .map_err(|e| e.to_string())
    }
    fn current_exe(&self) -> Result<PathBuf, String> {
        Ok(self.exe.clone())
    }
    fn create_desktop_shortcut(&self, _request: ShortcutRequest) -> Result<PathBuf, String> {
        Ok(self.docs.join("shortcut.lnk"))
    }
}

fn make_gam(area: &str) -> Vec<u8> {
    let party_offset = 0xB4usize;
    let mut data = vec![0_u8; party_offset + 0x160];
    data[0..8].copy_from_slice(b"GAMEV2.0");
    data[0x20..0x24].copy_from_slice(&(party_offset as u32).to_le_bytes());
    data[0x24..0x28].copy_from_slice(&1_u32.to_le_bytes());
    let b = area.as_bytes();
    data[party_offset + 0x18..party_offset + 0x18 + b.len()].copy_from_slice(b);
    data
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn setup_bridge_fixture() -> (
    TempDir,
    PathBuf,
    PathBuf,
    NativeBridge,
    Arc<IsolatedSaveSystem>,
) {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let recipe = workspace_root().join("manifest");
    let cache = root.join("cache");
    let app_data = root.join("app-data");
    let local_data = root.join("local");
    let docs = root.join("Documents");
    let managed = root.join("managed");
    let engine_name = "Test Campaign - aabbccddeeff";
    let save_root = docs.join(engine_name);
    fs::create_dir_all(&cache).unwrap();
    fs::create_dir_all(&app_data).unwrap();
    fs::create_dir_all(&local_data).unwrap();
    fs::create_dir_all(managed.join(".chriz")).unwrap();
    fs::create_dir_all(managed.join("game/override")).unwrap();
    fs::create_dir_all(save_root.join("save/000000004-BridgeSave")).unwrap();

    fs::write(
        managed.join("game/engine.lua"),
        format!("engine_name = \"{engine_name}\"\n"),
    )
    .unwrap();
    fs::write(managed.join("game/override/M___EEex.lua"), b"-- eeex\n").unwrap();
    fs::write(managed.join("game/WeiDU.log"), b"~EEEX/EEEX.TP2~ #0 #1\n").unwrap();
    fs::write(
        save_root.join("save/000000004-BridgeSave/BALDUR.gam"),
        make_gam("AR0700"),
    )
    .unwrap();

    let receipt = managed.join(".chriz/install-receipt.json");
    fs::write(&receipt, br#"{"outcome":"Succeeded"}"#).unwrap();
    let launch = managed.join("game/InfinityLoader.exe");
    fs::write(&launch, b"loader").unwrap();

    ManagedInstallRegistry::open_or_create(&app_data)
        .unwrap()
        .publish(&ManagedInstallRecord {
            schema_version: REGISTRY_SCHEMA_VERSION,
            install_id: "install-save-debug".to_owned(),
            display_name: "Test Campaign".to_owned(),
            managed_root: managed.clone(),
            recipe_version: "0.1.9".to_owned(),
            recipe_sha256: "22".repeat(32),
            engine_name: engine_name.to_owned(),
            managed_save_root: save_root,
            launch_path: launch,
            receipt_sha256: sha256_bytes(br#"{"outcome":"Succeeded"}"#),
            completed_at_millis: 1,
            recipe_id: None,
        })
        .unwrap();

    let exe = root.join("Chriz Easy BG.exe");
    fs::write(&exe, b"MZ").unwrap();
    let system = Arc::new(IsolatedSaveSystem {
        docs: docs.clone(),
        exe,
        opened_folders: Mutex::new(Vec::new()),
        launched: Mutex::new(Vec::new()),
    });
    let locks =
        bg_engine::lock::TargetLockNamespace::in_local_application_data(local_data).unwrap();
    let bridge = NativeBridge::with_configuration(
        recipe,
        "chris-recommended".to_owned(),
        cache,
        Some(app_data),
        Some(locks),
        Arc::new(StubEngine),
        system.clone(),
    );
    (temp, managed, docs, bridge, system)
}

#[test]
fn bridge_lists_saves_exports_bundle_and_syncs_ingame_exporter_on_launch() {
    let (temp, managed, _docs, bridge, system) = setup_bridge_fixture();

    let saves = bridge
        .list_installation_saves("install-save-debug")
        .unwrap();
    assert_eq!(saves.len(), 1);
    assert_eq!(saves[0].folder_name, "000000004-BridgeSave");
    assert_eq!(saves[0].area.as_deref(), Some("AR0700"));

    let out_dir = temp.path().join("exports");
    fs::create_dir_all(&out_dir).unwrap();
    let out_zip = out_dir.join("launcher-save-debug.zip");
    let resp = bridge
        .export_save_debug(
            "install-save-debug",
            SaveSelectionInput::Latest,
            Some(out_zip.clone()),
        )
        .unwrap()
        .unwrap();
    assert_eq!(
        PathBuf::from(&resp.path).canonicalize().unwrap(),
        out_zip.canonicalize().unwrap()
    );
    bridge.show_diagnostics_export().unwrap();
    assert_eq!(
        system.opened_folders.lock().unwrap().as_slice(),
        &[out_dir.canonicalize().unwrap()]
    );

    bridge.launch_install("install-save-debug", false).unwrap();
    assert!(managed.join("game/override/M_CZZDBG.lua").is_file());
    assert!(managed.join("game/override/CZZDBG.menu").is_file());
    let exporter = fs::read_to_string(managed.join(".chriz/debug-export/exporter.json")).unwrap();
    assert!(exporter.contains("Chriz Easy BG.exe"));
}

#[test]
fn headless_export_cli_creates_redacted_zip_and_result_json() {
    let (_temp, managed, docs, _bridge, _system) = setup_bridge_fixture();
    let live_state = managed.join(".chriz/debug-export/live-state.json");
    fs::create_dir_all(live_state.parent().unwrap()).unwrap();
    fs::write(&live_state, br#"{"party":[{"name":"Charname"}]}"#).unwrap();
    let result_file = managed.join(".chriz/debug-export/last-result.json");

    let code = debug_export_cli::export_request([
        "chriz-easy-bg.exe".into(),
        "--export-save-debug".into(),
        "--managed-root".into(),
        managed.as_os_str().to_os_string(),
        "--documents-dir".into(),
        docs.as_os_str().to_os_string(),
        "--trigger".into(),
        "ingame-hotkey".into(),
        "--latest-save".into(),
        "--live-state".into(),
        live_state.as_os_str().to_os_string(),
        "--result-file".into(),
        result_file.as_os_str().to_os_string(),
    ]);
    assert_eq!(code, Some(0));

    let result_json: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&result_file).unwrap()).unwrap();
    assert_eq!(result_json["ok"], true);
    let zip_path = PathBuf::from(result_json["path"].as_str().unwrap());
    assert!(zip_path.is_file());
    assert!(zip_path.to_string_lossy().contains("Bug Reports"));

    let mut archive = ZipArchive::new(fs::File::open(&zip_path).unwrap()).unwrap();
    let mut live_text = String::new();
    archive
        .by_name("live/live-state.json")
        .unwrap()
        .read_to_string(&mut live_text)
        .unwrap();
    assert!(live_text.contains("Charname"));
    let mut names = Vec::new();
    for i in 0..archive.len() {
        names.push(archive.by_index(i).unwrap().name().to_owned());
    }
    assert!(names.contains(&"save/save/000000004-BridgeSave/BALDUR.gam".to_owned()));
}

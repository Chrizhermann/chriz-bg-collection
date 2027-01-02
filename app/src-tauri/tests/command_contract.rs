use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

use bg_engine::cli::{
    CampaignReport, CampaignStatus, InstallCommandRequest, InstallReviewIdentity,
};
use bg_engine::digest::{plan_digest, selection_digest, sha256_bytes};
use bg_engine::events::{EngineEvent, EventSink, StepOutcome};
use bg_engine::game_log::GameLogSetting;
use bg_engine::games::{
    Eligibility, FindingKind, GameCandidate, GameFinding, GameRole, Storefront,
};
use bg_engine::recipe_view::NormalizedSelection;
use bg_engine::registry::{ManagedInstallRecord, ManagedInstallRegistry, REGISTRY_SCHEMA_VERSION};
use bg_engine::resolve::InstallPlan;
use bg_engine::session::{CampaignCreated, SessionEvent, SessionStore, SourceGameFingerprints};
use bg_engine::stage::{
    reserve_save_identity, ManagedLayout, SystemDocuments, TEST_DOCUMENTS_VARIABLE,
};
use bg_engine::weidu::runner::{RunnerControl, RunnerControlHandle};
use chriz_bg_app_lib::bridge::{
    display_windows_path, installation_defaults, parse_startup_install_id, BridgeEngine,
    BridgeSystem, GameLogLaunchState, NativeBridge, RadarLaunchState, RadarProcessOutcome,
    RunEventEnvelope, SequencedEventSink,
};
use chriz_bg_app_lib::error::CommandError;
use chriz_bg_app_lib::flavor::{BG, CURRENT, IWD};
use chriz_bg_app_lib::shortcut::{shortcut_file_name, ShortcutRequest};
use serde_json::json;
use tempfile::TempDir;

use bg_engine::recipe_envelope::{RecipeEnvelope, RecipeTrustStore, TrustedPublicKey};
use chriz_bg_app_lib::updates::{RecipeUpdateManager, RecipeUpdateState};
use minisign::{sign, KeyPair};
use std::io::{Cursor, Write};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("canonical workspace root")
}

fn copy_tree(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).expect("create fixture directory");
    let mut entries = fs::read_dir(source)
        .expect("read fixture directory")
        .collect::<Result<Vec<_>, _>>()
        .expect("read fixture entries");
    entries.sort_by_key(|entry| entry.file_name().to_string_lossy().to_ascii_lowercase());
    for entry in entries {
        let target = destination.join(entry.file_name());
        if entry.file_type().expect("read fixture entry type").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).expect("copy fixture file");
        }
    }
}

/// Previewing the removal of an incomplete installation looks up the Documents folder. Test
/// builds of the engine refuse the player's real one, so such tests share this stand-in; it is
/// set once and stays for the whole test process, whose tests run in parallel.
fn isolated_documents() {
    static DOCUMENTS: OnceLock<TempDir> = OnceLock::new();
    DOCUMENTS.get_or_init(|| {
        let documents = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR"))
            .expect("create isolated Documents folder");
        std::env::set_var(TEST_DOCUMENTS_VARIABLE, documents.path());
        documents
    });
}

/// The Baldur's Gate app's production bridge over packaged resources, also in the Icewind Dale
/// build.
fn packaged_bg_bridge(resources: &Path) -> NativeBridge {
    NativeBridge::from_resource_dir_for_flavor(resources, &resources.join(".chriz-cache"), &BG)
}

fn recipe_with_profiles() -> (TempDir, PathBuf) {
    let temp = tempfile::tempdir().expect("create bridge fixture root");
    let recipe = temp.path().join("recipe");
    copy_tree(
        &workspace_root().join("engine/tests/fixtures/manifest"),
        &recipe,
    );
    // The shared authoring fixture exercises explicit TP2 parsing. Native commands use
    // the production launch contract, so adapt only this disposable recipe copy.
    let installer = recipe.join("mods/eefixpack.toml");
    let text = fs::read_to_string(&installer).expect("read copied installer fixture");
    assert_eq!(
        text.matches("invocation_mode = \"explicit-tp2\"").count(),
        1
    );
    fs::write(
        installer,
        text.replace(
            "invocation_mode = \"explicit-tp2\"",
            "invocation_mode = \"setup-name\"",
        ),
    )
    .expect("select supported invocation for native command fixture");
    copy_tree(
        &workspace_root().join("engine/tests/fixtures/games/profiles"),
        &recipe.join("game-builds"),
    );
    (temp, recipe)
}

fn add_manual_artifact(recipe: &Path, id: &str, filename: &str, bytes: &[u8]) {
    let sha256 = sha256_bytes(bytes);
    let manifest = format!(
        r#"id = "{id}"
name = "Manual fixture"
version = "1.0"
acquisition = "manual-user-supplied"

[source]
kind = "manual"
url = "https://example.invalid/{id}"
reference = "1.0"
expected_filename = "{filename}"
expected_length = {length}
sha256 = "{sha256}"
redirect_hosts = []

[archive]
kind = "zip"
root_rule = "direct"
publish_roots = ["manual-fixture"]
tp2_paths = ["manual-fixture/setup-manual-fixture.tp2"]

[archive.limits]
max_depth = 8
max_entries = 64
max_entry_uncompressed_bytes = 1048576
max_total_uncompressed_bytes = 4194304
max_compression_ratio = 100

[provenance]
homepage = "https://example.invalid/{id}"
license = "User-supplied test fixture"
url = "https://example.invalid/{id}"
reviewed_on = "2026-09-04"
"#,
        length = bytes.len(),
    );
    fs::write(
        recipe.join("artifacts").join(format!("{id}.toml")),
        manifest,
    )
    .expect("write manual artifact fixture");
}

fn set_artifact_archive_kind(recipe: &Path, id: &str, kind: &str) {
    let path = recipe.join("artifacts").join(format!("{id}.toml"));
    let contents = fs::read_to_string(&path)
        .unwrap()
        .replace("kind = \"zip\"", &format!("kind = \"{kind}\""));
    fs::write(path, contents).unwrap();
}

fn make_eefixpack_manual(recipe: &Path, filename: &str, bytes: &[u8]) {
    let path = recipe.join("artifacts/eefixpack.toml");
    let contents = fs::read_to_string(&path)
        .unwrap()
        .replace(
            "acquisition = \"fetch-only\"",
            "acquisition = \"manual-user-supplied\"",
        )
        .replace("kind = \"github-release\"", "kind = \"manual\"")
        .replace(
            "expected_filename = \"ee-fixpack.zip\"",
            &format!("expected_filename = \"{filename}\""),
        )
        .replace(
            "expected_length = 1",
            &format!("expected_length = {}", bytes.len()),
        )
        .replace(
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
            &sha256_bytes(bytes),
        );
    fs::write(path, contents).unwrap();
    let collection = recipe.join("collection.toml");
    let mut contents = fs::read_to_string(&collection).unwrap();
    contents.push_str(
        r#"

[[features]]
id = "feature:eefixpack:required"
title = "EE Fixpack"
description = "Required fixture components."
category = "core"
decision = "mandatory"
readiness = "ready"
components = [
  { run_id = "eefixpack-bg1", component = 0 },
  { run_id = "eefixpack-bg1", component = 2 },
  { run_id = "eefixpack-bg2", component = 0 },
]
"#,
    );
    fs::write(collection, contents).unwrap();
}

fn candidate(
    role: GameRole,
    storefront: Storefront,
    root: &str,
    eligibility: Eligibility,
    kind: FindingKind,
    message: &str,
) -> GameCandidate {
    GameCandidate {
        role,
        storefront,
        root: PathBuf::from(root),
        build: Some("2.7.3.0".to_owned()),
        eligibility,
        findings: vec![GameFinding {
            kind,
            message: message.to_owned(),
            paths: Vec::new(),
        }],
        fingerprint: Some("11".repeat(32)),
    }
}

/// An answer the fake engine stored: managed root, install id, decision id, token and answer.
type StoredAnswer = (PathBuf, String, String, String, bg_engine::decision::Answer);

struct FakeBridgeEngine {
    bg1: PathBuf,
    bg2: PathBuf,
    installs: Mutex<Vec<(InstallCommandRequest, InstallReviewIdentity)>>,
    resumes: Mutex<Vec<(String, PathBuf)>>,
    controls: Mutex<Vec<RunnerControl>>,
    manual_download_drop_dir: Mutex<Option<String>>,
    review_recipe_digest: Mutex<String>,
    install_release: Condvar,
    install_released: Mutex<bool>,
    profile_repairs: Mutex<Vec<String>>,
    profile_repair_result: Mutex<Result<bool, String>>,
    profile_folders: Mutex<Vec<String>>,
    profile_folder_error: Mutex<Option<String>>,
    /// The question a campaign waits for, as the engine would report it.
    decision: Mutex<Option<bg_engine::cli::DecisionStatus>>,
    /// Every answer stored.
    answers: Mutex<Vec<StoredAnswer>>,
    /// What a resume ends with; complete by default.
    resume_status: Mutex<Option<CampaignStatus>>,
}

impl FakeBridgeEngine {
    fn new(bg1: PathBuf, bg2: PathBuf) -> Self {
        Self {
            bg1,
            bg2,
            installs: Mutex::new(Vec::new()),
            resumes: Mutex::new(Vec::new()),
            controls: Mutex::new(Vec::new()),
            manual_download_drop_dir: Mutex::new(None),
            review_recipe_digest: Mutex::new("aa".repeat(32)),
            install_release: Condvar::new(),
            install_released: Mutex::new(false),
            profile_repairs: Mutex::new(Vec::new()),
            profile_repair_result: Mutex::new(Ok(false)),
            profile_folders: Mutex::new(Vec::new()),
            profile_folder_error: Mutex::new(None),
            decision: Mutex::new(None),
            answers: Mutex::new(Vec::new()),
            resume_status: Mutex::new(None),
        }
    }

    fn release_install(&self) {
        *self.install_released.lock().unwrap() = true;
        self.install_release.notify_all();
    }

    fn change_review_identity(&self) {
        *self.review_recipe_digest.lock().unwrap() = "dd".repeat(32);
    }

    fn emit_manual_download_from(&self, drop_dir: &str) {
        *self.manual_download_drop_dir.lock().unwrap() = Some(drop_dir.to_owned());
    }
}

#[derive(Default)]
struct RecordingBridgeSystem {
    launches: Mutex<Vec<(PathBuf, PathBuf)>>,
    launch_error: Mutex<Option<String>>,
    radar_launches: Mutex<Vec<(PathBuf, PathBuf)>>,
    radar_launch_result: Mutex<Option<Result<RadarProcessOutcome, String>>>,
    folders: Mutex<Vec<PathBuf>>,
    urls: Mutex<Vec<String>>,
    diagnostics: Mutex<Vec<(PathBuf, PathBuf)>>,
    diagnostics_error: Mutex<Option<String>>,
    shortcuts: Mutex<Vec<ShortcutRequest>>,
}

impl BridgeSystem for RecordingBridgeSystem {
    fn launch(&self, executable: &Path, working_directory: &Path) -> Result<(), String> {
        self.launches
            .lock()
            .unwrap()
            .push((executable.to_path_buf(), working_directory.to_path_buf()));
        match self.launch_error.lock().unwrap().as_ref() {
            Some(error) => Err(error.clone()),
            None => Ok(()),
        }
    }

    fn launch_radar(
        &self,
        executable: &Path,
        working_directory: &Path,
    ) -> Result<RadarProcessOutcome, String> {
        self.radar_launches
            .lock()
            .unwrap()
            .push((executable.to_path_buf(), working_directory.to_path_buf()));
        self.radar_launch_result
            .lock()
            .unwrap()
            .clone()
            .unwrap_or(Ok(RadarProcessOutcome::Started))
    }

    fn open_folder(&self, path: &Path) -> Result<(), String> {
        self.folders.lock().unwrap().push(path.to_path_buf());
        Ok(())
    }

    fn open_https(&self, url: &str) -> Result<(), String> {
        self.urls.lock().unwrap().push(url.to_owned());
        Ok(())
    }

    fn export_diagnostics(&self, managed_root: &Path, output: &Path) -> Result<PathBuf, String> {
        if let Some(error) = self.diagnostics_error.lock().unwrap().take() {
            return Err(error);
        }
        self.diagnostics
            .lock()
            .unwrap()
            .push((managed_root.to_path_buf(), output.to_path_buf()));
        Ok(output.to_path_buf())
    }

    fn current_exe(&self) -> Result<PathBuf, String> {
        Ok(PathBuf::from(
            r"C:\Program Files\Chriz Easy BG\Chriz Easy BG.exe",
        ))
    }

    fn create_desktop_shortcut(&self, request: ShortcutRequest) -> Result<PathBuf, String> {
        self.shortcuts.lock().unwrap().push(request);
        Ok(PathBuf::from(r"C:\Users\Player\Desktop\Chriz Easy BG.lnk"))
    }
}

fn publish_managed_install(app_data: &Path, managed: &Path, install_id: &str) {
    fs::create_dir_all(managed.join(".chriz")).unwrap();
    fs::create_dir_all(managed.join("game")).unwrap();
    let receipt = managed.join(".chriz/install-receipt.json");
    fs::write(&receipt, b"immutable receipt").unwrap();
    let launch = managed.join("game/InfinityLoader.exe");
    fs::write(&launch, b"verified launcher").unwrap();
    ManagedInstallRegistry::open_or_create(app_data)
        .unwrap()
        .publish(&ManagedInstallRecord {
            schema_version: REGISTRY_SCHEMA_VERSION,
            install_id: install_id.to_owned(),
            display_name: "Task 23 fixture".to_owned(),
            managed_root: managed.canonicalize().unwrap(),
            recipe_version: "0.1.0-alpha.1".to_owned(),
            recipe_sha256: "11".repeat(32),
            engine_name: "task23-fixture".to_owned(),
            managed_save_root: managed.parent().unwrap().join("saves"),
            launch_path: launch.canonicalize().unwrap(),
            receipt_sha256: sha256_bytes(b"immutable receipt"),
            completed_at_millis: 1,
            recipe_id: None,
        })
        .unwrap();
}

fn publish_started_campaign(
    app_data: &Path,
    managed: &Path,
    cache: &Path,
    install_id: &str,
) -> SessionStore {
    publish_started_campaign_with_payload(
        app_data,
        managed,
        cache,
        install_id,
        b"PK\x03\x04restart fixture".to_vec(),
    )
}

fn publish_started_campaign_with_payload(
    app_data: &Path,
    managed: &Path,
    cache: &Path,
    install_id: &str,
    payload: Vec<u8>,
) -> SessionStore {
    fs::create_dir_all(managed).unwrap();
    fs::create_dir_all(cache).unwrap();
    let managed = managed.canonicalize().unwrap();
    let cache = cache.canonicalize().unwrap();
    let selection = NormalizedSelection {
        platform: "windows".to_owned(),
        features: BTreeMap::new(),
        inputs: BTreeMap::new(),
    };
    let plan = InstallPlan { runs: Vec::new() };
    let envelope = br#"{"kind":"restart-fixture"}"#.to_vec();
    let created = CampaignCreated {
        install_id: install_id.to_owned(),
        attempt_id: format!("attempt-{install_id}"),
        managed_root: managed.clone(),
        cache_root: cache,
        recipe_payload_sha256: sha256_bytes(&payload),
        recipe_payload: payload,
        recipe_envelope_sha256: sha256_bytes(&envelope),
        recipe_envelope: envelope,
        selection_sha256: selection_digest(&selection).unwrap(),
        normalized_selection: selection,
        plan_sha256: plan_digest(&plan).unwrap(),
        source_games: SourceGameFingerprints {
            bg1: Some("11".repeat(32)),
            bg2: "22".repeat(32),
            standalone_role: None,
        },
        artifact_identities: Vec::new(),
        tool_identities: Vec::new(),
        staged_bg1: Some(managed.join("bg1")),
        staged_bg2: managed.join("game"),
    };
    let store =
        SessionStore::create(&managed, SessionEvent::Created(Box::new(created.clone()))).unwrap();
    ManagedInstallRegistry::open_or_create(app_data)
        .unwrap()
        .publish_campaign(&created)
        .unwrap();
    store
}

impl BridgeEngine for FakeBridgeEngine {
    fn repair_profile_settings(&self, record: &ManagedInstallRecord) -> Result<bool, String> {
        self.profile_repairs
            .lock()
            .unwrap()
            .push(record.install_id.clone());
        self.profile_repair_result.lock().unwrap().clone()
    }

    fn prepare_profile_folder(&self, record: &ManagedInstallRecord) -> Result<PathBuf, String> {
        self.profile_folders
            .lock()
            .unwrap()
            .push(record.install_id.clone());
        match self.profile_folder_error.lock().unwrap().as_ref() {
            Some(error) => Err(error.clone()),
            None => Ok(record.managed_save_root.clone()),
        }
    }

    fn discover(&self, _recipe: &Path) -> Result<Vec<GameCandidate>, bg_engine::cli::CliError> {
        Ok(vec![
            candidate(
                GameRole::BgeeSod,
                Storefront::Steam,
                self.bg1.to_str().expect("Unicode fixture path"),
                Eligibility::Eligible,
                FindingKind::Fresh,
                "Clean supported installation.",
            ),
            candidate(
                GameRole::Bg2ee,
                Storefront::Steam,
                self.bg2.to_str().expect("Unicode fixture path"),
                Eligibility::Eligible,
                FindingKind::Fresh,
                "Clean supported installation.",
            ),
        ])
    }

    fn inspect_explicit(
        &self,
        _recipe: &Path,
        role: GameRole,
        path: &Path,
    ) -> Result<GameCandidate, bg_engine::cli::CliError> {
        Ok(candidate(
            role,
            Storefront::Steam,
            path.to_str().expect("Unicode fixture path"),
            Eligibility::Eligible,
            FindingKind::Fresh,
            "Clean supported installation.",
        ))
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
        request: &InstallCommandRequest,
    ) -> Result<InstallReviewIdentity, bg_engine::cli::CliError> {
        Ok(InstallReviewIdentity {
            display_name: request.display_name.clone(),
            recipe_payload_sha256: self.review_recipe_digest.lock().unwrap().clone(),
            selection_sha256: "bb".repeat(32),
            plan_sha256: "cc".repeat(32),
            source_games: SourceGameFingerprints {
                bg1: Some("11".repeat(32)),
                bg2: "11".repeat(32),
                standalone_role: None,
            },
            managed_root: request.managed_root.clone(),
            cache_root: request.cache.clone(),
        })
    }

    fn install(
        &self,
        request: &InstallCommandRequest,
        expected: &InstallReviewIdentity,
        sink: &SequencedEventSink,
        controls: &RunnerControlHandle,
    ) -> Result<CampaignReport, bg_engine::cli::CliError> {
        let registration = controls.register().expect("register fake runner controls");
        self.installs
            .lock()
            .expect("install fixture lock")
            .push((request.clone(), expected.clone()));
        sink.emit(EngineEvent::CampaignStarted {
            install_id: "install-fixture".to_owned(),
            resumed: false,
        });
        if let Some(drop_dir) = self.manual_download_drop_dir.lock().unwrap().clone() {
            sink.emit(EngineEvent::ManualDownloadNeeded {
                mod_id: "manual-fixture".to_owned(),
                page: "https://example.invalid/manual-fixture".to_owned(),
                expected_sha256: "11".repeat(32),
                drop_dir,
            });
        }
        let released = self.install_released.lock().unwrap();
        let _released = self
            .install_release
            .wait_while(released, |released| !*released)
            .unwrap();
        self.controls
            .lock()
            .expect("control fixture lock")
            .extend(registration.receiver().try_iter());
        sink.emit(EngineEvent::StepFinished {
            id: "install:fixture".to_owned(),
            outcome: StepOutcome::Succeeded,
        });
        sink.emit(EngineEvent::CampaignFinished {
            install_id: "install-fixture".to_owned(),
        });
        Ok(CampaignReport {
            install_id: "install-fixture".to_owned(),
            managed_root: request.managed_root.clone(),
            plan_sha256: "11".repeat(32),
            status: CampaignStatus::Complete,
        })
    }

    fn resume(
        &self,
        managed_root: &Path,
        expected_install_id: &str,
        sink: &SequencedEventSink,
        _controls: &RunnerControlHandle,
    ) -> Result<CampaignReport, bg_engine::cli::CliError> {
        self.resumes
            .lock()
            .expect("resume fixture lock")
            .push((expected_install_id.to_owned(), managed_root.to_path_buf()));
        sink.emit(EngineEvent::CampaignStarted {
            install_id: "install-fixture".to_owned(),
            resumed: true,
        });
        Ok(CampaignReport {
            install_id: "install-fixture".to_owned(),
            managed_root: managed_root.to_path_buf(),
            plan_sha256: "11".repeat(32),
            status: self
                .resume_status
                .lock()
                .unwrap()
                .clone()
                .unwrap_or(CampaignStatus::Complete),
        })
    }

    fn inspect_decision(
        &self,
        _managed_root: &Path,
        expected_install_id: &str,
    ) -> Result<Option<bg_engine::cli::DecisionStatus>, bg_engine::cli::CliError> {
        Ok(self
            .decision
            .lock()
            .unwrap()
            .clone()
            .filter(|decision| decision.install_id == expected_install_id))
    }

    fn answer_decision(
        &self,
        managed_root: &Path,
        expected_install_id: &str,
        decision_id: &str,
        token: &str,
        answer: bg_engine::decision::Answer,
    ) -> Result<(), bg_engine::cli::CliError> {
        self.answers.lock().unwrap().push((
            managed_root.to_path_buf(),
            expected_install_id.to_owned(),
            decision_id.to_owned(),
            token.to_owned(),
            answer,
        ));
        Ok(())
    }
}

/// A changed installer tool from a host the recipe did not review, as the ledger and the
/// engine's `check-decision` describe it.
fn unreviewed_tool_question() -> bg_engine::decision::Question {
    bg_engine::decision::Question {
        kind: bg_engine::decision::QuestionKind::UnreviewedTool,
        artifact_id: "weidu".to_owned(),
        artifact_kind: bg_engine::orchestrator::ArtifactKind::Tool,
        reviewed: bg_engine::session::FrozenIdentity {
            id: "weidu".to_owned(),
            version: "249.00".to_owned(),
            sha256: "33".repeat(32),
            length: 10,
        },
        served: Some(bg_engine::decision::ServedDownload {
            filename: Some("weidu.zip".to_owned()),
            length: 12,
            sha256: "44".repeat(32),
            link: "https://example.invalid/weidu.zip".to_owned(),
            final_url: "https://mirror.example.invalid/weidu.zip".to_owned(),
            hosts: vec![
                "example.invalid".to_owned(),
                "mirror.example.invalid".to_owned(),
            ],
            unreviewed_hosts: vec!["mirror.example.invalid".to_owned()],
        }),
        reason: None,
        leave_out: None,
        failed: None,
    }
}

fn unreviewed_tool_status(install_id: &str, decision_id: &str) -> bg_engine::cli::DecisionStatus {
    use bg_engine::cli::{AnswerText, DecisionStatus, QuestionTexts};
    use bg_engine::decision::Answer;
    let question = unreviewed_tool_question();
    DecisionStatus {
        install_id: install_id.to_owned(),
        step_id: "acquire:weidu".to_owned(),
        decision_id: decision_id.to_owned(),
        token: question.token(),
        texts: QuestionTexts {
            message: "A newer version of WeiDU was found. The reviewed version is no longer available at this link. Install it anyway? It came from mirror.example.invalid, which the collection did not review. If you're not sure, stop the installation.".to_owned(),
            details: vec!["File: weidu.zip".to_owned()],
            answers: vec![
                AnswerText {
                    answer: Answer::Yes,
                    label: "Install it".to_owned(),
                },
                AnswerText {
                    answer: Answer::No,
                    label: "Stop the installation".to_owned(),
                },
            ],
            focus: Answer::No,
            after_no: "You chose to stop. Resume this installation to check the download again."
                .to_owned(),
        },
        question,
        answer: None,
    }
}

#[test]
fn installation_defaults_use_the_injected_home_without_creating_directories() {
    let temp = tempfile::tempdir().expect("create defaults fixture root");
    let home = temp.path().join("Player");
    let expected = home.join("Games").join("Chriz Easy BG");

    let defaults = installation_defaults(&home).expect("project installation defaults");

    assert_eq!(defaults.name, "Chriz Easy BG");
    assert_eq!(defaults.path, display_windows_path(&expected).unwrap());
    assert!(
        !home.exists(),
        "reading defaults must not create the home path"
    );

    let windows_defaults = installation_defaults(Path::new(r"C:\Users\Player"))
        .expect("project Windows installation defaults");
    assert_eq!(
        windows_defaults.path,
        r"C:\Users\Player\Games\Chriz Easy BG"
    );
}

#[test]
fn display_paths_hide_only_windows_verbatim_prefixes() {
    assert_eq!(
        display_windows_path(Path::new(r"\\?\C:\Games\Example")).unwrap(),
        r"C:\Games\Example"
    );
    assert_eq!(
        display_windows_path(Path::new(r"\\?\UNC\server\share\Example")).unwrap(),
        r"\\server\share\Example"
    );
    assert_eq!(
        display_windows_path(Path::new(r"D:\Games\Example")).unwrap(),
        r"D:\Games\Example"
    );
}

#[test]
fn manual_download_paths_are_prettified_in_live_events_and_snapshots_only() {
    let (_temp, recipe) = recipe_with_profiles();
    let root = recipe.parent().unwrap().to_path_buf();
    let cache = root.join("cache");
    let bg1 = root.join("clean-bg1");
    let bg2 = root.join("clean-bg2");
    fs::create_dir(&cache).unwrap();
    fs::create_dir(&bg1).unwrap();
    fs::create_dir(&bg2).unwrap();
    let engine = Arc::new(FakeBridgeEngine::new(bg1, bg2));
    let canonical_drop_dir = r"\\?\C:\Installer Cache\manual";
    engine.emit_manual_download_from(canonical_drop_dir);
    let bridge = NativeBridge::with_engine(recipe, "recommended", cache, engine.clone());
    let discovery = bridge.discover_games().unwrap();
    let review = bridge
        .freeze_review(
            "Chriz Easy BG",
            &NormalizedSelection {
                platform: "windows".to_owned(),
                features: Default::default(),
                inputs: Default::default(),
            },
            &root.join("installation"),
            &discovery.selected_bg1_id,
            &discovery.selected_bg2_id,
        )
        .unwrap();
    let (event_tx, event_rx) = mpsc::channel::<RunEventEnvelope>();
    let started = bridge
        .start_build(&review.review_token, move |event| {
            let _ = event_tx.send(event);
        })
        .unwrap();

    let _started_event = event_rx.recv_timeout(Duration::from_secs(2)).unwrap();
    let live = event_rx.recv_timeout(Duration::from_secs(2)).unwrap();
    let EngineEvent::ManualDownloadNeeded { drop_dir, .. } = live.event else {
        panic!("expected live manual-download event");
    };
    assert_eq!(drop_dir, r"C:\Installer Cache\manual");

    let snapshot = bridge.get_run_snapshot(&started.run_id).unwrap();
    let stored_drop_dir = snapshot.events.iter().find_map(|event| match &event.event {
        EngineEvent::ManualDownloadNeeded { drop_dir, .. } => Some(drop_dir.as_str()),
        _ => None,
    });
    assert_eq!(stored_drop_dir, Some(r"C:\Installer Cache\manual"));
    assert_eq!(
        engine.manual_download_drop_dir.lock().unwrap().as_deref(),
        Some(canonical_drop_dir)
    );

    engine.release_install();
    while !matches!(
        event_rx.recv_timeout(Duration::from_secs(2)).unwrap().event,
        EngineEvent::CampaignFinished { .. }
    ) {}
}

#[test]
fn display_name_is_forwarded_and_changes_the_frozen_review_identity() {
    let (_temp, recipe) = recipe_with_profiles();
    let cache = recipe.parent().unwrap().join("cache");
    fs::create_dir(&cache).expect("create cache fixture");
    let bg1 = recipe.parent().unwrap().join("clean-bg1");
    let bg2 = recipe.parent().unwrap().join("clean-bg2");
    fs::create_dir(&bg1).expect("create BG1 fixture");
    fs::create_dir(&bg2).expect("create BG2 fixture");
    let destination = recipe.parent().unwrap().join("installation");
    let engine = Arc::new(FakeBridgeEngine::new(bg1, bg2));
    let bridge = NativeBridge::with_engine(recipe, "recommended", &cache, engine);
    let discovery = bridge.discover_games().expect("register discovered games");
    let selection = NormalizedSelection {
        platform: "windows".to_owned(),
        features: Default::default(),
        inputs: Default::default(),
    };

    let first = bridge
        .freeze_review(
            "Chriz Easy BG",
            &selection,
            &destination,
            &discovery.selected_bg1_id,
            &discovery.selected_bg2_id,
        )
        .expect("freeze default display name");
    let renamed = bridge
        .freeze_review(
            "My Baldur's Gate",
            &selection,
            &destination,
            &discovery.selected_bg1_id,
            &discovery.selected_bg2_id,
        )
        .expect("freeze renamed display name");

    assert_eq!(first.display_name, "Chriz Easy BG");
    assert_eq!(renamed.display_name, "My Baldur's Gate");
    assert_ne!(first.digest, renamed.digest);
}

#[test]
fn command_errors_have_one_stable_serialized_shape() {
    let error = CommandError::new(
        "invalid_selection",
        "That combination is unavailable.",
        "Review the highlighted options and try again.",
        "engine detail",
    );

    assert_eq!(
        serde_json::to_value(error).expect("serialize command error"),
        json!({
            "code": "invalid_selection",
            "message": "That combination is unavailable.",
            "recovery_action": "Review the highlighted options and try again.",
            "technical_detail": "engine detail"
        })
    );
}

#[test]
fn bootstrap_validates_the_recipe_without_claiming_an_unsigned_version() {
    let (_temp, recipe) = recipe_with_profiles();
    let bridge = NativeBridge::new(recipe, "recommended").with_flavor(&BG);

    let status = bridge.bootstrap().expect("bootstrap production recipe");

    assert_eq!(status.mode, "native");
    assert_eq!(status.engine_version, "0.1.0");
    assert_eq!(status.recipe_version, None);
    assert_eq!(status.startup_install_id, None);
}

#[test]
fn desktop_shortcut_startup_hint_accepts_only_one_exact_nonempty_argument() {
    assert_eq!(
        parse_startup_install_id(["cebg.exe", "--install-id=install-ready"]),
        Some("install-ready".to_owned())
    );
    assert_eq!(
        parse_startup_install_id(["cebg.exe", "--other=value"]),
        None
    );
    assert_eq!(parse_startup_install_id(["cebg.exe", "--install-id"]), None);
    assert_eq!(
        parse_startup_install_id(["cebg.exe", "--install-id="]),
        None
    );
    assert_eq!(
        parse_startup_install_id([
            "cebg.exe",
            "--install-id=install-one",
            "--install-id=install-two",
        ]),
        None
    );
}

#[test]
fn desktop_shortcut_filename_is_unicode_safe_and_windows_compatible() {
    assert_eq!(
        shortcut_file_name(" Ordinary — 이름<>:\"/\\|?*... "),
        "Play Ordinary — 이름.lnk"
    );
    // Fallback names come from the compiled app: CEBG / Chriz Easy BG, or Chriz Easy IWD.
    assert_eq!(
        shortcut_file_name("CON"),
        format!("Play {} - CON.lnk", CURRENT.short_name)
    );
    assert_eq!(
        shortcut_file_name(" ... "),
        format!("Play {}.lnk", CURRENT.product_name)
    );
    let long = shortcut_file_name(&"이".repeat(200));
    assert!(long.ends_with(".lnk"));
    assert!(long.encode_utf16().count() <= 124);
}

#[test]
fn production_bridge_loads_only_the_recipe_bundled_below_the_resource_directory() {
    let resources = tempfile::tempdir().expect("create packaged resource fixture");
    copy_tree(
        &workspace_root().join("manifest"),
        &resources.path().join("manifest"),
    );
    let bridge = packaged_bg_bridge(resources.path());

    let status = bridge.bootstrap().expect("bootstrap packaged recipe");

    assert_eq!(status.mode, "native");
    assert_eq!(status.recipe_version.as_deref(), Some("0.1.0-alpha.2"));
}

#[test]
fn packaged_profiles_are_selected_by_known_identity_only() {
    let resources = tempfile::tempdir().unwrap();
    copy_tree(
        &workspace_root().join("manifest"),
        &resources.path().join("manifest"),
    );
    let bridge = packaged_bg_bridge(resources.path());
    let status = bridge.bootstrap().unwrap();
    assert_eq!(status.profiles.len(), 1);
    assert_eq!(status.profiles[0].id, "public-alpha");
    let selected = bridge.select_profile("public-alpha").unwrap();
    assert_eq!(
        selected.bootstrap().unwrap().selected_profile,
        "public-alpha"
    );
    assert!(bridge.select_profile("../manifest").is_err());
    assert!(bridge.select_profile("qol-only").is_err());
}

#[test]
fn curated_full_profile_is_default_when_packaged_and_keeps_release_validation() {
    let resources = tempfile::tempdir().unwrap();
    copy_tree(
        &workspace_root().join("manifest"),
        &resources.path().join("manifest"),
    );
    let full = resources.path().join("recipes/curated-full-current");
    copy_tree(&workspace_root().join("manifest"), &full);
    let bridge = packaged_bg_bridge(resources.path());
    let status = bridge.bootstrap().unwrap();
    assert_eq!(status.selected_profile, "curated-full-current");
    assert_eq!(status.profiles[0].id, "curated-full-current");
    assert_eq!(status.profiles.len(), 3);
    assert_eq!(status.profiles[1].id, "qol-only");
    assert_eq!(
        bridge
            .select_profile("public-alpha")
            .unwrap()
            .bootstrap()
            .unwrap()
            .selected_profile,
        "public-alpha"
    );
    let cached = NativeBridge::from_resource_dir_for_flavor(
        resources.path(),
        &resources.path().join("cache"),
        &BG,
    );
    assert_eq!(
        cached.bootstrap().unwrap().selected_profile,
        "curated-full-current"
    );
    fs::remove_file(full.join("releases/v0.1.0-alpha.1/acceptance.toml")).unwrap();
    assert_eq!(bridge.bootstrap().unwrap_err().code, "validation_failed");
}

#[test]
fn qol_profile_uses_the_full_bg_catalog_and_honors_customizations() {
    let root = workspace_root();
    let full = packaged_bg_bridge(&root);
    let bridge = full.select_profile("qol-only").unwrap();
    assert_eq!(bridge.bootstrap().unwrap().selected_profile, "qol-only");
    assert_eq!(
        bridge.recipe_version().unwrap(),
        full.recipe_version().unwrap()
    );
    let mut selection = NormalizedSelection {
        platform: "windows".into(),
        features: BTreeMap::new(),
        inputs: BTreeMap::new(),
    };
    let base = bridge.evaluate_build(&selection).unwrap();
    // The downloadable choices use the stock importer, including on app versions
    // that have no dedicated QoL profile yet.
    let imported = full
        .import_mod_choices(Some(
            root.join("docs/mod-choices/Chriz-Easy-BG-Quality-of-Life-0.1.36.json"),
        ))
        .unwrap()
        .unwrap();
    assert!(imported.notes.is_empty(), "{:?}", imported.notes);
    assert!(imported.manual_breakpoints.is_empty());
    assert_eq!(base, imported.evaluation);
    assert!(bridge
        .inspect_manual_downloads(&selection)
        .unwrap()
        .is_empty());
    assert!(base.findings.is_empty(), "{:?}", base.findings);
    assert!(base.groups.iter().all(|g| g.selected_members.is_empty()));
    let mut components = BTreeMap::<&str, Vec<u32>>::new();
    for c in &base.manual_checkpoint_options {
        components.entry(&c.mod_id).or_default().push(c.component);
    }
    assert_eq!(components["eefixpack"], [0, 2, 0, 2]);
    assert_eq!(
        components["chriz-bg-modpack"],
        [135, 136, 460, 470, 697, 703, 706, 709]
    );
    assert_eq!(
        components["cdtweaks"],
        [110, 170, 182, 2010, 220, 240, 3290, 3354]
    );
    assert!(components.keys().all(|id| matches!(
        *id,
        "dlcmerger"
            | "eefixpack"
            | "eet"
            | "eet-end"
            | "eeex"
            | "bubb-spell-menu"
            | "cdtweaks"
            | "hidden-gameplay-options"
            | "chriz-overhead-text"
            | "chriz-multiplayer-fix"
            | "chriz-object-pool"
            | "chriz-bg-modpack"
            | "buffbot"
    )));
    #[derive(serde::Deserialize)]
    struct Section {
        included: Vec<String>,
        optional: Vec<String>,
    }
    let sections: Vec<Section> = serde_json::from_str(include_str!("../../src/qol.json")).unwrap();
    let mut choices = BTreeMap::new();
    for section in sections {
        for (id, included) in section
            .included
            .into_iter()
            .map(|id| (id, true))
            .chain(section.optional.into_iter().map(|id| (id, false)))
        {
            let control = base
                .view
                .controls
                .iter()
                .find(|c| c.id == id)
                .unwrap_or_else(|| panic!("missing QoL control {id}"));
            assert_eq!(control.selected, included, "{id}");
            assert!(
                choices.insert(id, included).is_none(),
                "duplicate QoL control"
            );
        }
    }
    for control in &base.view.controls {
        if control.selected && control.decision != bg_engine::manifest::Decision::Mandatory {
            assert_eq!(choices.get(&control.id), Some(&true), "{}", control.id);
        }
    }
    assert_eq!(
        bridge.evaluate_build(&base.normalized_selection).unwrap(),
        base
    );
    selection.features.insert("mod:buffbot".into(), false);
    selection
        .features
        .insert("feature:cdtweaks:component-3040".into(), true);
    let edited = bridge.evaluate_build(&selection).unwrap();
    let selected = |id: &str| {
        edited
            .view
            .controls
            .iter()
            .any(|c| c.id == id && c.selected)
    };
    assert!(selected("mod:eeex") && selected("feature:cdtweaks:component-3040"));
    assert!(!selected("mod:buffbot") && !selected("mod:stratagems"));
    selection.features.clear();
    let restored = bridge.select_profile("curated-full-current").unwrap();
    let original = full.evaluate_build(&selection).unwrap();
    assert!(original.selected_choice_count > base.selected_choice_count);
    assert_eq!(restored.evaluate_build(&selection).unwrap(), original);
    let iwd = NativeBridge::from_resource_dir_for_flavor(&root, &root.join(".chriz-cache"), &IWD);
    assert!(iwd.select_profile("qol-only").is_err());
}

#[test]
fn historical_full_recipe_is_not_offered_or_selectable_as_curated() {
    // Keep the historical recipe as evidence, but its presence is not approval.
    assert!(workspace_root()
        .join("recipes/creator-full-current/collection.toml")
        .is_file());
    let bridge = packaged_bg_bridge(&workspace_root());
    assert!(bridge
        .profiles()
        .iter()
        .all(|profile| profile.id != "creator-full-current"));
    let error = match bridge.select_profile("creator-full-current") {
        Ok(_) => panic!("historical WeiDU replay must not bypass curation"),
        Err(error) => error,
    };
    assert_eq!(error.code, "profile_requires_curation");
}

#[test]
fn production_recipe_bootstraps_and_reaches_game_discovery() {
    let bridge = NativeBridge::with_discoverer(
        workspace_root().join("manifest"),
        "chris-recommended",
        |_| {
            Ok(vec![
                candidate(
                    GameRole::BgeeSod,
                    Storefront::Steam,
                    r"C:\Fixture\BGEE",
                    Eligibility::Eligible,
                    FindingKind::Fresh,
                    "Clean supported installation.",
                ),
                candidate(
                    GameRole::Bg2ee,
                    Storefront::Steam,
                    r"C:\Fixture\BG2EE",
                    Eligibility::Eligible,
                    FindingKind::Fresh,
                    "Clean supported installation.",
                ),
            ])
        },
    );

    let status = bridge.bootstrap().expect("bootstrap production recipe");
    let discovery = bridge
        .discover_games()
        .expect("reach production game discovery");

    assert_eq!(status.mode, "native");
    assert_eq!(discovery.bg1_candidates.len(), 1);
    assert_eq!(discovery.bg2_candidates.len(), 1);
    assert!(!discovery.selected_bg1_id.is_empty());
    assert!(!discovery.selected_bg2_id.is_empty());
}

#[test]
fn discovery_groups_roles_and_selects_each_candidate_independently() {
    let bridge = NativeBridge::with_discoverer(
        workspace_root().join("engine/tests/fixtures/manifest"),
        "recommended",
        |_| {
            Ok(vec![
                candidate(
                    GameRole::Bg2ee,
                    Storefront::Gog,
                    r"C:\Fixture\BG2EE",
                    Eligibility::Experimental,
                    FindingKind::UnverifiedStorefront,
                    "GOG still needs release acceptance.",
                ),
                candidate(
                    GameRole::BgeeSod,
                    Storefront::Steam,
                    r"C:\Fixture\BGEE",
                    Eligibility::Eligible,
                    FindingKind::Fresh,
                    "Clean supported installation.",
                ),
            ])
        },
    );

    let discovery = bridge.discover_games().expect("project discovery");

    assert_eq!(discovery.bg1_candidates.len(), 1);
    assert_eq!(discovery.bg2_candidates.len(), 1);
    assert_eq!(discovery.selected_bg1_id, discovery.bg1_candidates[0].id);
    assert_eq!(discovery.selected_bg2_id, discovery.bg2_candidates[0].id);
    assert_ne!(discovery.selected_bg1_id, discovery.selected_bg2_id);
    assert!(discovery.bg1_candidates[0].eligible);
    assert_eq!(discovery.bg1_candidates[0].storefront, "steam");
    assert_eq!(
        discovery.bg1_candidates[0].build.as_deref(),
        Some("2.7.3.0")
    );
    assert!(discovery.bg1_candidates[0].tested);
    // A GOG copy is usable, with its "less tested" warning; it is not the tested setup.
    assert!(discovery.bg2_candidates[0].eligible);
    assert!(!discovery.bg2_candidates[0].tested);
    assert!(discovery.bg2_candidates[0].label.contains("less tested"));
}

#[test]
fn explicit_game_paths_are_inspected_by_the_engine_before_projection() {
    let (_temp, recipe) = recipe_with_profiles();
    let bridge = NativeBridge::new(recipe, "recommended");
    let game = workspace_root().join("engine/tests/fixtures/games/content/steam-bgee-sod");

    let inspected = bridge
        .inspect_game_path(GameRole::BgeeSod, &game)
        .expect("inspect fixture path");

    assert_eq!(
        Path::new(&inspected.path).canonicalize().unwrap(),
        game.canonicalize().unwrap()
    );
    assert!(!inspected.path.starts_with(r"\\?\"));
    // The fixture's program has no readable version: a warning, not a stop.
    assert!(inspected.eligible);
    assert!(!inspected.tested);
    assert!(inspected
        .findings
        .iter()
        .any(|finding| finding.contains("game version")));
}

#[test]
fn chosen_game_folders_are_validated_and_cancelled_choices_are_noops() {
    let (_temp, recipe) = recipe_with_profiles();
    let bridge = NativeBridge::new(recipe, "recommended");
    let game = workspace_root().join("engine/tests/fixtures/games/content/steam-bgee-sod");

    assert_eq!(
        bridge
            .choose_game_folder(GameRole::BgeeSod, None)
            .expect("cancel folder choice"),
        None
    );
    let inspected = bridge
        .choose_game_folder(GameRole::BgeeSod, Some(game.clone()))
        .expect("inspect chosen folder")
        .expect("chosen folder response");

    assert_eq!(
        Path::new(&inspected.path).canonicalize().unwrap(),
        game.canonicalize().unwrap()
    );
    assert!(!inspected.path.starts_with(r"\\?\"));
}

#[test]
fn evaluate_build_keeps_semantic_controls_and_exposes_explicit_advanced_pause_options() {
    let bridge = NativeBridge::new(workspace_root().join("manifest"), "chris-recommended");

    let evaluation = bridge
        .evaluate_build(&NormalizedSelection {
            platform: "windows".to_owned(),
            features: Default::default(),
            inputs: Default::default(),
        })
        .expect("evaluate recommended build");

    assert!(!evaluation.view.controls.is_empty());
    assert!(evaluation.selected_choice_count > 0);
    assert!(evaluation
        .plan
        .phases
        .iter()
        .any(|phase| phase.id == "main"));
    let serialized = serde_json::to_string(&evaluation).expect("serialize evaluation");
    assert!(!serialized.contains("\"components\":"));
    assert!(!evaluation.manual_checkpoint_options.is_empty());
    for option in &evaluation.manual_checkpoint_options {
        assert!(!option.run_id.is_empty());
        assert!(!option.mod_label.is_empty());
        assert!(!option.component_label.is_empty());
        assert!(evaluation
            .plan
            .phases
            .iter()
            .any(|phase| phase.id == option.phase));
    }
    assert!(serialized.contains("\"manual_checkpoint_options\":"));
    assert!(serialized.contains("\"runId\":"));
    assert!(serialized.contains("\"componentLabel\":"));
}

#[test]
fn evaluate_build_projects_the_challenge_mode_group_and_its_derived_state() {
    let bridge = NativeBridge::new(workspace_root().join("manifest"), "chris-recommended");
    let members = [
        "feature:chriz-bg-rebalance:component-301",
        "feature:chriz-bg-modpack:component-235",
        "feature:chriz-bg-rebalance:component-110",
        "feature:chriz-sod-remix:component-257",
        // Christopher, 2026-11-10: campaign XP caps with chapter caps; 652 requires 650 and
        // still counts as available, because switching the group on turns on both.
        "feature:chriz-bg-modpack:component-650",
        "feature:chriz-bg-modpack:component-652",
        // Christopher, 2026-11-22: no travel back into an earlier campaign (Modpack 680).
        "feature:chriz-bg-modpack:component-680",
        // Christopher, 2026-11-27: disable Quick Loot during combat (Modpack 696).
        "feature:chriz-bg-modpack:component-696",
        // Christopher, 2026-12-04: Challenge Mode Wave 1 EEex runtime rules (Rebalance 370).
        "feature:chriz-bg-rebalance:component-370",
        // Christopher, 2026-12-15: Challenge Mode combat exit locks & dungeon pursuit (Rebalance 372).
        "feature:chriz-bg-rebalance:component-372",
        // Christopher, 2026-12-20: Challenge Mode once-per-spell scribing XP (Modpack 710).
        "feature:chriz-bg-modpack:component-710",
    ];
    let evaluate = |features: &[(&str, bool)]| {
        bridge
            .evaluate_build(&NormalizedSelection {
                platform: "windows".to_owned(),
                features: features
                    .iter()
                    .map(|(id, selected)| ((*id).to_owned(), *selected))
                    .collect(),
                inputs: Default::default(),
            })
            .expect("evaluate build")
    };

    let recommended = evaluate(&[]);
    let cm_view = recommended
        .view
        .groups
        .iter()
        .find(|group| group.id == "challenge-mode")
        .expect("challenge-mode view group");
    assert_eq!(cm_view.members, members);
    let cm_idx = recommended
        .groups
        .iter()
        .position(|group| group.id == "challenge-mode")
        .expect("challenge-mode group");
    let serialized = serde_json::to_value(&recommended).expect("serialize evaluation");
    assert_eq!(serialized["groups"][cm_idx]["state"], "on");
    assert_eq!(
        serialized["groups"][cm_idx]["available_members"],
        serde_json::json!(members)
    );
    assert_eq!(
        serialized["view"]["groups"][cm_idx]["title"],
        "Challenge Mode"
    );
    // The derived state never becomes a stored selection key.
    assert!(!recommended
        .normalized_selection
        .features
        .contains_key("challenge-mode"));

    let mixed = evaluate(&[(members[3], false)]);
    let serialized = serde_json::to_value(&mixed).expect("serialize evaluation");
    assert_eq!(serialized["groups"][cm_idx]["state"], "mixed");
    let expected_selected: Vec<&str> = members
        .iter()
        .copied()
        .filter(|member| *member != members[3])
        .collect();
    assert_eq!(
        serialized["groups"][cm_idx]["selected_members"],
        serde_json::json!(expected_selected)
    );
}

#[test]
fn manual_breakpoint_missing_from_selection_is_rejected_before_source_or_destination_work() {
    let bridge =
        NativeBridge::new(workspace_root().join("manifest"), "chris-recommended").with_flavor(&BG);
    let selection = NormalizedSelection {
        platform: "windows".into(),
        features: Default::default(),
        inputs: Default::default(),
    };
    let error = bridge
        .freeze_review_with_breakpoints(
            "Manual fixture",
            &selection,
            Path::new("unreachable-destination"),
            "missing-bg1",
            "missing-bg2",
            &[bg_engine::manual_checkpoint::ManualBreakpoint {
                run_id: "not-selected".into(),
                component: 900,
            }],
        )
        .unwrap_err();
    assert_eq!(error.code, "invalid_manual_breakpoint");
    assert!(error.message.contains("no longer selected"));
}

#[test]
fn destination_review_freezes_exact_server_side_inputs_and_is_single_use() {
    let (_temp, recipe) = recipe_with_profiles();
    let cache = recipe.parent().unwrap().join("cache");
    fs::create_dir(&cache).expect("create cache fixture");
    let bg1 = recipe.parent().unwrap().join("clean-bg1");
    let bg2 = recipe.parent().unwrap().join("clean-bg2");
    fs::create_dir(&bg1).expect("create BG1 fixture");
    fs::create_dir(&bg2).expect("create BG2 fixture");
    let destination = recipe.parent().unwrap().join("campaign");
    let canonical_destination = recipe
        .parent()
        .unwrap()
        .canonicalize()
        .unwrap()
        .join("campaign");
    let engine = Arc::new(FakeBridgeEngine::new(bg1.clone(), bg2.clone()));
    let bridge = NativeBridge::with_engine(recipe, "recommended", &cache, engine.clone());
    let selection = NormalizedSelection {
        platform: "windows".to_owned(),
        features: Default::default(),
        inputs: Default::default(),
    };

    let discovery = bridge.discover_games().expect("register discovered games");
    let checked = bridge
        .inspect_destination(
            &destination,
            &discovery.selected_bg1_id,
            &discovery.selected_bg2_id,
        )
        .expect("inspect destination");
    assert!(checked.safe);
    assert_eq!(
        checked.path,
        display_windows_path(&canonical_destination).unwrap()
    );

    let review = bridge
        .freeze_review(
            "Chriz Easy BG",
            &selection,
            &destination,
            &discovery.selected_bg1_id,
            &discovery.selected_bg2_id,
        )
        .expect("freeze review");
    assert_eq!(
        review.destination,
        display_windows_path(&canonical_destination).unwrap()
    );
    assert_eq!(review.game_labels.len(), 2);
    assert_eq!(review.review_token.len(), 64);
    assert_eq!(review.digest.len(), 64);

    let (event_tx, event_rx) = mpsc::channel::<RunEventEnvelope>();
    let started = bridge
        .start_build(&review.review_token, move |event| {
            let _ = event_tx.send(event);
        })
        .expect("start reviewed build");

    let first = event_rx
        .recv_timeout(Duration::from_secs(2))
        .expect("campaign started event");
    assert!(matches!(first.event, EngineEvent::CampaignStarted { .. }));
    assert_eq!(engine.installs.lock().unwrap().len(), 1);
    let installed = &engine.installs.lock().unwrap()[0];
    assert_eq!(installed.0.bg1, Some(bg1.canonicalize().unwrap()));
    assert_eq!(installed.0.bg2, bg2.canonicalize().unwrap());
    assert_eq!(installed.0.managed_root, canonical_destination);
    assert_eq!(installed.0.cache, cache.canonicalize().unwrap());
    assert_eq!(installed.1.managed_root, installed.0.managed_root);
    assert_eq!(installed.1.cache_root, installed.0.cache);
    engine.release_install();
    let mut events = vec![first];
    while events
        .last()
        .is_none_or(|event| !matches!(event.event, EngineEvent::CampaignFinished { .. }))
    {
        events.push(
            event_rx
                .recv_timeout(Duration::from_secs(2))
                .expect("next campaign event"),
        );
    }
    assert_eq!(events.len(), 3);
    assert_eq!(events[0].sequence_as_string, "1");
    assert_eq!(events[2].sequence_as_string, "3");
    assert!(events.iter().all(|event| event.run_id == started.run_id));
    let deadline = Instant::now() + Duration::from_secs(2);
    let snapshot = loop {
        let snapshot = bridge
            .get_run_snapshot(&started.run_id)
            .expect("read completed run snapshot");
        if snapshot.report.is_some() {
            break snapshot;
        }
        assert!(
            Instant::now() < deadline,
            "worker did not publish its report"
        );
        std::thread::sleep(Duration::from_millis(5));
    };
    assert_eq!(
        snapshot.report.expect("completed report").managed_root,
        PathBuf::from(display_windows_path(&canonical_destination).unwrap())
    );

    let reused = bridge.start_build(&review.review_token, |_| {});
    assert_eq!(reused.unwrap_err().code, "review_token_invalid");
}

#[test]
fn start_rejects_an_engine_identity_that_changed_after_review() {
    let (_temp, recipe) = recipe_with_profiles();
    let cache = recipe.parent().unwrap().join("cache");
    fs::create_dir(&cache).expect("create cache fixture");
    let bg1 = recipe.parent().unwrap().join("clean-bg1");
    let bg2 = recipe.parent().unwrap().join("clean-bg2");
    fs::create_dir(&bg1).expect("create BG1 fixture");
    fs::create_dir(&bg2).expect("create BG2 fixture");
    let destination = recipe.parent().unwrap().join("campaign");
    let engine = Arc::new(FakeBridgeEngine::new(bg1, bg2));
    let bridge = NativeBridge::with_engine(recipe, "recommended", &cache, engine.clone());
    let discovery = bridge.discover_games().expect("register discovered games");
    let review = bridge
        .freeze_review(
            "Chriz Easy BG",
            &NormalizedSelection {
                platform: "windows".to_owned(),
                features: Default::default(),
                inputs: Default::default(),
            },
            &destination,
            &discovery.selected_bg1_id,
            &discovery.selected_bg2_id,
        )
        .expect("freeze review");

    engine.change_review_identity();
    let error = bridge
        .start_build(&review.review_token, |_| {})
        .expect_err("changed engine identity must not start");

    assert_eq!(error.code, "review_changed");
    assert!(engine.installs.lock().unwrap().is_empty());
    assert_eq!(bridge.active_run_count(), 0);
}

#[test]
fn sequenced_event_sink_uses_string_sequences_and_ignores_a_dropped_listener() {
    let received = Arc::new(Mutex::new(Vec::<RunEventEnvelope>::new()));
    let copy = Arc::clone(&received);
    let sink = SequencedEventSink::new("run-fixture", move |event| {
        copy.lock().expect("event fixture lock").push(event);
    });

    sink.emit(EngineEvent::PhaseStarted {
        name: "main".to_owned(),
    });
    sink.emit(EngineEvent::CampaignFinished {
        install_id: "install-fixture".to_owned(),
    });

    let received = received.lock().unwrap();
    assert_eq!(received[0].run_id, "run-fixture");
    assert_eq!(received[0].sequence_as_string, "1");
    assert_eq!(received[1].sequence_as_string, "2");

    let dropped = SequencedEventSink::new("run-dropped", |_| {});
    dropped.emit(EngineEvent::Error {
        step_id: None,
        message: "renderer gone".to_owned(),
    });
}

#[test]
fn restart_lists_and_resumes_only_a_verified_indexed_campaign() {
    let (_temp, recipe) = recipe_with_profiles();
    let root = recipe.parent().unwrap().to_path_buf();
    let cache = recipe.parent().unwrap().join("cache");
    fs::create_dir(&cache).expect("create cache fixture");
    let app_data = root.join("app-data");
    let destination = root.join("campaign");
    publish_started_campaign(&app_data, &destination, &cache, "install-restart");
    let bg1 = root.join("clean-bg1");
    let bg2 = root.join("clean-bg2");
    fs::create_dir(&bg1).expect("create BG1 fixture");
    fs::create_dir(&bg2).expect("create BG2 fixture");
    let canonical_destination = destination.canonicalize().unwrap();
    let engine = Arc::new(FakeBridgeEngine::new(bg1, bg2));
    // This bridge is constructed only after the campaign/index already exist.
    let bridge = NativeBridge::with_engine_and_system(
        recipe,
        "recommended",
        &cache,
        app_data,
        engine.clone(),
        Arc::new(RecordingBridgeSystem::default()),
    );

    let cards = bridge.list_managed_installations().unwrap();
    assert_eq!(cards.len(), 1);
    assert_eq!(cards[0].id, "install-restart");
    // Legacy campaigns have no display-name sidecar; use their unique folder
    // label instead of making every incomplete installation look identical.
    assert_eq!(cards[0].name, "campaign");
    assert!(!cards[0].available);
    assert!(cards[0].resumable);
    assert_eq!(cards[0].receipt_path, None);
    assert_eq!(cards[0].launch_path, None);
    assert_eq!(cards[0].completed_at_millis, None);

    let (resume_tx, resume_rx) = mpsc::channel();
    let resumed = bridge
        .resume_build("install-restart", move |event| {
            let _ = resume_tx.send(event);
        })
        .expect("queue resume");
    let resumed_event = resume_rx
        .recv_timeout(Duration::from_secs(2))
        .expect("resumed campaign event");
    assert_eq!(resumed_event.run_id, resumed.run_id);
    assert!(matches!(
        resumed_event.event,
        EngineEvent::CampaignStarted { resumed: true, .. }
    ));
    assert_eq!(
        engine.resumes.lock().unwrap().as_slice(),
        &[("install-restart".to_owned(), canonical_destination)]
    );

    let unknown = bridge.resume_build("install-unknown", |_| {});
    assert_eq!(unknown.unwrap_err().code, "managed_install_unknown");
}

/// The download cache was deleted by hand or by the uninstaller. Interrupted and paused builds
/// keep their status and stay resumable, because resuming recreates the cache.
#[test]
fn a_deleted_download_cache_keeps_interrupted_and_paused_builds_resumable() {
    let (_temp, recipe) = recipe_with_profiles();
    let root = recipe.parent().unwrap().to_path_buf();
    let cache = root.join("cache");
    let app_data = root.join("app-data");
    publish_started_campaign(
        &app_data,
        &root.join("interrupted"),
        &cache,
        "install-interrupted",
    );
    let paused =
        publish_started_campaign(&app_data, &root.join("paused"), &cache, "install-paused");
    paused
        .append(SessionEvent::StepStarted {
            step_id: "checkpoint:manual-bg1-after-fixture".to_owned(),
            attempt: 1,
        })
        .unwrap();
    fs::rename(&cache, root.join("deleted-cache")).unwrap();
    let engine = Arc::new(FakeBridgeEngine::new(root.join("bg1"), root.join("bg2")));
    let bridge = NativeBridge::with_engine_and_system(
        recipe,
        "recommended",
        &cache,
        app_data,
        engine.clone(),
        Arc::new(RecordingBridgeSystem::default()),
    );

    let cards = bridge.list_managed_installations().unwrap();

    assert_eq!(cards.len(), 2);
    assert!(cards.iter().all(|card| card.resumable), "{cards:?}");
    let status = |id: &str| {
        cards
            .iter()
            .find(|card| card.id == id)
            .unwrap()
            .status
            .clone()
    };
    assert_eq!(
        status("install-interrupted"),
        "Build interrupted — ready to resume"
    );
    assert_eq!(status("install-paused"), "Paused for your mods");
    let (resume_tx, resume_rx) = mpsc::channel();
    bridge
        .resume_build("install-interrupted", move |event| {
            let _ = resume_tx.send(event);
        })
        .expect("queue resume");
    assert!(matches!(
        resume_rx
            .recv_timeout(Duration::from_secs(2))
            .expect("resumed campaign event")
            .event,
        EngineEvent::CampaignStarted { resumed: true, .. }
    ));
}

#[test]
fn restart_keeps_stale_and_fresh_copy_campaigns_visible_but_not_resumable() {
    let (_temp, recipe) = recipe_with_profiles();
    let root = recipe.parent().unwrap();
    let cache = root.join("cache");
    let app_data = root.join("app-data");
    let stale_root = root.join("stale-campaign");
    let sealed_root = root.join("sealed-campaign");
    fs::create_dir(&cache).unwrap();
    publish_started_campaign(&app_data, &stale_root, &cache, "install-stale-start");
    let sealed = publish_started_campaign(&app_data, &sealed_root, &cache, "install-sealed");
    sealed
        .append(SessionEvent::StepStarted {
            step_id: "stage:bg1".to_owned(),
            attempt: 1,
        })
        .unwrap();
    sealed
        .append(SessionEvent::FreshCopyRequired {
            step_id: "stage:bg1".to_owned(),
            attempt: 1,
            detail: "staged bytes changed".to_owned(),
        })
        .unwrap();
    fs::rename(&stale_root, root.join("stale-moved-away")).unwrap();
    let engine = Arc::new(FakeBridgeEngine::new(root.join("bg1"), root.join("bg2")));
    let bridge = NativeBridge::with_engine_and_system(
        recipe,
        "recommended",
        cache,
        app_data,
        engine,
        Arc::new(RecordingBridgeSystem::default()),
    );

    let cards = bridge.list_managed_installations().unwrap();

    assert_eq!(cards.len(), 2);
    assert!(cards.iter().all(|card| !card.available && !card.resumable));
    assert!(cards
        .iter()
        .any(|card| card.id == "install-stale-start" && card.status.contains("unavailable")));
    assert!(cards.iter().any(|card| card.id == "install-sealed"
        && card.status == "Needs attention — automatic resume unavailable"));
    assert_eq!(
        bridge
            .resume_build("install-stale-start", |_| {})
            .unwrap_err()
            .code,
        "managed_campaign_stale"
    );
    let sealed_error = bridge.resume_build("install-sealed", |_| {}).unwrap_err();
    assert_eq!(sealed_error.code, "managed_campaign_fresh_copy_required");
    assert_eq!(
        sealed_error.message,
        "That installation needs attention; automatic resume is unavailable."
    );
    assert_eq!(
        sealed_error.recovery_action,
        "Keep this folder unchanged and export diagnostics. A supervised targeted repair may be possible after the underlying problem is assessed and fixed."
    );
}

#[test]
fn start_returns_before_the_worker_finishes() {
    let (_temp, recipe) = recipe_with_profiles();
    let cache = recipe.parent().unwrap().join("cache");
    fs::create_dir(&cache).expect("create cache fixture");
    let bg1 = recipe.parent().unwrap().join("clean-bg1");
    let bg2 = recipe.parent().unwrap().join("clean-bg2");
    fs::create_dir(&bg1).expect("create BG1 fixture");
    fs::create_dir(&bg2).expect("create BG2 fixture");
    let destination = recipe.parent().unwrap().join("campaign");
    let engine = Arc::new(FakeBridgeEngine::new(bg1, bg2));
    let bridge = NativeBridge::with_engine(recipe, "recommended", &cache, engine.clone());
    let discovery = bridge.discover_games().expect("register discovered games");
    let review = bridge
        .freeze_review(
            "Chriz Easy BG",
            &NormalizedSelection {
                platform: "windows".to_owned(),
                features: Default::default(),
                inputs: Default::default(),
            },
            &destination,
            &discovery.selected_bg1_id,
            &discovery.selected_bg2_id,
        )
        .expect("freeze review");

    let started = bridge
        .start_build(&review.review_token, |_| {})
        .expect("queue build without waiting for completion");
    assert!(started.run_id.starts_with("run-"));
    assert_eq!(bridge.active_run_count(), 1);
    engine.release_install();
}

#[test]
fn destination_checks_use_registered_candidates_and_never_create_the_target() {
    let (_temp, recipe) = recipe_with_profiles();
    let cache = recipe.parent().unwrap().join("cache");
    fs::create_dir(&cache).expect("create cache fixture");
    let bg1 = recipe.parent().unwrap().join("clean-bg1");
    let bg2 = recipe.parent().unwrap().join("clean-bg2");
    fs::create_dir(&bg1).expect("create BG1 fixture");
    fs::create_dir(&bg2).expect("create BG2 fixture");
    let engine = Arc::new(FakeBridgeEngine::new(bg1.clone(), bg2));
    let bridge = NativeBridge::with_engine(recipe, "recommended", &cache, engine);
    let discovery = bridge.discover_games().expect("register discovered games");
    let missing_parent = cache.parent().unwrap().join("missing-games-parent");
    let untouched = missing_parent.join("never-created");

    let unknown =
        bridge.inspect_destination(&untouched, "unregistered-bg1", &discovery.selected_bg2_id);
    assert_eq!(unknown.unwrap_err().code, "game_candidate_unknown");
    assert!(!untouched.exists());
    assert!(!missing_parent.exists());

    let overlap = bridge.inspect_destination(
        &bg1.join("managed-copy"),
        &discovery.selected_bg1_id,
        &discovery.selected_bg2_id,
    );
    assert_eq!(overlap.unwrap_err().code, "destination_unsafe");
    assert!(!bg1.join("managed-copy").exists());

    let occupied = cache.parent().unwrap().join("occupied");
    fs::create_dir(&occupied).expect("create occupied destination");
    fs::write(occupied.join("existing.txt"), b"owned by somebody else")
        .expect("write occupied fixture");
    let occupied_inspected = bridge
        .inspect_destination(
            &occupied,
            &discovery.selected_bg1_id,
            &discovery.selected_bg2_id,
        )
        .expect("a folder with files gets a new folder inside it");
    assert!(occupied_inspected.safe);
    assert_eq!(occupied_inspected.title, "Ready to install");
    assert_eq!(
        occupied_inspected.path,
        display_windows_path(&occupied.canonicalize().unwrap().join("Chriz Easy BG")).unwrap()
    );
    assert_eq!(
        occupied_inspected.note.as_deref(),
        Some("This folder already has files, so CEBG installs into a new folder inside it.")
    );
    assert!(!occupied.join("Chriz Easy BG").exists());
    assert_eq!(
        fs::read(occupied.join("existing.txt")).unwrap(),
        b"owned by somebody else"
    );

    // Taken names, folders or files alike, are skipped.
    fs::create_dir(occupied.join("Chriz Easy BG")).unwrap();
    fs::write(occupied.join("Chriz Easy BG (2)"), b"a file").unwrap();
    let numbered = bridge
        .inspect_destination(
            &occupied,
            &discovery.selected_bg1_id,
            &discovery.selected_bg2_id,
        )
        .expect("the next free folder name");
    assert_eq!(
        numbered.path,
        display_windows_path(&occupied.canonicalize().unwrap().join("Chriz Easy BG (3)")).unwrap()
    );

    // A file is still no install folder.
    let file = cache.parent().unwrap().join("a-file");
    fs::write(&file, b"not a folder").unwrap();
    assert_eq!(
        bridge
            .inspect_destination(
                &file,
                &discovery.selected_bg1_id,
                &discovery.selected_bg2_id
            )
            .unwrap_err()
            .code,
        "destination_unsafe"
    );

    let inspected = bridge
        .inspect_destination(
            &untouched,
            &discovery.selected_bg1_id,
            &discovery.selected_bg2_id,
        )
        .expect("inspect nested missing destination");
    assert!(inspected.safe);
    assert_eq!(inspected.title, "Ready to install");
    assert!(inspected.detail.contains("will create this folder"));
    assert_eq!(inspected.note, None);
    assert!(!missing_parent.exists());
}

#[test]
fn a_steam_or_program_files_destination_warns_but_stays_usable() {
    let (_temp, recipe) = recipe_with_profiles();
    let cache = recipe.parent().unwrap().join("cache");
    fs::create_dir(&cache).expect("create cache fixture");
    let bg1 = recipe.parent().unwrap().join("clean-bg1");
    let bg2 = recipe.parent().unwrap().join("clean-bg2");
    fs::create_dir(&bg1).expect("create BG1 fixture");
    fs::create_dir(&bg2).expect("create BG2 fixture");
    let engine = Arc::new(FakeBridgeEngine::new(bg1, bg2));
    let bridge = NativeBridge::with_engine(recipe.clone(), "recommended", &cache, engine);
    let discovery = bridge.discover_games().expect("register discovered games");

    for folder in [
        "SteamLibrary/steamapps/common/Chriz Easy BG",
        "Program Files/Chriz Easy BG",
        "Program Files (x86)/Chriz Easy BG",
    ] {
        let destination = recipe.parent().unwrap().join(folder);
        let inspected = bridge
            .inspect_destination(
                &destination,
                &discovery.selected_bg1_id,
                &discovery.selected_bg2_id,
            )
            .unwrap_or_else(|error| panic!("{folder}: {error:?}"));
        assert!(inspected.safe, "{folder}");
        assert_eq!(inspected.title, "Ready to install");
        let note = inspected.note.expect("a warning about the folder");
        assert!(note.contains("Steam or Windows may change files"), "{note}");
        assert!(note.contains("a folder elsewhere is safer"), "{note}");
        assert!(inspected.detail.contains(&note), "{}", inspected.detail);
        assert!(!destination.exists());
    }
    let ordinary = bridge
        .inspect_destination(
            &recipe
                .parent()
                .unwrap()
                .join("Games/steam-free/Chriz Easy BG"),
            &discovery.selected_bg1_id,
            &discovery.selected_bg2_id,
        )
        .unwrap();
    assert_eq!(ordinary.note, None);
}

#[test]
fn a_folder_with_files_is_frozen_and_started_as_its_new_inner_folder() {
    let (_temp, recipe) = recipe_with_profiles();
    let cache = recipe.parent().unwrap().join("cache");
    fs::create_dir(&cache).expect("create cache fixture");
    let bg1 = recipe.parent().unwrap().join("clean-bg1");
    let bg2 = recipe.parent().unwrap().join("clean-bg2");
    fs::create_dir(&bg1).expect("create BG1 fixture");
    fs::create_dir(&bg2).expect("create BG2 fixture");
    let chosen = recipe.parent().unwrap().join("Games");
    fs::create_dir(&chosen).unwrap();
    fs::write(chosen.join("other game.txt"), b"the player's").unwrap();
    let engine = Arc::new(FakeBridgeEngine::new(bg1, bg2));
    let bridge = NativeBridge::with_engine(recipe, "recommended", &cache, engine.clone());
    let discovery = bridge.discover_games().expect("register discovered games");
    let inspected = bridge
        .inspect_destination(
            &chosen,
            &discovery.selected_bg1_id,
            &discovery.selected_bg2_id,
        )
        .unwrap();
    let inner = chosen.canonicalize().unwrap().join("Chriz Easy BG");
    assert_eq!(inspected.path, display_windows_path(&inner).unwrap());

    // The app freezes the path the inspection answered; the start re-inspects it unchanged.
    let review = bridge
        .freeze_review(
            "Chriz Easy BG",
            &NormalizedSelection {
                platform: "windows".to_owned(),
                features: Default::default(),
                inputs: Default::default(),
            },
            Path::new(&inspected.path),
            &discovery.selected_bg1_id,
            &discovery.selected_bg2_id,
        )
        .expect("freeze review");
    assert!(
        Path::new(&review.destination).ends_with("Games/Chriz Easy BG"),
        "{}",
        review.destination
    );
    bridge
        .start_build(&review.review_token, |_| {})
        .expect("start the frozen inner folder");
    engine.release_install();
    assert_eq!(
        fs::read(chosen.join("other game.txt")).unwrap(),
        b"the player's"
    );
}

#[test]
fn chosen_destinations_are_validated_and_cancelled_choices_are_noops() {
    let (_temp, recipe) = recipe_with_profiles();
    let cache = recipe.parent().unwrap().join("cache");
    fs::create_dir(&cache).expect("create cache fixture");
    let bg1 = recipe.parent().unwrap().join("clean-bg1");
    let bg2 = recipe.parent().unwrap().join("clean-bg2");
    fs::create_dir(&bg1).expect("create BG1 fixture");
    fs::create_dir(&bg2).expect("create BG2 fixture");
    let engine = Arc::new(FakeBridgeEngine::new(bg1, bg2));
    let bridge = NativeBridge::with_engine(recipe, "recommended", &cache, engine);
    let discovery = bridge.discover_games().expect("register discovered games");
    let destination = cache.parent().unwrap().join("chosen-campaign");
    let canonical_destination = cache
        .parent()
        .unwrap()
        .canonicalize()
        .unwrap()
        .join("chosen-campaign");

    assert_eq!(
        bridge
            .choose_destination_folder(
                None,
                "not-consulted-after-cancel",
                "not-consulted-after-cancel",
            )
            .expect("cancel folder choice"),
        None
    );
    let inspected = bridge
        .choose_destination_folder(
            Some(destination.clone()),
            &discovery.selected_bg1_id,
            &discovery.selected_bg2_id,
        )
        .expect("inspect chosen destination")
        .expect("chosen destination response");

    assert!(inspected.safe);
    assert_eq!(
        inspected.path,
        display_windows_path(&canonical_destination).unwrap()
    );
}

#[test]
fn manual_archive_selection_uses_only_the_trusted_recipe_identity_and_owned_cache_path() {
    let (temp, recipe) = recipe_with_profiles();
    let bytes = b"manual fixture archive";
    add_manual_artifact(&recipe, "manual-fixture", "manual-fixture.zip", bytes);
    let selected = temp.path().join("downloaded-under-an-arbitrary-name.zip");
    fs::write(&selected, bytes).expect("write selected archive");
    let bridge = NativeBridge::new(&recipe, "recommended");

    assert_eq!(
        bridge
            .supply_manual_archive("not-consulted-after-cancel", None)
            .expect("cancel manual archive choice"),
        None
    );
    let supplied = bridge
        .supply_manual_archive("manual-fixture", Some(selected.clone()))
        .expect("supply valid manual archive")
        .expect("manual archive response");

    assert_eq!(supplied.artifact_id, "manual-fixture");
    assert_eq!(supplied.filename, "manual-fixture.zip");
    assert_eq!(supplied.length, bytes.len() as u64);
    assert_eq!(
        fs::read(temp.path().join(".chriz-cache/manual/manual-fixture.zip"))
            .expect("read published manual archive"),
        bytes
    );
    assert_eq!(fs::read(selected).expect("read original selection"), bytes);

    // A newer file than the reviewed one, which once was refused, is published as chosen.
    let newer = temp.path().join("manual-fixture-newer.zip");
    fs::write(&newer, b"a newer manual fixture archive").unwrap();
    let supplied = bridge
        .supply_manual_archive("manual-fixture", Some(newer))
        .expect("supply a newer manual archive")
        .expect("manual archive response");
    assert_eq!(
        supplied.length,
        b"a newer manual fixture archive".len() as u64
    );
    assert_eq!(
        fs::read(temp.path().join(".chriz-cache/manual/manual-fixture.zip")).unwrap(),
        b"a newer manual fixture archive"
    );
    assert_eq!(
        bridge
            .supply_manual_archive("not-a-recipe-artifact", Some(temp.path().join("missing")))
            .expect_err("unknown artifact must fail")
            .code,
        "manual_archive_unknown"
    );
}

#[test]
fn manual_picker_filter_accepts_each_declared_archive_kind_without_executing_sfx_bytes() {
    let (temp, recipe) = recipe_with_profiles();
    let sfx_bytes = b"synthetic executable-framed fixture; never execute";
    add_manual_artifact(&recipe, "manual-zip", "manual.zip", b"zip");
    add_manual_artifact(&recipe, "manual-iemod", "manual.iemod", b"iemod");
    set_artifact_archive_kind(&recipe, "manual-iemod", "iemod");
    add_manual_artifact(&recipe, "manual-sfx", "manual.exe", sfx_bytes);
    set_artifact_archive_kind(&recipe, "manual-sfx", "self-extracting-rar");
    let selected = temp.path().join("official-windows-sfx.exe");
    fs::write(&selected, sfx_bytes).unwrap();
    let bridge = NativeBridge::new(&recipe, "recommended");

    assert_eq!(
        bridge
            .manual_archive_filter_extensions("manual-zip")
            .unwrap(),
        vec!["zip", "iemod", "exe", "rar", "7z"]
    );
    assert_eq!(
        bridge
            .manual_archive_filter_extensions("manual-iemod")
            .unwrap(),
        vec!["iemod", "zip", "exe", "rar", "7z"]
    );
    assert_eq!(
        bridge
            .manual_archive_filter_extensions("manual-sfx")
            .unwrap(),
        vec!["exe", "zip", "iemod", "rar", "7z"]
    );
    let supplied = bridge
        .supply_manual_archive("manual-sfx", Some(selected))
        .unwrap()
        .unwrap();
    assert_eq!(supplied.filename, "manual.exe");
    assert_eq!(supplied.length, sfx_bytes.len() as u64);
    assert_eq!(
        fs::read(temp.path().join(".chriz-cache/manual/manual.exe")).unwrap(),
        sfx_bytes
    );
}

#[test]
fn manual_download_inspection_is_selection_scoped_deduped_read_only_and_accepts_a_newer_file() {
    let (temp, recipe) = recipe_with_profiles();
    let expected = b"exact manual fixture";
    make_eefixpack_manual(&recipe, "eefix-official.zip", expected);
    add_manual_artifact(&recipe, "unused-manual", "unused.zip", b"unused");
    let cache = temp.path().join("manual-cache");
    let bridge = NativeBridge::with_engine(
        &recipe,
        "recommended",
        &cache,
        Arc::new(FakeBridgeEngine::new(
            temp.path().join("bg1"),
            temp.path().join("bg2"),
        )),
    );
    let selection = NormalizedSelection {
        platform: "windows".to_owned(),
        features: Default::default(),
        inputs: Default::default(),
    };

    let missing = bridge.inspect_manual_downloads(&selection).unwrap();
    assert_eq!(missing.len(), 1, "two resolved runs share one artifact");
    assert_eq!(missing[0].artifact_id, "eefixpack");
    assert_eq!(missing[0].mod_ids, vec!["eefixpack"]);
    assert_eq!(missing[0].title, "EE Fixpack");
    assert_eq!(missing[0].filename, "eefix-official.zip");
    assert_eq!(missing[0].length, expected.len() as u64);
    assert!(!missing[0].ready);
    assert!(missing[0]
        .detail
        .as_deref()
        .unwrap()
        .contains("not been supplied"));
    assert!(!cache.exists(), "inspection must not create the cache");

    let cached = cache.join("manual/eefix-official.zip");
    fs::create_dir_all(cached.parent().unwrap()).unwrap();
    // A different file, for example a newer version, once blocked the installation; now it is
    // ready and installed as chosen, with a note that says so.
    for different in [b"short".to_vec(), vec![b'x'; expected.len()]] {
        fs::write(&cached, &different).unwrap();
        let chosen = bridge.inspect_manual_downloads(&selection).unwrap();
        assert!(chosen[0].ready);
        let note = chosen[0].detail.as_deref().unwrap();
        assert!(note.contains("differs from the reviewed version"), "{note}");
        assert!(
            note.contains(&format!("{} bytes", different.len())),
            "{note}"
        );
    }

    fs::write(&cached, expected).unwrap();
    let ready = bridge.inspect_manual_downloads(&selection).unwrap();
    assert!(ready[0].ready);
    assert_eq!(ready[0].detail, None);
    assert_eq!(fs::read(&cached).unwrap(), expected);
}

#[test]
fn freeze_and_start_recheck_manual_readiness_before_a_worker_can_start() {
    let (temp, recipe) = recipe_with_profiles();
    let expected = b"exact manual fixture";
    make_eefixpack_manual(&recipe, "eefix-official.zip", expected);
    let cache = temp.path().join("cache");
    let bg1 = temp.path().join("clean-bg1");
    let bg2 = temp.path().join("clean-bg2");
    fs::create_dir(&bg1).unwrap();
    fs::create_dir(&bg2).unwrap();
    let engine = Arc::new(FakeBridgeEngine::new(bg1, bg2));
    let bridge = NativeBridge::with_engine(&recipe, "recommended", &cache, engine.clone());
    let selection = NormalizedSelection {
        platform: "windows".to_owned(),
        features: Default::default(),
        inputs: Default::default(),
    };

    let error = bridge
        .freeze_review(
            "CEBG",
            &selection,
            &temp.path().join("campaign"),
            "unused-bg1",
            "unused-bg2",
        )
        .unwrap_err();
    assert_eq!(error.code, "manual_download_required");
    assert_eq!(bridge.active_run_count(), 0);
    assert!(engine.installs.lock().unwrap().is_empty());
    assert!(
        !cache.exists(),
        "missing-manual freeze must not initialize cache directories"
    );

    let selected = temp.path().join("selected.zip");
    fs::write(&selected, expected).unwrap();
    bridge
        .supply_manual_archive("eefixpack", Some(selected))
        .unwrap();
    let discovery = bridge.discover_games().unwrap();
    let review = bridge
        .freeze_review(
            "CEBG",
            &selection,
            &temp.path().join("campaign"),
            &discovery.selected_bg1_id,
            &discovery.selected_bg2_id,
        )
        .unwrap();
    fs::remove_file(cache.join("manual/eefix-official.zip")).unwrap();

    let error = bridge
        .start_build(&review.review_token, |_| {})
        .unwrap_err();
    assert_eq!(error.code, "manual_download_required");
    assert_eq!(bridge.active_run_count(), 0);
    assert!(engine.installs.lock().unwrap().is_empty());
}

#[test]
fn build_controls_are_scoped_to_the_named_active_run() {
    let (_temp, recipe) = recipe_with_profiles();
    let cache = recipe.parent().unwrap().join("cache");
    fs::create_dir(&cache).expect("create cache fixture");
    let bg1 = recipe.parent().unwrap().join("clean-bg1");
    let bg2 = recipe.parent().unwrap().join("clean-bg2");
    fs::create_dir(&bg1).expect("create BG1 fixture");
    fs::create_dir(&bg2).expect("create BG2 fixture");
    let destination = recipe.parent().unwrap().join("campaign");
    let engine = Arc::new(FakeBridgeEngine::new(bg1, bg2));
    let bridge = NativeBridge::with_engine(recipe, "recommended", &cache, engine.clone());
    let discovery = bridge.discover_games().expect("register discovered games");
    let review = bridge
        .freeze_review(
            "Chriz Easy BG",
            &NormalizedSelection {
                platform: "windows".to_owned(),
                features: Default::default(),
                inputs: Default::default(),
            },
            &destination,
            &discovery.selected_bg1_id,
            &discovery.selected_bg2_id,
        )
        .expect("freeze review");
    let (tx, rx) = mpsc::channel();
    let started = bridge
        .start_build(&review.review_token, move |event| {
            let _ = tx.send(event);
        })
        .expect("start build");
    rx.recv_timeout(Duration::from_secs(2))
        .expect("campaign started");

    bridge
        .continue_waiting(&started.run_id)
        .expect("continue named run");
    assert_eq!(
        bridge.pause_run("run-not-active").unwrap_err().code,
        "run_unknown"
    );
    bridge.pause_run(&started.run_id).expect("pause named run");
    assert_eq!(
        bridge
            .get_run_snapshot(&started.run_id)
            .expect("read pausing snapshot")
            .status,
        "pausing"
    );
    assert_eq!(
        bridge.cancel_run("run-not-active").unwrap_err().code,
        "run_unknown"
    );
    bridge
        .cancel_run(&started.run_id)
        .expect("cancel named run");
    engine.release_install();
    while bridge.active_run_count() != 0 {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(
        engine.controls.lock().unwrap().as_slice(),
        &[RunnerControl::ContinueWaiting, RunnerControl::Cancel]
    );
}

#[test]
fn managed_actions_reload_only_the_exact_available_registry_identity() {
    let (_temp, recipe) = recipe_with_profiles();
    let root = recipe.parent().unwrap();
    let cache = root.join("cache");
    let app_data = root.join("app-data");
    let managed = root.join("managed-campaign");
    fs::create_dir(&cache).unwrap();
    publish_started_campaign(&app_data, &managed, &cache, "install-task23");
    publish_managed_install(&app_data, &managed, "install-task23");
    let engine = Arc::new(FakeBridgeEngine::new(root.join("bg1"), root.join("bg2")));
    let system = Arc::new(RecordingBridgeSystem::default());

    // A fresh bridge instance simulates reopening the application after installation.
    let bridge = NativeBridge::with_engine_and_system(
        recipe,
        "recommended",
        cache,
        app_data,
        engine.clone(),
        system.clone(),
    );
    let cards = bridge.list_managed_installations().unwrap();
    assert_eq!(cards.len(), 1);
    assert_eq!(cards[0].id, "install-task23");
    assert!(cards[0].available);
    assert!(!cards[0].resumable);
    assert!(cards[0].receipt_path.is_some());
    assert_eq!(cards[0].status, "Ready to play");

    let canonical_managed = managed.canonicalize().unwrap();
    assert_eq!(
        cards[0].path,
        display_windows_path(&canonical_managed).unwrap()
    );
    let expected_receipt =
        display_windows_path(&canonical_managed.join(".chriz/install-receipt.json")).unwrap();
    assert_eq!(
        cards[0].receipt_path.as_deref(),
        Some(expected_receipt.as_str())
    );
    let expected_launch =
        display_windows_path(&canonical_managed.join("game/InfinityLoader.exe")).unwrap();
    assert_eq!(
        cards[0].launch_path.as_deref(),
        Some(expected_launch.as_str())
    );
    assert!(!cards[0]
        .launch_path
        .as_deref()
        .unwrap()
        .starts_with(r"\\?\"));
    assert_eq!(cards[0].completed_at_millis, Some(1));
    let save_root = managed.parent().unwrap().join("saves");
    let expected_profile = display_windows_path(&save_root).unwrap();
    assert_eq!(
        cards[0].profile_path.as_deref(),
        Some(expected_profile.as_str())
    );

    bridge.launch_install("install-task23", false).unwrap();
    bridge.open_install_folder("install-task23").unwrap();
    bridge.open_profile_folder("install-task23").unwrap();
    assert_eq!(
        system.launches.lock().unwrap().as_slice(),
        &[(
            canonical_managed.join("game/InfinityLoader.exe"),
            canonical_managed.join("game"),
        )]
    );
    assert_eq!(
        system.folders.lock().unwrap().as_slice(),
        &[canonical_managed, save_root]
    );
    assert_eq!(
        engine.profile_folders.lock().unwrap().as_slice(),
        ["install-task23"]
    );
    assert_eq!(
        bridge
            .launch_install("not-a-registry-id", false)
            .unwrap_err()
            .code,
        "managed_install_unknown"
    );
}

struct RadarLaunchFixture {
    _temp: TempDir,
    managed: PathBuf,
    bridge: NativeBridge,
    engine: Arc<FakeBridgeEngine>,
    system: Arc<RecordingBridgeSystem>,
}

impl RadarLaunchFixture {
    fn new() -> Self {
        let (temp, recipe) = recipe_with_profiles();
        let root = temp.path();
        let cache = root.join("cache");
        let app_data = root.join("app-data");
        let managed = root.join("radar-campaign");
        fs::create_dir(&cache).unwrap();
        publish_started_campaign(&app_data, &managed, &cache, "radar-fixture");
        publish_managed_install(&app_data, &managed, "radar-fixture");
        let system = Arc::new(RecordingBridgeSystem::default());
        let engine = Arc::new(FakeBridgeEngine::new(root.join("bg1"), root.join("bg2")));
        let bridge = NativeBridge::with_engine_and_system(
            recipe,
            "recommended",
            cache,
            app_data,
            engine.clone(),
            system.clone(),
        );
        Self {
            _temp: temp,
            managed: managed.canonicalize().unwrap(),
            bridge,
            engine,
            system,
        }
    }

    fn receipt(&self) -> PathBuf {
        self.managed.join(".chriz/addons/bg-radar-overlay.json")
    }

    fn install_radar(&self) {
        let directory = self.managed.join("game/BG Radar Overlay");
        fs::create_dir_all(&directory).unwrap();
        fs::create_dir_all(self.receipt().parent().unwrap()).unwrap();
        let mut files = Vec::new();
        // These are inert bytes. Every process launch remains behind RecordingBridgeSystem.
        for (path, bytes) in [
            ("BG Radar Overlay.exe", b"fake Radar executable".as_slice()),
            ("resources.pak", b"fake Radar resources".as_slice()),
        ] {
            fs::write(directory.join(path), bytes).unwrap();
            files.push(json!({
                "path": path,
                "length": bytes.len(),
                "sha256": sha256_bytes(bytes),
            }));
        }
        fs::write(
            self.receipt(),
            serde_json::to_vec(&json!({
                "schema": 1,
                "repository": "tapahob/BG2RadarOverlay",
                "install_directory": "BG Radar Overlay",
                "installed_at_unix_seconds": 1,
                "release": {
                    "release_id": 1,
                    "tag": "2.5.2.0",
                    "published_at": "2026-09-08T11:07:15Z",
                    "asset_id": 1,
                    "asset_name": "BG.Radar.Overlay.2.5.2.0.7z",
                    "asset_url": "https://github.com/tapahob/BG2RadarOverlay/releases/download/2.5.2.0/BG.Radar.Overlay.2.5.2.0.7z",
                    "asset_length": 100,
                    "sha256": "ab".repeat(32),
                },
                "files": files,
            }))
            .unwrap(),
        )
        .unwrap();
    }

    fn assert_game_launched_once(&self) {
        assert_eq!(
            self.system.launches.lock().unwrap().as_slice(),
            &[(
                self.managed.join("game/InfinityLoader.exe"),
                self.managed.join("game"),
            )],
        );
    }
}

#[test]
fn launch_brings_game_settings_up_to_date_and_never_blocks_playing() {
    for (outcome, expected) in [
        (
            Ok(true),
            json!({"state": "updated", "technicalDetail": null}),
        ),
        (
            Err("Baldur.lua is not UTF-8; left unchanged".to_owned()),
            json!({"state": "failed", "technicalDetail": "Baldur.lua is not UTF-8; left unchanged"}),
        ),
    ] {
        let fixture = RadarLaunchFixture::new();
        *fixture.engine.profile_repair_result.lock().unwrap() = outcome;
        assert!(fixture
            .bridge
            .launch_install("not-a-registry-id", false)
            .is_err());
        assert!(fixture.engine.profile_repairs.lock().unwrap().is_empty());

        let result = fixture
            .bridge
            .launch_install("radar-fixture", false)
            .unwrap();
        assert_eq!(
            serde_json::to_value(result).unwrap()["gameSettings"],
            expected
        );
        assert_eq!(
            fixture.engine.profile_repairs.lock().unwrap().as_slice(),
            ["radar-fixture"]
        );
        fixture.assert_game_launched_once();
    }
}

#[test]
fn radar_launch_opt_out_ignores_even_an_invalid_radar_installation() {
    let fixture = RadarLaunchFixture::new();
    fixture.install_radar();
    fs::write(
        fixture.receipt(),
        b"invalid receipt must not affect playing without Radar",
    )
    .unwrap();
    let result = fixture
        .bridge
        .launch_install("radar-fixture", false)
        .unwrap();
    assert_eq!(
        serde_json::to_value(result).unwrap(),
        json!({
            "installId": "radar-fixture",
            "radar": {"state": "not-requested", "detail": null, "technicalDetail": null},
            "gameSettings": {"state": "unchanged", "technicalDetail": null},
            "gameLog": {"state": "not-enabled", "technicalDetail": null},
        }),
    );
    fixture.assert_game_launched_once();
    assert!(fixture.system.radar_launches.lock().unwrap().is_empty());
}

#[test]
fn radar_launch_opt_in_starts_only_the_verified_overlay_after_the_game() {
    let fixture = RadarLaunchFixture::new();
    fixture.install_radar();
    let result = fixture
        .bridge
        .launch_install("radar-fixture", true)
        .unwrap();
    assert_eq!(
        serde_json::to_value(result).unwrap(),
        json!({
            "installId": "radar-fixture",
            "radar": {"state": "started", "detail": null, "technicalDetail": null},
            "gameSettings": {"state": "unchanged", "technicalDetail": null},
            "gameLog": {"state": "not-enabled", "technicalDetail": null},
        }),
    );
    fixture.assert_game_launched_once();
    assert_eq!(
        fixture.system.radar_launches.lock().unwrap().as_slice(),
        &[(
            fixture
                .managed
                .join("game/BG Radar Overlay/BG Radar Overlay.exe"),
            fixture.managed.join("game/BG Radar Overlay"),
        )],
    );
}

#[test]
fn radar_launch_consent_cancellation_leaves_a_successful_game_launch_and_visible_notice() {
    let fixture = RadarLaunchFixture::new();
    fixture.install_radar();
    *fixture.system.radar_launch_result.lock().unwrap() = Some(Ok(RadarProcessOutcome::Cancelled));
    let result = fixture
        .bridge
        .launch_install("radar-fixture", true)
        .unwrap();
    assert_eq!(result.radar.state, RadarLaunchState::Cancelled);
    assert!(result
        .radar
        .detail
        .as_deref()
        .unwrap()
        .contains("cancelled"));
    assert!(result
        .radar
        .technical_detail
        .as_deref()
        .unwrap()
        .contains("ERROR_CANCELLED"));
    fixture.assert_game_launched_once();
    assert_eq!(fixture.system.radar_launches.lock().unwrap().len(), 1);
}

#[test]
fn radar_launch_failure_is_nonfatal_and_preserves_the_actual_error() {
    let fixture = RadarLaunchFixture::new();
    fixture.install_radar();
    *fixture.system.radar_launch_result.lock().unwrap() =
        Some(Err("mock Windows launch failure 5".to_owned()));
    let result = fixture
        .bridge
        .launch_install("radar-fixture", true)
        .unwrap();
    assert_eq!(result.radar.state, RadarLaunchState::Failed);
    assert!(result
        .radar
        .detail
        .as_deref()
        .unwrap()
        .contains("Windows could not start"));
    assert_eq!(
        result.radar.technical_detail.as_deref(),
        Some("mock Windows launch failure 5")
    );
    fixture.assert_game_launched_once();
}

#[test]
fn radar_launch_missing_installation_produces_a_warning_not_a_game_failure() {
    let fixture = RadarLaunchFixture::new();
    let result = fixture
        .bridge
        .launch_install("radar-fixture", true)
        .unwrap();
    assert_eq!(result.radar.state, RadarLaunchState::Failed);
    assert!(result
        .radar
        .detail
        .as_deref()
        .unwrap()
        .contains("Install BG Radar Overlay"));
    assert!(result.radar.technical_detail.is_some());
    fixture.assert_game_launched_once();
    assert!(fixture.system.radar_launches.lock().unwrap().is_empty());
}

#[test]
fn radar_launch_checks_all_receipted_files_before_calling_windows() {
    for remove_file in [false, true] {
        let fixture = RadarLaunchFixture::new();
        fixture.install_radar();
        let resource = fixture.managed.join("game/BG Radar Overlay/resources.pak");
        if remove_file {
            fs::remove_file(resource).unwrap();
        } else {
            // Same length as the original: this must fail the digest check, not only size.
            fs::write(resource, b"FAKE Radar resources").unwrap();
        }
        let result = fixture
            .bridge
            .launch_install("radar-fixture", true)
            .unwrap();
        assert_eq!(result.radar.state, RadarLaunchState::Failed);
        assert!(result
            .radar
            .detail
            .as_deref()
            .unwrap()
            .contains("files are missing or changed"));
        assert!(result
            .radar
            .technical_detail
            .as_deref()
            .unwrap()
            .contains("integrity checks"));
        fixture.assert_game_launched_once();
        assert!(fixture.system.radar_launches.lock().unwrap().is_empty());
    }
}

#[test]
fn radar_launch_status_error_is_visible_and_does_not_fail_the_game() {
    let fixture = RadarLaunchFixture::new();
    fixture.install_radar();
    fs::write(fixture.receipt(), b"invalid receipt").unwrap();
    let result = fixture
        .bridge
        .launch_install("radar-fixture", true)
        .unwrap();
    assert_eq!(result.radar.state, RadarLaunchState::Failed);
    assert!(result
        .radar
        .detail
        .as_deref()
        .unwrap()
        .contains("could not verify"));
    assert!(result
        .radar
        .technical_detail
        .as_deref()
        .unwrap()
        .contains("invalid Radar Overlay receipt"));
    fixture.assert_game_launched_once();
    assert!(fixture.system.radar_launches.lock().unwrap().is_empty());
}

#[test]
fn radar_launch_game_failure_stays_an_error_and_does_not_start_radar() {
    let fixture = RadarLaunchFixture::new();
    fixture.install_radar();
    *fixture.system.launch_error.lock().unwrap() = Some("mock game launch failure".to_owned());
    let error = fixture
        .bridge
        .launch_install("radar-fixture", true)
        .unwrap_err();
    assert_eq!(error.code, "managed_launch_failed");
    assert!(fixture.system.radar_launches.lock().unwrap().is_empty());
}

/// InfinityLoader's settings as EEex installs them, shortened: the game writes no log.
const LOADER_INI: &str = "[General]\r\nExeNames=Baldur.exe\r\nLogFile=\r\nLuaLibrary=lua51.dll\r\n";

#[test]
fn game_log_switch_changes_only_the_loader_setting_of_an_available_installation() {
    let fixture = RadarLaunchFixture::new();
    let game = fixture.managed.join("game");
    let ini = game.join("InfinityLoader.ini");
    fs::write(&ini, LOADER_INI).unwrap();
    let display = |name: &str| display_windows_path(&game.join(name)).unwrap();
    let missing = |name: &str| {
        json!({"path": display(name), "state": "missing", "sizeBytes": null,
            "modifiedAtMillis": null, "detail": null})
    };

    let status = fixture.bridge.game_log_status("radar-fixture").unwrap();
    assert_eq!(
        serde_json::to_value(&status).unwrap(),
        json!({
            "installId": "radar-fixture",
            "setting": "off",
            "detail": null,
            "log": missing("InfinityLoader.log"),
            "previousLog": missing("InfinityLoader-previous.log"),
            "crashFolder": display("InfinityLoader_Crash"),
            "crashReports": 0,
        }),
    );
    assert!(!status.crash_folder.starts_with(r"\\?\"));

    let enabled = fixture.bridge.set_game_log("radar-fixture", true).unwrap();
    assert_eq!(enabled.setting, GameLogSetting::On);
    assert_eq!(
        fs::read_to_string(&ini).unwrap(),
        LOADER_INI.replace("LogFile=", "LogFile=InfinityLoader.log")
    );
    let disabled = fixture.bridge.set_game_log("radar-fixture", false).unwrap();
    assert_eq!(disabled.setting, GameLogSetting::Off);
    assert_eq!(fs::read_to_string(&ini).unwrap(), LOADER_INI);

    // Never while a build, update or removal runs, and only for a registered installation.
    let update = fixture.bridge.begin_app_update().unwrap();
    assert_eq!(
        fixture
            .bridge
            .set_game_log("radar-fixture", true)
            .unwrap_err()
            .code,
        "update_busy"
    );
    drop(update);
    for error in [
        fixture
            .bridge
            .set_game_log("not-a-registry-id", true)
            .unwrap_err(),
        fixture
            .bridge
            .game_log_status("not-a-registry-id")
            .unwrap_err(),
    ] {
        assert_eq!(error.code, "managed_install_unknown");
    }
    assert_eq!(fs::read_to_string(&ini).unwrap(), LOADER_INI);
    let mut names = fs::read_dir(&game)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect::<Vec<_>>();
    names.sort();
    assert_eq!(names, ["InfinityLoader.exe", "InfinityLoader.ini"]);
}

#[test]
fn launch_keeps_the_last_game_log_first_and_never_fails_because_of_it() {
    let fixture = RadarLaunchFixture::new();
    let game = fixture.managed.join("game");
    fs::write(
        game.join("InfinityLoader.ini"),
        LOADER_INI.replace("LogFile=", "LogFile=InfinityLoader.log"),
    )
    .unwrap();
    fs::write(game.join("InfinityLoader.log"), b"last session").unwrap();

    // The log is kept before Windows starts the game, so even a failed start keeps it.
    *fixture.system.launch_error.lock().unwrap() = Some("mock game launch failure".to_owned());
    assert_eq!(
        fixture
            .bridge
            .launch_install("radar-fixture", false)
            .unwrap_err()
            .code,
        "managed_launch_failed"
    );
    assert_eq!(
        fs::read(game.join("InfinityLoader-previous.log")).unwrap(),
        b"last session"
    );
    *fixture.system.launch_error.lock().unwrap() = None;
    let result = fixture
        .bridge
        .launch_install("radar-fixture", false)
        .unwrap();
    assert_eq!(
        serde_json::to_value(result).unwrap()["gameLog"],
        json!({"state": "kept", "technicalDetail": null}),
    );

    // A log that cannot be kept is reported, and the game still starts.
    fs::remove_file(game.join("InfinityLoader-previous.log")).unwrap();
    fs::create_dir(game.join("InfinityLoader-previous.log")).unwrap();
    let result = fixture
        .bridge
        .launch_install("radar-fixture", false)
        .unwrap();
    assert_eq!(result.game_log.state, GameLogLaunchState::Failed);
    let detail = result.game_log.technical_detail.unwrap();
    assert!(detail.contains("InfinityLoader-previous.log"), "{detail}");
    assert!(!detail.contains(r"\\?\"), "{detail}");
    assert_eq!(fixture.system.launches.lock().unwrap().len(), 3);
}

#[test]
fn installation_removal_requires_native_confirmation_and_refuses_busy_or_changed_identity() {
    let (_temp, recipe) = recipe_with_profiles();
    let root = recipe.parent().unwrap().to_path_buf();
    let cache = root.join("cache");
    let app_data = root.join("app-data");
    let managed = root.join("remove-fixture");
    fs::create_dir(&cache).unwrap();
    publish_started_campaign(&app_data, &managed, &cache, "remove-one");
    let moved = root.join("moved-fixture");
    fs::rename(&managed, &moved).unwrap();
    let system = Arc::new(RecordingBridgeSystem::default());
    let bridge = NativeBridge::with_engine_and_system(
        recipe,
        "recommended",
        cache,
        app_data.clone(),
        Arc::new(FakeBridgeEngine::new(root.join("bg1"), root.join("bg2"))),
        system.clone(),
    );
    assert!(bridge.preview_installation_removal("unknown-id").is_err());
    assert!(bridge
        .remove_installation("remove-one", "forged-token")
        .is_err());
    let preview = bridge.preview_installation_removal("remove-one").unwrap();
    assert_eq!(serde_json::to_value(&preview).unwrap()["action"], "forget");
    assert!(preview.approximate_size_bytes.is_none());
    assert!(app_data.join("managed-campaigns/remove-one.json").exists()); // Cancel means no execute.
    assert!(bridge
        .remove_installation("different-install", &preview.confirmation_token)
        .is_err());
    let preview = bridge.preview_installation_removal("remove-one").unwrap();
    let busy = bridge.begin_app_update().unwrap();
    assert!(bridge
        .remove_installation("remove-one", &preview.confirmation_token)
        .is_err());
    assert!(bridge.preview_installation_removal("remove-one").is_err());
    assert!(bridge.launch_install("remove-one", false).is_err());
    drop(busy);
    fs::create_dir(&managed).unwrap();
    assert!(bridge
        .remove_installation("remove-one", &preview.confirmation_token)
        .is_err());
    fs::remove_dir(&managed).unwrap();
    let confirmed = bridge.preview_installation_removal("remove-one").unwrap();
    bridge
        .remove_installation("remove-one", &confirmed.confirmation_token)
        .unwrap();
    assert!(bridge.list_managed_installations().unwrap().is_empty());
    assert!(moved.join(".chriz/ledger/0000000000.json").is_file());
    assert!(bridge
        .remove_installation("remove-one", &confirmed.confirmation_token)
        .is_err());
}

#[test]
fn installation_removal_size_is_advisory_and_does_not_change_confirmation_identity() {
    isolated_documents();
    let (_temp, recipe) = recipe_with_profiles();
    let root = recipe.parent().unwrap().to_path_buf();
    let cache = root.join("cache");
    let app_data = root.join("app-data");
    let managed = root.join("remove-size-fixture");
    let sources = root.join("source-games");
    fs::create_dir(&sources).unwrap();
    fs::write(sources.join("original"), [0; 500]).unwrap();
    let payload = serde_json::to_vec(&serde_json::json!({
        "bg1": { "root": sources.canonicalize().unwrap() },
        "bg2": { "root": sources.canonicalize().unwrap() }
    }))
    .unwrap();
    publish_started_campaign_with_payload(&app_data, &managed, &cache, "remove-size", payload);
    let bridge = NativeBridge::with_engine_and_system(
        recipe,
        "recommended",
        cache.clone(),
        app_data.clone(),
        Arc::new(FakeBridgeEngine::new(root.join("bg1"), root.join("bg2"))),
        Arc::new(RecordingBridgeSystem::default()),
    );
    let plan = bg_engine::removal::preview(&app_data, "remove-size").unwrap();
    let original = bridge.preview_installation_removal("remove-size").unwrap();
    let original_bytes = original
        .approximate_size_bytes
        .as_ref()
        .unwrap()
        .parse::<u64>()
        .unwrap();
    assert!(original_bytes > 0);
    assert_eq!(
        serde_json::to_value(&original).unwrap()["approximateSizeBytes"],
        original_bytes.to_string()
    );
    fs::create_dir(managed.join("game")).unwrap();
    fs::write(managed.join("game/changed-log"), [0; 123]).unwrap();
    let updated = bridge.preview_installation_removal("remove-size").unwrap();
    assert_eq!(
        updated.approximate_size_bytes,
        Some((original_bytes + 123).to_string())
    );
    assert_eq!(
        bg_engine::removal::preview(&app_data, "remove-size").unwrap(),
        plan
    );
    // The original confirmation remains valid when only file sizes change.
    bridge
        .remove_installation("remove-size", &original.confirmation_token)
        .unwrap();
    assert!(!managed.exists());
    assert!(sources.join("original").is_file());
    assert!(cache.is_dir());
}

#[test]
fn installation_removal_names_and_deletes_a_saved_game_profile_the_game_never_used() {
    isolated_documents();
    let (_temp, recipe) = recipe_with_profiles();
    let root = recipe.parent().unwrap().to_path_buf();
    let cache = root.join("cache");
    let app_data = root.join("app-data");
    let managed = root.join("remove-profile-fixture");
    let sources = [root.join("bg1-source"), root.join("bg2-source")];
    for source in &sources {
        fs::create_dir(source).unwrap();
    }
    let payload = serde_json::to_vec(&json!({
        "bg1": { "root": sources[0].canonicalize().unwrap() },
        "bg2": { "root": sources[1].canonicalize().unwrap() }
    }))
    .unwrap();
    publish_started_campaign_with_payload(&app_data, &managed, &cache, "remove-profile", payload);
    let layout = ManagedLayout::prepare(&managed, &sources[0], &sources[1]).unwrap();
    let profile = reserve_save_identity(
        &SystemDocuments,
        &layout,
        "Removal profile",
        "remove-profile",
    )
    .unwrap();
    fs::write(
        managed.join("game/engine.lua"),
        format!("engine_name = \"{}\"\n", profile.engine_name),
    )
    .unwrap();
    let bridge = NativeBridge::with_engine_and_system(
        recipe,
        "recommended",
        cache,
        app_data,
        Arc::new(FakeBridgeEngine::new(root.join("bg1"), root.join("bg2"))),
        Arc::new(RecordingBridgeSystem::default()),
    );

    let preview = bridge
        .preview_installation_removal("remove-profile")
        .unwrap();
    let shown = serde_json::to_value(&preview).unwrap();
    assert_eq!(
        shown["unusedSavePath"],
        display_windows_path(&profile.save_root).unwrap()
    );
    assert_eq!(shown["preservedSavePath"], serde_json::Value::Null);
    let result = bridge
        .remove_installation("remove-profile", &preview.confirmation_token)
        .unwrap();

    assert_eq!(
        serde_json::to_value(&result).unwrap(),
        json!({ "unusedSavePathKept": null })
    );
    assert!(!managed.exists());
    assert!(!profile.save_root.exists());
}

#[test]
fn desktop_shortcut_uses_only_the_available_registry_identity_and_current_app() {
    let (_temp, recipe) = recipe_with_profiles();
    let root = recipe.parent().unwrap();
    let cache = root.join("cache");
    let app_data = root.join("app-data");
    let managed = root.join("managed-campaign");
    fs::create_dir(&cache).unwrap();
    publish_managed_install(&app_data, &managed, "install-shortcut");
    let engine = Arc::new(FakeBridgeEngine::new(root.join("bg1"), root.join("bg2")));
    let system = Arc::new(RecordingBridgeSystem::default());
    let bridge = NativeBridge::with_engine_and_system(
        recipe,
        "recommended",
        cache,
        app_data,
        engine,
        system.clone(),
    );

    let response = bridge
        .create_desktop_shortcut("install-shortcut")
        .expect("create shortcut from available install");
    assert_eq!(response.path, r"C:\Users\Player\Desktop\Chriz Easy BG.lnk");
    assert_eq!(
        system.shortcuts.lock().unwrap().as_slice(),
        &[ShortcutRequest {
            install_id: "install-shortcut".to_owned(),
            display_name: "Task 23 fixture".to_owned(),
            target: PathBuf::from(r"C:\Program Files\Chriz Easy BG\Chriz Easy BG.exe"),
            arguments: "--install-id=install-shortcut".to_owned(),
            working_directory: PathBuf::from(r"C:\Program Files\Chriz Easy BG"),
        }]
    );
    assert_eq!(
        bridge
            .create_desktop_shortcut("not-a-registry-id")
            .unwrap_err()
            .code,
        "managed_install_unknown"
    );
}

#[test]
fn desktop_shortcut_rejects_stale_and_incomplete_installations() {
    let (_temp, recipe) = recipe_with_profiles();
    let root = recipe.parent().unwrap().to_path_buf();
    let cache = root.join("cache");
    let app_data = root.join("app-data");
    let stale = root.join("stale-campaign");
    let incomplete = root.join("incomplete-campaign");
    fs::create_dir(&cache).unwrap();
    publish_managed_install(&app_data, &stale, "install-stale-shortcut");
    fs::write(stale.join(".chriz/install-receipt.json"), b"changed").unwrap();
    publish_started_campaign(
        &app_data,
        &incomplete,
        &cache,
        "install-incomplete-shortcut",
    );
    let bridge = NativeBridge::with_engine_and_system(
        recipe,
        "recommended",
        cache,
        app_data,
        Arc::new(FakeBridgeEngine::new(root.join("bg1"), root.join("bg2"))),
        Arc::new(RecordingBridgeSystem::default()),
    );

    assert_eq!(
        bridge
            .create_desktop_shortcut("install-stale-shortcut")
            .unwrap_err()
            .code,
        "managed_install_stale"
    );
    assert_eq!(
        bridge
            .create_desktop_shortcut("install-incomplete-shortcut")
            .unwrap_err()
            .code,
        "managed_install_unknown"
    );
}

#[test]
fn stale_managed_install_is_listed_but_cannot_be_launched_or_opened() {
    let (_temp, recipe) = recipe_with_profiles();
    let root = recipe.parent().unwrap();
    let cache = root.join("cache");
    let app_data = root.join("app-data");
    let managed = root.join("managed-campaign");
    fs::create_dir(&cache).unwrap();
    publish_managed_install(&app_data, &managed, "install-stale");
    fs::write(
        managed.join(".chriz/install-receipt.json"),
        b"changed receipt",
    )
    .unwrap();
    let engine = Arc::new(FakeBridgeEngine::new(root.join("bg1"), root.join("bg2")));
    let system = Arc::new(RecordingBridgeSystem::default());
    let bridge = NativeBridge::with_engine_and_system(
        recipe,
        "recommended",
        cache,
        app_data,
        engine,
        system,
    );

    let cards = bridge.list_managed_installations().unwrap();
    assert!(!cards[0].available);
    assert_eq!(cards[0].status, "Unavailable — folder moved or changed");
    assert_eq!(
        bridge
            .launch_install("install-stale", false)
            .unwrap_err()
            .code,
        "managed_install_stale"
    );
    assert_eq!(
        bridge
            .open_install_folder("install-stale")
            .unwrap_err()
            .code,
        "managed_install_stale"
    );
    assert_eq!(
        bridge
            .open_profile_folder("install-stale")
            .unwrap_err()
            .code,
        "managed_install_stale"
    );
}

#[test]
fn profile_folder_opens_only_after_the_engine_proves_it_belongs_to_the_install() {
    let fixture = RadarLaunchFixture::new();
    assert_eq!(
        fixture
            .bridge
            .open_profile_folder("not-a-registry-id")
            .unwrap_err()
            .code,
        "managed_install_unknown"
    );
    assert!(fixture.engine.profile_folders.lock().unwrap().is_empty());

    *fixture.engine.profile_folder_error.lock().unwrap() =
        Some("ownership marker belongs to a different managed installation".to_owned());
    let error = fixture
        .bridge
        .open_profile_folder("radar-fixture")
        .unwrap_err();
    assert_eq!(error.code, "profile_folder_unavailable");
    assert_eq!(
        fixture.engine.profile_folders.lock().unwrap().as_slice(),
        ["radar-fixture"]
    );
    assert!(fixture.system.folders.lock().unwrap().is_empty());
}

#[test]
fn diagnostics_and_manual_page_use_native_choices_plus_trusted_recipe_identity() {
    let (_temp, recipe) = recipe_with_profiles();
    add_manual_artifact(&recipe, "manual-fixture", "manual-fixture.zip", b"fixture");
    let root = recipe.parent().unwrap().to_path_buf();
    let cache = root.join("cache");
    let app_data = root.join("app-data");
    let managed = root.join("managed-campaign");
    let incomplete = root.join("incomplete-campaign");
    let output = root.join("exports/task23-diagnostics.zip");
    let incomplete_output = root.join("exports/incomplete-diagnostics.zip");
    let stale_output = root.join("exports/stale-diagnostics.zip");
    fs::create_dir(&cache).unwrap();
    fs::create_dir_all(output.parent().unwrap()).unwrap();
    publish_managed_install(&app_data, &managed, "install-task23");
    publish_started_campaign(
        &app_data,
        &incomplete,
        &cache,
        "install-incomplete-diagnostics",
    );
    let canonical_managed = managed.canonicalize().unwrap();
    let engine = Arc::new(FakeBridgeEngine::new(root.join("bg1"), root.join("bg2")));
    let system = Arc::new(RecordingBridgeSystem::default());
    let bridge = NativeBridge::with_engine_and_system(
        recipe,
        "recommended",
        cache,
        app_data,
        engine,
        system.clone(),
    );

    assert_eq!(
        bridge
            .export_diagnostics("not-consulted-after-cancel", None)
            .unwrap(),
        None
    );
    let outside = output.parent().unwrap().to_path_buf();
    let inside = incomplete.join("game");
    fs::create_dir_all(&inside).unwrap();
    let conflict = root.join("Downloads");
    fs::create_dir_all(conflict.join("logs.zip")).unwrap();
    assert_eq!(
        bridge.diagnostics_start_folder(
            "install-incomplete-diagnostics",
            "logs.zip",
            [
                root.join("missing"),
                incomplete.clone(),
                inside.clone(),
                conflict,
                outside.clone(),
            ]
        ),
        Some(outside)
    );
    assert_eq!(
        bridge.diagnostics_start_folder(
            "install-incomplete-diagnostics",
            "logs.zip",
            [inside.clone()]
        ),
        None
    );
    let blocked = bridge
        .export_diagnostics(
            "install-incomplete-diagnostics",
            Some(inside.join("logs.zip")),
        )
        .unwrap_err();
    assert_eq!(blocked.code, "diagnostics_destination_invalid");
    assert!(blocked.recovery_action.contains("Downloads"));
    assert!(system.diagnostics.lock().unwrap().is_empty());
    *system.diagnostics_error.lock().unwrap() =
        Some("Missing evidence.\nAuthorization: Bearer invented-recorded-secret".to_owned());
    let missing = bridge
        .export_diagnostics("install-task23", Some(output.clone()))
        .unwrap_err();
    assert_eq!(missing.code, "diagnostics_failed");
    assert!(missing.message.contains("Missing evidence"));
    assert!(missing.message.contains("<redacted-sensitive-line>"));
    assert!(!missing.message.contains("invented-recorded-secret"));
    assert!(!missing.recovery_action.contains("outside"));
    let exported = bridge
        .export_diagnostics("install-task23", Some(output.clone()))
        .unwrap()
        .unwrap();
    assert_eq!(PathBuf::from(exported.path), output);
    bridge
        .export_diagnostics(
            "install-incomplete-diagnostics",
            Some(incomplete_output.clone()),
        )
        .unwrap()
        .unwrap();
    fs::remove_dir_all(&managed).unwrap();
    bridge
        .export_diagnostics("install-task23", Some(stale_output.clone()))
        .unwrap()
        .unwrap();
    assert_eq!(
        bridge
            .export_diagnostics("unknown-install", Some(root.join("exports/unknown.zip")))
            .unwrap_err()
            .code,
        "managed_install_unknown"
    );
    assert_eq!(
        system.diagnostics.lock().unwrap().as_slice(),
        &[
            (canonical_managed.clone(), output),
            (incomplete.canonicalize().unwrap(), incomplete_output),
            (canonical_managed, stale_output),
        ]
    );

    bridge.open_manual_source("manual-fixture").unwrap();
    assert_eq!(
        system.urls.lock().unwrap().as_slice(),
        &["https://example.invalid/manual-fixture"]
    );
    assert_eq!(
        bridge
            .open_manual_source("not-a-recipe-artifact")
            .unwrap_err()
            .code,
        "manual_source_unknown"
    );
}

#[test]
fn reports_open_only_fixed_pages_and_the_folder_of_the_last_export() {
    let (_temp, recipe) = recipe_with_profiles();
    let root = recipe.parent().unwrap().to_path_buf();
    let cache = root.join("cache");
    let app_data = root.join("app-data");
    let managed = root.join("managed-campaign");
    let output = root.join("exports/report-diagnostics.zip");
    fs::create_dir(&cache).unwrap();
    fs::create_dir_all(output.parent().unwrap()).unwrap();
    publish_managed_install(&app_data, &managed, "install-report");
    let engine = Arc::new(FakeBridgeEngine::new(root.join("bg1"), root.join("bg2")));
    let system = Arc::new(RecordingBridgeSystem::default());
    let bridge = NativeBridge::with_engine_and_system(
        recipe,
        "recommended",
        cache,
        app_data,
        engine,
        system.clone(),
    );

    // Before an export there is no folder to show, and none is opened.
    assert_eq!(
        bridge.show_diagnostics_export().unwrap_err().code,
        "diagnostics_export_unknown"
    );
    assert!(system.folders.lock().unwrap().is_empty());
    bridge
        .export_diagnostics("install-report", Some(output.clone()))
        .unwrap()
        .unwrap();
    bridge.show_diagnostics_export().unwrap();
    assert_eq!(
        system.folders.lock().unwrap().as_slice(),
        &[output.parent().unwrap().to_path_buf()]
    );

    let opened = bridge
        .open_report_issue("[Problem] It broke", "First line\nSecond & third")
        .unwrap();
    assert!(!opened.shortened);
    assert!(
        bridge
            .open_report_issue("[Problem] Long", &"word ".repeat(2000))
            .unwrap()
            .shortened
    );
    bridge.open_report_chat().unwrap();
    bridge
        .clone()
        .with_flavor(&IWD)
        .open_report_issue("[Feedback] Idea", "Text")
        .unwrap();
    let urls = system.urls.lock().unwrap();
    assert_eq!(urls.len(), 4);
    assert_eq!(
        urls[0],
        "https://github.com/Chrizhermann/chriz-easy-bg/issues/new?title=%5BProblem%5D%20It%20broke&body=First%20line%0ASecond%20%26%20third"
    );
    assert!(urls[1]
        .starts_with("https://github.com/Chrizhermann/chriz-easy-bg/issues/new?title=%5BProblem%5D%20Long&body=word%20word"));
    assert!(urls[1].len() <= chriz_bg_app_lib::report::MAX_ADDRESS_LENGTH);
    assert_eq!(urls[2], "https://discord.gg/RtXjRzy68k");
    assert_eq!(
        urls[3],
        "https://github.com/Chrizhermann/chriz-easy-iwd/issues/new?title=%5BFeedback%5D%20Idea&body=Text"
    );
}

#[test]
fn report_text_is_redacted_like_diagnostics_text_and_bounded() {
    let (_temp, recipe) = recipe_with_profiles();
    let root = recipe.parent().unwrap().to_path_buf();
    let engine = Arc::new(FakeBridgeEngine::new(root.join("bg1"), root.join("bg2")));
    let bridge = NativeBridge::with_engine_and_system(
        recipe,
        "recommended",
        root.join("cache"),
        root.join("app-data"),
        engine,
        Arc::new(RecordingBridgeSystem::default()),
    );

    let redacted = bridge.redact_report_text(
        "Step: install:tweaks-bg2\nReason: could not open D:\\Users\\Eva Example\\Documents\\save.gam\nDetail: password=hunter2\nApp: Chriz Easy BG 0.1.3",
    );
    assert_eq!(
        redacted,
        "Step: install:tweaks-bg2\nReason: could not open D:\\Users\\<redacted-user>\\Documents\\save.gam\n<redacted-sensitive-line>\nApp: Chriz Easy BG 0.1.3"
    );
    if let Some(home) = std::env::var_os("USERPROFILE").and_then(|home| home.into_string().ok()) {
        let redacted =
            bridge.redact_report_text(&format!("Reason: {home}\\Games\\x could not be read"));
        assert_eq!(
            redacted,
            "Reason: <redacted-home>\\Games\\x could not be read"
        );
    }

    // Far more text than a report holds is cut at a character, never rejected.
    assert_eq!(
        bridge.redact_report_text(&"ä".repeat(40_000)).len(),
        64 * 1024
    );
}

fn signed_recipe_candidate(
    version: &str,
    supersedes: &str,
    minimum_app_version: &str,
) -> (Vec<u8>, Vec<u8>, Vec<u8>, TrustedPublicKey) {
    let keys = KeyPair::generate_unencrypted_keypair().unwrap();
    let ledger = format!(
        "schema = 1\nrecipe_id = \"chriz-bg-collection\"\nversion = \"{version}\"\npublished_at = \"2026-09-04T00:00:00Z\"\nminimum_app_version = \"{minimum_app_version}\"\nsupersedes = \"{supersedes}\"\n\n[[changes]]\nid = \"npc-kit\"\ntitle = \"NPC kit correction\"\nsummary = \"Uses the corrected kit in a newly built campaign.\"\nsave_applicability = \"before-npc-join\"\nurgency = \"recommended\"\ncondition_note = \"This is authored guidance; the installer did not inspect the save.\"\ncovers = [\"feature:npc-kit\"]\n"
    );
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Stored)
        .last_modified_time(zip::DateTime::default());
    writer.start_file("collection.toml", options).unwrap();
    writer
        .write_all(b"schema=2\ngame_build='2.7.3.0'\n")
        .unwrap();
    writer
        .start_file(format!("releases/v{version}/ledger.toml"), options)
        .unwrap();
    writer.write_all(ledger.as_bytes()).unwrap();
    let payload = writer.finish().unwrap().into_inner();
    let envelope = serde_json::to_vec(&RecipeEnvelope {
        recipe_id: "chriz-bg-collection".to_owned(),
        version: version.to_owned(),
        payload_sha256: sha256_bytes(&payload),
        key_id: "test-update-key".to_owned(),
        minimum_app_version: minimum_app_version.to_owned(),
        published_at: "2026-09-04T00:00:00Z".to_owned(),
    })
    .unwrap();
    let signature = sign(
        None,
        &keys.sk,
        Cursor::new(&envelope),
        Some("task 24 update fixture"),
        None,
    )
    .unwrap()
    .into_string()
    .into_bytes();
    let public = TrustedPublicKey {
        key_id: "test-update-key".to_owned(),
        minisign_public_key: keys.pk.to_box().unwrap().to_string(),
    };
    (payload, envelope, signature, public)
}

#[test]
fn signed_recipe_update_projection_preserves_authored_guidance_and_app_prerequisite() {
    let (payload, envelope, signature, public) =
        signed_recipe_candidate("0.1.0-alpha.2", "0.1.0-alpha.1", "0.1.0-alpha.1");
    let manager = RecipeUpdateManager::new(
        RecipeTrustStore::new([public]).unwrap(),
        "0.1.0-alpha.1",
        "0.1.0-alpha.1",
    )
    .unwrap();
    let response = manager.check_candidate(&payload, &envelope, &signature);
    assert_eq!(response.state, RecipeUpdateState::Available);
    assert_eq!(response.available_version.as_deref(), Some("0.1.0-alpha.2"));
    assert_eq!(response.changes.len(), 1);
    assert!(response.changes[0]
        .condition_note
        .as_deref()
        .unwrap()
        .contains("did not inspect the save"));

    let (payload, envelope, signature, public) =
        signed_recipe_candidate("0.1.0-alpha.2", "0.1.0-alpha.1", "0.2.0");
    let manager = RecipeUpdateManager::new(
        RecipeTrustStore::new([public]).unwrap(),
        "0.1.0-alpha.1",
        "0.1.0-alpha.1",
    )
    .unwrap();
    let response = manager.check_candidate(&payload, &envelope, &signature);
    assert_eq!(response.state, RecipeUpdateState::RequiresApp);
    assert_eq!(response.minimum_app_version.as_deref(), Some("0.2.0"));
}

#[test]
fn invalid_and_replayed_recipe_updates_keep_the_trusted_recipe() {
    let (payload, envelope, mut signature, public) =
        signed_recipe_candidate("0.1.0-alpha.2", "0.1.0-alpha.1", "0.1.0-alpha.1");
    let manager = RecipeUpdateManager::new(
        RecipeTrustStore::new([public]).unwrap(),
        "0.1.0-alpha.1",
        "0.1.0-alpha.1",
    )
    .unwrap();
    let signed_line = signature.iter().position(|byte| *byte == b'\n').unwrap() + 5;
    signature[signed_line] = if signature[signed_line] == b'A' {
        b'B'
    } else {
        b'A'
    };
    let invalid = manager.check_candidate(&payload, &envelope, &signature);
    assert_eq!(invalid.state, RecipeUpdateState::Invalid);
    assert_eq!(manager.staged_version(), None);

    let (payload, envelope, signature, public) =
        signed_recipe_candidate("0.1.0-alpha.1", "0.1.0-alpha.0", "0.1.0-alpha.1");
    let manager = RecipeUpdateManager::new(
        RecipeTrustStore::new([public]).unwrap(),
        "0.1.0-alpha.1",
        "0.1.0-alpha.1",
    )
    .unwrap();
    let replayed = manager.check_candidate(&payload, &envelope, &signature);
    assert_eq!(replayed.state, RecipeUpdateState::Replayed);
    assert_eq!(manager.staged_version(), None);
}

#[test]
fn update_replacement_is_deferred_while_a_build_is_active() {
    let (_temp, recipe) = recipe_with_profiles();
    let cache = recipe.parent().unwrap().join("cache");
    fs::create_dir(&cache).unwrap();
    let bg1 = recipe.parent().unwrap().join("clean-bg1");
    let bg2 = recipe.parent().unwrap().join("clean-bg2");
    fs::create_dir(&bg1).unwrap();
    fs::create_dir(&bg2).unwrap();
    let destination = recipe.parent().unwrap().join("campaign");
    let engine = Arc::new(FakeBridgeEngine::new(bg1, bg2));
    let bridge = NativeBridge::with_engine(recipe, "recommended", &cache, engine.clone());
    let discovery = bridge.discover_games().unwrap();
    let review = bridge
        .freeze_review(
            "Chriz Easy BG",
            &NormalizedSelection {
                platform: "windows".to_owned(),
                features: Default::default(),
                inputs: Default::default(),
            },
            &destination,
            &discovery.selected_bg1_id,
            &discovery.selected_bg2_id,
        )
        .unwrap();
    let (_tx, rx) = mpsc::channel::<RunEventEnvelope>();
    bridge.start_build(&review.review_token, |_| {}).unwrap();
    while bridge.active_run_count() == 0 {
        std::thread::yield_now();
    }

    let error = bridge.ensure_update_idle().unwrap_err();
    assert_eq!(error.code, "update_deferred_build_active");
    engine.release_install();
    drop(rx);
}

#[test]
fn missing_release_keys_and_endpoints_are_clear_non_destructive_update_state() {
    let (_temp, recipe) = recipe_with_profiles();
    let root = recipe.parent().unwrap().to_path_buf();
    let cache = root.join("cache");
    let app_data = root.join("app-data");
    let managed = root.join("managed-campaign");
    fs::create_dir(&cache).unwrap();
    publish_managed_install(&app_data, &managed, "install-update-state");
    let bridge = NativeBridge::with_engine_and_system(
        recipe,
        "recommended",
        cache,
        app_data,
        Arc::new(FakeBridgeEngine::new(root.join("bg1"), root.join("bg2"))),
        Arc::new(RecordingBridgeSystem::default()),
    );

    let update = bridge.unconfigured_update_center("0.1.0-alpha.1").unwrap();
    assert_eq!(update.network_state, "unconfigured");
    assert_eq!(update.application.state, "unavailable");
    assert_eq!(update.recipe.state, RecipeUpdateState::Unavailable);
    assert!(update.application.detail.contains("release-time"));
    assert!(update.recipe.detail.contains("trusted recipe"));
    assert_eq!(update.managed_copies.len(), 1);
    assert_eq!(update.managed_copies[0].install_id, "install-update-state");
    assert_eq!(update.managed_copies[0].state, "unknown");
}

/// A campaign whose ledger holds a question is listed as waiting for an answer and stays
/// resumable; the bridge shows the engine's question with its texts and token, and stores the
/// player's answer for exactly that installation.
#[test]
fn a_waiting_question_is_listed_shown_and_answered_through_the_bridge() {
    let (_temp, recipe) = recipe_with_profiles();
    let root = recipe.parent().unwrap().to_path_buf();
    let cache = root.join("cache");
    let app_data = root.join("app-data");
    let waiting =
        publish_started_campaign(&app_data, &root.join("waiting"), &cache, "install-waiting");
    waiting
        .append(SessionEvent::StepStarted {
            step_id: "acquire:weidu".to_owned(),
            attempt: 1,
        })
        .unwrap();
    let question = unreviewed_tool_question();
    let decision_id = question.decision_id("acquire:weidu", 1);
    waiting
        .append(SessionEvent::DecisionRequired {
            step_id: "acquire:weidu".to_owned(),
            attempt: 1,
            decision_id: decision_id.clone(),
            question: Box::new(question),
        })
        .unwrap();
    let engine = Arc::new(FakeBridgeEngine::new(root.join("bg1"), root.join("bg2")));
    *engine.decision.lock().unwrap() =
        Some(unreviewed_tool_status("install-waiting", &decision_id));
    let bridge = NativeBridge::with_engine_and_system(
        recipe,
        "recommended",
        &cache,
        app_data,
        engine.clone(),
        Arc::new(RecordingBridgeSystem::default()),
    );

    let cards = bridge.list_managed_installations().unwrap();
    assert_eq!(cards.len(), 1);
    assert_eq!(cards[0].status, "Waiting for your answer");
    assert!(cards[0].resumable);

    let pending = bridge
        .get_pending_decision("install-waiting")
        .unwrap()
        .expect("the question");
    let wire = serde_json::to_value(&pending).unwrap();
    assert_eq!(wire["installId"], "install-waiting");
    assert_eq!(wire["decisionId"], decision_id.as_str());
    assert_eq!(wire["token"], unreviewed_tool_question().token());
    assert_eq!(wire["kind"], "unreviewed_tool");
    assert_eq!(wire["artifactId"], "weidu");
    assert_eq!(wire["focus"], "no");
    assert_eq!(
        wire["answers"],
        json!([
            { "answer": "yes", "label": "Install it" },
            { "answer": "no", "label": "Stop the installation" },
        ])
    );
    assert_eq!(wire["details"], json!(["File: weidu.zip"]));
    assert!(wire["message"]
        .as_str()
        .unwrap()
        .ends_with("If you're not sure, stop the installation."));
    assert_eq!(
        wire["afterNo"],
        "You chose to stop. Resume this installation to check the download again."
    );
    assert_eq!(wire["answered"], serde_json::Value::Null);

    bridge
        .answer_decision(
            "install-waiting",
            &decision_id,
            &pending.token,
            bg_engine::decision::Answer::Yes,
        )
        .unwrap();
    let canonical = root.join("waiting").canonicalize().unwrap();
    assert_eq!(
        engine.answers.lock().unwrap().as_slice(),
        &[(
            canonical,
            "install-waiting".to_owned(),
            decision_id.clone(),
            pending.token.clone(),
            bg_engine::decision::Answer::Yes,
        )]
    );
    // The answer arrives as the engine's spelling.
    assert_eq!(
        serde_json::from_value::<bg_engine::decision::Answer>(json!("leave_out")).unwrap(),
        bg_engine::decision::Answer::LeaveOut
    );
    assert_eq!(
        serde_json::from_value::<bg_engine::decision::Answer>(json!("retry")).unwrap(),
        bg_engine::decision::Answer::Retry
    );
    assert_eq!(
        json!(bg_engine::decision::QuestionKind::FailedComponent),
        json!("failed_component")
    );

    let unknown = bridge.get_pending_decision("install-unknown");
    assert_eq!(unknown.unwrap_err().code, "managed_install_unknown");
    let unknown = bridge.answer_decision(
        "install-unknown",
        &decision_id,
        &pending.token,
        bg_engine::decision::Answer::No,
    );
    assert_eq!(unknown.unwrap_err().code, "managed_install_unknown");
}

/// A resume that stops for a question ends as resumable and waiting, not as a failure: the run
/// snapshot reports it without an error.
#[test]
fn a_resume_that_stops_for_a_question_is_waiting_not_failed() {
    let (_temp, recipe) = recipe_with_profiles();
    let root = recipe.parent().unwrap().to_path_buf();
    let cache = root.join("cache");
    let app_data = root.join("app-data");
    publish_started_campaign(&app_data, &root.join("asking"), &cache, "install-asking");
    let engine = Arc::new(FakeBridgeEngine::new(root.join("bg1"), root.join("bg2")));
    let question = unreviewed_tool_question();
    *engine.resume_status.lock().unwrap() = Some(CampaignStatus::DecisionRequired {
        step_id: "acquire:weidu".to_owned(),
        decision_id: question.decision_id("acquire:weidu", 1),
        question: Box::new(question),
    });
    let bridge = NativeBridge::with_engine_and_system(
        recipe,
        "recommended",
        &cache,
        app_data,
        engine,
        Arc::new(RecordingBridgeSystem::default()),
    );

    let started = bridge.resume_build("install-asking", |_| {}).unwrap();

    let deadline = Instant::now() + Duration::from_secs(2);
    let snapshot = loop {
        let snapshot = bridge.get_run_snapshot(&started.run_id).unwrap();
        if snapshot.report.is_some() {
            break snapshot;
        }
        assert!(
            Instant::now() < deadline,
            "worker did not publish its report"
        );
        std::thread::sleep(Duration::from_millis(5));
    };
    assert_eq!(snapshot.status, "decision_required");
    assert!(snapshot.error.is_none(), "{:?}", snapshot.error);
    let wire = serde_json::to_value(snapshot.report.unwrap()).unwrap();
    assert_eq!(wire["status"]["status"], "decision_required");
    assert_eq!(wire["status"]["step_id"], "acquire:weidu");
}

#[test]
fn destination_containing_only_benign_os_metadata_is_treated_as_empty() {
    let (_temp, recipe) = recipe_with_profiles();
    let base = recipe.parent().unwrap().to_path_buf();
    let cache = base.join("cache");
    let bg1 = base.join("clean-bg1");
    let bg2 = base.join("clean-bg2");
    fs::create_dir_all(&cache).unwrap();
    fs::create_dir_all(&bg1).unwrap();
    fs::create_dir_all(&bg2).unwrap();
    let bridge = NativeBridge::with_engine(
        recipe,
        "recommended",
        &cache,
        Arc::new(FakeBridgeEngine::new(bg1, bg2)),
    );
    let discovery = bridge.discover_games().expect("register discovered games");
    let dest = base.join("metadata-only-dest");
    fs::create_dir_all(&dest).unwrap();
    fs::write(dest.join("desktop.ini"), "[.ShellClassInfo]\r\n").unwrap();
    fs::write(dest.join("Thumbs.db"), b"thumb").unwrap();

    let checked = bridge
        .inspect_destination(
            &dest,
            &discovery.selected_bg1_id,
            &discovery.selected_bg2_id,
        )
        .expect("inspect metadata-only destination");
    assert!(checked.safe);
    assert_eq!(
        checked.path,
        display_windows_path(&dest.canonicalize().unwrap()).unwrap()
    );
    assert!(checked.note.is_none(), "{:?}", checked.note);
}

#[test]
fn missing_infinity_loader_launch_reports_antivirus_quarantine_hint() {
    let fixture = RadarLaunchFixture::new();
    let loader = fixture.managed.join("game/InfinityLoader.exe");
    fs::remove_file(&loader).unwrap();
    let error = fixture
        .bridge
        .launch_install("radar-fixture", false)
        .unwrap_err();
    assert_eq!(error.code, "managed_install_stale");
    assert!(
        error.recovery_action.contains("Windows Security"),
        "{}",
        error.recovery_action
    );
}

#[test]
fn open_cir_configurator_checks_marker_exe_recovery_and_flavor() {
    let fixture = RadarLaunchFixture::new();
    let game_dir = fixture.managed.join("game");
    let cir_dir = game_dir.join("cir");
    let cir_exe = cir_dir.join("cir-configurator.exe");
    let marker = game_dir.join("override/flrandomiser3.mrk");

    // Missing marker and exe -> unavailable.
    let err = fixture
        .bridge
        .open_cir_configurator("radar-fixture")
        .unwrap_err();
    assert_eq!(err.code, "cir_configurator_unavailable");

    // Marker only -> unavailable.
    fs::create_dir_all(marker.parent().unwrap()).unwrap();
    fs::write(&marker, b"").unwrap();
    let err = fixture
        .bridge
        .open_cir_configurator("radar-fixture")
        .unwrap_err();
    assert_eq!(err.code, "cir_configurator_unavailable");

    // Marker + exe -> launches cir/cir-configurator.exe with cwd cir/.
    fs::create_dir_all(&cir_dir).unwrap();
    fs::write(&cir_exe, b"fake cir configurator").unwrap();
    let listed = fixture.bridge.list_managed_installations().unwrap();
    assert!(listed[0].cir_configurator_available);
    let launched_path = fixture
        .bridge
        .open_cir_configurator("radar-fixture")
        .expect("CIR configurator launches when marker and exe exist");
    assert_eq!(launched_path, display_windows_path(&cir_exe).unwrap());
    let launches = fixture.system.launches.lock().unwrap();
    assert_eq!(launches.len(), 1);
    assert_eq!(launches[0].0, cir_exe);
    assert_eq!(launches[0].1, cir_dir);
    drop(launches);

    // IWD flavor rejects open_cir_configurator.
    let iwd_bridge = NativeBridge::with_engine_and_system(
        fixture._temp.path().join("recipe"),
        "recommended",
        fixture._temp.path().join("cache"),
        fixture._temp.path().join("app-data"),
        fixture.engine.clone(),
        fixture.system.clone(),
    )
    .with_flavor(&IWD);
    let err = iwd_bridge
        .open_cir_configurator("radar-fixture")
        .unwrap_err();
    assert_eq!(err.code, "feature_unavailable");

    // Active patch recovery rejects open_cir_configurator.
    let tx_dir = fixture.managed.join(".chriz/patches/cebg-v1/tx1");
    fs::create_dir_all(&tx_dir).unwrap();
    fs::write(tx_dir.join("applied.json"), b"{}").unwrap();
    let err = fixture
        .bridge
        .open_cir_configurator("radar-fixture")
        .unwrap_err();
    assert_eq!(err.code, "patch_recovery_needed");
}

#[test]
fn mod_choices_export_import_roundtrip_and_safety_checks() {
    let fixture = RadarLaunchFixture::new();
    let export_dir = tempfile::tempdir().unwrap();
    let export_path = export_dir.path().join("my-choices");

    let eval = fixture
        .bridge
        .evaluate_build(&NormalizedSelection {
            platform: "windows".to_owned(),
            features: BTreeMap::new(),
            inputs: BTreeMap::new(),
        })
        .unwrap();

    // Cancel returns Ok(None).
    assert!(fixture
        .bridge
        .export_mod_choices(&eval.normalized_selection, &[], Some("My Run"), None)
        .unwrap()
        .is_none());
    assert!(fixture.bridge.import_mod_choices(None).unwrap().is_none());

    // Refuse writing inside the managed installation root.
    let inside_install = fixture.managed.join("choices.json");
    let err = fixture
        .bridge
        .export_mod_choices(
            &eval.normalized_selection,
            &[],
            Some("My Run"),
            Some(inside_install),
        )
        .unwrap_err();
    assert_eq!(err.code, "mod_choices_unsafe_path");

    // Export appends .json and writes outside managed root cleanly.
    let exported = fixture
        .bridge
        .export_mod_choices(
            &eval.normalized_selection,
            &[],
            Some(r"My Run\Test:1"),
            Some(export_path.clone()),
        )
        .unwrap()
        .expect("exported result");
    let expected_path = export_path.with_extension("json");
    assert!(expected_path.is_file());
    assert_eq!(exported.customized_count, 0);

    // Import roundtrips cleanly.
    let imported = fixture
        .bridge
        .import_mod_choices(Some(expected_path.clone()))
        .unwrap()
        .expect("imported result");
    assert_eq!(imported.source_label, "My Run Test 1");
    assert_eq!(imported.customized_count, 0);
    assert!(imported.notes.is_empty());

    // Wrong flavor rejects cleanly.
    let iwd_bridge = NativeBridge::with_engine_and_system(
        fixture._temp.path().join("recipe"),
        "recommended",
        fixture._temp.path().join("cache"),
        fixture._temp.path().join("app-data"),
        fixture.engine.clone(),
        fixture.system.clone(),
    )
    .with_flavor(&IWD);
    let err = iwd_bridge
        .import_mod_choices(Some(expected_path))
        .unwrap_err();
    assert_eq!(err.code, "mod_choices_wrong_flavor");
}

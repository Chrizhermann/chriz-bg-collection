//! Read-only native adapter over the engine's presentation-neutral CLI operations.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use bg_engine::cli::{
    diagnostics_for_managed_install, discover_games as engine_discover_games,
    export_save_debug_for_managed_install, inspect_game, inspect_game_as,
    install_campaign_reviewed, list_saves_for_managed_install, plan_recipe,
    resume_campaign_controlled_expected, review_install, validate_recipe, CampaignReport, CliError,
    InstallCommandRequest, InstallReviewIdentity, SelectionOverrides, ValidationProfile,
};
use bg_engine::digest::{plan_digest, selection_digest, sha256_bytes};
use bg_engine::events::{EngineEvent, EventSink};
use bg_engine::games::{
    Eligibility, FindingKind, GameCandidate, GameProfiles, GameRole, Storefront,
};
use bg_engine::loader::Manifest;
use bg_engine::manifest::{AcquisitionPolicy, ArchiveKind, Decision, InputValue, Phase};
use bg_engine::preflight::is_creator_protected_destination;
use bg_engine::recipe_view::{FeatureControl, NormalizedSelection, RecipeView, SelectionFinding};
use bg_engine::registry::{
    CampaignAvailability, InstallAvailability, ManagedCampaignCard, ManagedInstallCard,
    ManagedInstallRecord, ManagedInstallRegistry,
};
use bg_engine::resolve::InstallPlan;
use bg_engine::weidu::runner::RunnerControlHandle;
use serde::Serialize;

use crate::error::CommandError;
use crate::flavor::AppFlavor;
use crate::shortcut::{self, ShortcutRequest};
use crate::updates::{
    ApplicationUpdateResponse, ManagedCopyUpdateResponse, RecipeUpdateResponse, RecipeUpdateState,
    UpdateCenterResponse,
};

mod game_log;
mod game_settings;
mod ingame_qol;
mod radar_launch;
pub use game_log::{
    GameLogFileResponse, GameLogLaunchResponse, GameLogLaunchState, GameLogStatusResponse,
};
pub use game_settings::{GameSettingsResponse, GameSettingsState};
pub use ingame_qol::IngameQolStatusResponse;
pub use radar_launch::{
    LaunchInstallResponse, RadarLaunchResponse, RadarLaunchState, RadarProcessOutcome,
};

type Discoverer = dyn Fn(&Path) -> Result<Vec<GameCandidate>, CliError> + Send + Sync;

fn radar_error(error: impl std::fmt::Display) -> CommandError {
    CommandError::new(
        "radar_update_failed",
        "BG Radar Overlay could not be installed.",
        "Your game is still ready to play. Retry the overlay from Updates.",
        error.to_string(),
    )
}

const REVIEW_LIFETIME: Duration = Duration::from_secs(10 * 60);
const SNAPSHOT_EVENT_LIMIT: usize = 2_000;

include!("patch_bridge.rs");
include!("installed_update_bridge.rs");
include!("mod_upgrade_bridge.rs");
include!("hotpatch_bridge.rs");
include!("mod_update_bridge.rs");
include!("mod_choices_bridge.rs");
include!("install_names.rs");

/// Engine services used by the native bridge. The test-only seam exercises the same stateful
/// review and worker boundary without launching WeiDU.
#[doc(hidden)]
pub trait BridgeEngine: Send + Sync {
    fn discover(&self, recipe: &Path) -> Result<Vec<GameCandidate>, CliError>;
    fn inspect_explicit(
        &self,
        recipe: &Path,
        role: GameRole,
        path: &Path,
    ) -> Result<GameCandidate, CliError>;
    fn reinspect(
        &self,
        recipe: &Path,
        candidate: &GameCandidate,
    ) -> Result<GameCandidate, CliError>;
    fn review(&self, request: &InstallCommandRequest) -> Result<InstallReviewIdentity, CliError>;
    fn install(
        &self,
        request: &InstallCommandRequest,
        expected: &InstallReviewIdentity,
        sink: &SequencedEventSink,
        controls: &RunnerControlHandle,
    ) -> Result<CampaignReport, CliError>;
    fn resume(
        &self,
        managed_root: &Path,
        expected_install_id: &str,
        sink: &SequencedEventSink,
        controls: &RunnerControlHandle,
    ) -> Result<CampaignReport, CliError>;
    /// Brings a completed installation's isolated game profile up to date with the
    /// settings its installed components need. Returns whether the profile changed.
    fn repair_profile_settings(&self, record: &ManagedInstallRecord) -> Result<bool, String>;
    /// Proves the installation's isolated game profile is still its own and adds the
    /// portraits folder the game does not create. Returns the profile folder.
    fn prepare_profile_folder(&self, record: &ManagedInstallRecord) -> Result<PathBuf, String>;
    /// The question that the installation at `managed_root` waits for.
    fn inspect_decision(
        &self,
        managed_root: &Path,
        expected_install_id: &str,
    ) -> Result<Option<bg_engine::cli::DecisionStatus>, CliError> {
        bg_engine::cli::inspect_decision(managed_root, expected_install_id)
    }
    /// Stores the player's answer to that question, under the installation's lock.
    fn answer_decision(
        &self,
        managed_root: &Path,
        expected_install_id: &str,
        decision_id: &str,
        token: &str,
        answer: bg_engine::decision::Answer,
    ) -> Result<(), CliError> {
        bg_engine::cli::answer_decision(
            managed_root,
            expected_install_id,
            decision_id,
            token,
            answer,
        )
    }
}

/// A question that an installation waits for, as the app shows it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingDecisionResponse {
    pub install_id: String,
    pub step_id: String,
    pub decision_id: String,
    /// Binds the answer to exactly this question.
    pub token: String,
    pub kind: bg_engine::decision::QuestionKind,
    pub artifact_id: String,
    /// The question in English, with the mods that depend on the download.
    pub message: String,
    /// Further details, shown collapsed.
    pub details: Vec<String>,
    /// The answers offered, in order, with their button labels.
    pub answers: Vec<PendingDecisionAnswer>,
    /// The answer whose button has the initial focus.
    pub focus: bg_engine::decision::Answer,
    /// What the app says after "Stop the installation".
    pub after_no: String,
    /// The answer already stored and waiting for the resume, if any.
    pub answered: Option<bg_engine::decision::Answer>,
}

/// One offered answer and its button label.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingDecisionAnswer {
    pub answer: bg_engine::decision::Answer,
    pub label: String,
}

impl From<bg_engine::cli::DecisionStatus> for PendingDecisionResponse {
    fn from(status: bg_engine::cli::DecisionStatus) -> Self {
        Self {
            install_id: status.install_id,
            step_id: status.step_id,
            decision_id: status.decision_id,
            token: status.token,
            kind: status.question.kind,
            artifact_id: status.question.artifact_id,
            message: status.texts.message,
            details: status.texts.details,
            answers: status
                .texts
                .answers
                .into_iter()
                .map(|answer| PendingDecisionAnswer {
                    answer: answer.answer,
                    label: answer.label,
                })
                .collect(),
            focus: status.texts.focus,
            after_no: status.texts.after_no,
            answered: status.answer,
        }
    }
}

/// Longest report text the bridge redacts; the interface sends far less.
const MAX_REPORT_TEXT_BYTES: usize = 64 * 1024;

/// Operating-system actions kept behind the native bridge's validated identity boundary.
#[doc(hidden)]
pub trait BridgeSystem: Send + Sync {
    fn launch(&self, executable: &Path, working_directory: &Path) -> Result<(), String>;
    fn launch_radar(
        &self,
        executable: &Path,
        working_directory: &Path,
    ) -> Result<RadarProcessOutcome, String>;
    fn open_folder(&self, path: &Path) -> Result<(), String>;
    fn open_https(&self, url: &str) -> Result<(), String>;
    fn export_diagnostics(&self, managed_root: &Path, output: &Path) -> Result<PathBuf, String>;
    fn list_saves(
        &self,
        managed_root: &Path,
    ) -> Result<Vec<bg_engine::save_debug::SaveSlotSummary>, String> {
        let _ = managed_root;
        Ok(Vec::new())
    }
    fn export_save_debug(
        &self,
        managed_root: &Path,
        output: &Path,
        selection: bg_engine::save_debug::SaveSelection,
    ) -> Result<PathBuf, String> {
        let _ = (managed_root, selection);
        Ok(output.to_path_buf())
    }
    fn current_exe(&self) -> Result<PathBuf, String>;
    fn create_desktop_shortcut(&self, request: ShortcutRequest) -> Result<PathBuf, String>;
}

#[derive(Default)]
struct SystemBridgeSystem;

impl BridgeSystem for SystemBridgeSystem {
    fn launch(&self, executable: &Path, working_directory: &Path) -> Result<(), String> {
        let executable = bg_engine::reparse::display_windows_path(executable);
        let working_directory = bg_engine::reparse::display_windows_path(working_directory);
        Command::new(executable)
            .current_dir(working_directory)
            .spawn()
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    fn launch_radar(
        &self,
        executable: &Path,
        working_directory: &Path,
    ) -> Result<RadarProcessOutcome, String> {
        radar_launch::launch_with_consent(executable, working_directory)
    }

    fn open_folder(&self, path: &Path) -> Result<(), String> {
        let path = bg_engine::reparse::display_windows_path(path);
        open_with_shell(path.as_os_str())
    }

    fn open_https(&self, url: &str) -> Result<(), String> {
        open_with_shell(std::ffi::OsStr::new(url))
    }

    fn export_diagnostics(&self, managed_root: &Path, output: &Path) -> Result<PathBuf, String> {
        diagnostics_for_managed_install(managed_root, output)
            .map(|bundle| bundle.path)
            .map_err(|error| error.to_string())
    }

    fn list_saves(
        &self,
        managed_root: &Path,
    ) -> Result<Vec<bg_engine::save_debug::SaveSlotSummary>, String> {
        list_saves_for_managed_install(managed_root).map_err(|error| error.to_string())
    }

    fn export_save_debug(
        &self,
        managed_root: &Path,
        output: &Path,
        selection: bg_engine::save_debug::SaveSelection,
    ) -> Result<PathBuf, String> {
        export_save_debug_for_managed_install(managed_root, output, selection, "launcher", None)
            .map(|bundle| bundle.path)
            .map_err(|error| error.to_string())
    }

    fn current_exe(&self) -> Result<PathBuf, String> {
        std::env::current_exe().map_err(|error| error.to_string())
    }

    fn create_desktop_shortcut(&self, request: ShortcutRequest) -> Result<PathBuf, String> {
        shortcut::create_desktop_shortcut(request)
    }
}

#[cfg(windows)]
fn open_with_shell(target: &std::ffi::OsStr) -> Result<(), String> {
    Command::new("rundll32.exe")
        .arg("url.dll,FileProtocolHandler")
        .arg(target)
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[cfg(not(windows))]
fn open_with_shell(target: &std::ffi::OsStr) -> Result<(), String> {
    Command::new("xdg-open")
        .arg(target)
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[derive(Default)]
struct SystemBridgeEngine;

impl BridgeEngine for SystemBridgeEngine {
    fn discover(&self, recipe: &Path) -> Result<Vec<GameCandidate>, CliError> {
        engine_discover_games(recipe)
    }

    fn inspect_explicit(
        &self,
        recipe: &Path,
        role: GameRole,
        path: &Path,
    ) -> Result<GameCandidate, CliError> {
        inspect_game(recipe, role, path).map(|report| report.candidate)
    }

    fn reinspect(
        &self,
        recipe: &Path,
        candidate: &GameCandidate,
    ) -> Result<GameCandidate, CliError> {
        // The store discovery or the first inspection named stays: a folder alone does not
        // always show it, for example a GOG install without its `goggame-*.info` file.
        inspect_game_as(
            recipe,
            candidate.role,
            candidate.storefront,
            &candidate.root,
        )
        .map(|report| report.candidate)
    }

    fn review(&self, request: &InstallCommandRequest) -> Result<InstallReviewIdentity, CliError> {
        review_install(request)
    }

    fn install(
        &self,
        request: &InstallCommandRequest,
        expected: &InstallReviewIdentity,
        sink: &SequencedEventSink,
        controls: &RunnerControlHandle,
    ) -> Result<CampaignReport, CliError> {
        install_campaign_reviewed(request, expected, sink, controls)
    }

    fn resume(
        &self,
        managed_root: &Path,
        expected_install_id: &str,
        sink: &SequencedEventSink,
        controls: &RunnerControlHandle,
    ) -> Result<CampaignReport, CliError> {
        resume_campaign_controlled_expected(managed_root, expected_install_id, sink, controls)
    }

    fn repair_profile_settings(&self, record: &ManagedInstallRecord) -> Result<bool, String> {
        bg_engine::stage::repair_installed_profile_settings(
            &record.managed_root,
            &record.install_id,
            &record.engine_name,
            &record.managed_save_root,
        )
        .map_err(|error| error.to_string())
    }

    fn prepare_profile_folder(&self, record: &ManagedInstallRecord) -> Result<PathBuf, String> {
        bg_engine::stage::prepare_installed_profile_folder(
            &record.managed_root,
            &record.install_id,
            &record.engine_name,
            &record.managed_save_root,
        )
        .map_err(|error| error.to_string())
    }
}

struct DiscovererBridgeEngine {
    discoverer: Arc<Discoverer>,
    system: SystemBridgeEngine,
}

impl BridgeEngine for DiscovererBridgeEngine {
    fn discover(&self, recipe: &Path) -> Result<Vec<GameCandidate>, CliError> {
        (self.discoverer)(recipe)
    }

    fn inspect_explicit(
        &self,
        recipe: &Path,
        role: GameRole,
        path: &Path,
    ) -> Result<GameCandidate, CliError> {
        self.system.inspect_explicit(recipe, role, path)
    }

    fn reinspect(
        &self,
        recipe: &Path,
        candidate: &GameCandidate,
    ) -> Result<GameCandidate, CliError> {
        self.system.reinspect(recipe, candidate)
    }

    fn review(&self, request: &InstallCommandRequest) -> Result<InstallReviewIdentity, CliError> {
        self.system.review(request)
    }

    fn install(
        &self,
        request: &InstallCommandRequest,
        expected: &InstallReviewIdentity,
        sink: &SequencedEventSink,
        controls: &RunnerControlHandle,
    ) -> Result<CampaignReport, CliError> {
        self.system.install(request, expected, sink, controls)
    }

    fn resume(
        &self,
        managed_root: &Path,
        expected_install_id: &str,
        sink: &SequencedEventSink,
        controls: &RunnerControlHandle,
    ) -> Result<CampaignReport, CliError> {
        self.system
            .resume(managed_root, expected_install_id, sink, controls)
    }

    fn repair_profile_settings(&self, record: &ManagedInstallRecord) -> Result<bool, String> {
        self.system.repair_profile_settings(record)
    }

    fn prepare_profile_folder(&self, record: &ManagedInstallRecord) -> Result<PathBuf, String> {
        self.system.prepare_profile_folder(record)
    }
}

#[derive(Default)]
struct BridgeRuntime {
    app_update_active: bool,
    removal_active: bool,
    removal_previews: HashMap<String, (Instant, bg_engine::removal::RemovalPlan)>,
    candidates: HashMap<String, GameCandidate>,
    reviews: HashMap<String, ReviewSnapshot>,
    active_runs: HashMap<String, RunnerControlHandle>,
    run_snapshots: HashMap<String, RunSnapshotResponse>,
    known_installs: HashMap<String, PathBuf>,
    /// The diagnostics ZIP this session exported last, for "Show in folder".
    last_diagnostics_export: Option<PathBuf>,
}

#[derive(Clone)]
struct ReviewSnapshot {
    expires_at: Instant,
    digest: String,
    recipe_digest: String,
    selection_digest: String,
    plan_digest: String,
    /// The BG:EE + SoD source; `None` for a standalone collection.
    bg1: Option<GameCandidate>,
    /// The BG2:EE source, or a standalone collection's one game.
    bg2: GameCandidate,
    request: InstallCommandRequest,
    engine_identity: InstallReviewIdentity,
}

/// The wire slot whose candidate id names a source game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SourceSlot {
    Bg1,
    Bg2,
}

/// Native adapter configuration and process-local review/run registries shared by commands.
#[derive(Clone)]
pub struct NativeBridge {
    /// The app this bridge serves: its collection, folders, texts and features.
    flavor: &'static AppFlavor,
    resource_root: Option<PathBuf>,
    profile_id: String,
    profile_defaults: BTreeMap<String, bool>,
    recipe: PathBuf,
    preset: String,
    cache: PathBuf,
    app_data: Option<PathBuf>,
    /// Where installations are locked: below LOCALAPPDATA, independent of `app_data`.
    target_locks: Option<bg_engine::lock::TargetLockNamespace>,
    engine: Arc<dyn BridgeEngine>,
    system: Arc<dyn BridgeSystem>,
    startup_install_id: Option<String>,
    runtime: Arc<Mutex<BridgeRuntime>>,
    sequence: Arc<AtomicU64>,
}

pub struct AppUpdateGuard(Arc<Mutex<BridgeRuntime>>);

struct RemovalGuard(Arc<Mutex<BridgeRuntime>>);

impl Drop for RemovalGuard {
    fn drop(&mut self) {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .removal_active = false;
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallationRemovalPreview {
    pub install_id: String,
    pub display_name: String,
    pub managed_root: String,
    pub action: bg_engine::removal::RemovalAction,
    /// Why the folder will not be deleted, only when the action removes just the entry.
    pub reason: Option<String>,
    /// Advisory only: never part of the removal plan, token identity or journal.
    pub approximate_size_bytes: Option<String>,
    pub preserved_save_path: Option<String>,
    /// The saved-game profile the game never used, which removal deletes too.
    pub unused_save_path: Option<String>,
    pub confirmation_token: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallationRemovalResult {
    /// The unused saved-game profile the preview named, when it stays after all.
    pub unused_save_path_kept: Option<String>,
}

impl Drop for AppUpdateGuard {
    fn drop(&mut self) {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .app_update_active = false;
    }
}

/// One engine event with a JS-lossless sequence and opaque process-local run identity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RunEventEnvelope {
    pub run_id: String,
    pub sequence_as_string: String,
    pub event: EngineEvent,
}

/// An event sink that sequences delivery and deliberately ignores a dropped listener.
pub struct SequencedEventSink {
    run_id: String,
    sequence: AtomicU64,
    listener: Arc<dyn Fn(RunEventEnvelope) + Send + Sync>,
}

impl SequencedEventSink {
    pub fn new(
        run_id: impl Into<String>,
        listener: impl Fn(RunEventEnvelope) + Send + Sync + 'static,
    ) -> Self {
        Self {
            run_id: run_id.into(),
            sequence: AtomicU64::new(0),
            listener: Arc::new(listener),
        }
    }
}

impl EventSink for SequencedEventSink {
    fn emit(&self, event: EngineEvent) {
        let sequence = self.sequence.fetch_add(1, Ordering::Relaxed) + 1;
        (self.listener)(RunEventEnvelope {
            run_id: self.run_id.clone(),
            sequence_as_string: sequence.to_string(),
            event,
        });
    }
}

/// Read-only destination safety result shown before Review.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DestinationEvaluationResponse {
    /// Display-only normalized path; freezing the review resolves and validates it again.
    pub path: String,
    pub safe: bool,
    pub title: String,
    pub detail: String,
    /// The part of `detail` the install screen shows even for a usable folder: CEBG installs
    /// into a new folder inside the chosen one, or the folder may be changed by Steam or Windows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// Player-editable defaults for a new installation. Computing these never writes to disk.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct InstallationDefaultsResponse {
    /// Initial editable installation name.
    pub name: String,
    /// Display-only suggested location; computing it does not create or authorize the folder.
    pub path: String,
}

/// Frozen, server-owned review identity. The opaque token is short-lived and single-use.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FrozenReviewResponse {
    pub review_token: String,
    pub digest: String,
    pub display_name: String,
    /// Display-only destination backed by the canonical path frozen in the server-side review.
    pub destination: String,
    pub game_labels: Vec<String>,
    pub evaluation: EvaluateBuildResponse,
}

/// Immediate response from a detached install or resume worker.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StartBuildResponse {
    pub run_id: String,
}

/// Verified manual archive copied into the installer-owned cache.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ManualArchiveResponse {
    pub artifact_id: String,
    pub filename: String,
    pub sha256: String,
    pub length: u64,
}

/// One selected manual artifact and its exact installer-owned cache readiness.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ManualDownloadRequirementResponse {
    pub artifact_id: String,
    pub mod_ids: Vec<String>,
    pub title: String,
    pub filename: String,
    pub length: u64,
    pub ready: bool,
    pub detail: Option<String>,
}

/// One sanitized diagnostics archive created through a native file choice.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DiagnosticsExportResponse {
    pub path: String,
}

/// One discovered saved-game slot belonging to a managed installation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SaveSlotResponse {
    pub mode: String,
    pub mode_label: String,
    pub folder_name: String,
    pub display_name: String,
    pub area: Option<String>,
    pub modified_at_millis: u64,
    pub created_at_secs: Option<u64>,
    pub size_bytes: u64,
}

/// Player's save selection for a launcher save-debug export.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum SaveSelectionInput {
    Latest,
    Specific {
        mode: String,
        folder_name: String,
        expected_created_secs: Option<u64>,
    },
    None,
}

/// The GitHub issue page was opened with a report filled in.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReportIssueResponse {
    /// The report did not fit into the address; the page asks for the whole text.
    pub shortened: bool,
}

/// Display-only path returned after writing a verified CEBG launcher shortcut.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DesktopShortcutResponse {
    pub path: String,
}

/// One immutable registry record projected without exposing executable authority.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ManagedInstallationResponse {
    pub id: String,
    pub name: String,
    /// Display-only installation directory; actions accept the registry id, not this path.
    pub path: String,
    pub status: String,
    pub receipt_path: Option<String>,
    /// Display-only verified launcher path; actions still accept only the registry id.
    pub launch_path: Option<String>,
    /// Display-only isolated game profile (saves, portraits); actions accept the registry id.
    pub profile_path: Option<String>,
    /// Successful receipt completion time used only for launcher display and ordering.
    pub completed_at_millis: Option<u64>,
    pub available: bool,
    pub patch_recovery_needed: bool,
    pub resumable: bool,
    pub recipe_version: Option<String>,
    pub consistency: Option<crate::consistency::ConsistencySummary>,
    pub radar_version: Option<String>,
    pub cir_configurator_available: bool,
    pub customized: bool,
}

/// Process-local run snapshot. Durable restart recovery remains an explicit post-v0 slice.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RunSnapshotResponse {
    pub run_id: String,
    pub status: String,
    pub events: Vec<RunEventEnvelope>,
    pub report: Option<CampaignReport>,
    pub error: Option<CommandError>,
}

/// Native backend identity returned during application startup.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BootstrapResponse {
    /// Always `native` for this bridge.
    pub mode: String,
    /// Compiled engine crate version.
    pub engine_version: String,
    pub application_version: String,
    pub profiles: Vec<InstallProfileResponse>,
    pub selected_profile: String,
    /// Signed recipe release version; absent until Task 20 supplies it.
    pub recipe_version: Option<String>,
    /// Optional semantic launcher hint; callers must still match it to a current registry record.
    pub startup_install_id: Option<String>,
    /// The standalone collection a standalone app installs; absent in the Baldur's Gate app,
    /// whose interface knows its two sources.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collection: Option<CollectionResponse>,
}

/// What the interface of a standalone app needs to know about its collection.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CollectionResponse {
    /// Flavor key the interface compares with the flavor it was built for.
    pub flavor: String,
    pub game: bg_engine::manifest::CollectionGame,
    pub product_name: String,
    /// The source games, in the wire slots their candidate ids use.
    pub sources: Vec<SourceSlotResponse>,
}

/// One source game of a collection and the wire slot that carries its candidate id.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SourceSlotResponse {
    /// `bg1` or `bg2`; a standalone collection's one game uses `bg2`.
    pub slot: String,
    pub role: GameRole,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct InstallProfileResponse {
    pub id: String,
    pub label: String,
    pub description: String,
}

/// Parses one launcher-provided install identity without granting it filesystem authority.
pub fn parse_startup_install_id<I, S>(arguments: I) -> Option<String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let mut selected = None;
    for argument in arguments {
        let Some(argument) = argument.as_ref().to_str() else {
            continue;
        };
        let Some(install_id) = argument.strip_prefix("--install-id=") else {
            continue;
        };
        if install_id.is_empty() || selected.is_some() {
            return None;
        }
        selected = Some(install_id.to_owned());
    }
    selected
}

/// Player-facing freshness category for one candidate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CandidateFreshness {
    /// All profiled evidence matches a clean release.
    Fresh,
    /// A mod-sensitive surface differs.
    Modified,
    /// The executable version is unsupported.
    UnsupportedVersion,
    /// Siege of Dragonspear is missing.
    MissingSod,
    /// The storefront has not completed release acceptance.
    UnverifiedStorefront,
    /// Core hashes do not match a known clean variant.
    UnknownFingerprint,
    /// The game is set to a language other than English.
    UnsupportedLocale,
    /// Leftovers of earlier mod installs, which the copy leaves out.
    LeftOut,
    /// Siege of Dragonspear is already merged into the folder (Beamdog copies).
    SodMerged,
    /// Files every installation needs are missing.
    MissingFiles,
    /// Game files could not be read.
    Unreadable,
    /// A Microsoft Store folder that Windows protects.
    ProtectedFolder,
}

/// UI-safe projection of an inspected source game.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GameCandidateResponse {
    /// Stable semantic identity independent of list position.
    pub id: String,
    /// Human-readable game, storefront, and status.
    pub label: String,
    /// Human-readable source directory; later commands use its server-side semantic id.
    pub path: String,
    /// Storefront profile used by the engine.
    pub storefront: String,
    /// Four-part executable product version, when readable.
    pub build: Option<String>,
    /// Highest-priority freshness category.
    pub freshness: CandidateFreshness,
    /// Whether an installation can use this exact source, tested or with warnings.
    pub eligible: bool,
    /// Whether it is the tested setup (store, version, language and files); a usable source
    /// that is not tested installs with the warnings in `findings`.
    pub tested: bool,
    /// Every engine finding, without suppressing simultaneous problems.
    pub findings: Vec<String>,
}

/// Independently grouped BG1 and BG2 discovery results.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GameDiscoveryResponse {
    /// BGEE plus SoD candidates.
    pub bg1_candidates: Vec<GameCandidateResponse>,
    /// BG2EE candidates.
    pub bg2_candidates: Vec<GameCandidateResponse>,
    /// Best BG1 candidate identity, or an empty string when none was found.
    pub selected_bg1_id: String,
    /// Best BG2 candidate identity, or an empty string when none was found.
    pub selected_bg2_id: String,
}

/// One phase of the exact resolved plan, without WeiDU component numbers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PhaseSummaryResponse {
    /// Stable phase id.
    pub id: String,
    /// Player-facing title.
    pub title: String,
    /// Short explanation of the phase.
    pub detail: String,
}

/// Safe plan projection used by the setup screen.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PlanSummaryResponse {
    /// Selected phases in execution order.
    pub phases: Vec<PhaseSummaryResponse>,
}

/// Semantic recipe evaluation returned to the frontend.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EvaluateBuildResponse {
    /// Engine-owned controls.
    pub view: RecipeView,
    /// Complete normalized semantic selection.
    pub normalized_selection: NormalizedSelection,
    /// Nonfatal compatibility and omission findings.
    pub findings: Vec<SelectionFinding>,
    /// Phase-only plan projection; numeric component identities remain native.
    pub plan: PlanSummaryResponse,
    /// Number of currently selected visible controls.
    pub selected_choice_count: usize,
    pub manual_checkpoint_options: Vec<bg_engine::manual_checkpoint::CheckpointComponent>,
    /// Derived feature-group states (on/off/mixed); the authored groups are in `view.groups`.
    pub groups: Vec<bg_engine::recipe_view::FeatureGroupEvaluation>,
}

impl NativeBridge {
    /// Creates the production adapter over system game discovery.
    pub fn new(recipe: impl Into<PathBuf>, preset: impl Into<String>) -> Self {
        let recipe = recipe.into();
        let cache = recipe
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(".chriz-cache");
        Self::with_configuration(
            recipe,
            preset.into(),
            cache,
            default_application_data_root(crate::flavor::CURRENT),
            system_target_locks(),
            Arc::new(SystemBridgeEngine),
            Arc::new(SystemBridgeSystem),
        )
    }

    /// Creates the production adapter from Tauri's trusted packaged-resource directory.
    pub fn from_resource_dir(resource_dir: &Path) -> Self {
        let mut bridge = Self::new(resource_dir.join("manifest"), "chris-recommended");
        bridge.resource_root = Some(resource_dir.to_path_buf());
        bridge.use_packaged_default();
        bridge
    }

    /// Creates the production adapter with a native-owned writable cache directory.
    pub fn from_resource_dir_with_cache(resource_dir: &Path, cache: &Path) -> Self {
        Self::from_resource_dir_for_flavor(resource_dir, cache, crate::flavor::CURRENT)
    }

    /// Creates the adapter of one app flavor over packaged resources: its bundled collection,
    /// its registry folder below `LOCALAPPDATA` and its features.
    #[doc(hidden)]
    pub fn from_resource_dir_for_flavor(
        resource_dir: &Path,
        cache: &Path,
        flavor: &'static AppFlavor,
    ) -> Self {
        let mut bridge = Self::with_configuration(
            resource_dir.join("manifest"),
            "chris-recommended".to_owned(),
            cache.to_path_buf(),
            default_application_data_root(flavor),
            system_target_locks(),
            Arc::new(SystemBridgeEngine),
            Arc::new(SystemBridgeSystem),
        );
        bridge.flavor = flavor;
        bridge.resource_root = Some(resource_dir.to_path_buf());
        bridge.use_packaged_default();
        bridge
    }

    /// Serves another app flavor with the injected engine, host and application data. Only
    /// tests switch flavors; production bridges are built for the compiled one.
    #[doc(hidden)]
    pub fn with_flavor(mut self, flavor: &'static AppFlavor) -> Self {
        self.flavor = flavor;
        if let Some(collection) = &flavor.standalone {
            self.profile_id = collection.profile_id.to_owned();
            self.profile_defaults.clear();
        }
        self
    }

    fn use_packaged_default(&mut self) {
        let Some(root) = &self.resource_root else {
            return;
        };
        if let Some(collection) = &self.flavor.standalone {
            // A standalone app installs only its own collection; it has no fallback recipe.
            self.recipe = root.join(collection.recipe);
            self.profile_id = collection.profile_id.to_owned();
            return;
        }
        let curated = root.join("recipes/curated-full-current");
        if curated.join("collection.toml").is_file() {
            self.recipe = curated;
            self.profile_id = "curated-full-current".to_owned();
        }
    }

    pub fn profiles(&self) -> Vec<InstallProfileResponse> {
        if let Some(collection) = &self.flavor.standalone {
            return vec![InstallProfileResponse {
                id: collection.profile_id.to_owned(),
                label: collection.profile_label.to_owned(),
                description: collection.profile_description.to_owned(),
            }];
        }
        // A bundled historical recipe is evidence, not an approved install selection.
        let mut profiles = Vec::new();
        if self.resource_root.as_ref().is_some_and(|root| {
            root.join("recipes/curated-full-current/collection.toml")
                .is_file()
        }) {
            profiles.push(InstallProfileResponse {
                id: "curated-full-current".to_owned(),
                label: "Full curated setup".to_owned(),
                description:
                    "Your curated collection. Some mods need a manually supplied download."
                        .to_owned(),
            });
            profiles.push(InstallProfileResponse {
                id: "qol-only".to_owned(),
                label: "Quality of life only".to_owned(),
                description: "Start with EEex, BuffBot, inventory tools and interface tweaks. No SCS or Challenge Mode by default.".to_owned(),
            });
        }
        profiles.push(InstallProfileResponse {
            id: "public-alpha".to_owned(),
            label: "Smaller downloadable setup".to_owned(),
            description: "Limited setup using automatically downloadable mods only.".to_owned(),
        });
        profiles
    }

    pub fn select_profile(&self, id: &str) -> Result<Self, CommandError> {
        let mut runtime = self.runtime_lock();
        if !runtime.active_runs.is_empty() || runtime.app_update_active || runtime.removal_active {
            return Err(CommandError::new(
                "build_active",
                "Wait for the installation to finish.",
                "Change setup after the current operation finishes.",
                "profile selection during an active operation",
            ));
        }
        if id == "creator-full-current" {
            return Err(CommandError::new(
                "profile_requires_curation",
                "This historical setup does not match the curated collection.",
                "Choose one of the curated setups included in this release.",
                "legacy WeiDU replay bypasses recorded curation and must not be installed",
            ));
        }
        if !self.profiles().iter().any(|profile| profile.id == id) {
            return Err(CommandError::new(
                "unknown_profile",
                "That setup is unavailable.",
                "Choose one of the included setups.",
                id,
            ));
        }
        let root = self.resource_root.as_ref().ok_or_else(|| {
            CommandError::new(
                "unknown_profile",
                "Setup selection is unavailable.",
                format!("Use a packaged {} release.", self.flavor.short_name),
                "no packaged resource root",
            )
        })?;
        let mut next = self.clone();
        next.profile_id = id.to_owned();
        next.recipe = root.join(match &self.flavor.standalone {
            Some(collection) => collection.recipe,
            None if matches!(id, "curated-full-current" | "qol-only") => {
                "recipes/curated-full-current"
            }
            None => "manifest",
        });
        next.preset = "chris-recommended".to_owned();
        next.profile_defaults.clear();
        if id == "qol-only" {
            // Use the signed full catalog, including its dependencies and install order.
            // Opt in by semantic id so future additions to the full setup stay off here.
            #[derive(serde::Deserialize)]
            struct QolSection {
                included: Vec<String>,
            }
            let sections: Vec<QolSection> =
                serde_json::from_str(include_str!("../../src/qol.json"))
                    .expect("bundled quality of life choices");
            let included: BTreeSet<_> = sections.into_iter().flat_map(|s| s.included).collect();
            let manifest = Manifest::load(&next.recipe)
                .map_err(|error| checkpoint_command_error("recipe_load_failed", error))?;
            next.profile_defaults = manifest
                .collection
                .features
                .iter()
                .filter(|feature| {
                    matches!(feature.decision, Decision::Default | Decision::Optional)
                })
                .map(|feature| (feature.id.clone(), included.contains(&feature.id)))
                .collect();
        }
        runtime.reviews.clear();
        Ok(next)
    }

    fn profile_overrides(&self, selection: Option<&NormalizedSelection>) -> SelectionOverrides {
        let mut overrides = selection.map(selection_overrides).unwrap_or_default();
        for (id, enabled) in &self.profile_defaults {
            if !selection.is_some_and(|state| state.features.contains_key(id)) {
                overrides
                    .features
                    .push(format!("{id}={}", if *enabled { "on" } else { "off" }));
            }
        }
        overrides
    }

    fn validation_profile(&self) -> ValidationProfile {
        ValidationProfile::PublicAlpha
    }

    pub fn recipe_version(&self) -> Result<Option<String>, CommandError> {
        bg_engine::cli::recipe_release_version(&self.recipe).map_err(CommandError::from_cli)
    }

    /// Attaches a process-start selection hint that remains subject to registry validation.
    pub fn with_startup_install_id(mut self, startup_install_id: Option<String>) -> Self {
        self.startup_install_id = startup_install_id;
        self
    }

    /// Replaces only host discovery, allowing deterministic command-contract tests.
    ///
    /// Like the other test constructors, it serves the Baldur's Gate app in either build, so
    /// command-contract tests do not depend on the compiled flavor; [`Self::with_flavor`]
    /// switches it.
    #[doc(hidden)]
    pub fn with_discoverer<F>(
        recipe: impl Into<PathBuf>,
        preset: impl Into<String>,
        discoverer: F,
    ) -> Self
    where
        F: Fn(&Path) -> Result<Vec<GameCandidate>, CliError> + Send + Sync + 'static,
    {
        let recipe = recipe.into();
        let cache = recipe
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(".chriz-cache");
        Self::with_configuration(
            recipe,
            preset.into(),
            cache,
            default_application_data_root(&crate::flavor::BG),
            system_target_locks(),
            Arc::new(DiscovererBridgeEngine {
                discoverer: Arc::new(discoverer),
                system: SystemBridgeEngine,
            }),
            Arc::new(SystemBridgeSystem),
        )
        .with_flavor(&crate::flavor::BG)
    }

    /// Injects all engine effects while retaining the production bridge state machine.
    #[doc(hidden)]
    pub fn with_engine(
        recipe: impl Into<PathBuf>,
        preset: impl Into<String>,
        cache: impl Into<PathBuf>,
        engine: Arc<dyn BridgeEngine>,
    ) -> Self {
        let cache = cache.into();
        let app_data = cache
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("app-data");
        let target_locks = test_target_locks(&app_data);
        Self::with_configuration(
            recipe.into(),
            preset.into(),
            cache,
            Some(app_data),
            target_locks,
            engine,
            Arc::new(SystemBridgeSystem),
        )
        .with_flavor(&crate::flavor::BG)
    }

    /// Injects engine and host services plus the exact managed-install registry root.
    #[doc(hidden)]
    pub fn with_engine_and_system(
        recipe: impl Into<PathBuf>,
        preset: impl Into<String>,
        cache: impl Into<PathBuf>,
        app_data: impl Into<PathBuf>,
        engine: Arc<dyn BridgeEngine>,
        system: Arc<dyn BridgeSystem>,
    ) -> Self {
        let app_data = app_data.into();
        let target_locks = test_target_locks(&app_data);
        Self::with_configuration(
            recipe.into(),
            preset.into(),
            cache.into(),
            Some(app_data),
            target_locks,
            engine,
            system,
        )
        .with_flavor(&crate::flavor::BG)
    }

    /// Validates the complete public-alpha recipe and its configured preset.
    pub fn bootstrap(&self) -> Result<BootstrapResponse, CommandError> {
        validate_recipe(&self.recipe, self.validation_profile()).map_err(CommandError::from_cli)?;
        self.check_collection(&Manifest::load(&self.recipe).map_err(recipe_load_error)?)?;
        GameProfiles::load(self.recipe.join("game-builds")).map_err(|error| {
            CommandError::new(
                "game_profiles_failed",
                "Verified game detection data is unavailable.",
                "Install a release that includes verified game profiles.",
                error.to_string(),
            )
        })?;
        plan_recipe(
            &self.recipe,
            &self.preset,
            "windows",
            &self.profile_overrides(None),
        )
        .map_err(CommandError::from_cli)?;
        Ok(BootstrapResponse {
            mode: "native".to_owned(),
            engine_version: bg_engine::VERSION.to_owned(),
            application_version: crate::flavor::APP_VERSION.to_owned(),
            profiles: self.profiles(),
            selected_profile: self.profile_id.clone(),
            recipe_version: self.recipe_version()?,
            startup_install_id: self.startup_install_id.clone(),
            collection: self.collection_response(),
        })
    }

    fn collection_response(&self) -> Option<CollectionResponse> {
        let collection = self.flavor.standalone.as_ref()?;
        Some(CollectionResponse {
            flavor: self.flavor.key.to_owned(),
            game: self.flavor.game,
            product_name: self.flavor.product_name.to_owned(),
            sources: vec![SourceSlotResponse {
                slot: "bg2".to_owned(),
                role: collection.source_role,
                label: collection.source_role.display_name().to_owned(),
            }],
        })
    }

    /// Refuses a recipe made for another app: its game and its registry folder must be this
    /// app's, or its installations would land in a registry this app never lists.
    fn check_collection(&self, manifest: &Manifest) -> Result<(), CommandError> {
        let collection = &manifest.collection;
        let directory = collection
            .application_data_directory
            .as_deref()
            .unwrap_or(bg_engine::registry::names::DEFAULT_APPLICATION_DATA_DIRECTORY);
        if collection.game == self.flavor.game
            && directory == self.flavor.application_data_directory
        {
            return Ok(());
        }
        Err(CommandError::new(
            "collection_mismatch",
            format!(
                "This installer recipe is not a {} collection.",
                self.flavor.product_name
            ),
            format!(
                "Reinstall {} from its official download.",
                self.flavor.product_name
            ),
            format!(
                "recipe {} installs {:?} with records in {directory:?}; {} installs {:?} with records in {:?}",
                manifest.root.display(),
                collection.game,
                self.flavor.product_name,
                self.flavor.game,
                self.flavor.application_data_directory
            ),
        ))
    }

    /// The wire slot of a source role in this app: BG1 and BG2 in the Baldur's Gate app, `bg2`
    /// for the one game of a standalone app, and none for another app's game.
    fn source_slot(&self, role: GameRole) -> Option<SourceSlot> {
        match &self.flavor.standalone {
            Some(collection) => (role == collection.source_role).then_some(SourceSlot::Bg2),
            None => match role {
                GameRole::BgeeSod => Some(SourceSlot::Bg1),
                GameRole::Bg2ee => Some(SourceSlot::Bg2),
                GameRole::Iwdee => None,
            },
        }
    }

    /// Discovers and independently groups installed BG1 and BG2 sources.
    pub fn discover_games(&self) -> Result<GameDiscoveryResponse, CommandError> {
        let candidates = self
            .engine
            .discover(&self.recipe)
            .map_err(CommandError::from_cli)?;
        let mut bg1_candidates = Vec::new();
        let mut bg2_candidates = Vec::new();
        for candidate in candidates {
            // This app never installs another app's game; ignore its candidates.
            let Some(slot) = self.source_slot(candidate.role) else {
                continue;
            };
            let response = project_candidate(candidate.clone())?;
            self.runtime_lock()
                .candidates
                .insert(response.id.clone(), candidate);
            match slot {
                SourceSlot::Bg1 => bg1_candidates.push(response),
                SourceSlot::Bg2 => bg2_candidates.push(response),
            }
        }
        sort_candidates(&mut bg1_candidates);
        sort_candidates(&mut bg2_candidates);
        let selected_bg1_id = bg1_candidates
            .first()
            .map(|candidate| candidate.id.clone())
            .unwrap_or_default();
        let selected_bg2_id = bg2_candidates
            .first()
            .map(|candidate| candidate.id.clone())
            .unwrap_or_default();
        Ok(GameDiscoveryResponse {
            bg1_candidates,
            bg2_candidates,
            selected_bg1_id,
            selected_bg2_id,
        })
    }

    /// Validates one explicit path against the configured immutable profiles.
    pub fn inspect_game_path(
        &self,
        role: GameRole,
        path: &Path,
    ) -> Result<GameCandidateResponse, CommandError> {
        let candidate = self
            .engine
            .inspect_explicit(&self.recipe, role, path)
            .map_err(CommandError::from_cli)?;
        let response = project_candidate(candidate.clone())?;
        self.runtime_lock()
            .candidates
            .insert(response.id.clone(), candidate);
        Ok(response)
    }

    /// Validates a native folder choice immediately; cancellation leaves bridge state unchanged.
    pub fn choose_game_folder(
        &self,
        role: GameRole,
        selected: Option<PathBuf>,
    ) -> Result<Option<GameCandidateResponse>, CommandError> {
        selected
            .map(|path| self.inspect_game_path(role, &path))
            .transpose()
    }

    /// Evaluates the configured preset plus a normalized semantic frontend selection.
    pub fn evaluate_build(
        &self,
        selection: &NormalizedSelection,
    ) -> Result<EvaluateBuildResponse, CommandError> {
        let report = plan_recipe(
            &self.recipe,
            &self.preset,
            &selection.platform,
            &self.profile_overrides(Some(selection)),
        )
        .map_err(CommandError::from_cli)?;
        let manifest = Manifest::load(&self.recipe)
            .map_err(|error| checkpoint_command_error("recipe_load_failed", error))?;
        Ok(project_evaluation(report.evaluation, &manifest))
    }

    /// Lists selected manual artifacts and verifies only their exact installer-owned cache paths.
    pub fn inspect_manual_downloads(
        &self,
        selection: &NormalizedSelection,
    ) -> Result<Vec<ManualDownloadRequirementResponse>, CommandError> {
        let report = plan_recipe(
            &self.recipe,
            &self.preset,
            &selection.platform,
            &self.profile_overrides(Some(selection)),
        )
        .map_err(CommandError::from_cli)?;
        self.manual_download_requirements(&report.evaluation.plan)
    }

    fn manual_download_requirements(
        &self,
        plan: &InstallPlan,
    ) -> Result<Vec<ManualDownloadRequirementResponse>, CommandError> {
        let manifest = Manifest::load(&self.recipe).map_err(|error| {
            CommandError::new(
                "recipe_load_failed",
                "The installer recipe could not be verified.",
                "Repair or replace the installer recipe, then try again.",
                error.to_string(),
            )
        })?;
        let mut owners = BTreeMap::<String, BTreeSet<String>>::new();
        for run in &plan.runs {
            for artifact_id in [&run.artifact_id, &run.weidu_artifact_id] {
                let artifact = manifest.artifacts.get(artifact_id).ok_or_else(|| {
                    invalid_manual_contract(artifact_id, "resolved artifact metadata")
                })?;
                if artifact.acquisition == AcquisitionPolicy::ManualUserSupplied {
                    owners
                        .entry(artifact_id.clone())
                        .or_default()
                        .insert(run.mod_id.clone());
                }
            }
        }

        owners
            .into_iter()
            .map(|(artifact_id, mod_ids)| {
                let artifact = &manifest.artifacts[&artifact_id];
                let filename = artifact
                    .source
                    .expected_filename
                    .as_deref()
                    .filter(|filename| {
                        let mut components = Path::new(filename).components();
                        matches!(components.next(), Some(Component::Normal(_)))
                            && components.next().is_none()
                    })
                    .ok_or_else(|| {
                        invalid_manual_contract(&artifact_id, "safe expected filename")
                    })?;
                let length = artifact.source.expected_length.ok_or_else(|| {
                    invalid_manual_contract(&artifact_id, "expected archive length")
                })?;
                let mod_ids = mod_ids.into_iter().collect::<Vec<_>>();
                let title = mod_ids
                    .iter()
                    .map(|mod_id| {
                        manifest
                            .mods
                            .get(mod_id)
                            .map(|mod_file| mod_file.name.as_str())
                            .unwrap_or(mod_id.as_str())
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                let path = self.cache.join("manual").join(filename);
                let (ready, detail) =
                    inspect_manual_cache_file(&path, &artifact.source.sha256, length, filename);
                Ok(ManualDownloadRequirementResponse {
                    artifact_id,
                    mod_ids,
                    title,
                    filename: filename.to_owned(),
                    length,
                    ready,
                    detail,
                })
            })
            .collect()
    }

    fn ensure_manual_downloads_ready(&self, plan: &InstallPlan) -> Result<(), CommandError> {
        let missing = self
            .manual_download_requirements(plan)?
            .into_iter()
            .filter(|requirement| !requirement.ready)
            .collect::<Vec<_>>();
        if missing.is_empty() {
            return Ok(());
        }
        let detail = missing
            .iter()
            .map(|requirement| {
                format!(
                    "{} ({}): {}",
                    requirement.title,
                    requirement.filename,
                    requirement.detail.as_deref().unwrap_or("not ready")
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        Err(CommandError::new(
            "manual_download_required",
            "A selected mod still needs its official download.",
            "Choose the exact official archive, or skip that mod before starting the installation.",
            detail,
        ))
    }

    /// Validates a prospective managed-copy destination without creating or claiming it.
    /// A standalone app passes an empty `bg1_candidate_id` and its one game in the `bg2` slot.
    pub fn inspect_destination(
        &self,
        destination: &Path,
        bg1_candidate_id: &str,
        bg2_candidate_id: &str,
    ) -> Result<DestinationEvaluationResponse, CommandError> {
        let (bg1, bg2) = self.registered_sources(bg1_candidate_id, bg2_candidate_id)?;
        let mut response = inspect_destination_path(
            destination,
            &source_roots(bg1.as_ref(), &bg2),
            &self.cache,
            self.flavor.short_name,
            self.flavor.default_installation_name,
            &self.registered_install_roots()?,
        )?;
        response.path = display_windows_path(Path::new(&response.path))?;
        Ok(response)
    }

    /// Validates a native destination choice immediately; cancellation is a no-op.
    pub fn choose_destination_folder(
        &self,
        selected: Option<PathBuf>,
        bg1_candidate_id: &str,
        bg2_candidate_id: &str,
    ) -> Result<Option<DestinationEvaluationResponse>, CommandError> {
        selected
            .map(|path| self.inspect_destination(&path, bg1_candidate_id, bg2_candidate_id))
            .transpose()
    }

    /// Verifies and publishes one user-selected archive using only trusted recipe metadata.
    pub fn supply_manual_archive(
        &self,
        artifact_id: &str,
        selected: Option<PathBuf>,
    ) -> Result<Option<ManualArchiveResponse>, CommandError> {
        let Some(selected) = selected else {
            return Ok(None);
        };
        validate_recipe(&self.recipe, self.validation_profile()).map_err(CommandError::from_cli)?;
        let manifest = Manifest::load(&self.recipe).map_err(|error| {
            CommandError::new(
                "recipe_load_failed",
                "The installer recipe could not be verified.",
                "Repair or replace the installer recipe, then try again.",
                error.to_string(),
            )
        })?;
        let artifact = manifest.artifacts.get(artifact_id).ok_or_else(|| {
            CommandError::new(
                "manual_archive_unknown",
                "That archive is not part of this installer recipe.",
                "Return to the build screen and choose the archive requested there.",
                format!("unknown manual artifact id {artifact_id:?}"),
            )
        })?;
        if artifact.acquisition != AcquisitionPolicy::ManualUserSupplied {
            return Err(CommandError::new(
                "manual_archive_not_allowed",
                "That recipe artifact is not supplied manually.",
                "Return to the build screen and choose the archive requested there.",
                format!("artifact {artifact_id:?} is {:?}", artifact.acquisition),
            ));
        }
        let filename = artifact
            .source
            .expected_filename
            .as_deref()
            .filter(|filename| {
                let mut components = Path::new(filename).components();
                matches!(components.next(), Some(Component::Normal(_)))
                    && components.next().is_none()
            })
            .ok_or_else(|| invalid_manual_contract(artifact_id, "safe expected filename"))?;
        let expected_length = artifact
            .source
            .expected_length
            .ok_or_else(|| invalid_manual_contract(artifact_id, "expected archive length"))?;
        bg_engine::acquire::ArtifactCache::open(&self.cache).map_err(|error| {
            CommandError::new(
                "cache_unavailable",
                "The installer cache is not writable.",
                "Choose a writable local app-data location and try again.",
                error.to_string(),
            )
        })?;
        let destination = self.cache.join("manual").join(filename);
        // A newer or different file than the reviewed one is accepted as chosen, as a newer
        // file under a mod's official link is; only its size is bounded here.
        let published = bg_engine::acquire::publish_chosen_manual_archive(
            &selected,
            &destination,
            &artifact.source.sha256,
            expected_length,
            bg_engine::acquire::served_length_limit(expected_length),
        )
        .map(|chosen| chosen.archive)
        .map_err(|error| {
            CommandError::new(
                "manual_archive_invalid",
                "That file cannot be used for this mod.",
                "Choose the archive you downloaded from the mod's page named on the install screen.",
                error.to_string(),
            )
        })?;
        Ok(Some(ManualArchiveResponse {
            artifact_id: artifact.id.clone(),
            filename: filename.to_owned(),
            sha256: published.sha256,
            length: published.length,
        }))
    }

    /// Returns the sole extension allowed by this manual artifact's validated archive kind.
    #[doc(hidden)]
    pub fn manual_archive_filter_extensions(
        &self,
        artifact_id: &str,
    ) -> Result<Vec<String>, CommandError> {
        validate_recipe(&self.recipe, self.validation_profile()).map_err(CommandError::from_cli)?;
        let manifest = Manifest::load(&self.recipe).map_err(|error| {
            CommandError::new(
                "recipe_load_failed",
                "The installer recipe could not be verified.",
                "Repair or replace the installer recipe, then try again.",
                error.to_string(),
            )
        })?;
        let artifact = manifest.artifacts.get(artifact_id).ok_or_else(|| {
            CommandError::new(
                "manual_archive_unknown",
                "That file is not part of this installer recipe.",
                "Return to setup and choose the download requested there.",
                format!("unknown manual artifact id {artifact_id:?}"),
            )
        })?;
        if artifact.acquisition != AcquisitionPolicy::ManualUserSupplied {
            return Err(CommandError::new(
                "manual_archive_not_allowed",
                "That recipe file is not supplied manually.",
                "Return to setup and use the requested download action.",
                format!("artifact {artifact_id:?} is {:?}", artifact.acquisition),
            ));
        }
        let first = match artifact.archive.kind {
            ArchiveKind::Zip => "zip",
            ArchiveKind::Iemod => "iemod",
            ArchiveKind::SelfExtractingRar => "exe",
        };
        let mut extensions = vec![first.to_owned()];
        for extra in ["zip", "iemod", "exe", "rar", "7z"] {
            if extra != first {
                extensions.push(extra.to_owned());
            }
        }
        Ok(extensions)
    }

    /// Opens only the HTTPS manual-download page declared by a verified recipe artifact.
    pub fn open_manual_source(&self, artifact_id: &str) -> Result<(), CommandError> {
        validate_recipe(&self.recipe, self.validation_profile()).map_err(CommandError::from_cli)?;
        let manifest = Manifest::load(&self.recipe).map_err(|error| {
            CommandError::new(
                "recipe_load_failed",
                "The installer recipe could not be verified.",
                "Repair or replace the installer recipe, then try again.",
                error.to_string(),
            )
        })?;
        let artifact = manifest.artifacts.get(artifact_id).ok_or_else(|| {
            CommandError::new(
                "manual_source_unknown",
                "That download page is not part of this installer recipe.",
                "Return to the build screen and use the requested manual download.",
                format!("unknown manual artifact id {artifact_id:?}"),
            )
        })?;
        if artifact.acquisition != AcquisitionPolicy::ManualUserSupplied {
            return Err(CommandError::new(
                "manual_source_not_allowed",
                "That recipe artifact does not use a manual download page.",
                "Return to the build screen and follow the acquisition action shown there.",
                format!("artifact {artifact_id:?} is {:?}", artifact.acquisition),
            ));
        }
        let url = artifact.source.url.trim();
        if !url.starts_with("https://")
            || url.len() == "https://".len()
            || url.chars().any(char::is_whitespace)
        {
            return Err(invalid_manual_contract(
                artifact_id,
                "safe HTTPS source URL",
            ));
        }
        self.system.open_https(url).map_err(|error| {
            CommandError::new(
                "manual_source_open_failed",
                "The manual download page could not be opened.",
                "Open the trusted source shown in the build details and try again.",
                error,
            )
        })
    }

    /// Lists completed managed installs from the immutable app-data registry.
    pub fn list_managed_installations(
        &self,
    ) -> Result<Vec<ManagedInstallationResponse>, CommandError> {
        let mut trace = crate::installation_lookup_trace::LookupTrace::new(
            self.app_data.as_deref(),
            &self.recipe,
            self.resource_root.as_deref(),
        );
        let result = (|| {
            let completed = self.registry_cards()?;
            trace.completed(&completed);
            let completed_ids = completed
                .iter()
                .map(|card| card.record.install_id.clone())
                .collect::<BTreeSet<_>>();
            let mut responses = completed
                .into_iter()
                .map(project_managed_install)
                .collect::<Result<Vec<_>, _>>()?;
            let campaigns = self.campaign_cards()?;
            trace.campaigns(&campaigns, &completed_ids);
            responses.extend(
                campaigns
                    .into_iter()
                    .filter(|card| !completed_ids.contains(&card.record.install_id))
                    .map(|card| project_managed_campaign(card, self.flavor.product_name))
                    .collect::<Result<Vec<_>, _>>()?,
            );
            responses.sort_by(|left, right| left.id.cmp(&right.id));
            let registry = self.registry()?;
            for response in &mut responses {
                response.name = registry
                    .display_name(&response.id)
                    .map_err(installation_name_error)?;
            }
            Ok(responses)
        })();
        trace.finish(&result);
        result
    }

    /// End-summary lines of one completed installation, in English: mods left out because their
    /// downloads could not be used, and downloads or tools that differed from their reviewed
    /// versions. Empty when the installation used exactly the reviewed files.
    pub fn installation_summary(&self, install_id: &str) -> Result<Vec<String>, CommandError> {
        let record = self.available_managed_install(install_id)?.record;
        bg_engine::cli::report_managed_install(&record.managed_root)
            .map(|report| report.notes)
            .map_err(|error| {
                CommandError::new(
                    "installation_summary_unavailable",
                    "The summary of this installation could not be read.",
                    "The installation itself is complete. Export diagnostics from My installs if this keeps happening.",
                    error.to_string(),
                )
            })
    }

    /// Launches the exact verified InfinityLoader path owned by one available registry id.
    pub fn launch_install(
        &self,
        install_id: &str,
        start_radar: bool,
    ) -> Result<LaunchInstallResponse, CommandError> {
        if start_radar {
            self.ensure_feature(self.flavor.radar, "BG Radar Overlay")?;
        }
        // Serialize launch with local removal from the check through process creation.
        let runtime = self.runtime_lock();
        if !runtime.active_runs.is_empty() || runtime.app_update_active || runtime.removal_active {
            return Err(CommandError::new(
                "build_active",
                "The game cannot be launched while an installer build is running.",
                "Wait for the build to finish before launching the campaign.",
                "one or more installer workers are active",
            ));
        }
        let record = self.available_managed_install(install_id)?.record;
        let locks = self
            .target_locks
            .as_ref()
            .ok_or_else(|| removal_error("Application data is unavailable."))?;
        let _target_lock = locks.try_acquire(&record.managed_root).map_err(|error| {
            CommandError::new(
                "managed_install_busy",
                "This installation is in use.",
                "Wait for its installation or removal to finish before launching it.",
                error.to_string(),
            )
        })?;
        bg_engine::patches::launch_guard(&record.managed_root).map_err(patch_error)?;
        bg_engine::mod_upgrades::launch_guard(&record.managed_root).map_err(mod_upgrade_error)?;
        bg_engine::hotpatch::launch_guard(&record.managed_root).map_err(hotpatch_error)?;
        let launch_name = record
            .launch_path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        let game_executable = self
            .flavor
            .primary_role()
            .known_executables()
            .iter()
            .any(|known| launch_name.eq_ignore_ascii_case(known));
        if !launch_name.eq_ignore_ascii_case("InfinityLoader.exe") && !game_executable {
            return Err(CommandError::new(
                "managed_launch_invalid",
                "The managed campaign has no verified InfinityLoader executable.",
                "Run diagnostics and rebuild the campaign before launching it.",
                format!("registered launch path is {}", record.launch_path.display()),
            ));
        }
        let working_directory = record.launch_path.parent().ok_or_else(|| {
            CommandError::new(
                "managed_launch_invalid",
                "The managed campaign launch path is incomplete.",
                "Run diagnostics and rebuild the campaign before launching it.",
                format!(
                    "launch path has no parent: {}",
                    record.launch_path.display()
                ),
            )
        })?;
        // Installations made before the installer seeded a setting get it before the
        // game reads its profile. Playing never depends on it. Those settings are EET's;
        // a standalone game has none.
        let game_settings =
            GameSettingsResponse::from_repair(if self.flavor.standalone.is_some() {
                Ok(false)
            } else {
                self.engine.repair_profile_settings(&record)
            });
        // The game empties its log when it starts, so the last session's log is kept first.
        let game_log = GameLogLaunchResponse::from_kept(bg_engine::game_log::keep_previous(
            &record.managed_root,
        ));
        let exe_for_ingame = self.system.current_exe().ok();
        let _ = bg_engine::ingame_debug::sync_for_managed_install(
            &record.managed_root,
            exe_for_ingame.as_deref(),
            self.flavor.short_name,
        );
        self.system
            .launch(&record.launch_path, working_directory)
            .map_err(|error| {
                let recovery = if launch_name.eq_ignore_ascii_case("InfinityLoader.exe")
                    && !record.launch_path.is_file()
                {
                    "InfinityLoader.exe may have been quarantined by Windows Security or antivirus software. Restore it in Windows Security Protection history and add an exclusion for this game folder, or run diagnostics."
                } else {
                    "Close any running game instance, then try again."
                };
                CommandError::new(
                    "managed_launch_failed",
                    "The managed campaign could not be launched.",
                    recovery,
                    error,
                )
            })?;
        // An unchecked option must not even read/hash the optional add-on's files.
        let radar = if start_radar {
            radar_launch::launch_checked(
                self.system.as_ref(),
                &record.managed_root,
                working_directory,
            )
        } else {
            RadarLaunchResponse::not_requested()
        };
        Ok(LaunchInstallResponse {
            install_id: install_id.to_owned(),
            radar,
            game_settings,
            game_log,
        })
    }

    pub fn install_radar(
        &self,
        install_id: &str,
    ) -> Result<bg_engine::radar::RadarInstallResult, CommandError> {
        self.ensure_feature(self.flavor.radar, "BG Radar Overlay")?;
        let release = bg_engine::radar::check_latest().map_err(radar_error)?;
        let _guard = self.begin_app_update()?;
        let record = self.available_managed_install(install_id)?.record;
        let game_root = record.managed_root.join("game");
        bg_engine::radar::install(
            &self.cache,
            &record.managed_root,
            &game_root,
            &release,
            &bg_engine::events::ConsoleSink,
        )
        .map_err(radar_error)
    }

    pub fn radar_update(&self) -> crate::updates::RadarUpdateResponse {
        let latest = bg_engine::radar::check_latest_with_notes();
        let current_version = self.list_managed_installations().ok().and_then(|copies| {
            copies
                .into_iter()
                .filter(|copy| copy.available)
                .max_by_key(|copy| copy.completed_at_millis)
                .and_then(|copy| copy.radar_version)
        });
        match latest {
            Ok(latest) => {
                let release = latest.release;
                let release_url = format!(
                    "https://github.com/{}/releases/tag/{}",
                    bg_engine::radar::RADAR_REPOSITORY,
                    release.tag
                );
                let release_notes = match latest.notes {
                    Some(notes) => format!(
                        "BG Radar Overlay {} (published {})\n\n{}\n\n{}",
                        release.tag, release.published_at, notes, release_url
                    ),
                    None => format!(
                        "BG Radar Overlay {}\nPublished {}\n{}",
                        release.tag, release.published_at, release_url
                    ),
                };
                crate::updates::RadarUpdateResponse {
                    state: if current_version.as_deref() == Some(release.tag.as_str()) {
                        "up-to-date"
                    } else {
                        "available"
                    }
                    .to_owned(),
                    current_version,
                    available_version: Some(release.tag),
                    detail:
                        "Optional overlay. Updated separately without changing your mods or saves."
                            .to_owned(),
                    release_notes: Some(release_notes),
                }
            }
            Err(error) => crate::updates::RadarUpdateResponse {
                state: "offline".to_owned(),
                current_version,
                available_version: None,
                detail: format!("Could not check BG Radar Overlay: {error}"),
                release_notes: None,
            },
        }
    }

    /// Opens only the managed root attached to one available immutable registry id.
    pub fn open_install_folder(&self, install_id: &str) -> Result<(), CommandError> {
        let record = self.available_managed_install(install_id)?.record;
        self.system
            .open_folder(&record.managed_root)
            .map_err(|error| {
                CommandError::new(
                    "managed_folder_open_failed",
                    "The managed campaign folder could not be opened.",
                    "Check that the campaign folder is still available, then try again.",
                    error,
                )
            })
    }

    /// Opens only the isolated game profile of one available immutable registry id,
    /// after proving it still belongs to that installation.
    pub fn open_profile_folder(&self, install_id: &str) -> Result<(), CommandError> {
        let record = self.available_managed_install(install_id)?.record;
        let profile = self
            .engine
            .prepare_profile_folder(&record)
            .map_err(|error| {
                CommandError::new(
                    "profile_folder_unavailable",
                    "The saves & portraits folder could not be prepared.",
                    "Export diagnostics and share them when you ask for help.",
                    error,
                )
            })?;
        self.system.open_folder(&profile).map_err(|error| {
            CommandError::new(
                "profile_folder_open_failed",
                "The saves & portraits folder could not be opened.",
                "Check that the folder in your Documents is still available, then try again.",
                error,
            )
        })
    }

    /// Launches `cir/cir-configurator.exe` for an available managed installation that has CIR installed.
    pub fn open_cir_configurator(&self, install_id: &str) -> Result<String, CommandError> {
        self.ensure_feature(self.flavor.randomiser_configurator, "Chriz Item Randomiser")?;
        // Serialize configurator launch with installer builds, updates, and local removal.
        let runtime = self.runtime_lock();
        if !runtime.active_runs.is_empty() || runtime.app_update_active || runtime.removal_active {
            return Err(CommandError::new(
                "build_active",
                "Chriz Item Randomiser cannot be opened while an installer operation is running.",
                "Wait for the active operation to finish before configuring Chriz Item Randomiser.",
                "one or more installer operations are active",
            ));
        }
        let record = self.available_managed_install(install_id)?.record;
        let locks = self
            .target_locks
            .as_ref()
            .ok_or_else(|| removal_error("Application data is unavailable."))?;
        let _target_lock = locks.try_acquire(&record.managed_root).map_err(|error| {
            CommandError::new(
                "managed_install_busy",
                "This installation is in use.",
                "Wait for its installation or removal to finish before configuring Chriz Item Randomiser.",
                error.to_string(),
            )
        })?;
        if bg_engine::patches::launch_guard(&record.managed_root).is_err()
            || bg_engine::mod_upgrades::launch_guard(&record.managed_root).is_err()
            || bg_engine::hotpatch::launch_guard(&record.managed_root).is_err()
        {
            return Err(CommandError::new(
                "patch_recovery_needed",
                "Finish update recovery before configuring Chriz Item Randomiser.",
                "Open Updates and restore the interrupted update first.",
                "update recovery guard active",
            ));
        }
        let Some(exe) = cir_configurator_executable(&record.managed_root) else {
            return Err(CommandError::new(
                "cir_configurator_unavailable",
                "Chriz Item Randomiser configurator is not available in this installation.",
                "Check Installation details to verify that Chriz Item Randomiser is installed.",
                "missing override/flrandomiser3.mrk or cir/cir-configurator.exe",
            ));
        };
        let cir_dir = exe.parent().ok_or_else(|| {
            CommandError::new(
                "cir_configurator_unavailable",
                "Chriz Item Randomiser folder could not be resolved.",
                "Open the game folder and start cir\\cir-configurator.exe manually.",
                "missing parent directory for cir-configurator.exe",
            )
        })?;
        self.system.launch(&exe, cir_dir).map_err(|error| {
            CommandError::new(
                "cir_configurator_failed",
                "Chriz Item Randomiser configurator could not be started.",
                "Open the game folder and double-click cir\\cir-configurator.exe manually.",
                error,
            )
        })?;
        display_windows_path(&exe)
    }

    /// Creates a launcher shortcut only after reloading an available registry identity.
    pub fn create_desktop_shortcut(
        &self,
        install_id: &str,
    ) -> Result<DesktopShortcutResponse, CommandError> {
        let record = self.available_managed_install(install_id)?.record;
        let app = self.flavor.short_name;
        let target = self.system.current_exe().map_err(|error| {
            CommandError::new(
                "application_executable_unavailable",
                format!("The {app} application path could not be found."),
                format!("Open {app} normally, then try creating the shortcut again."),
                error,
            )
        })?;
        if !target.is_absolute()
            || target
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.eq_ignore_ascii_case("InfinityLoader.exe"))
        {
            return Err(CommandError::new(
                "application_executable_invalid",
                format!("The {app} application path is not safe for a shortcut."),
                format!("Open the installed {app} application, then try again."),
                format!("current executable resolved to {}", target.display()),
            ));
        }
        let working_directory = target
            .parent()
            .ok_or_else(|| {
                CommandError::new(
                    "application_executable_invalid",
                    format!("The {app} application folder could not be found."),
                    format!("Open the installed {app} application, then try again."),
                    format!("current executable has no parent: {}", target.display()),
                )
            })?
            .to_path_buf();
        let request = ShortcutRequest {
            install_id: record.install_id.clone(),
            display_name: self
                .registry()?
                .display_name(&record.install_id)
                .map_err(installation_name_error)?,
            target,
            arguments: format!("--install-id={}", record.install_id),
            working_directory,
        };
        let path = self
            .system
            .create_desktop_shortcut(request)
            .map_err(|error| {
                CommandError::new(
                    "desktop_shortcut_failed",
                    "The desktop shortcut could not be created.",
                    "Your installation is ready to play. Retry the shortcut from My installs.",
                    error,
                )
            })?;
        Ok(DesktopShortcutResponse {
            path: display_windows_path(&path)?.to_owned(),
        })
    }

    /// A previous native folder picker may have left Windows inside this installation.
    /// Suggest an existing directory outside it without choosing a file for the player.
    pub fn diagnostics_start_folder(
        &self,
        install_id: &str,
        file_name: &str,
        candidates: impl IntoIterator<Item = PathBuf>,
    ) -> Option<PathBuf> {
        let root = self.diagnostics_managed_root(install_id).ok()?;
        candidates.into_iter().find(|folder| {
            bg_engine::diagnostics::resolve_new_output(&folder.join(file_name), &root).is_ok()
        })
    }

    /// Exports diagnostics for an engine-known install to one native-selected output path.
    pub fn export_diagnostics(
        &self,
        install_id: &str,
        selected_output: Option<PathBuf>,
    ) -> Result<Option<DiagnosticsExportResponse>, CommandError> {
        let Some(output) = selected_output else {
            return Ok(None);
        };
        let managed_root = self.diagnostics_managed_root(install_id)?;
        bg_engine::diagnostics::resolve_new_output(&output, &managed_root).map_err(|error| {
            CommandError::new(
                "diagnostics_destination_invalid",
                "The diagnostics ZIP cannot be saved here.",
                "Choose a regular file in a folder outside this installation, such as Downloads.",
                error.to_string(),
            )
        })?;
        let path = self
            .system
            .export_diagnostics(&managed_root, &output)
            .map_err(|error| {
                let reason = self.redact_report_text(&error);
                CommandError::new(
                    "diagnostics_failed",
                    format!("The installer diagnostics could not be exported. {reason}"),
                    "Check that the installation is accessible and the ZIP folder is writable, then retry.",
                    error,
                )
            })?;
        self.runtime_lock().last_diagnostics_export = Some(path.clone());
        let path = display_windows_path(&path).map_err(|error| {
            CommandError::new(
                "diagnostics_path_invalid",
                "The diagnostics path cannot be displayed safely.",
                "Choose a local path with a Windows-compatible name and try again.",
                error.technical_detail,
            )
        })?;
        Ok(Some(DiagnosticsExportResponse { path }))
    }

    /// Lists saved games in the isolated profile of one available installation.
    pub fn list_installation_saves(
        &self,
        install_id: &str,
    ) -> Result<Vec<SaveSlotResponse>, CommandError> {
        let record = self.available_managed_install(install_id)?.record;
        let saves = self
            .system
            .list_saves(&record.managed_root)
            .map_err(|error| {
                CommandError::new(
                    "save_list_failed",
                    "The saved games of this installation could not be read.",
                    "Check that your Documents folder is accessible and try again.",
                    error,
                )
            })?;
        Ok(saves
            .into_iter()
            .map(|slot| SaveSlotResponse {
                mode: slot.mode.folder_name().to_owned(),
                mode_label: slot.mode.label().to_owned(),
                folder_name: slot.folder_name,
                display_name: slot.display_name,
                area: slot.area,
                modified_at_millis: slot.modified_at_millis,
                created_at_secs: slot.created_at_secs,
                size_bytes: slot.size_bytes,
            })
            .collect())
    }

    /// Exports a compact save + gameplay debug bundle for one available installation.
    pub fn export_save_debug(
        &self,
        install_id: &str,
        selection: SaveSelectionInput,
        selected_output: Option<PathBuf>,
    ) -> Result<Option<DiagnosticsExportResponse>, CommandError> {
        let Some(output) = selected_output else {
            return Ok(None);
        };
        let record = self.available_managed_install(install_id)?.record;
        let engine_selection = match selection {
            SaveSelectionInput::Latest => bg_engine::save_debug::SaveSelection::Latest,
            SaveSelectionInput::None => bg_engine::save_debug::SaveSelection::None,
            SaveSelectionInput::Specific {
                mode,
                folder_name,
                expected_created_secs,
            } => {
                let parsed_mode = match mode.as_str() {
                    "save" => bg_engine::save_debug::SaveMode::SinglePlayer,
                    "mpsave" => bg_engine::save_debug::SaveMode::Multiplayer,
                    "bpsave" => bg_engine::save_debug::SaveMode::BlackPits,
                    other => {
                        return Err(CommandError::new(
                            "invalid_save_mode",
                            "The selected save category is not recognized.",
                            "Choose a save from the list and try again.",
                            format!("unknown save mode {other:?}"),
                        ));
                    }
                };
                bg_engine::save_debug::SaveSelection::Specific {
                    mode: parsed_mode,
                    folder_name,
                    expected_created_secs,
                }
            }
        };
        let path = self
            .system
            .export_save_debug(&record.managed_root, &output, engine_selection)
            .map_err(|error| {
                CommandError::new(
                    "save_debug_export_failed",
                    "The save & debug ZIP could not be exported.",
                    "Choose a new ZIP path outside the managed installation and try again.",
                    error,
                )
            })?;
        self.runtime_lock().last_diagnostics_export = Some(path.clone());
        let path = display_windows_path(&path).map_err(|error| {
            CommandError::new(
                "diagnostics_path_invalid",
                "The debug bundle path cannot be displayed safely.",
                "Choose a local path with a Windows-compatible name and try again.",
                error.technical_detail,
            )
        })?;
        Ok(Some(DiagnosticsExportResponse { path }))
    }

    /// Opens the folder of the diagnostics ZIP this session exported last, and no other folder.
    pub fn show_diagnostics_export(&self) -> Result<(), CommandError> {
        let exported = self.runtime_lock().last_diagnostics_export.clone();
        let folder = exported.as_deref().and_then(Path::parent).ok_or_else(|| {
            CommandError::new(
                "diagnostics_export_unknown",
                "No diagnostics ZIP was exported since the app started.",
                "Export diagnostics first.",
                String::new(),
            )
        })?;
        self.system.open_folder(folder).map_err(|error| {
            CommandError::new(
                "diagnostics_folder_open_failed",
                "The folder of the diagnostics ZIP could not be opened.",
                "Open the folder shown next to the export yourself.",
                error,
            )
        })
    }

    /// Text for a report as the player may share it: home folder, user names, the computer
    /// name and common secrets are redacted like text in a diagnostics ZIP.
    pub fn redact_report_text(&self, text: &str) -> String {
        let end = text
            .char_indices()
            .map(|(index, character)| index + character.len_utf8())
            .take_while(|end| *end <= MAX_REPORT_TEXT_BYTES)
            .last()
            .unwrap_or(0);
        bg_engine::diagnostics::redact_for_sharing(&text[..end], &[])
    }

    /// Opens this product's GitHub issue page in the browser with a report filled in. The
    /// player reads and submits it there; the app transmits nothing.
    pub fn open_report_issue(
        &self,
        title: &str,
        body: &str,
    ) -> Result<ReportIssueResponse, CommandError> {
        let repository = self.flavor.report_repository;
        let address = crate::report::issue_address(repository, title, body);
        self.system.open_https(&address.url).map_err(|error| {
            CommandError::new(
                "report_page_open_failed",
                "The GitHub issue page could not be opened.",
                format!("Use Copy text, then open github.com/{repository}/issues in your browser yourself."),
                error,
            )
        })?;
        Ok(ReportIssueResponse {
            shortened: address.shortened,
        })
    }

    /// Opens the invitation to the Discord server where reports are read.
    pub fn open_report_chat(&self) -> Result<(), CommandError> {
        self.system
            .open_https(crate::report::CHAT_INVITATION)
            .map_err(|error| {
                CommandError::new(
                    "report_chat_open_failed",
                    "The Discord invitation could not be opened.",
                    "Open ChrizFader's Discord yourself and paste the copied text there.",
                    error,
                )
            })
    }

    /// Re-inspects exact server-side candidates and freezes a short-lived, single-use review.
    pub fn freeze_review(
        &self,
        display_name: &str,
        selection: &NormalizedSelection,
        destination: &Path,
        bg1_candidate_id: &str,
        bg2_candidate_id: &str,
    ) -> Result<FrozenReviewResponse, CommandError> {
        self.freeze_review_with_breakpoints(
            display_name,
            selection,
            destination,
            bg1_candidate_id,
            bg2_candidate_id,
            &[],
        )
    }

    pub fn freeze_review_with_breakpoints(
        &self,
        display_name: &str,
        selection: &NormalizedSelection,
        destination: &Path,
        bg1_candidate_id: &str,
        bg2_candidate_id: &str,
        manual_breakpoints: &[bg_engine::manual_checkpoint::ManualBreakpoint],
    ) -> Result<FrozenReviewResponse, CommandError> {
        let display_name = self.validate_installation_name(display_name, None)?.name;
        let overrides = self.profile_overrides(Some(selection));
        let plan_report = plan_recipe(&self.recipe, &self.preset, &selection.platform, &overrides)
            .map_err(CommandError::from_cli)?;
        let manifest = Manifest::load(&self.recipe)
            .map_err(|error| checkpoint_command_error("recipe_load_failed", error))?;
        self.check_collection(&manifest)?;
        bg_engine::manual_checkpoint::split_plan(&plan_report.evaluation.plan, manual_breakpoints)
            .map_err(|error| checkpoint_command_error("invalid_manual_breakpoint", error))?;
        self.ensure_manual_downloads_ready(&plan_report.evaluation.plan)?;
        let (registered_bg1, registered_bg2) =
            self.registered_sources(bg1_candidate_id, bg2_candidate_id)?;
        let bg1 = registered_bg1
            .as_ref()
            .map(|bg1| self.reinspect_source(bg1, GameRole::BgeeSod))
            .transpose()?;
        let bg2 = self.reinspect_source(&registered_bg2, self.flavor.primary_role())?;
        let destination = inspect_destination_path(
            destination,
            &source_roots(bg1.as_ref(), &bg2),
            &self.cache,
            self.flavor.short_name,
            self.flavor.default_installation_name,
            &self.registered_install_roots()?,
        )?;
        let destination_path = PathBuf::from(&destination.path);
        bg_engine::acquire::ArtifactCache::open(&self.cache).map_err(|error| {
            CommandError::new(
                "cache_unavailable",
                "The installer cache is not writable.",
                "Choose a writable local app-data location and try again.",
                error.to_string(),
            )
        })?;
        let cache = bg_engine::reparse::canonicalize_flexible(&self.cache).map_err(|error| {
            path_error(
                "cache_unavailable",
                "The installer cache could not be resolved safely.",
                &self.cache,
                error,
            )
        })?;
        let normalized_selection = &plan_report.evaluation.normalized_selection;
        let recipe_digest = recipe_directory_digest(&plan_report.recipe)?;
        let selection_digest = selection_digest(normalized_selection).map_err(digest_error)?;
        let plan_digest = plan_digest(&plan_report.evaluation.plan).map_err(digest_error)?;
        let mut request = InstallCommandRequest {
            application_version: Some(crate::flavor::APP_VERSION.to_owned()),
            display_name: display_name.to_owned(),
            recipe: plan_report.recipe.clone(),
            preset: self.preset.clone(),
            platform: normalized_selection.platform.clone(),
            overrides: selection_overrides(normalized_selection),
            bg1: bg1.as_ref().map(|bg1| bg1.root.clone()),
            bg2: bg2.root.clone(),
            managed_root: destination_path,
            cache,
        };
        request.overrides.manual_breakpoints = manual_breakpoints.to_vec();
        let engine_identity = self
            .engine
            .review(&request)
            .map_err(CommandError::from_cli)?;
        let frozen_display_name = engine_identity.display_name.clone();
        let digest = review_digest(
            &recipe_digest,
            &selection_digest,
            &plan_digest,
            bg1.as_ref(),
            &bg2,
            &destination.path,
            &engine_identity,
        )?;
        let token_seed = format!(
            "{digest}\0{}\0{}",
            unix_nanos()?,
            self.sequence.fetch_add(1, Ordering::Relaxed)
        );
        let review_token = sha256_bytes(token_seed.as_bytes());
        self.runtime_lock().reviews.insert(
            review_token.clone(),
            ReviewSnapshot {
                expires_at: Instant::now() + REVIEW_LIFETIME,
                digest: digest.clone(),
                recipe_digest,
                selection_digest,
                plan_digest,
                bg1: bg1.clone(),
                bg2: bg2.clone(),
                request,
                engine_identity,
            },
        );
        let game_labels = bg1
            .into_iter()
            .chain([bg2])
            .map(|candidate| project_candidate(candidate).map(|response| response.label))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(FrozenReviewResponse {
            review_token,
            digest,
            display_name: frozen_display_name,
            destination: display_windows_path(Path::new(&destination.path))?,
            game_labels,
            evaluation: project_evaluation(plan_report.evaluation, &manifest),
        })
    }

    pub fn inspect_manual_checkpoint(
        &self,
        install_id: &str,
        check_changes: bool,
    ) -> Result<Option<bg_engine::manual_checkpoint::ManualCheckpointStatus>, CommandError> {
        let root = self.resumable_campaign(install_id)?;
        let mut result =
            bg_engine::cli::inspect_manual_checkpoint(&root, install_id, check_changes)
                .map_err(CommandError::from_cli)?;
        if let Some(status) = &mut result {
            status.target_path = PathBuf::from(display_windows_path(&status.target_path)?);
        }
        Ok(result)
    }

    pub fn open_manual_checkpoint_folder(&self, install_id: &str) -> Result<(), CommandError> {
        let status = self
            .inspect_manual_checkpoint(install_id, false)?
            .ok_or_else(|| {
                checkpoint_command_error(
                    "manual_checkpoint_unavailable",
                    "This installation is not paused for manual mods.",
                )
            })?;
        self.system
            .open_folder(&status.target_path)
            .map_err(|error| {
                CommandError::new(
                    "managed_folder_open_failed",
                    "The manual installation folder could not be opened.",
                    "Check that the folder is still available, then try again.",
                    error,
                )
            })
    }

    /// The question that a resumable installation waits for; `None` when it
    /// waits for none.
    pub fn get_pending_decision(
        &self,
        install_id: &str,
    ) -> Result<Option<PendingDecisionResponse>, CommandError> {
        let root = self.resumable_campaign(install_id)?;
        self.engine
            .inspect_decision(&root, install_id)
            .map(|decision| decision.map(PendingDecisionResponse::from))
            .map_err(CommandError::from_cli)
    }

    /// Stores the player's answer to the question `decision_id` of a resumable installation.
    /// The app then resumes the installation, which applies it.
    pub fn answer_decision(
        &self,
        install_id: &str,
        decision_id: &str,
        token: &str,
        answer: bg_engine::decision::Answer,
    ) -> Result<(), CommandError> {
        let root = self.resumable_campaign(install_id)?;
        self.engine
            .answer_decision(&root, install_id, decision_id, token, answer)
            .map_err(CommandError::from_cli)
    }

    pub fn accept_manual_checkpoint(
        &self,
        install_id: &str,
        review_token: &str,
        accept_additions: bool,
    ) -> Result<(), CommandError> {
        let root = self.resumable_campaign(install_id)?;
        bg_engine::cli::accept_manual_checkpoint(&root, install_id, review_token, accept_additions)
            .map_err(CommandError::from_cli)
    }

    /// Starts a reviewed install on a retained worker and returns immediately.
    pub fn start_build<F>(
        &self,
        review_token: &str,
        listener: F,
    ) -> Result<StartBuildResponse, CommandError>
    where
        F: Fn(RunEventEnvelope) + Send + Sync + 'static,
    {
        let review = self
            .runtime_lock()
            .reviews
            .remove(review_token)
            .ok_or_else(invalid_review_token)?;
        self.validate_review_snapshot(&review)?;
        let plan = plan_recipe(
            &review.request.recipe,
            &review.request.preset,
            &review.request.platform,
            &review.request.overrides,
        )
        .map_err(CommandError::from_cli)?;
        self.ensure_manual_downloads_ready(&plan.evaluation.plan)?;
        self.spawn_install_worker(review.request, review.engine_identity, listener)
    }

    /// Resumes only an exact application-data identity backed by a verified campaign ledger.
    pub fn resume_build<F>(
        &self,
        install_id: &str,
        listener: F,
    ) -> Result<StartBuildResponse, CommandError>
    where
        F: Fn(RunEventEnvelope) + Send + Sync + 'static,
    {
        let managed_root = self.resumable_campaign(install_id)?;
        self.spawn_resume_worker(install_id.to_owned(), managed_root, listener)
    }

    /// Returns the latest process-local event/result snapshot for one opaque run id.
    pub fn get_run_snapshot(&self, run_id: &str) -> Result<RunSnapshotResponse, CommandError> {
        let mut snapshot = self
            .runtime_lock()
            .run_snapshots
            .get(run_id)
            .cloned()
            .ok_or_else(|| unknown_run(run_id))?;
        if let Some(report) = snapshot.report.as_mut() {
            report.managed_root = PathBuf::from(display_windows_path(&report.managed_root)?);
        }
        Ok(snapshot)
    }

    /// Rearms the silence watchdog for exactly one active worker.
    pub fn continue_waiting(&self, run_id: &str) -> Result<(), CommandError> {
        self.active_controls(run_id)?.continue_waiting();
        Ok(())
    }

    /// Requests cancellation for exactly one active worker.
    pub fn cancel_run(&self, run_id: &str) -> Result<(), CommandError> {
        self.active_controls(run_id)?.cancel();
        Ok(())
    }

    /// Requests a cooperative stop after the active step is durably complete.
    pub fn pause_run(&self, run_id: &str) -> Result<(), CommandError> {
        self.active_controls(run_id)?.pause_after_boundary();
        if let Some(snapshot) = self.runtime_lock().run_snapshots.get_mut(run_id) {
            snapshot.status = "pausing".to_owned();
        }
        Ok(())
    }

    #[doc(hidden)]
    pub fn active_run_count(&self) -> usize {
        self.runtime_lock().active_runs.len()
    }

    /// Returns the sole active run id, when this process owns a build worker.
    #[doc(hidden)]
    pub fn active_run_id(&self) -> Option<String> {
        self.runtime_lock().active_runs.keys().next().cloned()
    }

    /// Refuses application or trusted-recipe replacement while this process owns a build.
    /// Download-only checks remain allowed because each campaign already freezes exact bytes.
    #[doc(hidden)]
    pub fn ensure_update_idle(&self) -> Result<(), CommandError> {
        if self.active_run_count() == 0 {
            Ok(())
        } else {
            Err(CommandError::new(
                "update_deferred_build_active",
                "The update is ready, but cannot be installed while a campaign build is running.",
                "Let the current build finish, then install the update.",
                "one or more native build workers retain an immutable recipe snapshot",
            ))
        }
    }

    pub fn begin_app_update(&self) -> Result<AppUpdateGuard, CommandError> {
        let mut state = self.runtime_lock();
        if !state.active_runs.is_empty() || state.app_update_active || state.removal_active {
            return Err(CommandError::new(
                "update_busy",
                "An installation or update is already running.",
                "Wait for it to finish.",
                "Update and build workers cannot overlap.",
            ));
        }
        state.app_update_active = true;
        Ok(AppUpdateGuard(Arc::clone(&self.runtime)))
    }

    /// Returns an honest offline-safe projection until release-time trust material is supplied.
    #[doc(hidden)]
    pub fn unconfigured_update_center(
        &self,
        running_app_version: &str,
    ) -> Result<UpdateCenterResponse, CommandError> {
        let managed_copies = self
            .list_managed_installations()?
            .into_iter()
            .map(|copy| {
                let stale = !copy.available && !copy.resumable;
                ManagedCopyUpdateResponse {
                    install_id: copy.id,
                    name: copy.name,
                    path: copy.path,
                    installed_recipe_version: copy.recipe_version,
                    state: if stale { "stale" } else { "unknown" }.to_owned(),
                    detail: if stale {
                        "The registered folder moved or changed; no update action is available."
                            .to_owned()
                    } else {
                        "No signed recipe channel is configured, so update applicability is unknown."
                            .to_owned()
                    },
                }
            })
            .collect();
        Ok(UpdateCenterResponse {
            lookup_trace_enabled: cfg!(feature = "installation-lookup-diagnostics").then_some(true),
            checked_at: None,
            network_state: "unconfigured".to_owned(),
            application: ApplicationUpdateResponse {
                state: "unavailable".to_owned(),
                current_version: running_app_version.to_owned(),
                available_version: None,
                detail: "The application update key and endpoint must be supplied at release-time."
                    .to_owned(),
                release_notes: None,
            },
            recipe: RecipeUpdateResponse {
                state: RecipeUpdateState::Unavailable,
                current_version: "bundled".to_owned(),
                available_version: None,
                minimum_app_version: None,
                disposition: "unknown-applicability".to_owned(),
                detail: "No signed channel is configured; the bundled trusted recipe was kept."
                    .to_owned(),
                changes: Vec::new(),
            },
            managed_copies,
            radar: None,
        })
    }
}

impl NativeBridge {
    pub fn with_configuration(
        recipe: PathBuf,
        preset: String,
        cache: PathBuf,
        app_data: Option<PathBuf>,
        target_locks: Option<bg_engine::lock::TargetLockNamespace>,
        engine: Arc<dyn BridgeEngine>,
        system: Arc<dyn BridgeSystem>,
    ) -> Self {
        Self {
            flavor: crate::flavor::CURRENT,
            resource_root: None,
            profile_id: "public-alpha".to_owned(),
            profile_defaults: BTreeMap::new(),
            recipe,
            preset,
            cache,
            app_data,
            target_locks,
            engine,
            system,
            startup_install_id: None,
            runtime: Arc::new(Mutex::new(BridgeRuntime::default())),
            sequence: Arc::new(AtomicU64::new(0)),
        }
    }

    fn registry_cards(&self) -> Result<Vec<ManagedInstallCard>, CommandError> {
        self.registry()?.list().map_err(registry_error)
    }

    pub fn preview_installation_removal(
        &self,
        install_id: &str,
    ) -> Result<InstallationRemovalPreview, CommandError> {
        let mut runtime = self.runtime_lock();
        if !runtime.active_runs.is_empty() || runtime.app_update_active || runtime.removal_active {
            return Err(removal_error(
                "Wait for the active installation or update to finish.",
            ));
        }
        let app_data = self
            .app_data
            .as_ref()
            .ok_or_else(|| removal_error("Application data is unavailable."))?;
        let plan = bg_engine::removal::preview(app_data, install_id).map_err(removal_error)?;
        let token = sha256_bytes(
            format!(
                "remove\0{}\0{:?}\0{}\0{:?}",
                install_id,
                plan,
                self.sequence.fetch_add(1, Ordering::Relaxed),
                SystemTime::now()
            )
            .as_bytes(),
        );
        let mut response = InstallationRemovalPreview {
            install_id: plan.install_id.clone(),
            display_name: self
                .registry()?
                .display_name(install_id)
                .map_err(installation_name_error)?,
            managed_root: display_windows_path(&plan.managed_root)?,
            action: plan.action,
            reason: plan.reason.clone(),
            approximate_size_bytes: None,
            preserved_save_path: plan
                .preserved_save_path
                .as_ref()
                .map(|path| display_windows_path(path))
                .transpose()?,
            unused_save_path: plan
                .unused_save_path
                .as_ref()
                .map(|path| display_windows_path(path))
                .transpose()?,
            confirmation_token: token.clone(),
        };
        runtime
            .removal_previews
            .retain(|_, (expires, _)| *expires > Instant::now());
        runtime
            .removal_previews
            .insert(token, (Instant::now() + REVIEW_LIFETIME, plan.clone()));
        drop(runtime);
        // The command already runs on a background worker. Do not retain the runtime
        // lock during the advisory scan; execution still revalidates the original plan.
        if plan.action == bg_engine::removal::RemovalAction::Delete {
            response.approximate_size_bytes =
                crate::removal_size::estimate(&plan.managed_root).map(|bytes| bytes.to_string());
        }
        Ok(response)
    }

    pub fn remove_installation(
        &self,
        install_id: &str,
        token: &str,
    ) -> Result<InstallationRemovalResult, CommandError> {
        let (plan, _guard) = {
            let mut runtime = self.runtime_lock();
            if !runtime.active_runs.is_empty()
                || runtime.app_update_active
                || runtime.removal_active
            {
                return Err(removal_error(
                    "Wait for the active installation or update to finish.",
                ));
            }
            let (expires, plan) = runtime.removal_previews.remove(token).ok_or_else(|| {
                removal_error("Removal confirmation expired or is invalid. Review it again.")
            })?;
            if expires < Instant::now() || plan.install_id != install_id {
                return Err(removal_error(
                    "Removal confirmation does not match this installation.",
                ));
            }
            runtime.removal_active = true;
            (plan, RemovalGuard(Arc::clone(&self.runtime)))
        };
        let app_data = self
            .app_data
            .as_ref()
            .ok_or_else(|| removal_error("Application data is unavailable."))?;
        let locks = self
            .target_locks
            .as_ref()
            .ok_or_else(|| removal_error("Application data is unavailable."))?;
        let outcome = bg_engine::removal::execute(app_data, locks, &plan).map_err(removal_error)?;
        self.runtime_lock().known_installs.remove(install_id);
        Ok(InstallationRemovalResult {
            // The preview showed this path already, so it is text.
            unused_save_path_kept: outcome
                .unused_save_path_kept
                .map(|path| display_windows_path_text(&path.to_string_lossy())),
        })
    }

    fn campaign_cards(&self) -> Result<Vec<ManagedCampaignCard>, CommandError> {
        self.registry()?.list_campaigns().map_err(registry_error)
    }

    /// Display paths of every registered completed and incomplete installation; none when the
    /// app has no application data folder.
    fn registered_install_roots(&self) -> Result<Vec<PathBuf>, CommandError> {
        if self.app_data.is_none() {
            return Ok(Vec::new());
        }
        let registry = self.registry()?;
        let completed = registry.list().map_err(registry_error)?;
        let campaigns = registry.list_campaigns().map_err(registry_error)?;
        completed
            .into_iter()
            .map(|card| card.record.managed_root)
            .chain(campaigns.into_iter().map(|card| card.record.managed_root))
            .map(|root| display_windows_path(&root).map(PathBuf::from))
            .collect()
    }

    fn registry(&self) -> Result<ManagedInstallRegistry, CommandError> {
        let app_data = self.app_data.as_ref().ok_or_else(|| {
            CommandError::new(
                "application_data_unavailable",
                "Managed campaign records are unavailable.",
                "Restart Windows normally, then open the installer again.",
                "LOCALAPPDATA is missing or is not an absolute path",
            )
        })?;
        ManagedInstallRegistry::open_or_create(app_data)
            .map(|registry| {
                registry.with_default_display_name(self.flavor.default_installation_name)
            })
            .map_err(registry_error)
    }

    fn resumable_campaign(&self, install_id: &str) -> Result<PathBuf, CommandError> {
        if self
            .registry_cards()?
            .iter()
            .any(|card| card.record.install_id == install_id)
        {
            return Err(CommandError::new(
                "managed_campaign_complete",
                "That managed campaign is already complete.",
                "Launch it from Home instead of resuming the installer.",
                format!("completed managed campaign {install_id:?} cannot resume"),
            ));
        }
        let card = self
            .campaign_cards()?
            .into_iter()
            .find(|card| card.record.install_id == install_id)
            .ok_or_else(|| unknown_managed_install(install_id))?;
        match card.availability {
            CampaignAvailability::Resumable => Ok(card.record.managed_root),
            CampaignAvailability::FreshCopyRequired => Err(CommandError::new(
                "managed_campaign_fresh_copy_required",
                "That installation needs attention; automatic resume is unavailable.",
                "Keep this folder unchanged and export diagnostics. A supervised targeted repair may be possible after the underlying problem is assessed and fixed.",
                format!("managed campaign {install_id:?} has a fresh-copy seal"),
            )),
            CampaignAvailability::Stale => Err(CommandError::new(
                "managed_campaign_stale",
                "That interrupted campaign folder moved or its ledger changed.",
                "Restore the exact folder or build a fresh managed campaign copy.",
                format!("managed campaign {install_id:?} is stale"),
            )),
        }
    }

    fn available_managed_install(
        &self,
        install_id: &str,
    ) -> Result<ManagedInstallCard, CommandError> {
        let card = self
            .registry_cards()?
            .into_iter()
            .find(|card| card.record.install_id == install_id)
            .ok_or_else(|| unknown_managed_install(install_id))?;
        if card.availability != InstallAvailability::Available {
            let quarantined_loader = card.record.managed_root.is_dir()
                && card
                    .record
                    .launch_path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.eq_ignore_ascii_case("InfinityLoader.exe"))
                && !card.record.launch_path.is_file();
            let recovery = if quarantined_loader {
                "InfinityLoader.exe may have been quarantined by Windows Security or antivirus software. Restore it in Windows Security Protection history and add an exclusion for this game folder, or build a new managed campaign copy."
            } else {
                "Restore the exact folder or build a new managed campaign copy."
            };
            return Err(CommandError::new(
                "managed_install_stale",
                "That managed campaign folder moved or changed after it was registered.",
                recovery,
                format!("managed install {install_id:?} is stale"),
            ));
        }
        Ok(card)
    }

    fn diagnostics_managed_root(&self, install_id: &str) -> Result<PathBuf, CommandError> {
        if let Some(root) = self.runtime_lock().known_installs.get(install_id).cloned() {
            return Ok(root);
        }
        if let Some(card) = self
            .registry_cards()?
            .into_iter()
            .find(|card| card.record.install_id == install_id)
        {
            return Ok(card.record.managed_root);
        }
        if let Some(card) = self
            .campaign_cards()?
            .into_iter()
            .find(|card| card.record.install_id == install_id)
        {
            return Ok(card.record.managed_root);
        }
        Err(unknown_managed_install(install_id))
    }

    fn runtime_lock(&self) -> std::sync::MutexGuard<'_, BridgeRuntime> {
        self.runtime
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// The registered sources named by the wire slots: BG1 and BG2 in the Baldur's Gate app, or
    /// a standalone app's one game in `bg2` with an empty `bg1`.
    fn registered_sources(
        &self,
        bg1_candidate_id: &str,
        bg2_candidate_id: &str,
    ) -> Result<(Option<GameCandidate>, GameCandidate), CommandError> {
        let runtime = self.runtime_lock();
        let registered = |candidate_id: &str| {
            runtime
                .candidates
                .get(candidate_id)
                .cloned()
                .ok_or_else(|| unregistered_candidate(candidate_id))
        };
        if let Some(collection) = &self.flavor.standalone {
            let game = registered(bg2_candidate_id)?;
            if !bg1_candidate_id.is_empty() || game.role != collection.source_role {
                let name = collection.source_role.display_name();
                return Err(CommandError::new(
                    "game_candidate_role_mismatch",
                    format!("The selected game folder is not {name}."),
                    format!("Select one clean {name} folder."),
                    format!(
                        "BG1 id {bg1_candidate_id:?}; game id role {:?}; {} installs {:?}",
                        game.role, self.flavor.product_name, collection.source_role
                    ),
                ));
            }
            return Ok((None, game));
        }
        let bg1 = registered(bg1_candidate_id)?;
        let bg2 = registered(bg2_candidate_id)?;
        if bg1.role != GameRole::BgeeSod || bg2.role != GameRole::Bg2ee {
            return Err(CommandError::new(
                "game_candidate_role_mismatch",
                "The selected game folders do not fill the required BG1 and BG2 roles.",
                "Select one clean BG:EE + SoD folder and one clean BGII:EE folder.",
                format!("BG1 id role {:?}; BG2 id role {:?}", bg1.role, bg2.role),
            ));
        }
        Ok((Some(bg1), bg2))
    }

    /// Refuses a feature this app does not offer, before it reads or changes anything.
    fn ensure_feature(&self, offered: bool, feature: &str) -> Result<(), CommandError> {
        if offered {
            return Ok(());
        }
        Err(CommandError::new(
            "feature_unavailable",
            format!("{feature} is not part of {}.", self.flavor.product_name),
            "Return to My installs; nothing was changed.",
            format!("{feature} is disabled in the {:?} app", self.flavor.key),
        ))
    }

    fn reinspect_source(
        &self,
        registered: &GameCandidate,
        expected_role: GameRole,
    ) -> Result<GameCandidate, CommandError> {
        let registered = canonical_candidate(registered.clone())?;
        let inspected = self
            .engine
            .reinspect(&self.recipe, &registered)
            .map_err(CommandError::from_cli)?;
        let inspected = canonical_candidate(inspected)?;
        if inspected.role != expected_role
            || inspected.storefront != registered.storefront
            || inspected.root != registered.root
            || inspected.build != registered.build
            || inspected.fingerprint != registered.fingerprint
            || inspected.eligibility != registered.eligibility
        {
            return Err(CommandError::new(
                "game_candidate_changed",
                "A selected game folder changed after it was inspected.",
                "Inspect the game folders again before reviewing the build.",
                format!("registered {registered:?}; re-inspected {inspected:?}"),
            ));
        }
        if !inspected.eligibility.is_usable() || inspected.fingerprint.is_none() {
            return Err(CommandError::new(
                "source_not_fresh",
                "A selected game folder cannot be used for an installation.",
                "Open the game's details on the install screen to see why, fix it, then check the games again.",
                format!("candidate at {} is {inspected:?}", inspected.root.display()),
            ));
        }
        Ok(inspected)
    }

    fn validate_review_snapshot(&self, review: &ReviewSnapshot) -> Result<(), CommandError> {
        if Instant::now() > review.expires_at {
            return Err(invalid_review_token());
        }
        let recipe_digest = recipe_directory_digest(&review.request.recipe)?;
        if recipe_digest != review.recipe_digest {
            return Err(changed_review("recipe digest changed"));
        }
        let plan = plan_recipe(
            &review.request.recipe,
            &review.request.preset,
            &review.request.platform,
            &review.request.overrides,
        )
        .map_err(CommandError::from_cli)?;
        let current_selection_digest =
            selection_digest(&plan.evaluation.normalized_selection).map_err(digest_error)?;
        let current_plan_digest = plan_digest(&plan.evaluation.plan).map_err(digest_error)?;
        if current_selection_digest != review.selection_digest
            || current_plan_digest != review.plan_digest
        {
            return Err(changed_review("selection or resolved plan changed"));
        }
        let bg1 = review
            .bg1
            .as_ref()
            .map(|bg1| self.reinspect_source(bg1, GameRole::BgeeSod))
            .transpose()?;
        let bg2 = self.reinspect_source(&review.bg2, self.flavor.primary_role())?;
        let destination = inspect_destination_path(
            &review.request.managed_root,
            &source_roots(bg1.as_ref(), &bg2),
            &review.request.cache,
            self.flavor.short_name,
            self.flavor.default_installation_name,
            &self.registered_install_roots()?,
        )?;
        let current_engine_identity = self
            .engine
            .review(&review.request)
            .map_err(CommandError::from_cli)?;
        if current_engine_identity != review.engine_identity {
            return Err(changed_review("engine-owned install identity changed"));
        }
        let current_digest = review_digest(
            &recipe_digest,
            &current_selection_digest,
            &current_plan_digest,
            bg1.as_ref(),
            &bg2,
            &destination.path,
            &current_engine_identity,
        )?;
        if current_digest != review.digest {
            return Err(changed_review("frozen review identity changed"));
        }
        Ok(())
    }

    fn spawn_install_worker<F>(
        &self,
        request: InstallCommandRequest,
        expected: InstallReviewIdentity,
        listener: F,
    ) -> Result<StartBuildResponse, CommandError>
    where
        F: Fn(RunEventEnvelope) + Send + Sync + 'static,
    {
        let run_id = self.begin_run()?;
        let run_id_for_worker = run_id.clone();
        let engine = Arc::clone(&self.engine);
        let runtime = Arc::clone(&self.runtime);
        let controls = self.active_controls(&run_id)?;
        let worker = std::thread::Builder::new()
            .name(format!("installer-{run_id}"))
            .spawn(move || {
                let sink = run_sink(&run_id_for_worker, Arc::clone(&runtime), listener);
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    engine.install(&request, &expected, &sink, &controls)
                }));
                finish_worker(&runtime, &run_id_for_worker, &sink, result);
            });
        if let Err(error) = worker {
            self.runtime_lock().active_runs.remove(&run_id);
            return Err(CommandError::new(
                "build_worker_failed",
                "The installer could not start its background worker.",
                "Close other installer windows and try again.",
                error.to_string(),
            ));
        }
        Ok(StartBuildResponse { run_id })
    }

    fn spawn_resume_worker<F>(
        &self,
        expected_install_id: String,
        managed_root: PathBuf,
        listener: F,
    ) -> Result<StartBuildResponse, CommandError>
    where
        F: Fn(RunEventEnvelope) + Send + Sync + 'static,
    {
        let run_id = self.begin_run()?;
        let run_id_for_worker = run_id.clone();
        let engine = Arc::clone(&self.engine);
        let runtime = Arc::clone(&self.runtime);
        let controls = self.active_controls(&run_id)?;
        let worker = std::thread::Builder::new()
            .name(format!("installer-{run_id}"))
            .spawn(move || {
                let sink = run_sink(&run_id_for_worker, Arc::clone(&runtime), listener);
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    engine.resume(&managed_root, &expected_install_id, &sink, &controls)
                }));
                finish_worker(&runtime, &run_id_for_worker, &sink, result);
            });
        if let Err(error) = worker {
            self.runtime_lock().active_runs.remove(&run_id);
            return Err(CommandError::new(
                "build_worker_failed",
                "The installer could not start its background worker.",
                "Close other installer windows and try again.",
                error.to_string(),
            ));
        }
        Ok(StartBuildResponse { run_id })
    }

    fn begin_run(&self) -> Result<String, CommandError> {
        let run_id = format!(
            "run-{:016x}",
            self.sequence.fetch_add(1, Ordering::Relaxed) + 1
        );
        let controls = RunnerControlHandle::new();
        let mut runtime = self.runtime_lock();
        if !runtime.active_runs.is_empty() || runtime.app_update_active || runtime.removal_active {
            return Err(CommandError::new(
                "build_already_running",
                "Another installer build is already running.",
                "Wait for the current build to finish or cancel it first.",
                "CEBG permits one active WeiDU campaign per process",
            ));
        }
        runtime.active_runs.insert(run_id.clone(), controls);
        runtime.run_snapshots.insert(
            run_id.clone(),
            RunSnapshotResponse {
                run_id: run_id.clone(),
                status: "running".to_owned(),
                events: Vec::new(),
                report: None,
                error: None,
            },
        );
        Ok(run_id)
    }

    fn active_controls(&self, run_id: &str) -> Result<RunnerControlHandle, CommandError> {
        self.runtime_lock()
            .active_runs
            .get(run_id)
            .cloned()
            .ok_or_else(|| unknown_run(run_id))
    }
}

fn run_sink<F>(run_id: &str, runtime: Arc<Mutex<BridgeRuntime>>, listener: F) -> SequencedEventSink
where
    F: Fn(RunEventEnvelope) + Send + Sync + 'static,
{
    SequencedEventSink::new(run_id, move |envelope| {
        let envelope = project_run_event(envelope);
        {
            let mut state = runtime
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if let Some(snapshot) = state.run_snapshots.get_mut(&envelope.run_id) {
                snapshot.events.push(envelope.clone());
                if snapshot.events.len() > SNAPSHOT_EVENT_LIMIT {
                    let overflow = snapshot.events.len() - SNAPSHOT_EVENT_LIMIT;
                    snapshot.events.drain(..overflow);
                }
            }
        }
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| listener(envelope)));
    })
}

fn project_run_event(mut envelope: RunEventEnvelope) -> RunEventEnvelope {
    if let EngineEvent::ManualDownloadNeeded { drop_dir, .. } = &mut envelope.event {
        *drop_dir = display_windows_path_text(drop_dir);
    }
    envelope
}

fn finish_worker(
    runtime: &Arc<Mutex<BridgeRuntime>>,
    run_id: &str,
    sink: &SequencedEventSink,
    result: std::thread::Result<Result<CampaignReport, CliError>>,
) {
    let (report, error) = match result {
        Ok(Ok(report)) if matches!(report.status, bg_engine::cli::CampaignStatus::Complete) => {
            (Some(report), None)
        }
        Ok(Ok(report))
            if matches!(
                report.status,
                bg_engine::cli::CampaignStatus::Paused { .. }
                    | bg_engine::cli::CampaignStatus::DecisionRequired { .. }
            ) =>
        {
            (Some(report), None)
        }
        Ok(Ok(report)) => {
            let error = CommandError::from_cli(CliError::from_campaign(report.clone()));
            (Some(report), Some(error))
        }
        Ok(Err(error)) => {
            let report = error.campaign_report().cloned();
            (report, Some(CommandError::from_cli(error)))
        }
        Err(payload) => {
            let detail = payload
                .downcast_ref::<&str>()
                .map(|value| (*value).to_owned())
                .or_else(|| payload.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "background worker panicked without text".to_owned());
            (
                None,
                Some(CommandError::new(
                    "build_worker_panicked",
                    "The installer worker stopped unexpectedly.",
                    "Keep the managed copy untouched and retry from the installer.",
                    detail,
                )),
            )
        }
    };
    let terminal_message = error.as_ref().map(|error| error.message.clone());
    {
        let mut state = runtime
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        state.active_runs.remove(run_id);
        if let Some(report) = &report {
            state
                .known_installs
                .insert(report.install_id.clone(), report.managed_root.clone());
        }
        if let Some(snapshot) = state.run_snapshots.get_mut(run_id) {
            snapshot.status = match report.as_ref().map(|report| &report.status) {
                Some(bg_engine::cli::CampaignStatus::Paused { .. }) => "paused".to_owned(),
                // Resumable, not a failure: the app shows the question.
                Some(bg_engine::cli::CampaignStatus::DecisionRequired { .. }) => {
                    "decision_required".to_owned()
                }
                _ if error.is_some() => "failed".to_owned(),
                _ => "complete".to_owned(),
            };
            snapshot.report = report;
            snapshot.error = error;
        }
    }
    if let Some(message) = terminal_message {
        sink.emit(EngineEvent::Error {
            step_id: None,
            message,
        });
    }
}

fn selection_overrides(selection: &NormalizedSelection) -> SelectionOverrides {
    let mut overrides = SelectionOverrides::default();
    overrides.features.extend(
        selection.features.iter().map(|(feature, selected)| {
            format!("{feature}={}", if *selected { "on" } else { "off" })
        }),
    );
    for (feature, inputs) in &selection.inputs {
        overrides.inputs.extend(
            inputs
                .iter()
                .map(|(input, value)| format!("{feature}/{input}={}", encode_input_value(value))),
        );
    }
    overrides
}

/// The production lock namespace below LOCALAPPDATA; `None` fails every locked operation closed.
fn system_target_locks() -> Option<bg_engine::lock::TargetLockNamespace> {
    bg_engine::lock::TargetLockNamespace::system().ok()
}

/// Test bridges lock in the folder that holds their injected application data.
fn test_target_locks(app_data: &Path) -> Option<bg_engine::lock::TargetLockNamespace> {
    bg_engine::lock::TargetLockNamespace::in_local_application_data(app_data.parent()?).ok()
}

/// The app's installation registry below `LOCALAPPDATA`: `Chriz BG Collection`, or the folder a
/// standalone app's collection names.
fn default_application_data_root(flavor: &AppFlavor) -> Option<PathBuf> {
    let root = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    root.is_absolute()
        .then(|| root.join(flavor.application_data_directory))
}

/// Suggests the initial player-facing name and location beneath an injected home path.
///
/// This is intentionally a pure projection. The destination is not created or trusted;
/// the existing destination inspection and frozen-review boundaries re-resolve it before use.
pub fn installation_defaults(home: &Path) -> Result<InstallationDefaultsResponse, CommandError> {
    installation_defaults_named(home, "Chriz Easy BG")
}

pub fn installation_defaults_named(
    home: &Path,
    name: &str,
) -> Result<InstallationDefaultsResponse, CommandError> {
    let name = name.to_owned();
    let path = display_windows_path(&home.join("Games").join(&name))?;
    Ok(InstallationDefaultsResponse { name, path })
}

fn checkpoint_command_error(code: &str, error: impl std::fmt::Display) -> CommandError {
    CommandError::new(code, error.to_string(), "Keep the installation history intact. Correct the pause or manual installation, then check again.", error.to_string())
}

fn project_evaluation(
    evaluation: bg_engine::recipe_view::SelectionEvaluation,
    manifest: &Manifest,
) -> EvaluateBuildResponse {
    let manual_checkpoint_options = bg_engine::manual_checkpoint::options(&evaluation.plan)
        .into_iter()
        .map(|mut component| {
            bg_engine::manual_checkpoint::label_component(&mut component, &manifest.mods);
            component
        })
        .collect();
    let selected_choice_count = evaluation
        .view
        .controls
        .iter()
        .filter(|control: &&FeatureControl| control.selected)
        .count();
    let plan = PlanSummaryResponse {
        phases: phase_summaries(&evaluation.plan.runs),
    };
    EvaluateBuildResponse {
        view: evaluation.view,
        normalized_selection: evaluation.normalized_selection,
        findings: evaluation.findings,
        plan,
        selected_choice_count,
        manual_checkpoint_options,
        groups: evaluation.groups,
    }
}

fn canonical_candidate(mut candidate: GameCandidate) -> Result<GameCandidate, CommandError> {
    candidate.root =
        bg_engine::reparse::canonicalize_flexible(&candidate.root).map_err(|error| {
            path_error(
                "game_path_unavailable",
                "A selected game folder is no longer available.",
                &candidate.root,
                error,
            )
        })?;
    Ok(candidate)
}

/// The source folders a destination must stay clear of, by the label its messages use.
fn source_roots<'a>(
    bg1: Option<&'a GameCandidate>,
    primary: &'a GameCandidate,
) -> Vec<(&'static str, &'a Path)> {
    match bg1 {
        Some(bg1) => vec![("BG1", bg1.root.as_path()), ("BG2", primary.root.as_path())],
        None => vec![("game", primary.root.as_path())],
    }
}

/// `app` names the installer in the result, such as `CEBG`.
/// `registered` holds the roots of CEBG's registered installations, as display paths.
fn inspect_destination_path(
    destination: &Path,
    sources: &[(&str, &Path)],
    cache: &Path,
    app: &str,
    installation_name: &str,
    registered: &[PathBuf],
) -> Result<DestinationEvaluationResponse, CommandError> {
    if !destination.is_absolute()
        || destination
            .components()
            .any(|component| matches!(component, Component::ParentDir | Component::CurDir))
    {
        return Err(unsafe_destination(
            destination,
            "the destination must be one absolute normalized folder path",
        ));
    }
    if is_creator_protected_destination(destination) {
        return Err(unsafe_destination(
            destination,
            "the creator's reference installation is permanently read-only",
        ));
    }
    let normalized = normalize_prospective_path(destination)?;
    let mut protected = Vec::with_capacity(sources.len() + 1);
    for (label, source) in sources {
        let root = bg_engine::reparse::canonicalize_flexible(source).map_err(|error| {
            path_error(
                "game_path_unavailable",
                &format!("The selected {label} source is no longer available."),
                source,
                error,
            )
        })?;
        protected.push((format!("{label} source"), root));
    }
    protected.push(("cache".to_owned(), normalize_prospective_path(cache)?));
    let refuse_overlap = |candidate: &Path| -> Result<(), CommandError> {
        for (label, protected) in &protected {
            if paths_overlap(candidate, protected) {
                return Err(unsafe_destination(
                    destination,
                    &format!("the destination overlaps the {label}"),
                ));
            }
        }
        Ok(())
    };
    refuse_overlap(&normalized)?;
    let destination_exists = normalized.try_exists().map_err(|error| {
        path_error(
            "destination_unavailable",
            "The destination could not be inspected safely.",
            &normalized,
            error,
        )
    })?;
    let mut target = normalized.clone();
    let mut sentences = Vec::new();
    let mut notes = Vec::new();
    if destination_exists {
        let metadata = fs::symlink_metadata(&normalized).map_err(|error| {
            path_error(
                "destination_unavailable",
                "The destination could not be inspected safely.",
                &normalized,
                error,
            )
        })?;
        if !metadata.is_dir() || bg_engine::reparse::metadata_is_link(&normalized, &metadata) {
            return Err(unsafe_destination(
                destination,
                "the destination must be a direct ordinary directory",
            ));
        }
        let entries = fs::read_dir(&normalized).map_err(|error| {
            path_error(
                "destination_unavailable",
                "The destination could not be inspected safely.",
                &normalized,
                error,
            )
        })?;
        let mut has_real_entries = false;
        for entry in entries {
            let entry = entry.map_err(|error| {
                path_error(
                    "destination_unavailable",
                    "The destination could not be inspected safely.",
                    &normalized,
                    error,
                )
            })?;
            if !bg_engine::reparse::is_benign_os_metadata_filename(&entry.file_name()) {
                has_real_entries = true;
                break;
            }
        }
        if has_real_entries {
            // Never write into a folder that already has files: install into a new folder
            // inside it. The new-root claim at installation start stays strict. Another CEBG
            // installation's folder is never the parent of a new one.
            let shown = PathBuf::from(display_windows_path(&normalized)?);
            if registered.iter().any(|root| path_is_within(&shown, root)) {
                return Err(unsafe_destination(
                    destination,
                    "the folder belongs to another CEBG installation",
                ));
            }
            target = free_install_subfolder(&normalized, destination, installation_name)?;
            refuse_overlap(&target)?;
            let note =
                "This folder already has files, so CEBG installs into a new folder inside it.";
            sentences.push(note);
            notes.push(note);
        } else {
            sentences.push(
                "CEBG will use this empty folder and repeat its safety checks when installation starts.",
            );
        }
    } else {
        sentences.push(
            "CEBG will create this folder when installation starts, then repeat its safety checks.",
        );
    }
    if in_store_or_program_folder(&target) {
        let note = "Steam or Windows may change files in this folder, so a folder elsewhere is safer. CEBG can still install here.";
        sentences.push(note);
        notes.push(note);
    }
    Ok(DestinationEvaluationResponse {
        path: path_to_string(&target)?,
        safe: true,
        title: "Ready to install".to_owned(),
        detail: sentences.join(" ").replace("CEBG", app),
        note: (!notes.is_empty()).then(|| notes.join(" ").replace("CEBG", app)),
    })
}

/// The first unused product-named subfolder: `Chriz Easy BG`, `Chriz Easy BG (2)`, etc., or
/// the corresponding IWD names. Existing files, folders and links all reserve a name.
fn free_install_subfolder(
    folder: &Path,
    chosen: &Path,
    installation_name: &str,
) -> Result<PathBuf, CommandError> {
    for number in 1..=999_u32 {
        let name = if number == 1 {
            installation_name.to_owned()
        } else {
            format!("{installation_name} ({number})")
        };
        let candidate = folder.join(name);
        match fs::symlink_metadata(&candidate) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(candidate),
            Ok(_) => {}
            Err(error) => {
                return Err(path_error(
                    "destination_unavailable",
                    "The destination could not be inspected safely.",
                    &candidate,
                    error,
                ))
            }
        }
    }
    Err(unsafe_destination(
        chosen,
        "the folder already holds every new CEBG folder name",
    ))
}

/// Whether a path component is a Steam library or a Windows program folder, where Steam or
/// Windows may change files. Only a warning: the folder stays usable.
fn in_store_or_program_folder(path: &Path) -> bool {
    path.components().any(|component| {
        matches!(component, Component::Normal(name)
            if ["steamapps", "program files", "program files (x86)"]
                .iter()
                .any(|known| name.to_string_lossy().eq_ignore_ascii_case(known)))
    })
}

fn normalize_prospective_path(path: &Path) -> Result<PathBuf, CommandError> {
    let mut cursor = path.to_path_buf();
    let mut missing = Vec::<OsString>::new();
    loop {
        match cursor.try_exists() {
            Ok(true) => break,
            Ok(false) => {
                let name = cursor.file_name().ok_or_else(|| {
                    unsafe_destination(path, "the destination has no existing directory ancestor")
                })?;
                missing.push(name.to_os_string());
                cursor = cursor
                    .parent()
                    .ok_or_else(|| {
                        unsafe_destination(
                            path,
                            "the destination has no existing directory ancestor",
                        )
                    })?
                    .to_path_buf();
            }
            Err(error) => {
                return Err(path_error(
                    "destination_unavailable",
                    "The destination could not be inspected safely.",
                    &cursor,
                    error,
                ));
            }
        }
    }
    if let Err(error) = bg_engine::reparse::ensure_existing_ancestors_are_directories(path) {
        if error.kind() == io::ErrorKind::InvalidInput {
            return Err(unsafe_destination(path, &error.to_string()));
        }
        return Err(path_error(
            "destination_unavailable",
            "A destination ancestor could not be inspected safely.",
            path,
            error,
        ));
    }
    let mut normalized = bg_engine::reparse::canonicalize_flexible(&cursor).map_err(|error| {
        path_error(
            "destination_unavailable",
            "The destination could not be resolved safely.",
            &cursor,
            error,
        )
    })?;
    for component in missing.into_iter().rev() {
        normalized.push(component);
    }
    Ok(normalized)
}

fn paths_overlap(left: &Path, right: &Path) -> bool {
    path_is_within(left, right) || path_is_within(right, left)
}

fn path_is_within(path: &Path, base: &Path) -> bool {
    let path = path.components().collect::<Vec<_>>();
    let base = base.components().collect::<Vec<_>>();
    path.len() >= base.len()
        && path
            .iter()
            .zip(base.iter())
            .all(|(left, right)| component_eq(left.as_os_str(), right.as_os_str()))
}

fn component_eq(left: &std::ffi::OsStr, right: &std::ffi::OsStr) -> bool {
    #[cfg(windows)]
    {
        left.to_string_lossy()
            .eq_ignore_ascii_case(&right.to_string_lossy())
    }
    #[cfg(not(windows))]
    {
        left == right
    }
}

fn recipe_directory_digest(root: &Path) -> Result<String, CommandError> {
    let root = bg_engine::reparse::canonicalize_flexible(root).map_err(|error| {
        path_error(
            "recipe_load_failed",
            "The installer recipe could not be resolved safely.",
            root,
            error,
        )
    })?;
    let mut files = Vec::new();
    collect_recipe_files(&root, &root, &mut files)?;
    files.sort_by(|left, right| left.0.cmp(&right.0));
    let mut bytes = Vec::new();
    for (relative, path) in files {
        bytes.extend_from_slice(relative.as_bytes());
        bytes.push(0);
        let content = fs::read(&path).map_err(|error| {
            path_error(
                "recipe_load_failed",
                "The installer recipe changed while it was being frozen.",
                &path,
                error,
            )
        })?;
        bytes.extend_from_slice(content.len().to_string().as_bytes());
        bytes.push(0);
        bytes.extend_from_slice(&content);
        bytes.push(0xff);
    }
    Ok(sha256_bytes(&bytes))
}

fn collect_recipe_files(
    root: &Path,
    directory: &Path,
    files: &mut Vec<(String, PathBuf)>,
) -> Result<(), CommandError> {
    let mut entries = fs::read_dir(directory)
        .map_err(|error| {
            path_error(
                "recipe_load_failed",
                "The installer recipe could not be read safely.",
                directory,
                error,
            )
        })?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| {
            path_error(
                "recipe_load_failed",
                "The installer recipe could not be read safely.",
                directory,
                error,
            )
        })?;
    entries.sort_by_key(|entry| entry.file_name().to_string_lossy().to_ascii_lowercase());
    for entry in entries {
        let path = entry.path();
        let metadata = fs::symlink_metadata(&path).map_err(|error| {
            path_error(
                "recipe_load_failed",
                "The installer recipe contains unreadable filesystem evidence.",
                &path,
                error,
            )
        })?;
        if bg_engine::reparse::metadata_is_link(&path, &metadata) {
            return Err(CommandError::new(
                "recipe_load_failed",
                "The installer recipe contains an unsafe redirected path.",
                "Repair or replace the installer recipe, then try again.",
                path.display().to_string(),
            ));
        }
        if metadata.is_dir() {
            collect_recipe_files(root, &path, files)?;
        } else if metadata.is_file() {
            let relative = path.strip_prefix(root).expect("walk remains below root");
            let relative = relative.to_str().ok_or_else(|| {
                CommandError::new(
                    "path_encoding_unsupported",
                    "The installer recipe contains a path that cannot be shown safely.",
                    "Move the installer to a folder whose path uses valid Unicode text.",
                    format!("non-Unicode recipe path: {relative:?}"),
                )
            })?;
            files.push((relative.replace('\\', "/"), path));
        }
    }
    Ok(())
}

/// The frozen review identity. A standalone collection (no `bg1`) uses its own versioned
/// layout, so the Baldur's Gate digest stays exactly `review-v3`.
fn review_digest(
    recipe_digest: &str,
    selection_digest: &str,
    plan_digest: &str,
    bg1: Option<&GameCandidate>,
    bg2: &GameCandidate,
    destination: &str,
    engine_identity: &InstallReviewIdentity,
) -> Result<String, CommandError> {
    let bg2_path = path_to_string(&bg2.root)?;
    let engine_managed_root = path_to_string(&engine_identity.managed_root)?;
    let engine_cache_root = path_to_string(&engine_identity.cache_root)?;
    let Some(bg1) = bg1 else {
        let identity = format!(
            "review-standalone-v1\0{recipe_digest}\0{selection_digest}\0{plan_digest}\0{:?}\0{:?}\0{}\0{}\0{destination}\0{}\0{}\0{}\0{:?}\0{}\0{:?}\0{}\0{engine_managed_root}\0{engine_cache_root}",
            bg2.role,
            bg2.storefront,
            bg2_path,
            bg2.fingerprint.as_deref().unwrap_or_default(),
            engine_identity.recipe_payload_sha256,
            engine_identity.selection_sha256,
            engine_identity.plan_sha256,
            engine_identity.source_games.bg1,
            engine_identity.source_games.bg2,
            engine_identity.source_games.standalone_role,
            engine_identity.display_name,
        );
        return Ok(sha256_bytes(identity.as_bytes()));
    };
    let bg1_path = path_to_string(&bg1.root)?;
    let identity = format!(
        "review-v3\0{recipe_digest}\0{selection_digest}\0{plan_digest}\0{:?}\0{:?}\0{}\0{}\0{:?}\0{:?}\0{}\0{}\0{destination}\0{}\0{}\0{}\0{}\0{}\0{}\0{engine_managed_root}\0{engine_cache_root}",
        bg1.role,
        bg1.storefront,
        bg1_path,
        bg1.fingerprint.as_deref().unwrap_or_default(),
        bg2.role,
        bg2.storefront,
        bg2_path,
        bg2.fingerprint.as_deref().unwrap_or_default(),
        engine_identity.recipe_payload_sha256,
        engine_identity.selection_sha256,
        engine_identity.plan_sha256,
        engine_identity.source_games.bg1.as_deref().unwrap_or_default(),
        engine_identity.source_games.bg2,
        engine_identity.display_name,
    );
    Ok(sha256_bytes(identity.as_bytes()))
}

fn path_to_string(path: &Path) -> Result<String, CommandError> {
    path.to_str().map(str::to_owned).ok_or_else(|| {
        CommandError::new(
            "path_encoding_unsupported",
            "A native path cannot be represented safely in the interface.",
            "Choose a folder whose path uses valid Unicode text.",
            format!("non-Unicode native path: {path:?}"),
        )
    })
}

/// Formats a native path for display without changing the canonical path used by the engine.
pub fn display_windows_path(path: &Path) -> Result<String, CommandError> {
    let path = path_to_string(path)?;
    Ok(display_windows_path_text(&path))
}

fn display_windows_path_text(path: &str) -> String {
    if let Some(unc) = path.strip_prefix(r"\\?\UNC\") {
        return format!(r"\\{unc}");
    }
    path.strip_prefix(r"\\?\")
        .map_or_else(|| path.to_owned(), str::to_owned)
}

fn unix_nanos() -> Result<u128, CommandError> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .map_err(|error| {
            CommandError::new(
                "system_clock_invalid",
                "The system clock cannot create a review token.",
                "Correct the system clock and review the build again.",
                error.to_string(),
            )
        })
}

fn recipe_load_error(error: impl std::fmt::Display) -> CommandError {
    CommandError::new(
        "recipe_load_failed",
        "The installer recipe could not be verified.",
        "Repair or replace the installer recipe, then try again.",
        error.to_string(),
    )
}

fn digest_error(error: impl std::fmt::Display) -> CommandError {
    CommandError::new(
        "review_digest_failed",
        "The installer could not freeze the exact reviewed build.",
        "Review the selected options and try again.",
        error.to_string(),
    )
}

fn path_error(
    code: &str,
    message: &str,
    path: &Path,
    error: impl std::fmt::Display,
) -> CommandError {
    CommandError::new(
        code,
        message,
        "Choose an accessible local folder and try again.",
        format!("{}: {error}", path.display()),
    )
}

fn unsafe_destination(path: &Path, reason: &str) -> CommandError {
    CommandError::new(
        "destination_unsafe",
        "That folder cannot be used for a new isolated installation.",
        "Choose a local folder outside both source games and the installer cache.",
        format!("{}: {reason}", path.display()),
    )
}

fn unregistered_candidate(candidate_id: &str) -> CommandError {
    CommandError::new(
        "game_candidate_unknown",
        "That game selection is no longer available.",
        "Run game detection or inspect the folder again.",
        format!("unregistered candidate id {candidate_id:?}"),
    )
}

fn invalid_review_token() -> CommandError {
    CommandError::new(
        "review_token_invalid",
        "That reviewed build is no longer available to start.",
        "Return to Review and freeze the current build again.",
        "review token is unknown, expired, or was already used",
    )
}

fn invalid_manual_contract(artifact_id: &str, missing: &str) -> CommandError {
    CommandError::new(
        "manual_archive_contract_invalid",
        "The requested manual archive is not frozen completely in this recipe.",
        "Install a corrected recipe release before continuing.",
        format!("manual artifact {artifact_id:?} has no valid {missing}"),
    )
}

fn inspect_manual_cache_file(
    path: &Path,
    expected_sha256: &str,
    expected_length: u64,
    filename: &str,
) -> (bool, Option<String>) {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return (false, Some(format!("{filename} has not been supplied yet")));
        }
        Err(error) => {
            return (
                false,
                Some(format!("could not inspect {filename}: {error}")),
            );
        }
    };
    if bg_engine::reparse::metadata_is_link(path, &metadata) || !metadata.is_file() {
        return (
            false,
            Some(format!("{filename} is not a regular cache file")),
        );
    }
    match bg_engine::acquire::inspect_manual_archive(path) {
        Ok(chosen)
            if chosen.length == expected_length
                && chosen.sha256.eq_ignore_ascii_case(expected_sha256) =>
        {
            (true, None)
        }
        // A newer or different file is installed as chosen, like a newer file under a mod's
        // official link; the installation records it under its own checksum.
        Ok(chosen)
            if chosen.length <= bg_engine::acquire::served_length_limit(expected_length) =>
        {
            (
                true,
                Some(format!(
                    "The file you chose differs from the reviewed version, for example because it is newer. CEBG installs it as chosen and records it; if something does not work, please report it. ({} bytes, SHA-256 {})",
                    chosen.length, chosen.sha256
                )),
            )
        }
        Ok(chosen) => (
            false,
            Some(format!(
                "{filename} has {} bytes, more than a newer version of this archive may have",
                chosen.length
            )),
        ),
        Err(error) => (
            false,
            Some(format!("could not inspect {filename}: {error}")),
        ),
    }
}
fn changed_review(reason: &str) -> CommandError {
    CommandError::new(
        "review_changed",
        "The build changed after Review and was not started.",
        "Inspect the sources and destination, then review the build again.",
        reason,
    )
}

fn unknown_run(run_id: &str) -> CommandError {
    CommandError::new(
        "run_unknown",
        "That installer run is not active in this session.",
        "Return to the current Build screen and try again.",
        format!("unknown process-local run id {run_id:?}"),
    )
}

fn unknown_managed_install(install_id: &str) -> CommandError {
    CommandError::new(
        "managed_install_unknown",
        "That managed campaign is not registered on this computer.",
        "Return to Home and select a campaign discovered by the installer.",
        format!("unknown managed install id {install_id:?}"),
    )
}

fn registry_error(error: bg_engine::registry::RegistryError) -> CommandError {
    CommandError::new(
        "managed_install_registry_failed",
        "Managed campaign records could not be verified.",
        "Keep the campaign folders unchanged and retain this error for diagnosis.",
        error.to_string(),
    )
}

fn removal_error(error: impl std::fmt::Display) -> CommandError {
    CommandError::new("installation_removal_failed", "The installation could not be removed.",
        "Close the game and other installer windows, then try again. Your installation stays listed if removal is incomplete.", error.to_string())
}

fn encode_input_value(value: &InputValue) -> String {
    match value {
        InputValue::Boolean(value) => format!("boolean:{value}"),
        InputValue::Choice(value) => format!("choice:{value}"),
        InputValue::Integer(value) => format!("integer:{value}"),
    }
}

fn phase_summaries(runs: &[bg_engine::resolve::PlannedRun]) -> Vec<PhaseSummaryResponse> {
    let mut seen = BTreeSet::new();
    runs.iter()
        .filter(|run| seen.insert(run.phase))
        .map(|run| phase_summary(run.phase))
        .collect()
}

fn phase_summary(phase: Phase) -> PhaseSummaryResponse {
    let (id, title, detail) = match phase {
        Phase::Bg1Preparation => (
            "bg1-preparation",
            "Prepare the BG1 campaign",
            "Apply the pinned pre-merge recipe to the separate BG1 copy.",
        ),
        Phase::Bg2Preparation => (
            "bg2-preparation",
            "Prepare the BG2 campaign",
            "Apply the pinned pre-merge recipe to the separate BG2 copy.",
        ),
        Phase::EetInitialization => (
            "eet-initialization",
            "Merge with EET",
            "Import the prepared BG1 campaign into the BG2 campaign.",
        ),
        Phase::Main => (
            "main",
            "Build the main campaign",
            "Install the selected curated content and rules in order.",
        ),
        Phase::EetFinalization => (
            "eet-finalization",
            "Finalize EET",
            "Finalize the merged campaign after the main recipe.",
        ),
        Phase::PostEetEnd => (
            "post-eet-end",
            "Apply the reviewed tail",
            "Install the explicitly audited post-finalization additions.",
        ),
    };
    PhaseSummaryResponse {
        id: id.to_owned(),
        title: title.to_owned(),
        detail: detail.to_owned(),
    }
}

fn project_candidate(candidate: GameCandidate) -> Result<GameCandidateResponse, CommandError> {
    let canonical_path = path_to_string(&candidate.root)?;
    let display_path = display_windows_path(&candidate.root)?;
    let freshness = candidate_freshness(&candidate);
    let role = match candidate.role {
        GameRole::BgeeSod => "BG:EE + SoD",
        GameRole::Bg2ee => "BGII:EE",
        GameRole::Iwdee => "Icewind Dale: Enhanced Edition",
    };
    let storefront_id = match candidate.storefront {
        Storefront::Steam => "steam",
        Storefront::Gog => "gog",
        Storefront::Beamdog => "beamdog",
        Storefront::Microsoft => "microsoft",
        Storefront::Other => "other",
    };
    let storefront = candidate.storefront.display_name();
    let status = match (candidate.eligibility, freshness) {
        (Eligibility::Eligible, CandidateFreshness::LeftOut) => "clean, leftovers left out",
        (Eligibility::Eligible, _) => "clean",
        (Eligibility::Experimental, _) => "less tested",
        (Eligibility::Ineligible, CandidateFreshness::MissingSod) => "SoD missing",
        (Eligibility::Ineligible, CandidateFreshness::ProtectedFolder) => "protected folder",
        (Eligibility::Ineligible, CandidateFreshness::Unreadable) => "cannot be read",
        (Eligibility::Ineligible, _) => "files missing",
    };
    let identity = format!(
        "{:?}\0{:?}\0{canonical_path}",
        candidate.role, candidate.storefront
    );
    Ok(GameCandidateResponse {
        id: format!("game-{}", &sha256_bytes(identity.as_bytes())[..20]),
        label: format!("{role} — {storefront} — {status}"),
        path: display_path,
        storefront: storefront_id.to_owned(),
        build: candidate.build,
        freshness,
        eligible: candidate.eligibility.is_usable(),
        tested: candidate.eligibility == Eligibility::Eligible,
        findings: candidate
            .findings
            .into_iter()
            .map(|finding| finding.message)
            .collect(),
    })
}

fn project_managed_install(
    card: ManagedInstallCard,
) -> Result<ManagedInstallationResponse, CommandError> {
    let available = card.availability == InstallAvailability::Available;
    let record = card.record;
    let customized =
        bg_engine::manual_checkpoint::is_customized(&record.managed_root).unwrap_or(true);
    let consistency = available.then(|| crate::consistency::inspect(&record.managed_root));
    let patch_recovery_needed = available
        && (bg_engine::patches::launch_guard(&record.managed_root).is_err()
            || bg_engine::mod_upgrades::launch_guard(&record.managed_root).is_err()
            || bg_engine::hotpatch::launch_guard(&record.managed_root).is_err());
    let radar_version = if available {
        bg_engine::radar::status(&record.managed_root, record.managed_root.join("game"), None)
            .ok()
            .and_then(|status| status.installed_version)
    } else {
        None
    };
    let cir_configurator_available = available
        && !patch_recovery_needed
        && cir_configurator_executable(&record.managed_root).is_some();
    let path = display_windows_path(&record.managed_root)?;
    let receipt = record.managed_root.join(".chriz/install-receipt.json");
    let receipt_path = display_windows_path(&receipt)?;
    let launch_path = display_windows_path(&record.launch_path)?;
    let profile_path = display_windows_path(&record.managed_save_root)?;
    Ok(ManagedInstallationResponse {
        id: record.install_id,
        name: record.display_name,
        path,
        status: if patch_recovery_needed {
            "Update recovery needed — open Updates".to_owned()
        } else if available && customized {
            "Customized — manual mods added".to_owned()
        } else if available {
            "Ready to play".to_owned()
        } else {
            "Unavailable — folder moved or changed".to_owned()
        },
        receipt_path: Some(receipt_path),
        launch_path: Some(launch_path),
        profile_path: Some(profile_path),
        completed_at_millis: Some(record.completed_at_millis),
        available,
        patch_recovery_needed,
        resumable: false,
        recipe_version: Some(record.recipe_version),
        consistency,
        radar_version,
        cir_configurator_available,
        customized,
    })
}

fn cir_configurator_executable(managed_root: &Path) -> Option<PathBuf> {
    let game_root = managed_root.join("game");
    let game_meta = fs::symlink_metadata(&game_root).ok()?;
    if !game_meta.is_dir() || bg_engine::reparse::metadata_is_link(&game_root, &game_meta) {
        return None;
    }
    let override_dir = game_root.join("override");
    let override_meta = fs::symlink_metadata(&override_dir).ok()?;
    if !override_meta.is_dir()
        || bg_engine::reparse::metadata_is_link(&override_dir, &override_meta)
    {
        return None;
    }
    let marker = override_dir.join("flrandomiser3.mrk");
    let marker_meta = fs::symlink_metadata(&marker).ok()?;
    if !marker_meta.is_file() || bg_engine::reparse::metadata_is_link(&marker, &marker_meta) {
        return None;
    }
    let cir_dir = game_root.join("cir");
    let dir_meta = fs::symlink_metadata(&cir_dir).ok()?;
    if !dir_meta.is_dir() || bg_engine::reparse::metadata_is_link(&cir_dir, &dir_meta) {
        return None;
    }
    let exe = cir_dir.join("cir-configurator.exe");
    let exe_meta = fs::symlink_metadata(&exe).ok()?;
    if !exe_meta.is_file() || bg_engine::reparse::metadata_is_link(&exe, &exe_meta) {
        return None;
    }
    Some(exe)
}

fn project_managed_campaign(
    card: ManagedCampaignCard,
    product_name: &str,
) -> Result<ManagedInstallationResponse, CommandError> {
    let path = display_windows_path(&card.record.managed_root)?;
    let replay = bg_engine::session::SessionStore::open(&card.record.managed_root)
        .and_then(|store| store.replay_for_inspection())
        .ok();
    let manual_pause = replay.as_ref().is_some_and(|replay| {
        replay
            .unresolved_step()
            .is_some_and(|step| step.starts_with("checkpoint:manual-"))
    });
    // A question waits for the player's answer.
    let waiting_for_answer = replay
        .as_ref()
        .and_then(|replay| replay.pending_decision())
        .is_some();
    let customized =
        bg_engine::manual_checkpoint::is_customized(&card.record.managed_root).unwrap_or(true);
    let (status, resumable) = match card.availability {
        CampaignAvailability::Resumable if manual_pause => ("Paused for your mods", true),
        CampaignAvailability::Resumable if waiting_for_answer => ("Waiting for your answer", true),
        CampaignAvailability::Resumable => ("Build interrupted — ready to resume", true),
        CampaignAvailability::FreshCopyRequired => {
            ("Needs attention — automatic resume unavailable", false)
        }
        CampaignAvailability::Stale => ("Build unavailable — folder moved or changed", false),
    };
    Ok(ManagedInstallationResponse {
        id: card.record.install_id,
        name: format!("{product_name} — incomplete installation"),
        path,
        status: status.to_owned(),
        receipt_path: None,
        launch_path: None,
        profile_path: None,
        completed_at_millis: None,
        consistency: None,
        patch_recovery_needed: false,
        radar_version: None,
        cir_configurator_available: false,
        available: false,
        resumable,
        recipe_version: None,
        customized,
    })
}

fn candidate_freshness(candidate: &GameCandidate) -> CandidateFreshness {
    for (kind, freshness) in [
        // What stops an installation first, then the warnings by weight.
        (
            FindingKind::ProtectedFolder,
            CandidateFreshness::ProtectedFolder,
        ),
        (FindingKind::Unreadable, CandidateFreshness::Unreadable),
        (FindingKind::MissingFiles, CandidateFreshness::MissingFiles),
        (FindingKind::MissingSod, CandidateFreshness::MissingSod),
        (FindingKind::Modified, CandidateFreshness::Modified),
        (
            FindingKind::UnsupportedVersion,
            CandidateFreshness::UnsupportedVersion,
        ),
        (
            FindingKind::UnsupportedLocale,
            CandidateFreshness::UnsupportedLocale,
        ),
        (
            FindingKind::UnknownFingerprint,
            CandidateFreshness::UnknownFingerprint,
        ),
        (
            FindingKind::UnverifiedStorefront,
            CandidateFreshness::UnverifiedStorefront,
        ),
        (FindingKind::SodMerged, CandidateFreshness::SodMerged),
        (FindingKind::LeftOut, CandidateFreshness::LeftOut),
    ] {
        if candidate
            .findings
            .iter()
            .any(|finding| finding.kind == kind)
        {
            return freshness;
        }
    }
    CandidateFreshness::Fresh
}

fn sort_candidates(candidates: &mut [GameCandidateResponse]) {
    // The tested setup first, then other usable copies, then those that cannot be used.
    candidates.sort_by(|left, right| {
        right
            .eligible
            .cmp(&left.eligible)
            .then_with(|| right.tested.cmp(&left.tested))
            .then_with(|| left.label.cmp(&right.label))
            .then_with(|| left.path.cmp(&right.path))
    });
}

#[cfg(test)]
mod profile_folder_tests {
    use super::*;
    use bg_engine::stage::{
        finalize_game_identity, read_engine_name, reserve_save_identity, stage_initial_games,
        DocumentsLocator, ManagedLayout,
    };

    struct FixedDocuments(PathBuf);

    impl DocumentsLocator for FixedDocuments {
        fn documents_dir(&self) -> io::Result<PathBuf> {
            Ok(self.0.clone())
        }
    }

    /// Records the folders the bridge asks Windows to open; every other action is refused.
    #[derive(Default)]
    struct OpenedFolders(Mutex<Vec<PathBuf>>);

    impl BridgeSystem for OpenedFolders {
        fn launch(&self, _: &Path, _: &Path) -> Result<(), String> {
            Err("not part of this test".to_owned())
        }

        fn launch_radar(&self, _: &Path, _: &Path) -> Result<RadarProcessOutcome, String> {
            Err("not part of this test".to_owned())
        }

        fn open_folder(&self, path: &Path) -> Result<(), String> {
            self.0.lock().unwrap().push(path.to_path_buf());
            Ok(())
        }

        fn open_https(&self, _: &str) -> Result<(), String> {
            Err("not part of this test".to_owned())
        }

        fn export_diagnostics(&self, _: &Path, _: &Path) -> Result<PathBuf, String> {
            Err("not part of this test".to_owned())
        }

        fn current_exe(&self) -> Result<PathBuf, String> {
            Err("not part of this test".to_owned())
        }

        fn create_desktop_shortcut(&self, _: ShortcutRequest) -> Result<PathBuf, String> {
            Err("not part of this test".to_owned())
        }
    }

    fn source_game(root: &Path, name: &str) -> PathBuf {
        let source = root.join(name);
        fs::create_dir_all(source.join("data/empty")).unwrap();
        fs::write(source.join("data/base.bif"), b"base payload").unwrap();
        fs::write(
            source.join("engine.lua"),
            b"engine_name = \"Store Game\"\r\nengine_mode = 1\r\n",
        )
        .unwrap();
        source
    }

    #[test]
    fn the_button_opens_the_profile_folder_the_game_uses_for_a_cleaned_installation_name() {
        // Since PR #93 a typed name that Windows cannot use as a folder name is cleaned, not
        // refused: forbidden characters become "-" and edge spaces go. The installer reserves
        // the profile from that cleaned name with the engine's save identity code and records
        // what it reserved; the button reuses that record instead of deriving a folder name.
        let typed = "Chris: Run 2/3? <Stream>. ";
        let display_name = bg_engine::registry::names::normalize_display_name(typed);
        assert_eq!(display_name, "Chris- Run 2-3- -Stream-.");

        let temp = tempfile::tempdir().unwrap();
        let root = fs::canonicalize(temp.path()).unwrap();
        let documents = root.join("Documents");
        fs::create_dir(&documents).unwrap();
        let layout = ManagedLayout::prepare(
            root.join("managed"),
            source_game(&root, "source-bg1"),
            source_game(&root, "source-bg2"),
        )
        .unwrap();
        let install_id = "cleaned-name";
        let identity = reserve_save_identity(
            &FixedDocuments(documents.clone()),
            &layout,
            &display_name,
            install_id,
        )
        .unwrap();
        stage_initial_games(&layout, &identity).unwrap();
        fs::write(layout.game_root().join("WeiDU.log"), b"").unwrap();
        finalize_game_identity(&layout, &identity).unwrap();

        // The game keeps saves and portraits in the Documents child named by engine.lua's
        // engine_name; its name has no character Windows refuses and no trailing dot or space.
        let engine_name = read_engine_name(layout.game_root()).unwrap();
        let game_folder = documents.join(&engine_name);
        assert_eq!(identity.save_root, game_folder);
        assert!(
            !engine_name.contains(['<', '>', ':', '"', '/', '\\', '|', '?', '*']),
            "{engine_name}"
        );
        assert!(!engine_name.ends_with(['.', ' ']), "{engine_name}");
        assert!(
            engine_name.starts_with("Chris- Run 2-3- -Stream - "),
            "{engine_name}"
        );

        // Register the installation as the installer does, then press the button.
        let receipt: &[u8] = b"fixture receipt";
        fs::write(layout.state_root().join("install-receipt.json"), receipt).unwrap();
        let launch = layout.game_root().join("InfinityLoader.exe");
        fs::write(&launch, b"fixture launcher").unwrap();
        let record = ManagedInstallRecord {
            schema_version: bg_engine::registry::REGISTRY_SCHEMA_VERSION,
            install_id: install_id.to_owned(),
            display_name,
            managed_root: layout.root().to_path_buf(),
            recipe_version: "0.1.1".to_owned(),
            recipe_sha256: "11".repeat(32),
            engine_name,
            managed_save_root: identity.save_root.clone(),
            launch_path: launch,
            receipt_sha256: sha256_bytes(receipt),
            completed_at_millis: 1,
            recipe_id: None,
        };
        ManagedInstallRegistry::open_or_create(&root.join("app-data"))
            .unwrap()
            .publish(&record)
            .unwrap();
        let system = Arc::new(OpenedFolders::default());
        let bridge = NativeBridge::with_configuration(
            root.join("recipe"),
            "recommended".to_owned(),
            root.join("cache"),
            Some(root.join("app-data")),
            Some(
                bg_engine::lock::TargetLockNamespace::in_local_application_data(root.join("local"))
                    .unwrap(),
            ),
            Arc::new(SystemBridgeEngine),
            system.clone(),
        );
        bridge.open_profile_folder(install_id).unwrap();
        assert_eq!(
            system.0.lock().unwrap().as_slice(),
            std::slice::from_ref(&game_folder)
        );
        assert!(game_folder.join("portraits").is_dir());
    }
}

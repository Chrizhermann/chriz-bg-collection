//! Deterministic, presentation-neutral operations exposed by the headless installer CLI.
//!
//! Argument parsing stays in the binary. This module owns recipe evaluation, game inspection,
//! managed-state reporting, and diagnostics selection so the desktop bridge can reuse the same
//! behavior without invoking a subprocess.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering as AtomicOrdering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::acquire::{
    announce_and_wait_before_asking_again, extract_archive_with_stop, extract_served_archive,
    inspect_manual_archive, plan_materialization, served_length_limit, AcceptedContent,
    AcquireError, ArchiveFormat, ArchiveLimits, ArchiveMode, ArchiveRequirements, ArtifactCache,
    AuthorizedContent, CacheDisposition, CacheRepair, DownloadRequest, DownloadRoute,
    ExtractedArtifact, MaterializationRequest, ServedRedirects, ServedRules, StopSignal,
    DEFAULT_DOWNLOAD_ATTEMPTS,
};
use crate::decision::{
    answered_decisions, Answer, AnswerSource, FailedPart, PendingDecision, PresetAnswers, Question,
    QuestionKind, ServedDownload, UnusableKind, UnusableReason,
};
use crate::diagnostics::{export_diagnostics, DiagnosticsBundle, DiagnosticsRequest};
use crate::digest::{plan_digest, selection_digest, sha256_bytes};
use crate::events::{EngineEvent, EventSink};
use crate::games::{
    detect_storefront, discover_installed_games, inspect_game_path, left_out_root_patterns,
    GameCandidate, GameProfiles, GameRole, Storefront, SystemFileSystem,
};
use crate::lock::LockError;
use crate::manifest::{
    AcquisitionPolicy, ArchiveKind as ManifestArchiveKind, ArchiveRootRule, Artifact, Collection,
    ComponentRef, GameRoot, InvocationMode, ModFile, PresetFile,
};
use crate::orchestrator::{
    run_campaign_controlled, AcquisitionOutcome, AnsweredAcquisition, ArtifactAcquirer,
    ArtifactKind, ArtifactMaterializer, BuiltInvocation, CampaignClock, CampaignOutcome,
    CampaignPreflight, CampaignRecorder, CampaignRequest, InstallLogVerifier,
    InstallReconciliation, InvocationBuilder, MaterializationOutcome, MaterializationTask,
    MutationCheck, MutationKind, ProcessResult, ProcessRunner, ReceiptDraft, ReceiptWriter,
    StagingService, StepAttempt, StepFailure,
};
use crate::preflight::{
    initial_preflight, recheck_staging_target_before_mutation, recheck_target_before_mutation,
    InitialPreflight, RequiredInput, SpaceRequirement,
};
use crate::receipt::{
    ArtifactCacheOutcome, ArtifactReceipt, DownloadIdentity, FinalLogReceipt, FinalReceiptState,
    InstallReceipt, LogComponentReceipt, LogDiffReceipt, ManagedReceiptWriter, PromptReceipt,
    ReceiptEvidence, ReceiptOutcome, ReceiptStore, ReceiptVersions, ReviewedTool,
    RunAttemptReceipt, RunReceipt, RunTiming, ServedDifference, SourceGameReceipt,
    WeiDuToolReceipt, RECEIPT_SCHEMA_VERSION,
};
use crate::recipe_view::{
    evaluate, feature_group_changes, FeatureGroupState, FeatureGroupTarget, SelectionEvaluation,
};
use crate::registry::ManagedInstallRegistry;
use crate::resolve::{InstallPlan, PlannedRun, Selection};
use crate::session::{
    CampaignCreated, FrozenIdentity, SessionEvent, SessionReplay, SessionStore,
    SourceGameFingerprints,
};
use crate::stage::{
    finalize_game_identity, read_engine_name, reserve_save_identity, stage_bgee_sod,
    stage_game_copy, ManagedLayout, ReservedSaveIdentity, SystemDocuments,
};
use crate::validate::{self, Severity};
use crate::weidu::invocation::{
    build as build_invocation, verify_served_tool, verify_tool_contract, Invocation,
    InvocationInput, ResolvedPrompt, StagedRoots, VerifiedWeidu,
};
use crate::weidu::log::{
    has_new_uninstall_comment, normalize_tp2_key, parse_active_entries, parse_terminal_statuses,
    DebugStatus, LogEntry,
};
use crate::weidu::runner::{
    parse_prompt_results, run_controlled, PromptAnswerEvidence, RunOutcome, RunnerControlHandle,
    RunnerRequest, PROMPT_RESULTS_FILE_NAME,
};
use crate::weidu::verify::{reconcile as reconcile_weidu, ExpectedRun, Reconciliation};
use crate::Manifest;

mod installed_update;
mod recovery;
pub use installed_update::inspect_installed_update;
pub(crate) use installed_update::{
    verify_installed_baseline, PlayerMods, VerifiedInstalledBaseline,
};
pub use recovery::{
    accept_supervised_recovery, inspect_supervised_recovery, SupervisedRecoveryRequest,
};

const GAME_PROFILE_DIRECTORY: &str = "game-builds";
const STATE_DIRECTORY: &str = ".chriz";
const ATTEMPTS_DIRECTORY: &str = "attempts";
const ATTEMPT_RECEIPT_FILE: &str = "receipt.json";
const LEGACY_CLI_FROZEN_RECIPE_SCHEMA: u32 = 1;
const CLI_FROZEN_RECIPE_SCHEMA: u32 = 2;
const LEGACY_DISPLAY_NAME: &str = "Chriz BG Collection";
const APPLICATION_DATA_DIRECTORY: &str = "Chriz BG Collection";
const EVIDENCE_DIRECTORY: &str = "evidence";
/// Later, accepted acquisitions of an artifact whose final URL differs from its write-once first
/// acquisition evidence, or that were downloaded anew. Stored as
/// `<category>/<artifact-id>/<digest>.json`.
const ARTIFACT_REACQUISITIONS_EVIDENCE: &str = "artifact-reacquisitions";
/// Damaged download or extraction cache entries that were set aside and rebuilt. Stored as
/// `<category>/<artifact-id>/<digest>.json`.
const CACHE_REPAIRS_EVIDENCE: &str = "cache-repairs";
/// Placing steps of changed downloads that began to write files into a game copy. Stored as
/// `<category>/<materialization-id>.json` before the first file is written, complete or not at
/// all ([`publish_contained_json`]): a step without the record has not begun to write.
const PUBLICATIONS_EVIDENCE: &str = "publications";
/// Answers to questions about downloads, written by `decide` under the target lock and read by
/// the campaign worker on resume. Stored as `<category>/<decision-id>.json`, complete or not at
/// all ([`publish_contained_json`]), once per question.
const DECISIONS_EVIDENCE: &str = "decisions";
const BEFORE_LOG_FILE: &str = "before.log";
const AFTER_LOG_FILE: &str = "after.log";
const INVOCATION_FILE: &str = "invocation.json";
/// Recipe-authored configuration files placed before the attempt's WeiDU run.
const CONFIG_FILES_EVIDENCE_FILE: &str = "config-files.json";
const PRE_SPAWN_FAILURE_FILE: &str = "pre-spawn-failure.json";
const PROCESS_RESULT_FILE: &str = "process-result.json";
const PROCESS_OUTPUT_FILE: &str = "process-output.log";
const STDOUT_FILE: &str = "stdout.log";
const STDERR_FILE: &str = "stderr.log";
const DEBUG_LOG_FILE: &str = "weidu.debug.log";
const WEIDU_SILENCE_THRESHOLD: Duration = Duration::from_secs(5 * 60);
static CAMPAIGN_SEQUENCE: AtomicU64 = AtomicU64::new(0);
static APPLICATION_DATA_DIRECTORY_OVERRIDE: std::sync::OnceLock<String> =
    std::sync::OnceLock::new();

/// Which derived cache held a damaged entry.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
enum CacheRepairKind {
    Download,
    Extraction,
}

#[derive(Serialize)]
struct CacheRepairRecord<'a> {
    cache: CacheRepairKind,
    artifact_id: &'a str,
    artifact_sha256: &'a str,
    reason: &'a str,
}

/// A placing step that may have written files: recorded durably before its publication writes
/// the first one, and the same for every attempt of the step.
#[derive(Debug, Deserialize, Serialize)]
struct PublicationStart {
    step_id: String,
    materialization_id: String,
}

type InterruptHandler = Box<dyn FnMut() + Send + 'static>;

/// Install the process-wide Ctrl+C handler used by one CLI install or resume command.
///
/// The handler requests explicit runner cancellation; the command itself remains blocked until
/// the supervised process tree has terminated and durable attempt evidence has been flushed.
pub fn install_interrupt_handler(controls: &RunnerControlHandle) -> Result<(), CliError> {
    install_interrupt_handler_with(controls, ctrlc::set_handler)
}

fn install_interrupt_handler_with<E>(
    controls: &RunnerControlHandle,
    register: impl FnOnce(InterruptHandler) -> Result<(), E>,
) -> Result<(), CliError>
where
    E: std::fmt::Display,
{
    let controls = controls.clone();
    register(Box::new(move || controls.cancel())).map_err(|error| {
        CliError::new(
            "interrupt_handler_failed",
            format!("could not install the Ctrl+C cancellation handler: {error}"),
        )
    })
}

/// Validation strength requested by the caller.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ValidationProfile {
    /// Permit authoring-only warnings while still rejecting structural errors.
    #[default]
    Authoring,
    /// Enforce static evidence, omission, and approved-tail records for the public alpha.
    PublicAlpha,
}

impl ValidationProfile {
    /// Stable CLI spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Authoring => "authoring",
            Self::PublicAlpha => "public-alpha",
        }
    }
}

/// Stable finding detached from internal static lifetimes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValidationFinding {
    /// `warning` or `error`.
    pub severity: String,
    /// Stable validation rule id.
    pub rule: String,
    /// Player/author-facing detail.
    pub message: String,
}

/// Deterministic validation result.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValidationReport {
    /// Canonical recipe directory.
    pub recipe: PathBuf,
    /// Requested validation strength.
    pub profile: ValidationProfile,
    /// Stable validation findings.
    pub findings: Vec<ValidationFinding>,
}

/// Raw semantic overrides parsed from repeatable CLI options.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SelectionOverrides {
    /// `group-id=on|off` values, expanded into member features after `features` apply; a group
    /// never overwrites a feature chosen explicitly in `features`, and leaves a variant's choice
    /// group to `features` when an explicit choice there disagrees with the group.
    pub groups: Vec<String>,
    /// `feature-id=on|off` values.
    pub features: Vec<String>,
    /// `feature-id/input-id=<typed-value>` values.
    pub inputs: Vec<String>,
    /// Advanced, opt-in component boundaries frozen with the reviewed recipe.
    pub manual_breakpoints: Vec<crate::manual_checkpoint::ManualBreakpoint>,
}

/// Deterministic evaluated-plan result.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanReport {
    /// Canonical recipe directory.
    pub recipe: PathBuf,
    /// Preset used as the semantic base selection.
    pub preset: String,
    /// Exact normalized selection, findings, projection, and component plan.
    pub evaluation: SelectionEvaluation,
}

/// One explicit-path inspection result.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameInspectionReport {
    /// Canonical candidate selected from the immutable storefront profiles.
    pub candidate: GameCandidate,
}

/// Existing terminal receipt selected for `report` and `diagnostics`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManagedReport {
    /// Canonical managed root.
    pub managed_root: PathBuf,
    /// Exact latest immutable terminal receipt.
    pub receipt: InstallReceipt,
    /// Separate completion lineage after an explicitly supervised repair. The original
    /// terminal receipt above retains its actual failed outcome.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recovery: Option<crate::recovery_receipt::RecoveryReceipt>,
    /// Player-facing end-summary lines: mods left out because their downloads could not be
    /// used, and downloads that differed from their reviewed versions. Empty normally.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

/// Inputs for one new CLI-owned managed installation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstallCommandRequest {
    /// Desktop application version, when this request originates from the launcher.
    pub application_version: Option<String>,
    /// Validated player-facing installation name frozen for review and resume.
    pub display_name: String,
    /// Executable recipe directory to freeze.
    pub recipe: PathBuf,
    /// Semantic preset used as the selection base.
    pub preset: String,
    /// Target platform passed to recipe evaluation.
    pub platform: String,
    /// Repeatable semantic feature and typed-input overrides.
    pub overrides: SelectionOverrides,
    /// Read-only BGEE plus SoD source; required for an EET recipe and `None` for a standalone
    /// recipe such as Icewind Dale: Enhanced Edition.
    pub bg1: Option<PathBuf>,
    /// Read-only primary source: BG2EE for an EET recipe, or the one game of a standalone
    /// recipe.
    pub bg2: PathBuf,
    /// New isolated managed installation root.
    pub managed_root: PathBuf,
    /// Explicit shared immutable-artifact cache root.
    pub cache: PathBuf,
}

/// Exact engine-owned identity shown at Review and required again at Start.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InstallReviewIdentity {
    /// Exact player-facing installation name included in the frozen recipe identity.
    pub display_name: String,
    /// Digest of the complete serialized recipe, profiles, sources, selection, and plan.
    pub recipe_payload_sha256: String,
    /// Canonical normalized semantic selection digest.
    pub selection_sha256: String,
    /// Canonical resolved component-plan digest.
    pub plan_sha256: String,
    /// Exact clean source-game fingerprints.
    pub source_games: SourceGameFingerprints,
    /// Canonical prospective managed-copy root.
    pub managed_root: PathBuf,
    /// Canonical content-addressed cache root.
    pub cache_root: PathBuf,
}

/// Machine-readable result retained even when a campaign stops on a safe guard.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CampaignReport {
    /// Frozen managed-install identity.
    pub install_id: String,
    /// Canonical managed root claimed by the campaign.
    pub managed_root: PathBuf,
    /// Digest of the exact frozen plan used by install or resume.
    pub plan_sha256: String,
    /// Terminal campaign status.
    pub status: CampaignStatus,
}

/// Stable terminal spelling for CLI and desktop consumers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum CampaignStatus {
    /// Every frozen step completed and its receipt was published.
    Complete,
    /// The current step completed durably and the frozen campaign can be resumed.
    Paused {
        /// Last pipeline step proven complete before orchestration stopped.
        after_step_id: String,
    },
    /// One retryable step failed and can be resumed from the frozen campaign.
    Failed {
        /// Stable failed pipeline step.
        step_id: String,
        /// Durable, user-facing reason.
        reason: String,
    },
    /// Existing evidence made this managed copy unsafe to continue.
    FreshCopyRequired {
        /// Stable step at which unsafe evidence was found.
        step_id: String,
        /// Durable, user-facing reason.
        reason: String,
    },
    /// A step asked a question and waits for the answer: `check-decision` shows it, `decide`
    /// answers it, and `resume` continues. Resumable, not an error.
    DecisionRequired {
        /// The step that asks.
        step_id: String,
        /// The question's id.
        decision_id: String,
        /// The question, exactly as the ledger keeps it.
        question: Box<Question>,
    },
}

/// A question that waits for the player's answer, for `check-decision`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecisionStatus {
    /// Managed-install identity.
    pub install_id: String,
    /// The step that asks.
    pub step_id: String,
    /// The question's id, for `decide --decision`.
    pub decision_id: String,
    /// Binds an answer to exactly this question, for `decide --token`.
    pub token: String,
    /// The question, exactly as the ledger keeps it.
    pub question: Question,
    /// The question in the player's words.
    pub texts: QuestionTexts,
    /// The answer already given and waiting for `resume`, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer: Option<Answer>,
}

/// A question in English, as the installer shows it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuestionTexts {
    /// The question itself.
    pub message: String,
    /// Further details, shown collapsed.
    pub details: Vec<String>,
    /// The answers offered, in the order shown.
    pub answers: Vec<AnswerText>,
    /// The answer that has the initial focus.
    pub focus: Answer,
    /// What the installer says after "No".
    pub after_no: String,
}

/// One offered answer and its button label.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnswerText {
    /// The answer.
    pub answer: Answer,
    /// Its label.
    pub label: String,
}

/// An answer to a question, stored once per question by `decide`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AnswerRecord {
    decision_id: String,
    token: String,
    answer: Answer,
    answered_at: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct FrozenCliRecipe {
    schema: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    release_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    application_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    display_name: Option<String>,
    collection: Collection,
    artifacts: BTreeMap<String, Artifact>,
    mods: BTreeMap<String, ModFile>,
    presets: BTreeMap<String, PresetFile>,
    profiles: GameProfiles,
    plan: InstallPlan,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    manual_checkpoints: Vec<crate::manual_checkpoint::FrozenCheckpoint>,
    normalized_selection: crate::recipe_view::NormalizedSelection,
    preset: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    bg1: Option<FrozenSource>,
    /// Primary source: BG2EE for EET, or the one standalone game.
    bg2: FrozenSource,
    /// Stable recipe-family id from the release ledger; frozen only for standalone recipes so
    /// every EET payload keeps its exact bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    recipe_id: Option<String>,
}

impl FrozenCliRecipe {
    /// Every frozen source in staging order: BGEE+SoD (EET only), then the primary game.
    fn sources(&self) -> Vec<&FrozenSource> {
        self.bg1.iter().chain(std::iter::once(&self.bg2)).collect()
    }

    /// Every staged root in staging order: BG1 (EET only), then the primary game root.
    fn targets(&self) -> Vec<GameRoot> {
        if self.bg1.is_some() {
            vec![GameRoot::Bg1, GameRoot::Bg2]
        } else {
            vec![GameRoot::Bg2]
        }
    }

    /// Executable launched when no EEex loader applies. Use the same reference profiles as
    /// source discovery: an accepted Less tested store/build still launches its own game.
    fn fallback_executable(&self) -> Result<String, String> {
        if self.collection.game.standalone_role().is_none() {
            return Ok("Baldur.exe".to_owned());
        }
        let source = &self.bg2;
        let profiles =
            crate::games::probe::role_profiles(&self.profiles, source.role, source.storefront);
        profiles
            .iter()
            .copied()
            .find(|profile| Some(&profile.product_version) == source.build.as_ref())
            .or_else(|| profiles.first().copied())
            .map(|profile| profile.executable.clone())
            .ok_or_else(|| {
                format!(
                    "the frozen recipe has no {} profile",
                    source.role.display_name()
                )
            })
    }

    fn recipe_version(&self, digest: &str) -> String {
        self.release_version
            .clone()
            .unwrap_or_else(|| format!("local-{}", &digest[..12]))
    }

    fn effective_display_name(&self) -> &str {
        self.display_name.as_deref().unwrap_or(LEGACY_DISPLAY_NAME)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct FrozenSource {
    role: GameRole,
    storefront: Storefront,
    root: PathBuf,
    build: Option<String>,
    fingerprint: String,
}

/// Reads optional release metadata bundled with the recipe. The exact version is frozen
/// into the campaign payload; older local recipes retain their content-hash identity.
pub fn recipe_release_version(root: &Path) -> Result<Option<String>, CliError> {
    let path = root.join("release.json");
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(CliError::new("recipe_release_invalid", error.to_string())),
    };
    if bytes.len() > 16 * 1024 {
        return Err(CliError::new(
            "recipe_release_invalid",
            "release metadata exceeds 16 KiB",
        ));
    }
    #[derive(Deserialize)]
    struct Release {
        version: String,
    }
    let release: Release = serde_json::from_slice(&bytes)
        .map_err(|error| CliError::new("recipe_release_invalid", error.to_string()))?;
    semver::Version::parse(&release.version)
        .map_err(|error| CliError::new("recipe_release_invalid", error.to_string()))?;
    Ok(Some(release.version))
}

/// Reads the frozen mod choices and manual-mod pauses recorded inside a managed installation's
/// session ledger, without rejecting player-added mods, left-out downloads, or paused installs.
pub fn read_managed_install_choices(
    managed_root: &Path,
    expected_install_id: &str,
    expected_recipe_sha256: Option<&str>,
    display_name: &str,
    flavor: &str,
    product_name: &str,
    exported_at: &str,
) -> Result<crate::mod_choices::ModChoicesFile, CliError> {
    let root = canonical_direct_directory(managed_root, "managed installation")?;
    let meta = fs::symlink_metadata(managed_root)
        .map_err(|error| CliError::new("mod_choices_unavailable", error.to_string()))?;
    if crate::reparse::metadata_is_link(managed_root, &meta)
        || !crate::reparse::same_normalized_windows_path(&root, managed_root)
    {
        return Err(CliError::new(
            "mod_choices_unavailable",
            "Linked or moved installation folders cannot be read.",
        ));
    }
    let store = SessionStore::open(&root)
        .map_err(|error| CliError::new("mod_choices_unavailable", error.to_string()))?;
    let replay = store
        .replay()
        .map_err(|error| CliError::new("mod_choices_unavailable", error.to_string()))?;
    let created = replay.created();
    if created.install_id != expected_install_id
        || !crate::reparse::same_normalized_windows_path(&created.managed_root, &root)
        || expected_recipe_sha256
            .is_some_and(|sha| !created.recipe_payload_sha256.eq_ignore_ascii_case(sha))
    {
        return Err(CliError::new(
            "mod_choices_unavailable",
            "The saved choices belong to a different installation.",
        ));
    }
    let frozen: FrozenCliRecipe = serde_json::from_slice(&created.recipe_payload)
        .map_err(|error| CliError::new("mod_choices_unavailable", error.to_string()))?;
    validate_frozen_cli_recipe(created, &frozen)?;
    let frozen_manifest = Manifest {
        root: root.clone(),
        collection: frozen.collection.clone(),
        artifacts: frozen.artifacts.clone(),
        mods: frozen.mods.clone(),
        presets: frozen.presets.clone(),
    };
    let breakpoints = frozen
        .manual_checkpoints
        .iter()
        .map(|checkpoint| crate::manual_checkpoint::ManualBreakpoint {
            run_id: checkpoint.after.run_id.clone(),
            component: checkpoint.after.component,
        })
        .collect::<Vec<_>>();
    let recipe_version = frozen.recipe_version(&created.recipe_payload_sha256);
    crate::mod_choices::build_mod_choices_file(
        &frozen_manifest,
        flavor,
        product_name,
        &recipe_version,
        exported_at,
        Some(display_name),
        &frozen.normalized_selection,
        &breakpoints,
    )
    .map_err(|error| CliError::new("mod_choices_unavailable", error.to_string()))
}

/// Reads the stable recipe-family id from the release ledger of `version`, when the recipe
/// ships release metadata. A recipe without `release.json` has no recipe id.
fn recipe_release_id(root: &Path, version: Option<&str>) -> Result<Option<String>, CliError> {
    let Some(version) = version else {
        return Ok(None);
    };
    let path = root
        .join("releases")
        .join(format!("v{version}"))
        .join("ledger.toml");
    let release = crate::updates::load_release(&path)
        .map_err(|error| CliError::new("recipe_release_invalid", error.to_string()))?;
    if release.version != version {
        return Err(CliError::new(
            "recipe_release_invalid",
            format!(
                "release ledger {} records version {}, but release.json names {version}",
                path.display(),
                release.version
            ),
        ));
    }
    Ok(Some(release.recipe_id))
}

/// Every source profile of a recipe must describe a game this collection installs: the two EET
/// sources for EET, or exactly the standalone game otherwise.
fn check_profile_roles(
    game: crate::manifest::CollectionGame,
    profiles: &GameProfiles,
) -> Result<(), CliError> {
    for profile in profiles.iter() {
        let allowed = match game.standalone_role() {
            Some(role) => profile.role == role,
            None => matches!(profile.role, GameRole::BgeeSod | GameRole::Bg2ee),
        };
        if !allowed {
            return Err(CliError::new(
                "validation_failed",
                format!(
                    "game profile {:?} is for {}, which this {} recipe does not install",
                    profile.id,
                    profile.role.display_name(),
                    game.display_name()
                ),
            ));
        }
    }
    Ok(())
}

struct PreparedInstall {
    created: CampaignCreated,
    frozen: FrozenCliRecipe,
}

#[derive(Debug, Serialize)]
#[serde(deny_unknown_fields)]
struct FrozenRecipeEnvelope<'a> {
    schema: u32,
    kind: &'a str,
    payload_sha256: &'a str,
}

/// Stable command failure with a machine-readable category.
#[derive(Debug, Error)]
#[error("{message}")]
pub struct CliError {
    code: &'static str,
    message: String,
    report: Option<Box<CampaignReport>>,
    events: Box<[EngineEvent]>,
}

impl CliError {
    /// Stable machine-readable error code.
    pub const fn code(&self) -> &'static str {
        self.code
    }

    /// Campaign context retained for deterministic machine-readable failures.
    pub fn campaign_report(&self) -> Option<&CampaignReport> {
        self.report.as_deref()
    }

    /// Buffered engine events attached to a JSON-mode campaign failure.
    pub fn events(&self) -> &[EngineEvent] {
        &self.events
    }

    fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            report: None,
            events: Box::default(),
        }
    }

    /// An invalid combination of command-line arguments.
    pub fn invalid_arguments(message: impl Into<String>) -> Self {
        Self::new("invalid_arguments", message)
    }

    /// Convert a non-success campaign result into a stable CLI failure.
    pub fn from_campaign(report: CampaignReport) -> Self {
        let (code, message) = match &report.status {
            CampaignStatus::Complete => (
                "invalid_campaign_result",
                "a complete campaign cannot be represented as an error".to_owned(),
            ),
            CampaignStatus::Paused { .. } => (
                "invalid_campaign_result",
                "a paused campaign is resumable and cannot be represented as an error".to_owned(),
            ),
            CampaignStatus::DecisionRequired { decision_id, .. } => (
                "decision_required",
                format!(
                    "the installation waits for the answer to question {decision_id}; answer it, then resume"
                ),
            ),
            CampaignStatus::Failed { step_id, reason } => {
                let code = if let Some(code) = folder_step_code(reason) {
                    code
                } else if reason == crate::weidu::ui_compat::LEGACY_FAILURE {
                    "installer_launch_unsupported"
                } else if step_id == "preflight" && reason.contains("source_not_fresh") {
                    "source_not_fresh"
                } else if step_id.starts_with("acquire:")
                    || reason.contains("required artifact")
                    || reason.contains("required tool")
                {
                    "required_input_unavailable"
                } else {
                    "campaign_failed"
                };
                (code, reason.clone())
            }
            CampaignStatus::FreshCopyRequired { reason, .. } => {
                ("fresh_copy_required", reason.clone())
            }
        };
        Self {
            code,
            message,
            report: Some(Box::new(report)),
            events: Box::default(),
        }
    }

    /// Attach deterministically ordered engine events captured by a machine-mode caller.
    pub fn with_events(mut self, events: Vec<EngineEvent>) -> Self {
        self.events = events.into_boxed_slice();
        self
    }
}

/// Load and evaluate a recipe under one validation profile.
pub fn validate_recipe(
    recipe: &Path,
    profile: ValidationProfile,
) -> Result<ValidationReport, CliError> {
    let manifest = load_recipe(recipe)?;
    let mut raw_findings = validate::validate(&manifest);
    if profile == ValidationProfile::PublicAlpha {
        raw_findings.extend(
            crate::release_validate::validate_public_alpha(&manifest).map_err(|error| {
                CliError::new(
                    "validation_failed",
                    format!(
                        "recipe {} could not load public-alpha release records: {error}",
                        manifest.root.display()
                    ),
                )
            })?,
        );
    }
    let findings = raw_findings
        .into_iter()
        .map(|finding| ValidationFinding {
            severity: match finding.severity {
                Severity::Warning => "warning",
                Severity::Error => "error",
            }
            .to_owned(),
            rule: finding.rule.to_owned(),
            message: finding.message,
        })
        .collect::<Vec<_>>();
    let blocked = findings.iter().any(|finding| {
        finding.severity == "error"
            || (profile == ValidationProfile::PublicAlpha && finding.severity == "warning")
    });
    if blocked {
        let details = findings
            .iter()
            .map(|finding| {
                format!(
                    "{}[{}]: {}",
                    finding.severity, finding.rule, finding.message
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        return Err(CliError::new(
            "validation_failed",
            format!(
                "recipe {} failed validation:\n{details}",
                manifest.root.display()
            ),
        ));
    }
    Ok(ValidationReport {
        recipe: manifest.root,
        profile,
        findings,
    })
}

/// Resolve a named preset plus semantic feature/input overrides.
pub fn plan_recipe(
    recipe: &Path,
    preset_id: &str,
    platform: &str,
    overrides: &SelectionOverrides,
) -> Result<PlanReport, CliError> {
    let manifest = load_recipe(recipe)?;
    validate::check(&manifest).map_err(|error| {
        CliError::new(
            "validation_failed",
            format!(
                "recipe {} failed validation:\n{error}",
                manifest.root.display()
            ),
        )
    })?;
    let choices = selection_choices(&manifest, preset_id, platform, overrides)?;
    let evaluation = evaluate(
        &manifest,
        &Selection {
            platform: platform.to_owned(),
            choices,
        },
    )
    .map_err(|error| CliError::new("invalid_selection", error.to_string()))?;
    Ok(PlanReport {
        recipe: manifest.root,
        preset: preset_id.to_owned(),
        evaluation,
    })
}

/// Discover installed games using the recipe's immutable profile directory.
pub fn discover_games(recipe: &Path) -> Result<Vec<GameCandidate>, CliError> {
    let profiles = load_profiles(recipe)?;
    discover_installed_games(&profiles)
        .map_err(|error| CliError::new("game_discovery_failed", error.to_string()))
}

/// Inspect an explicit path, with the store [`detect_storefront`] tells from the folder.
///
/// A raw path does not establish storefront provenance, so the store is only the folder's
/// best guess; when the recipe has no profile for it, the role's tested profiles are the
/// reference and the store difference is a warning.
pub fn inspect_game(
    recipe: &Path,
    role: GameRole,
    path: &Path,
) -> Result<GameInspectionReport, CliError> {
    let storefront = detect_storefront(&SystemFileSystem, path);
    inspect_game_as(recipe, role, storefront, path)
}

/// Inspect an explicit path as a game from `storefront`, as discovery or an earlier
/// inspection named it.
pub fn inspect_game_as(
    recipe: &Path,
    role: GameRole,
    storefront: Storefront,
    path: &Path,
) -> Result<GameInspectionReport, CliError> {
    let profiles = load_profiles(recipe)?;
    let candidate = inspect_game_path(&profiles, &SystemFileSystem, role, storefront, path)
        .map_err(|error| CliError::new("game_inspection_failed", error.to_string()))?;
    Ok(GameInspectionReport { candidate })
}

/// Freeze and start one new managed campaign through the Task-13 state machine.
///
/// The immutable identities are frozen from authored artifact metadata. The production adapter
/// then acquires, stages, materializes, invokes, reconciles, and records only that frozen plan.
pub fn install_campaign<S: EventSink + Sync>(
    request: &InstallCommandRequest,
    sink: &S,
) -> Result<CampaignReport, CliError> {
    install_campaign_controlled(request, sink, &RunnerControlHandle::new())
}

/// Freeze and start a managed campaign controlled by the caller's interrupt handle.
pub fn install_campaign_controlled<S: EventSink + Sync>(
    request: &InstallCommandRequest,
    sink: &S,
    controls: &RunnerControlHandle,
) -> Result<CampaignReport, CliError> {
    install_campaign_with_answers(request, &PresetAnswers::none(), sink, controls)
}

/// [`install_campaign_controlled`] with preset answers to the questions this run may ask
/// (`--answer`, for tests and automation). Each answer it gives is recorded as a preset
/// answer; a question without one stops the installation as usual.
pub fn install_campaign_with_answers<S: EventSink + Sync>(
    request: &InstallCommandRequest,
    answers: &PresetAnswers,
    sink: &S,
    controls: &RunnerControlHandle,
) -> Result<CampaignReport, CliError> {
    let prepared = prepare_install(request)?;
    execute_frozen_campaign(prepared.created, prepared.frozen, answers, sink, controls)
}

/// Parses repeatable `--answer <question>=<answer>` values.
pub fn parse_preset_answers(values: &[String]) -> Result<PresetAnswers, CliError> {
    PresetAnswers::parse(values).map_err(|message| CliError::new("invalid_answer", message))
}

/// Resolve the complete engine-owned identity that a UI must show and bind at Review.
pub fn review_install(request: &InstallCommandRequest) -> Result<InstallReviewIdentity, CliError> {
    let prepared = prepare_install(request)?;
    Ok(install_review_identity(
        &prepared.created,
        prepared.frozen.effective_display_name(),
    ))
}

/// Start only when the current inputs still match the identity accepted at Review.
pub fn install_campaign_reviewed<S: EventSink + Sync>(
    request: &InstallCommandRequest,
    expected: &InstallReviewIdentity,
    sink: &S,
    controls: &RunnerControlHandle,
) -> Result<CampaignReport, CliError> {
    let prepared = prepare_install(request)?;
    let current =
        install_review_identity(&prepared.created, prepared.frozen.effective_display_name());
    if current != *expected {
        return Err(CliError::new(
            "review_changed",
            "the installation name, recipe, selection, sources, destination, or cache changed after Review; review the build again",
        ));
    }
    execute_frozen_campaign(
        prepared.created,
        prepared.frozen,
        &PresetAnswers::none(),
        sink,
        controls,
    )
}

fn prepare_install(request: &InstallCommandRequest) -> Result<PreparedInstall, CliError> {
    let manifest = load_recipe(&request.recipe)?;
    // Sanitized, never refused; recording the campaign numbers a name another copy has.
    let display_name = crate::registry::names::normalize_display_name_with_default(
        &request.display_name,
        manifest.collection.game.default_installation_name(),
    );
    validate::check(&manifest).map_err(|error| {
        CliError::new(
            "validation_failed",
            format!(
                "recipe {} failed validation:\n{error}",
                manifest.root.display()
            ),
        )
    })?;
    // The folder must agree with this process before anything else is checked.
    collection_application_data_directory(&manifest.collection)?;
    let unsupported = crate::release_validate::validate_production_invocations(&manifest);
    if !unsupported.is_empty() {
        return Err(CliError::new(
            "installer_launch_unsupported",
            unsupported
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("\n"),
        ));
    }
    let choices = selection_choices(
        &manifest,
        &request.preset,
        &request.platform,
        &request.overrides,
    )?;
    let evaluation = evaluate(
        &manifest,
        &Selection {
            platform: request.platform.clone(),
            choices,
        },
    )
    .map_err(|error| CliError::new("invalid_selection", error.to_string()))?;
    let profiles = load_profiles(&manifest.root)?;
    let game = manifest.collection.game;
    check_profile_roles(game, &profiles)?;
    let standalone_role = game.standalone_role();
    let bg1 = match (standalone_role, &request.bg1) {
        (None, Some(path)) => Some(inspect_source_for_campaign(
            &profiles,
            GameRole::BgeeSod,
            path,
            "BGEE+SoD",
        )?),
        (None, None) => {
            return Err(CliError::new(
                "invalid_sources",
                "this Enhanced Edition Trilogy recipe needs a Baldur's Gate: Enhanced Edition source",
            ));
        }
        (Some(role), Some(_)) => {
            return Err(CliError::new(
                "invalid_sources",
                format!(
                    "this {} recipe installs one game; do not supply a Baldur's Gate: Enhanced Edition source",
                    role.display_name()
                ),
            ));
        }
        (Some(_), None) => None,
    };
    let primary_role = standalone_role.unwrap_or(GameRole::Bg2ee);
    let primary_label = primary_role.short_label();
    let bg2 = inspect_source_for_campaign(&profiles, primary_role, &request.bg2, primary_label)?;
    let frozen_bg1 = bg1
        .as_ref()
        .map(|bg1| FrozenSource::from_candidate(bg1, "BGEE+SoD"))
        .transpose()?;
    let frozen_bg2 = FrozenSource::from_candidate(&bg2, primary_label)?;
    let managed_root = prospective_direct_path(&request.managed_root, "managed root")?;
    let cache_root = canonical_existing_directory(&request.cache, "cache root")?;
    let mut source_roots = Vec::new();
    if let Some(bg1) = &bg1 {
        source_roots.push(("BGEE+SoD", bg1.root.as_path()));
    }
    source_roots.push((primary_label, bg2.root.as_path()));
    reject_campaign_path_overlaps(&managed_root, &cache_root, &source_roots)?;
    checked_application_data_root(&manifest.collection, &managed_root)?;
    let release_version = recipe_release_version(&manifest.root)?;
    let recipe_id = if game.is_standalone() {
        recipe_release_id(&manifest.root, release_version.as_deref())?
    } else {
        None
    };
    let source_plan = bg1.as_ref().map_or_else(
        || evaluation.plan.clone(),
        |source| without_runs_the_sources_provide(&evaluation.plan, &manifest.mods, source),
    );
    let (execution_plan, mut manual_checkpoints) =
        crate::manual_checkpoint::split_plan(&source_plan, &request.overrides.manual_breakpoints)
            .map_err(|error| CliError::new("invalid_manual_breakpoint", error))?;
    for checkpoint in &mut manual_checkpoints {
        crate::manual_checkpoint::label_component(&mut checkpoint.after, &manifest.mods);
        if let Some(next) = &mut checkpoint.next {
            crate::manual_checkpoint::label_component(next, &manifest.mods);
        }
    }
    let frozen = FrozenCliRecipe {
        schema: CLI_FROZEN_RECIPE_SCHEMA,
        release_version,
        application_version: request.application_version.clone(),
        display_name: Some(display_name),
        collection: manifest.collection.clone(),
        artifacts: manifest.artifacts.clone(),
        mods: manifest.mods.clone(),
        presets: manifest.presets.clone(),
        profiles,
        plan: execution_plan,
        manual_checkpoints,
        normalized_selection: evaluation.normalized_selection.clone(),
        preset: request.preset.clone(),
        bg1: frozen_bg1,
        bg2: frozen_bg2,
        recipe_id,
    };
    let recipe_payload = serialize_frozen_recipe(&frozen)?;
    let recipe_payload_sha256 = sha256_bytes(&recipe_payload);
    let recipe_envelope = frozen_recipe_envelope(&recipe_payload_sha256)?;
    let seed = new_campaign_seed(&managed_root, &recipe_payload_sha256)?;
    let created = CampaignCreated {
        install_id: format!("install-{}", &seed[..20]),
        attempt_id: format!("attempt-{}", &seed[20..40]),
        managed_root: managed_root.clone(),
        cache_root,
        recipe_payload,
        recipe_payload_sha256,
        recipe_envelope_sha256: sha256_bytes(&recipe_envelope),
        recipe_envelope,
        selection_sha256: selection_digest(&evaluation.normalized_selection)
            .map_err(|error| CliError::new("recipe_freeze_failed", error.to_string()))?,
        normalized_selection: evaluation.normalized_selection,
        plan_sha256: plan_digest(&frozen.plan)
            .map_err(|error| CliError::new("recipe_freeze_failed", error.to_string()))?,
        source_games: SourceGameFingerprints {
            bg1: frozen.bg1.as_ref().map(|bg1| bg1.fingerprint.clone()),
            bg2: frozen.bg2.fingerprint.clone(),
            standalone_role,
        },
        artifact_identities: frozen_payload_identities(&frozen)?,
        tool_identities: frozen_tool_identities(&frozen)?,
        staged_bg1: frozen.bg1.as_ref().map(|_| managed_root.join("bg1")),
        staged_bg2: managed_root.join("game"),
    };
    Ok(PreparedInstall { created, frozen })
}

/// TP2 file of DLC Merger, whose component 1 merges Siege of Dragonspear into BG:EE.
const DLC_MERGER_TP2: &str = "dlcmerger.tp2";
const DLC_MERGER_SOD_COMPONENT: u32 = 1;

/// `plan` without the work a source game already has done: when the BG:EE copy has Siege of
/// Dragonspear merged in already, as Beamdog copies do, DLC Merger's merge is left out. DLC
/// Merger refuses such a game ("already merged"), which would stop the installation at its
/// first run. Nothing else changes.
fn without_runs_the_sources_provide(
    plan: &InstallPlan,
    mods: &BTreeMap<String, crate::manifest::ModFile>,
    bg1: &GameCandidate,
) -> InstallPlan {
    let sod_merged = bg1
        .findings
        .iter()
        .any(|finding| finding.kind == crate::games::FindingKind::SodMerged);
    if !sod_merged {
        return plan.clone();
    }
    let is_dlc_merger = |run: &PlannedRun| {
        mods.get(&run.mod_id).is_some_and(|installer| {
            Path::new(&installer.tp2)
                .file_name()
                .is_some_and(|name| name.to_string_lossy().eq_ignore_ascii_case(DLC_MERGER_TP2))
        })
    };
    InstallPlan {
        runs: plan
            .runs
            .iter()
            .filter_map(|run| {
                if !is_dlc_merger(run) || !run.components.contains(&DLC_MERGER_SOD_COMPONENT) {
                    return Some(run.clone());
                }
                let mut kept = run.clone();
                kept.components
                    .retain(|component| *component != DLC_MERGER_SOD_COMPONENT);
                kept.prompt_scripts
                    .retain(|script| script.component.component != DLC_MERGER_SOD_COMPONENT);
                // The recipe's checks describe the complete run.
                kept.postconditions.clear();
                (!kept.components.is_empty()).then_some(kept)
            })
            .collect(),
    }
}

fn install_review_identity(created: &CampaignCreated, display_name: &str) -> InstallReviewIdentity {
    InstallReviewIdentity {
        display_name: display_name.to_owned(),
        recipe_payload_sha256: created.recipe_payload_sha256.clone(),
        selection_sha256: created.selection_sha256.clone(),
        plan_sha256: created.plan_sha256.clone(),
        source_games: created.source_games.clone(),
        managed_root: created.managed_root.clone(),
        cache_root: created.cache_root.clone(),
    }
}

/// Checks the name frozen in a campaign's recipe on resume. A player's name is sanitized before
/// it is frozen (and names frozen by earlier versions followed these rules), so this only
/// catches a frozen record that no installer wrote.
fn validate_display_name(display_name: &str) -> Result<(), CliError> {
    if display_name.trim().is_empty() {
        return Err(CliError::new(
            "invalid_display_name",
            "installation name must not be blank",
        ));
    }
    if display_name.chars().any(char::is_control) {
        return Err(CliError::new(
            "invalid_display_name",
            "installation name must not contain control characters",
        ));
    }
    if display_name.chars().any(|character| {
        matches!(
            character,
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*'
        )
    }) {
        return Err(CliError::new(
            "invalid_display_name",
            "installation name must not contain Windows filename characters < > : \" / \\ | ? *",
        ));
    }
    Ok(())
}

/// Resume only the campaign identity and recipe payload frozen below `managed_root`.
pub fn resume_campaign<S: EventSink + Sync>(
    managed_root: &Path,
    sink: &S,
) -> Result<CampaignReport, CliError> {
    resume_campaign_controlled(managed_root, sink, &RunnerControlHandle::new())
}

/// Resume a frozen campaign controlled by the caller's interrupt handle.
pub fn resume_campaign_controlled<S: EventSink + Sync>(
    managed_root: &Path,
    sink: &S,
    controls: &RunnerControlHandle,
) -> Result<CampaignReport, CliError> {
    resume_campaign_with_answers(managed_root, &PresetAnswers::none(), sink, controls)
}

/// [`resume_campaign_controlled`] with preset answers for this run, as
/// [`install_campaign_with_answers`] takes them.
pub fn resume_campaign_with_answers<S: EventSink + Sync>(
    managed_root: &Path,
    answers: &PresetAnswers,
    sink: &S,
    controls: &RunnerControlHandle,
) -> Result<CampaignReport, CliError> {
    resume_campaign_internal(managed_root, None, answers, sink, controls)
}

/// Resume only when the requested install id owns the frozen campaign ledger at this path.
pub fn resume_campaign_controlled_expected<S: EventSink + Sync>(
    managed_root: &Path,
    expected_install_id: &str,
    sink: &S,
    controls: &RunnerControlHandle,
) -> Result<CampaignReport, CliError> {
    resume_campaign_internal(
        managed_root,
        Some(expected_install_id),
        &PresetAnswers::none(),
        sink,
        controls,
    )
}

fn resume_campaign_internal<S: EventSink + Sync>(
    managed_root: &Path,
    expected_install_id: Option<&str>,
    answers: &PresetAnswers,
    sink: &S,
    controls: &RunnerControlHandle,
) -> Result<CampaignReport, CliError> {
    let managed_root = canonical_existing_directory(managed_root, "managed root")?;
    let store = SessionStore::open(&managed_root).map_err(|error| {
        CliError::new(
            "resume_unavailable",
            format!(
                "could not open frozen campaign {}: {error}",
                managed_root.display()
            ),
        )
    })?;
    recreate_deleted_cache_root(&store, &managed_root, expected_install_id)?;
    let replay = store.replay().map_err(|error| {
        CliError::new(
            "resume_unavailable",
            format!(
                "could not replay frozen campaign {}: {error}",
                managed_root.display()
            ),
        )
    })?;
    let created = replay.created().clone();
    let frozen = resumable_frozen_recipe(&created, &managed_root, expected_install_id)?;
    execute_frozen_campaign(created, frozen, answers, sink, controls)
}

/// The frozen recipe of a campaign that this request may resume.
fn resumable_frozen_recipe(
    created: &CampaignCreated,
    managed_root: &Path,
    expected_install_id: Option<&str>,
) -> Result<FrozenCliRecipe, CliError> {
    if expected_install_id.is_some_and(|expected| expected != created.install_id) {
        return Err(CliError::new(
            "resume_identity_mismatch",
            format!(
                "requested install id does not own the frozen campaign at {}",
                managed_root.display()
            ),
        ));
    }
    let frozen: FrozenCliRecipe =
        serde_json::from_slice(&created.recipe_payload).map_err(|error| {
            CliError::new(
                "resume_unavailable",
                format!("frozen recipe payload is not a supported CLI snapshot: {error}"),
            )
        })?;
    validate_frozen_cli_recipe(created, &frozen)?;
    // A campaign is resumed only into its own, safely placed application data folder; this runs
    // before the deleted-cache repair or anything else writes.
    checked_application_data_root(&frozen.collection, managed_root)?;
    Ok(frozen)
}

/// Creates the campaign's download cache again at its recorded path when that folder no longer
/// exists, for example after it was deleted by hand or by the uninstaller, so that resuming
/// downloads again whatever is missing. Anything else at that path is left for the usual
/// campaign checks to report, and nothing is ever removed.
///
/// Only a campaign that this request may resume gets its cache back, and nothing is created
/// unless the recorded path still leads through direct folders to itself, so that no link that
/// replaced one of its folders is followed, its source games can be inspected, and the campaign
/// checks would accept a cache there.
fn recreate_deleted_cache_root(
    store: &SessionStore,
    managed_root: &Path,
    expected_install_id: Option<&str>,
) -> Result<(), CliError> {
    // A campaign that cannot be read is reported by the full replay that follows.
    let Ok(replay) = store.replay_for_inspection() else {
        return Ok(());
    };
    let created = replay.created();
    let cache_root = &created.cache_root;
    match fs::symlink_metadata(cache_root) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        _ => return Ok(()),
    }
    let frozen = resumable_frozen_recipe(created, managed_root, expected_install_id)?;
    let unavailable = |reason: String| {
        CliError::new(
            "resume_unavailable",
            format!(
                "the download cache {} was deleted and cannot be created there again: {reason}",
                cache_root.display()
            ),
        )
    };
    if !cache_root.is_absolute()
        || cache_root
            .components()
            .any(|component| matches!(component, Component::ParentDir | Component::CurDir))
    {
        return Err(unavailable(
            "its recorded path is not a full path".to_owned(),
        ));
    }
    let resolved = prospective_direct_path(cache_root, "download cache")
        .map_err(|error| unavailable(error.to_string()))?;
    if !crate::preflight::paths_equal(&resolved, cache_root) {
        return Err(unavailable(format!(
            "its path now leads to {}",
            resolved.display()
        )));
    }
    // The source games are checked as recorded and where they are now, as resuming checks them
    // next: a source folder that moved behind a link must not receive the cache either.
    let recorded = frozen
        .sources()
        .into_iter()
        .map(|source| source.root.clone())
        .collect::<Vec<_>>();
    let current = frozen
        .sources()
        .into_iter()
        .map(|source| inspect_frozen_source(&frozen.profiles, source).map(|found| found.root))
        .collect::<Result<Vec<_>, _>>()?;
    for roots in [&recorded, &current] {
        crate::preflight::check_cache_root_placement(&resolved, roots, managed_root)
            .map_err(|error| unavailable(error.to_string()))?;
    }
    fs::create_dir_all(cache_root).map_err(|error| {
        CliError::new(
            "resume_unavailable",
            format!(
                "could not create the download cache {} again: {error}",
                cache_root.display()
            ),
        )
    })
}

fn open_manual_campaign(
    managed_root: &Path,
    expected_install_id: &str,
) -> Result<(SessionReplay, FrozenCliRecipe), CliError> {
    // A paused campaign can be checked without its downloads; resuming recreates the cache.
    let replay = SessionStore::open(managed_root)
        .and_then(|store| store.replay_for_inspection())
        .map_err(|error| CliError::new("manual_checkpoint_unavailable", error.to_string()))?;
    if replay.created().install_id != expected_install_id || replay.fresh_copy_required().is_some()
    {
        return Err(CliError::new(
            "manual_checkpoint_unavailable",
            "The saved campaign identity is unavailable or requires attention.",
        ));
    }
    let frozen: FrozenCliRecipe = serde_json::from_slice(&replay.created().recipe_payload)
        .map_err(|error| CliError::new("manual_checkpoint_unavailable", error.to_string()))?;
    validate_frozen_cli_recipe(replay.created(), &frozen)?;
    Ok((replay, frozen))
}

fn pending_manual<'a>(
    replay: &SessionReplay,
    frozen: &'a FrozenCliRecipe,
) -> Option<&'a crate::manual_checkpoint::FrozenCheckpoint> {
    let step = replay.unresolved_step()?;
    frozen
        .manual_checkpoints
        .iter()
        .find(|checkpoint| step == format!("checkpoint:{}", checkpoint.checkpoint_id))
}

/// Read a saved manual pause; fresh changes are inspected only on an explicit check.
pub fn inspect_manual_checkpoint(
    managed_root: &Path,
    expected_install_id: &str,
    check_changes: bool,
) -> Result<Option<crate::manual_checkpoint::ManualCheckpointStatus>, CliError> {
    let lock_root = target_lock_root()?;
    let _lock = crate::lock::TargetLock::try_acquire(&lock_root, managed_root)
        .map_err(|error| CliError::new("manual_checkpoint_busy", error.to_string()))?;
    let (replay, frozen) = open_manual_campaign(managed_root, expected_install_id)?;
    let Some(checkpoint) = pending_manual(&replay, &frozen) else {
        return Ok(None);
    };
    if check_changes {
        crate::manual_checkpoint::check_manual_processes().map_err(manual_error)?;
        recheck_staged_roots(replay.created())?;
        crate::manual_checkpoint::review(
            managed_root,
            checkpoint,
            &frozen.plan,
            &frozen.mods,
            &frozen.artifacts,
        )
        .map(|reviewed| Some(reviewed.status))
        .map_err(manual_error)
    } else {
        crate::manual_checkpoint::paused_status(managed_root, checkpoint)
            .map(Some)
            .map_err(manual_error)
    }
}

/// Bind explicit confirmation to the exact reviewed history under the campaign mutation lock.
pub fn accept_manual_checkpoint(
    managed_root: &Path,
    expected_install_id: &str,
    review_token: &str,
    accept_additions: bool,
) -> Result<(), CliError> {
    let lock_root = target_lock_root()?;
    let _lock = crate::lock::TargetLock::try_acquire(&lock_root, managed_root)
        .map_err(|error| CliError::new("manual_checkpoint_busy", error.to_string()))?;
    let (replay, frozen) = open_manual_campaign(managed_root, expected_install_id)?;
    let checkpoint = pending_manual(&replay, &frozen)
        .ok_or_else(|| manual_error("This campaign is not paused for manual mods."))?;
    crate::manual_checkpoint::check_manual_processes().map_err(manual_error)?;
    recheck_staged_roots(replay.created())?;
    let reviewed = crate::manual_checkpoint::review(
        managed_root,
        checkpoint,
        &frozen.plan,
        &frozen.mods,
        &frozen.artifacts,
    )
    .map_err(manual_error)?;
    if reviewed.status.review_token != review_token || review_token.is_empty() {
        return Err(manual_error("Manual installation evidence changed since review. Check changes again before accepting."));
    }
    if !accept_additions && !reviewed.status.additions.is_empty() {
        return Err(manual_error("Manual additions were found. Review and explicitly accept them, or restore the checkpoint backup."));
    }
    crate::manual_checkpoint::accept(managed_root, checkpoint, &reviewed).map_err(manual_error)
}

fn manual_error(error: impl std::fmt::Display) -> CliError {
    CliError::new("manual_checkpoint_needs_attention", error.to_string())
}

/// The campaign at `managed_root`, which must belong to `expected_install_id` and may still be
/// resumed, for a question about a download.
fn open_decision_campaign(
    managed_root: &Path,
    expected_install_id: &str,
) -> Result<(SessionReplay, FrozenCliRecipe), CliError> {
    // A question can be answered without the downloads; resuming recreates the cache.
    let replay = SessionStore::open(managed_root)
        .and_then(|store| store.replay_for_inspection())
        .map_err(|error| CliError::new("decision_unavailable", error.to_string()))?;
    if replay.created().install_id != expected_install_id || replay.fresh_copy_required().is_some()
    {
        return Err(CliError::new(
            "decision_unavailable",
            "The saved campaign identity is unavailable or requires attention.",
        ));
    }
    let frozen: FrozenCliRecipe = serde_json::from_slice(&replay.created().recipe_payload)
        .map_err(|error| CliError::new("decision_unavailable", error.to_string()))?;
    validate_frozen_cli_recipe(replay.created(), &frozen)?;
    Ok((replay, frozen))
}

/// The evidence folder of the campaign at `managed_root`, which must be its canonical path.
fn evidence_root_of(managed_root: &Path) -> PathBuf {
    managed_root.join(STATE_DIRECTORY).join(EVIDENCE_DIRECTORY)
}

/// The folder `.chriz/evidence/<category>` of the campaign at `managed_root`, which must be its
/// canonical path. Every folder on the way is a direct folder, never a link, junction or other
/// reparse point that could lead outside the installation. With `create`, missing folders are
/// created; otherwise `None` when one is missing.
fn contained_evidence_directory(
    managed_root: &Path,
    category: &Path,
    create: bool,
) -> Result<Option<PathBuf>, String> {
    let mut names = vec![
        std::ffi::OsString::from(STATE_DIRECTORY),
        std::ffi::OsString::from(EVIDENCE_DIRECTORY),
    ];
    for component in category.components() {
        match component {
            Component::Normal(name) => names.push(name.to_owned()),
            _ => {
                return Err(format!(
                    "{} is not a plain evidence category",
                    category.display()
                ))
            }
        }
    }
    let mut path = managed_root.to_path_buf();
    for name in names {
        path.push(name);
        match fs::symlink_metadata(&path) {
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                if !create {
                    return Ok(None);
                }
                match fs::create_dir(&path) {
                    Ok(()) => {}
                    Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                    Err(error) => return Err(format!("{}: {error}", path.display())),
                }
            }
            Err(error) => return Err(format!("{}: {error}", path.display())),
        }
        let metadata =
            fs::symlink_metadata(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        if crate::reparse::metadata_is_link(&path, &metadata) || !metadata.is_dir() {
            return Err(format!(
                "{} is not a direct folder of this installation",
                path.display()
            ));
        }
    }
    Ok(Some(path))
}

/// Where `decide` stores the answer to `decision_id`; `None` when no answer folder exists yet
/// and `create` is false.
fn decision_answer_path(
    managed_root: &Path,
    decision_id: &str,
    create: bool,
) -> Result<Option<PathBuf>, String> {
    if !crate::decision::is_decision_id(decision_id) {
        return Err(format!("{decision_id:?} is not a question id"));
    }
    Ok(
        contained_evidence_directory(managed_root, Path::new(DECISIONS_EVIDENCE), create)?
            .map(|directory| directory.join(format!("{decision_id}.json"))),
    )
}

/// The JSON evidence at `path`, read through a handle that really lies inside `root`, the
/// installation's evidence folder; `None` when there is none.
fn read_contained_json<T: for<'de> Deserialize<'de>>(
    path: &Path,
    root: &Path,
) -> Result<Option<T>, StepFailure> {
    let Some(bytes) = crate::contained::read_inside(path, root).map_err(step_error)? else {
        return Ok(None);
    };
    serde_json::from_slice(&bytes)
        .map(Some)
        .map_err(|error| StepFailure::new(format!("{}: {error}", path.display())))
}

/// Publishes `value` as JSON evidence at `path`, complete or not at all and only inside `root`,
/// the installation's evidence folder ([`crate::contained::publish_inside`]). The same record
/// again is accepted; a different one is refused.
fn publish_contained_json<T: Serialize>(
    path: &Path,
    value: &T,
    root: &Path,
) -> Result<(), StepFailure> {
    let mut bytes = serde_json::to_vec_pretty(value).map_err(step_error)?;
    bytes.push(b'\n');
    let published = crate::contained::publish_inside(path, &bytes, root, |temporary| {
        #[cfg(any(debug_assertions, feature = "test-hooks"))]
        let temporary = interrupt_record_for_test(temporary, path, &bytes)
            .map_err(|failure| std::io::Error::other(failure.to_string()))?;
        Ok(temporary)
    })
    .map_err(step_error)?;
    match published {
        crate::contained::Published::Written | crate::contained::Published::AlreadyThere => Ok(()),
        crate::contained::Published::Differs => Err(StepFailure::new(format!(
            "create-once evidence differs at {}",
            path.display()
        ))),
    }
}

/// The answer file of `decision`, when `decide` wrote one for exactly this question with an
/// answer the question offers.
fn read_decision_answer(
    managed_root: &Path,
    decision: &PendingDecision,
) -> Result<Option<AnswerRecord>, String> {
    let Some(path) = decision_answer_path(managed_root, &decision.decision_id, false)? else {
        return Ok(None);
    };
    let Some(record) = read_contained_json::<AnswerRecord>(&path, &evidence_root_of(managed_root))
        .map_err(|failure| failure.to_string())?
    else {
        return Ok(None);
    };
    if record.decision_id != decision.decision_id || record.token != decision.question.token() {
        return Err(format!(
            "the answer stored for question {} was given to another question",
            decision.decision_id
        ));
    }
    if !decision.question.offers(record.answer) {
        return Err(format!(
            "the answer stored for question {} is {}, which the question does not offer",
            decision.decision_id,
            record.answer.flag_value()
        ));
    }
    Ok(Some(record))
}
/// The question that the installation at `managed_root` waits for, with its English texts and
/// the token that `decide` needs; `None` when it waits for nothing.
pub fn inspect_decision(
    managed_root: &Path,
    expected_install_id: &str,
) -> Result<Option<DecisionStatus>, CliError> {
    let lock_root = target_lock_root()?;
    let _lock = crate::lock::TargetLock::try_acquire(&lock_root, managed_root)
        .map_err(|error| CliError::new("decision_busy", error.to_string()))?;
    let managed_root = canonical_existing_directory(managed_root, "managed root")?;
    let (replay, frozen) = open_decision_campaign(&managed_root, expected_install_id)?;
    let Some(pending) = replay.pending_decision() else {
        return Ok(None);
    };
    let answer = match pending.answer {
        Some(recorded) => Some(recorded.answer),
        None => read_decision_answer(&managed_root, &pending)
            .map_err(|message| CliError::new("decision_needs_attention", message))?
            .map(|record| record.answer),
    };
    Ok(Some(DecisionStatus {
        install_id: replay.created().install_id.clone(),
        step_id: pending.step_id.clone(),
        decision_id: pending.decision_id.clone(),
        token: pending.question.token(),
        texts: render_question(&frozen, &pending.question, &left_out_runs(&replay)),
        question: pending.question,
        answer,
    }))
}

/// Answers the question `decision_id` of the installation at `managed_root` with `answer`,
/// under the target lock and without touching the ledger: the answer is stored once, complete
/// or not at all, and `resume` applies it. `token` must be that of the question as it stands,
/// so that a stale window cannot answer a question that has changed. The same answer again is
/// accepted; a different one is refused.
pub fn answer_decision(
    managed_root: &Path,
    expected_install_id: &str,
    decision_id: &str,
    token: &str,
    answer: Answer,
) -> Result<(), CliError> {
    let lock_root = target_lock_root()?;
    let _lock = crate::lock::TargetLock::try_acquire(&lock_root, managed_root)
        .map_err(|error| CliError::new("decision_busy", error.to_string()))?;
    let managed_root = canonical_existing_directory(managed_root, "managed root")?;
    let (replay, _) = open_decision_campaign(&managed_root, expected_install_id)?;
    let pending = replay
        .pending_decision()
        .filter(|pending| pending.decision_id == decision_id)
        .ok_or_else(|| {
            CliError::new(
                "decision_stale",
                "This question no longer waits for an answer. Check the installation again.",
            )
        })?;
    if token.is_empty() || pending.question.token() != token {
        return Err(CliError::new(
            "decision_stale",
            "The question changed since it was shown. Check it again before answering.",
        ));
    }
    if !pending.question.offers(answer) {
        return Err(CliError::new(
            "decision_answer_invalid",
            format!(
                "{} is not an answer this question offers.",
                answer.flag_value()
            ),
        ));
    }
    let given = match pending.answer {
        Some(recorded) => Some(recorded.answer),
        None => read_decision_answer(&managed_root, &pending)
            .map_err(|message| CliError::new("decision_needs_attention", message))?
            .map(|record| record.answer),
    };
    match given {
        Some(given) if given == answer => return Ok(()),
        Some(given) => {
            return Err(CliError::new(
                "decision_already_answered",
                format!(
                    "This question was already answered with {}.",
                    given.flag_value()
                ),
            ))
        }
        None => {}
    }
    let record = AnswerRecord {
        decision_id: pending.decision_id.clone(),
        token: token.to_owned(),
        answer,
        answered_at: unix_millis()
            .map_err(|failure| CliError::new("decision_failed", failure.to_string()))?,
    };
    let path = decision_answer_path(&managed_root, &pending.decision_id, true)
        .map_err(|message| CliError::new("decision_unavailable", message))?
        .ok_or_else(|| {
            CliError::new(
                "decision_unavailable",
                "the installation has no state folder",
            )
        })?;
    publish_contained_json(&path, &record, &evidence_root_of(&managed_root))
        .map_err(|failure| CliError::new("decision_failed", failure.to_string()))
}

/// The player-facing name of the artifact `id` in the frozen recipe.
fn frozen_artifact_name(frozen: &FrozenCliRecipe, id: &str) -> String {
    frozen
        .artifacts
        .get(id)
        .map_or_else(|| id.to_owned(), |artifact| artifact.name.clone())
}

/// Every run that the leave-outs recorded in `replay` removed.
fn left_out_runs(replay: &SessionReplay) -> BTreeSet<String> {
    replay
        .records
        .iter()
        .filter_map(|record| match &record.event {
            SessionEvent::ArtifactLeftOut { removed_runs, .. } => Some(removed_runs.clone()),
            _ => None,
        })
        .flatten()
        .collect()
}
/// The title the player knows component `component` of planned run `run_id` by: the title of the
/// feature that installs it, or else its number. An option of a choice is named with its choice,
/// because its title alone, such as "Maximum", says little.
fn component_title(frozen: &FrozenCliRecipe, run_id: &str, component: u32) -> String {
    let recipe_run = crate::recipe_view::recipe_run_in(&frozen.collection, run_id)
        .map_or(run_id, |run| run.run_id.as_str());
    let feature = frozen.collection.features.iter().find(|feature| {
        feature
            .components
            .iter()
            .any(|part| part.run_id == recipe_run && part.component == component)
    });
    match feature {
        Some(feature) => match (&feature.choice_group, &feature.group_label) {
            (Some(_), Some(group)) => format!("{group}: {}", feature.title),
            _ => feature.title.clone(),
        },
        None => format!("Component {component}"),
    }
}

/// The name the player knows the mod `mod_id` by: the source name its features show, or else
/// the name of its installer.
fn mod_display_name(frozen: &FrozenCliRecipe, mod_id: &str) -> String {
    frozen
        .collection
        .features
        .iter()
        .find(|feature| {
            feature.components.iter().any(|part| {
                frozen
                    .collection
                    .runs
                    .iter()
                    .any(|run| run.run_id == part.run_id && run.mod_id == mod_id)
            })
        })
        .and_then(|feature| feature.source_label.clone())
        .or_else(|| {
            frozen
                .mods
                .get(mod_id)
                .map(|installer| installer.name.clone())
        })
        .unwrap_or_else(|| mod_id.to_owned())
}

/// The name of the mod that planned run `run_id` installs from `artifact_id`.
fn run_mod_name(frozen: &FrozenCliRecipe, run_id: &str, artifact_id: &str) -> String {
    frozen
        .plan
        .runs
        .iter()
        .find(|run| run.run_id == run_id)
        .map_or_else(
            || frozen_artifact_name(frozen, artifact_id),
            |run| mod_display_name(frozen, &run.mod_id),
        )
}

/// What the player knows the failed `component` of planned run `run_id` by: as
/// [`component_title`], or by its own name when its feature installs more than this component,
/// because the rest of that feature may stay.
fn failed_component_title(frozen: &FrozenCliRecipe, run_id: &str, component: u32) -> String {
    crate::recipe_view::recipe_run_in(&frozen.collection, run_id)
        .filter(|run| {
            frozen.collection.features.iter().any(|feature| {
                feature.components.len() > 1
                    && feature
                        .components
                        .iter()
                        .any(|part| part.run_id == run.run_id && part.component == component)
            })
        })
        .and_then(|run| frozen.mods.get(&run.mod_id))
        .and_then(|installer| installer.components.iter().find(|own| own.id == component))
        .map_or_else(
            || component_title(frozen, run_id, component),
            |own| own.name.clone(),
        )
}

/// The titles of what failed in `part`, each once.
fn failed_titles(frozen: &FrozenCliRecipe, part: &FailedPart) -> Vec<String> {
    let mut titles = Vec::<String>::new();
    for component in part.left_out() {
        let title = failed_component_title(frozen, &part.run_id, component);
        if !titles.contains(&title) {
            titles.push(title);
        }
    }
    titles
}

/// "<component> (<mod>)", what failed in `part` in the player's words.
fn failed_part_name(frozen: &FrozenCliRecipe, artifact_id: &str, part: &FailedPart) -> String {
    let titles = failed_titles(frozen, part);
    let named = match titles.as_slice() {
        [] => "A component".to_owned(),
        [first, second] => format!("{first} and {second}"),
        titles => short_list(titles),
    };
    format!(
        "{named} ({})",
        run_mod_name(frozen, &part.run_id, artifact_id)
    )
}

/// The other parts of the failed mod that leave with the failed component of `part`, by title:
/// those it did not reach and those of its other runs.
fn parts_leaving_with(
    frozen: &FrozenCliRecipe,
    artifact_id: &str,
    part: &FailedPart,
    removed: &[String],
    kept_components: impl Fn(&str) -> Option<Vec<u32>>,
) -> Vec<String> {
    let failed_titles = failed_titles(frozen, part);
    let failed = part.left_out();
    let mut titles = Vec::<String>::new();
    let mut add = |run_id: &str, component: u32| {
        let title = component_title(frozen, run_id, component);
        if !failed_titles.contains(&title) && !titles.contains(&title) {
            titles.push(title);
        }
    };
    for component in part
        .components
        .iter()
        .filter(|component| !failed.contains(component) && !part.continues_with.contains(component))
    {
        add(&part.run_id, *component);
    }
    for run in frozen
        .plan
        .runs
        .iter()
        .filter(|run| run.artifact_id == artifact_id && run.run_id != part.run_id)
    {
        let kept = kept_components(&run.run_id);
        for component in &run.components {
            let leaves = removed.contains(&run.run_id)
                || kept.as_ref().is_some_and(|kept| !kept.contains(component));
            if leaves {
                add(&run.run_id, *component);
            }
        }
    }
    titles
}

/// `names`, joined, with a long list cut short: the question stays readable, and its details
/// keep the whole list.
fn short_list(names: &[String]) -> String {
    const SHOWN: usize = 6;
    if names.len() <= SHOWN + 1 {
        names.join(", ")
    } else {
        format!(
            "{} and {} more",
            names[..SHOWN].join(", "),
            names.len() - SHOWN
        )
    }
}

/// One sentence that names `question`, for the installation log and "You chose to stop: …".
fn question_summary(frozen: &FrozenCliRecipe, question: &Question) -> String {
    if question.kind == QuestionKind::ModdedSource {
        let (game, source) = source_of_question(frozen, question);
        return format!(
            "your {game} game at {} looks modded already.",
            source.root.display()
        );
    }
    if let Some(part) = &question.failed {
        return format!(
            "{} could not be installed.",
            failed_part_name(frozen, &question.artifact_id, part)
        );
    }
    let name = frozen_artifact_name(frozen, &question.artifact_id);
    match (question.kind, &question.reason, &question.served) {
        (QuestionKind::UnusableDownload, Some(reason), _) => {
            format!("{name} can't be installed ({}).", reason.short())
        }
        (QuestionKind::UnreviewedTool, _, Some(served)) => format!(
            "a newer version of {name} came from {}, which the collection did not review.",
            served.unreviewed_hosts.join(", ")
        ),
        _ => format!("a newer version of {name} was found at its link."),
    }
}

/// The mods that leaving out `artifact_id` affects, split into those left out entirely and
/// those still installed without some of their parts: a mod with a run in `remaining`, the
/// runs still planned without it, keeps being installed even when it loses other runs.
fn affected_mods(
    frozen: &FrozenCliRecipe,
    artifact_id: &str,
    removed: &[String],
    changed: &[String],
    remaining: &BTreeSet<String>,
) -> (Vec<String>, Vec<String>) {
    let name = |mod_id: &str| mod_display_name(frozen, mod_id);
    let (mut left_out, mut reduced) = (Vec::<String>::new(), Vec::<String>::new());
    for run in frozen
        .plan
        .runs
        .iter()
        .filter(|run| removed.contains(&run.run_id) && run.artifact_id != artifact_id)
    {
        let keeps_runs = frozen
            .plan
            .runs
            .iter()
            .any(|other| other.mod_id == run.mod_id && remaining.contains(&other.run_id));
        let list = if keeps_runs {
            &mut reduced
        } else {
            &mut left_out
        };
        let name = name(&run.mod_id);
        if !list.contains(&name) {
            list.push(name);
        }
    }
    // A mod that lost parts but no longer has any run in `remaining` was left out later on
    // its own account, or with another mod: it is not installed, so it is not named here.
    for run in frozen
        .plan
        .runs
        .iter()
        .filter(|run| changed.contains(&run.run_id))
    {
        let still_installed = frozen
            .plan
            .runs
            .iter()
            .any(|other| other.mod_id == run.mod_id && remaining.contains(&other.run_id));
        let name = name(&run.mod_id);
        if still_installed && !reduced.contains(&name) && !left_out.contains(&name) {
            reduced.push(name);
        }
    }
    (left_out, reduced)
}

/// The other mods that a leaving out of `artifact_id` shortened and that left the plan later:
/// a later failure names only what failed then, so this answer names them.
fn mods_gone_later(
    frozen: &FrozenCliRecipe,
    artifact_id: &str,
    changed: &[String],
    remaining: &BTreeSet<String>,
) -> Vec<String> {
    let mut names = Vec::<String>::new();
    for run in frozen
        .plan
        .runs
        .iter()
        .filter(|run| changed.contains(&run.run_id) && run.artifact_id != artifact_id)
    {
        let still_installed = frozen
            .plan
            .runs
            .iter()
            .any(|other| other.mod_id == run.mod_id && remaining.contains(&other.run_id));
        let name = mod_display_name(frozen, &run.mod_id);
        if !still_installed && !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

/// The game a [`QuestionKind::ModdedSource`] question is about, and its frozen source.
fn source_of_question<'a>(
    frozen: &'a FrozenCliRecipe,
    question: &Question,
) -> (&'static str, &'a FrozenSource) {
    if let Some(bg1) = &frozen.bg1 {
        if question.artifact_id == crate::decision::source_subject(GameRole::BgeeSod) {
            return ("Baldur's Gate", bg1);
        }
    }
    let label = match frozen.bg2.role {
        GameRole::Iwdee => "Icewind Dale",
        _ => "Baldur's Gate II",
    };
    (label, &frozen.bg2)
}

/// `question` in the player's words, as the app and the command line show it. `earlier` are
/// the runs that earlier leave-outs of this installation removed.
fn render_question(
    frozen: &FrozenCliRecipe,
    question: &Question,
    earlier: &BTreeSet<String>,
) -> QuestionTexts {
    let name = frozen_artifact_name(frozen, &question.artifact_id);
    let (dependents, reduced) = question.leave_out.as_ref().map_or_else(
        || (Vec::new(), Vec::new()),
        |closure| {
            let remaining = frozen
                .plan
                .runs
                .iter()
                .map(|run| run.run_id.clone())
                .filter(|run_id| {
                    !earlier.contains(run_id) && !closure.removed_runs.contains(run_id)
                })
                .collect::<BTreeSet<_>>();
            let changed = closure
                .changed_runs
                .iter()
                .map(|run| run.run_id.clone())
                .collect::<Vec<_>>();
            affected_mods(
                frozen,
                &question.artifact_id,
                &closure.removed_runs,
                &changed,
                &remaining,
            )
        },
    );
    let stop = AnswerText {
        answer: Answer::No,
        label: "Stop the installation".to_owned(),
    };
    let after_no = "You chose to stop. Resume this installation to check the download again.";
    match question.kind {
        QuestionKind::FailedComponent => {
            render_failed_component(frozen, question, &dependents, &reduced, stop)
        }
        QuestionKind::ModdedSource => {
            let (game, source) = source_of_question(frozen, question);
            QuestionTexts {
                message: "Your game looks modded already. Installing on top of it may fail later. Continue anyway? If you're not sure, choose No."
                    .to_owned(),
                details: vec![
                    format!("{game}: {}", source.root.display()),
                    format!(
                        "Version: {}",
                        source.build.as_deref().unwrap_or("unknown")
                    ),
                    "For the best result, restore a clean game first, for example with your store's verify or repair option.".to_owned(),
                ],
                answers: vec![
                    AnswerText {
                        answer: Answer::Yes,
                        label: "Yes, continue anyway".to_owned(),
                    },
                    AnswerText {
                        answer: Answer::No,
                        label: "No, stop the installation".to_owned(),
                    },
                ],
                focus: Answer::No,
                after_no: "You chose to stop. Restore a clean game, or resume this installation to be asked again.".to_owned(),
            }
        }
        QuestionKind::UnusableDownload => {
            let short = question
                .reason
                .as_ref()
                .map_or("its download can't be used", UnusableReason::short);
            let mut message = if dependents.is_empty() {
                format!("{name} can't be installed ({short}). It will be left out.")
            } else {
                format!(
                    "{name} can't be installed ({short}). It and the mods that depend on it ({}) will be left out.",
                    dependents.join(", ")
                )
            };
            if !reduced.is_empty() {
                message.push_str(&format!(
                    " Installed without the parts that need it: {}.",
                    reduced.join(", ")
                ));
            }
            message.push_str(" Continue the installation?");
            let mut details = Vec::new();
            if let Some(reason) = &question.reason {
                details.push(reason.detail.clone());
            }
            QuestionTexts {
                message,
                details,
                answers: vec![
                    AnswerText {
                        answer: Answer::Yes,
                        label: if dependents.is_empty() && reduced.is_empty() {
                            "Continue without it".to_owned()
                        } else {
                            "Continue without them".to_owned()
                        },
                    },
                    stop,
                ],
                focus: Answer::Yes,
                after_no: after_no.to_owned(),
            }
        }
        QuestionKind::ChangedDownload | QuestionKind::UnreviewedTool => {
            let mut message = format!(
                "A newer version of {name} was found. The reviewed version is no longer available at this link. Install it anyway?"
            );
            let served = question.served.as_ref();
            if question.kind == QuestionKind::UnreviewedTool {
                message.push_str(&format!(
                    " It came from {}, which the collection did not review. If you're not sure, stop the installation.",
                    served.map_or_else(String::new, |served| served.unreviewed_hosts.join(", "))
                ));
            }
            if question.offers(Answer::LeaveOut) {
                if !dependents.is_empty() {
                    message.push_str(&format!(
                        " If you leave it out, the mods that depend on it are left out too: {}.",
                        dependents.join(", ")
                    ));
                }
                if !reduced.is_empty() {
                    message.push_str(&format!(
                        " Without it, these are installed without the parts that need it: {}.",
                        reduced.join(", ")
                    ));
                }
            }
            let mut details = Vec::new();
            if let Some(served) = served {
                if let Some(filename) = &served.filename {
                    details.push(format!("File: {filename}"));
                }
                details.push(format!("Size: {} bytes", served.length));
                details.push(format!("SHA-256: {}", served.sha256));
                details.push(format!("From: {}", served.hosts.join(", ")));
            }
            details.push(format!(
                "Reviewed version: {} ({} bytes, SHA-256 {})",
                question.reviewed.version, question.reviewed.length, question.reviewed.sha256
            ));
            let mut answers = vec![AnswerText {
                answer: Answer::Yes,
                label: "Install it".to_owned(),
            }];
            if question.offers(Answer::LeaveOut) {
                answers.push(AnswerText {
                    answer: Answer::LeaveOut,
                    label: "Leave it out and continue".to_owned(),
                });
            }
            answers.push(stop);
            QuestionTexts {
                message,
                details,
                answers,
                focus: if question.kind == QuestionKind::UnreviewedTool {
                    Answer::No
                } else {
                    Answer::Yes
                },
                after_no: after_no.to_owned(),
            }
        }
    }
}

/// A [`QuestionKind::FailedComponent`] question in the player's words: `dependents` are the
/// other mods that leave with the component, `reduced` those that lose parts.
fn render_failed_component(
    frozen: &FrozenCliRecipe,
    question: &Question,
    dependents: &[String],
    reduced: &[String],
    stop: AnswerText,
) -> QuestionTexts {
    let retry = AnswerText {
        answer: Answer::Retry,
        label: "Try again".to_owned(),
    };
    let Some(part) = &question.failed else {
        return QuestionTexts {
            message: "A part of this collection could not be installed.".to_owned(),
            details: Vec::new(),
            answers: vec![retry, stop],
            focus: Answer::Retry,
            after_no: String::new(),
        };
    };
    let after_no = if part.can_retry() {
        "You chose to stop. Resume this installation to try this part again."
    } else {
        "You chose to stop. Resume this installation to answer again."
    }
    .to_owned();
    let name = failed_part_name(frozen, &question.artifact_id, part);
    let own_mod = run_mod_name(frozen, &part.run_id, &question.artifact_id);
    let numbers = part
        .left_out()
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    let mut details = vec![format!("Run {}, component {numbers}", part.run_id)];
    if let Some(error) = &part.error {
        details.push(format!("The installer said: {error}"));
    }
    let Some(closure) = &question.leave_out else {
        if let Some(required) = &part.required {
            details.push(required.clone());
        }
        return QuestionTexts {
            message: format!(
                "{name} could not be installed, and the installation can't go on without it. Try again?"
            ),
            details,
            answers: vec![retry, stop],
            focus: Answer::Retry,
            after_no,
        };
    };
    let own_parts = parts_leaving_with(
        frozen,
        &question.artifact_id,
        part,
        &closure.removed_runs,
        |run_id| {
            closure
                .changed_runs
                .iter()
                .find(|run| run.run_id == run_id)
                .map(|run| run.components.clone())
        },
    );
    let reduced = reduced
        .iter()
        .filter(|name| **name != own_mod)
        .cloned()
        .collect::<Vec<_>>();
    let it = if part.left_out().len() > 1 {
        "them"
    } else {
        "it"
    };
    let mut message = format!("{name} could not be installed. Leave {it} out and continue?");
    if !part.can_retry() {
        details.push(format!(
            "The installer went on after the error, so trying again would install {it} out of order."
        ));
    }
    if !own_parts.is_empty() {
        message.push_str(&format!(
            " The parts of {own_mod} that need {it} are left out too: {}.",
            short_list(&own_parts)
        ));
        details.push(format!(
            "Also left out of {own_mod}: {}",
            own_parts.join(", ")
        ));
    }
    if !dependents.is_empty() {
        message.push_str(&format!(
            " The mods that depend on {it} are left out too: {}.",
            short_list(dependents)
        ));
    }
    if !reduced.is_empty() {
        message.push_str(&format!(
            " Installed without the parts that need {it}: {}.",
            short_list(&reduced)
        ));
    }
    let mut answers = vec![AnswerText {
        answer: Answer::LeaveOut,
        label: format!("Leave {it} out and continue"),
    }];
    if part.can_retry() {
        answers.push(retry);
    }
    answers.push(stop);
    QuestionTexts {
        message,
        details,
        answers,
        focus: Answer::LeaveOut,
        after_no,
    }
}

/// Rechecks every staged root of the campaign (BG1 only for EET) before manual-mod review.
fn recheck_staged_roots(created: &CampaignCreated) -> Result<(), CliError> {
    for root in created
        .staged_bg1
        .iter()
        .chain(std::iter::once(&created.staged_bg2))
    {
        recheck_target_before_mutation(root, "en_US").map_err(manual_error)?;
    }
    Ok(())
}

fn verify_manual_prefix(
    root: &Path,
    frozen_prefix: &InstallPlan,
    installed_prefix: &InstallPlan,
    frozen: &FrozenCliRecipe,
) -> Result<(), String> {
    let (bg1, bg2) = crate::manual_checkpoint::read_logs(root)?;
    for (target, log) in [(GameRoot::Bg1, bg1), (GameRoot::Bg2, bg2)] {
        let entries = parse_active_entries(&log).map_err(|e| e.to_string())?;
        let expected = crate::manual_checkpoint::expected_components(
            root,
            frozen_prefix,
            installed_prefix,
            &frozen.mods,
            &frozen.manual_checkpoints,
            target,
        )?;
        if entries.len() != expected.len()
            || !entries.iter().zip(&expected).all(|(a, b)| {
                a.tp2_key == b.tp2 && a.language == b.language && a.component == b.component
            })
        {
            return Err("Game history changed outside a declared manual checkpoint. Preserve WeiDU.log and the installation folder.".into());
        }
    }
    Ok(())
}

fn execute_frozen_campaign<S: EventSink + Sync>(
    created: CampaignCreated,
    frozen: FrozenCliRecipe,
    answers: &PresetAnswers,
    sink: &S,
    controls: &RunnerControlHandle,
) -> Result<CampaignReport, CliError> {
    let app_data = checked_application_data_root(&frozen.collection, &created.managed_root)?;
    let registry_root = target_lock_root()?;
    let current_bg1 = frozen
        .bg1
        .as_ref()
        .map(|bg1| inspect_frozen_source(&frozen.profiles, bg1))
        .transpose()?;
    let current_bg2 = inspect_frozen_source(&frozen.profiles, &frozen.bg2)?;
    let request = CampaignRequest {
        registry_root,
        created: created.clone(),
        plan: frozen.plan.clone(),
    };
    let mut dependencies = GuardedCliDependencies::new(
        &created,
        &frozen,
        current_bg1,
        current_bg2,
        app_data,
        sink,
        controls.clone(),
    )
    .with_preset_answers(answers.clone());
    let outcome =
        run_campaign_controlled(&request, &mut dependencies, sink, controls).map_err(|error| {
            dependencies
                .placement_error
                .take()
                .unwrap_or_else(|| map_orchestrator_error(error, &created))
        })?;
    let status = match outcome {
        CampaignOutcome::Complete => CampaignStatus::Complete,
        CampaignOutcome::Paused { after_step_id } => CampaignStatus::Paused { after_step_id },
        CampaignOutcome::Failed { step_id, reason } => CampaignStatus::Failed { step_id, reason },
        CampaignOutcome::FreshCopyRequired { step_id, reason } => {
            CampaignStatus::FreshCopyRequired { step_id, reason }
        }
        CampaignOutcome::DecisionRequired {
            step_id,
            decision_id,
        } => {
            let question = SessionStore::open(&created.managed_root)
                .and_then(|store| store.replay_for_inspection())
                .map_err(|error| map_orchestrator_error(error.into(), &created))?
                .pending_decision()
                .filter(|pending| pending.decision_id == decision_id)
                .ok_or_else(|| {
                    CliError::new(
                        "campaign_error",
                        format!("the ledger does not hold question {decision_id}"),
                    )
                })?
                .question;
            CampaignStatus::DecisionRequired {
                step_id,
                decision_id,
                question: Box::new(question),
            }
        }
    };
    Ok(CampaignReport {
        install_id: created.install_id,
        managed_root: created.managed_root,
        plan_sha256: created.plan_sha256,
        status,
    })
}

/// Read the newest immutable attempt receipt without trusting mutable summary state.
pub fn report_managed_install(managed_root: &Path) -> Result<ManagedReport, CliError> {
    let managed_root = canonical_direct_directory(managed_root, "managed root")?;
    let store = SessionStore::open(&managed_root).map_err(|error| {
        CliError::new(
            "report_unavailable",
            format!(
                "could not open frozen campaign {}: {error}",
                managed_root.display()
            ),
        )
    })?;
    let replay = store.replay().map_err(|error| {
        CliError::new(
            "report_unavailable",
            format!(
                "could not replay frozen campaign {}: {error}",
                managed_root.display()
            ),
        )
    })?;
    let created = replay.created();
    let frozen: FrozenCliRecipe =
        serde_json::from_slice(&created.recipe_payload).map_err(|error| {
            CliError::new(
                "report_unavailable",
                format!("frozen recipe payload is not a supported CLI snapshot: {error}"),
            )
        })?;
    validate_frozen_cli_recipe(created, &frozen).map_err(|error| {
        CliError::new(
            "report_unavailable",
            format!("frozen campaign identity is invalid: {error}"),
        )
    })?;
    let attempts = managed_root.join(STATE_DIRECTORY).join(ATTEMPTS_DIRECTORY);
    validate_direct_directory(&attempts, "attempt receipt directory")?;
    let mut receipts = Vec::new();
    for entry in fs::read_dir(&attempts).map_err(|source| {
        CliError::new(
            "report_unavailable",
            format!("{}: {source}", attempts.display()),
        )
    })? {
        let entry = entry.map_err(|source| {
            CliError::new(
                "report_unavailable",
                format!("{}: {source}", attempts.display()),
            )
        })?;
        let metadata = fs::symlink_metadata(entry.path()).map_err(|source| {
            CliError::new(
                "report_unavailable",
                format!("{}: {source}", entry.path().display()),
            )
        })?;
        if crate::reparse::metadata_is_link(&entry.path(), &metadata) || !metadata.is_dir() {
            return Err(CliError::new(
                "report_unavailable",
                format!(
                    "attempt entry is not a direct directory: {}",
                    entry.path().display()
                ),
            ));
        }
        let directory_name = entry.file_name().into_string().map_err(|_| {
            CliError::new(
                "report_unavailable",
                format!(
                    "attempt directory name is not valid Unicode: {}",
                    entry.path().display()
                ),
            )
        })?;
        let path = entry.path().join(ATTEMPT_RECEIPT_FILE);
        let metadata = match fs::symlink_metadata(&path) {
            Ok(metadata) => metadata,
            Err(error)
                if error.kind() == std::io::ErrorKind::NotFound
                    && directory_name == created.attempt_id =>
            {
                continue;
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Err(CliError::new(
                    "report_unavailable",
                    format!(
                        "attempt directory has no receipt: {}",
                        entry.path().display()
                    ),
                ));
            }
            Err(source) => {
                return Err(CliError::new(
                    "report_unavailable",
                    format!("{}: {source}", path.display()),
                ));
            }
        };
        if crate::reparse::metadata_is_link(&path, &metadata) || !metadata.is_file() {
            return Err(CliError::new(
                "report_unavailable",
                format!(
                    "attempt receipt is not a direct regular file: {}",
                    path.display()
                ),
            ));
        }
        let bytes = fs::read(&path).map_err(|source| {
            CliError::new(
                "report_unavailable",
                format!("{}: {source}", path.display()),
            )
        })?;
        let receipt: InstallReceipt = serde_json::from_slice(&bytes).map_err(|source| {
            CliError::new(
                "report_unavailable",
                format!("invalid receipt JSON at {}: {source}", path.display()),
            )
        })?;
        validate_report_receipt(&receipt, &directory_name, created, &frozen, &replay).map_err(
            |message| {
                CliError::new(
                    "report_unavailable",
                    format!("invalid receipt at {}: {message}", path.display()),
                )
            },
        )?;
        receipts.push(receipt);
    }
    receipts.sort_by(|left, right| {
        right
            .completed_at_millis
            .cmp(&left.completed_at_millis)
            .then_with(|| right.attempt_id.cmp(&left.attempt_id))
    });
    let receipt = receipts.into_iter().next().ok_or_else(|| {
        CliError::new(
            "report_unavailable",
            format!(
                "no immutable attempt receipt exists under {}",
                attempts.display()
            ),
        )
    })?;
    let recovery = recovery::report_recovery(&managed_root, &receipt, &frozen)?;
    let notes = receipt_notes(&receipt, &frozen, &replay.records);
    Ok(ManagedReport {
        managed_root,
        receipt,
        recovery,
        notes,
    })
}

/// End-summary lines, in English, for what a receipt records about changed downloads: one per
/// answer that took effect, and the earlier generic lines for whatever no answer covers.
fn receipt_notes(
    receipt: &InstallReceipt,
    frozen: &FrozenCliRecipe,
    records: &[crate::session::LedgerRecord],
) -> Vec<String> {
    let artifact_name = |id: &str| frozen_artifact_name(frozen, id);
    // A later answer can take the rest of a run, so the installed plan cannot say what an
    // earlier one left out of it. Its question recorded what each run kept.
    let kept_after = answered_decisions(records)
        .into_iter()
        .map(|decision| {
            let kept = decision
                .question
                .leave_out
                .iter()
                .flat_map(|closure| &closure.changed_runs)
                .map(|run| (run.run_id.clone(), run.components.clone()))
                .collect::<BTreeMap<_, _>>();
            (decision.decision_id, kept)
        })
        .collect::<BTreeMap<_, _>>();
    // A mod still installed with other runs lost only parts; one without runs was left out.
    let remaining = receipt
        .effective_plan()
        .runs
        .iter()
        .map(|run| run.run_id.clone())
        .collect::<BTreeSet<_>>();
    let affected = |artifact_id: &str, removed: &[String], changed: &[String]| {
        affected_mods(frozen, artifact_id, removed, changed, &remaining)
    };
    let effective = receipt
        .decisions
        .iter()
        .filter(|decision| {
            decision.outcome == crate::decision::DecisionOutcome::Applied
                && decision.answer != Answer::No
        })
        .collect::<Vec<_>>();
    let answered_leave_out = |left_out: &crate::receipt::LeftOutReceipt| {
        effective.iter().any(|decision| {
            decision.artifact_id == left_out.artifact_id
                && decision.failed.as_ref().map(|part| &part.run_id) == left_out.failed_run.as_ref()
                && match decision.kind {
                    QuestionKind::UnusableDownload => decision.answer == Answer::Yes,
                    _ => decision.answer == Answer::LeaveOut,
                }
        })
    };
    let answered_install = |id: &str| {
        effective.iter().any(|decision| {
            decision.artifact_id == id
                && decision.kind != QuestionKind::UnusableDownload
                && decision.answer == Answer::Yes
        })
    };
    let mut notes = Vec::new();
    // The parts of a mod that a line named already: answers add up, each names its own.
    let mut named_parts = BTreeSet::new();
    let left_out_in_the_end = |id: &str| {
        receipt
            .left_out
            .iter()
            .any(|left_out| left_out.artifact_id == id)
    };
    for decision in &effective {
        let name = artifact_name(&decision.artifact_id);
        let file = decision.served.as_ref().map_or_else(String::new, |served| {
            served
                .filename
                .clone()
                .unwrap_or_else(|| format!("{} bytes", served.length))
        });
        match (decision.kind, decision.answer) {
            // Trying again changes nothing by itself: what became of the part has its own line.
            (_, Answer::Retry) => {}
            (QuestionKind::FailedComponent, _) => {
                let Some(part) = &decision.failed else {
                    continue;
                };
                let mut note = format!(
                    "You chose to continue without {}: its installer stopped with an error.",
                    failed_part_name(frozen, &decision.artifact_id, part)
                );
                let own_mod = run_mod_name(frozen, &part.run_id, &decision.artifact_id);
                let own_parts = parts_leaving_with(
                    frozen,
                    &decision.artifact_id,
                    part,
                    &decision.removed_runs,
                    |run_id| {
                        kept_after
                            .get(&decision.decision_id)
                            .and_then(|kept| kept.get(run_id))
                            .cloned()
                    },
                )
                .into_iter()
                .filter(|title| named_parts.insert((decision.artifact_id.clone(), title.clone())))
                .collect::<Vec<_>>();
                if !own_parts.is_empty() {
                    note.push_str(&format!(
                        " Also left out of {own_mod}: {}.",
                        own_parts.join(", ")
                    ));
                }
                let (mut dependents, changed) = affected(
                    &decision.artifact_id,
                    &decision.removed_runs,
                    &decision.changed_runs,
                );
                for name in mods_gone_later(
                    frozen,
                    &decision.artifact_id,
                    &decision.changed_runs,
                    &remaining,
                ) {
                    if !dependents.contains(&name) {
                        dependents.push(name);
                    }
                }
                if !dependents.is_empty() {
                    note.push_str(&format!(" Also left out: {}.", dependents.join(", ")));
                }
                let changed = changed
                    .into_iter()
                    .filter(|name| *name != own_mod)
                    .collect::<Vec<_>>();
                if !changed.is_empty() {
                    note.push_str(&format!(
                        " Installed without the parts that need it: {}.",
                        changed.join(", ")
                    ));
                }
                notes.push(note);
            }
            // A newer download that was installed, then left out after all, as when placing
            // its files met another mod's, has only its leave-out line.
            (QuestionKind::ChangedDownload | QuestionKind::UnreviewedTool, Answer::Yes)
                if left_out_in_the_end(&decision.artifact_id) => {}
            (QuestionKind::ChangedDownload, Answer::Yes) => {
                notes.push(format!("Installed a newer download of {name} ({file})."));
            }
            (QuestionKind::ModdedSource, Answer::Yes) => {
                let game = match decision.artifact_id.as_str() {
                    "source-iwd" => "Icewind Dale",
                    "source-bg2" => "Baldur's Gate II",
                    _ => "Baldur's Gate",
                };
                notes.push(format!(
                    "You chose to install on top of your {game} game, which looks modded already."
                ));
            }
            (QuestionKind::UnreviewedTool, Answer::Yes) => {
                let version = receipt
                    .weidu_tools
                    .iter()
                    .find(|tool| tool.id == decision.artifact_id)
                    .map_or_else(String::new, |tool| format!(" (WeiDU {})", tool.version));
                notes.push(format!(
                    "You chose to use a newer installer tool {name}{version}, which came from {}.",
                    decision.unreviewed_hosts.join(", ")
                ));
            }
            (kind, _) => {
                let why = match (kind, &decision.reason) {
                    (QuestionKind::UnusableDownload, Some(reason)) => reason.short().to_owned(),
                    _ => format!("a newer download than the reviewed one was found: {file}"),
                };
                let mut note = format!("Continued without {name} ({why}).");
                let (dependents, changed) = affected(
                    &decision.artifact_id,
                    &decision.removed_runs,
                    &decision.changed_runs,
                );
                if !dependents.is_empty() {
                    note.push_str(&format!(" Also left out: {}.", dependents.join(", ")));
                }
                if !changed.is_empty() {
                    note.push_str(&format!(
                        " Installed without the parts that need it: {}.",
                        changed.join(", ")
                    ));
                }
                notes.push(note);
            }
        }
    }
    for left_out in receipt
        .left_out
        .iter()
        .filter(|left_out| !answered_leave_out(left_out))
    {
        let name = artifact_name(&left_out.artifact_id);
        let mut note = match &left_out.failed_run {
            None => format!("Left out: {name}. Its download could not be used."),
            // Parts installed before the failure stay; the run is then among the changed runs.
            Some(run_id) if left_out.changed_runs.contains(run_id) => format!(
                "Installed {name} without some of its parts: its installer stopped with an error, so the installation continued without them."
            ),
            Some(_) => format!(
                "Left out: {name}. Its installer stopped with an error, so the installation continued without it."
            ),
        };
        let (dependents, changed) = affected(
            &left_out.artifact_id,
            &left_out.runs,
            &left_out.changed_runs,
        );
        if !dependents.is_empty() {
            note.push_str(&format!(
                " Also left out because they need it: {}.",
                dependents.join(", ")
            ));
        }
        if !changed.is_empty() {
            note.push_str(&format!(
                " Installed without the parts that need it: {}.",
                changed.join(", ")
            ));
        }
        notes.push(note);
    }
    let changed_downloads = receipt
        .artifacts
        .iter()
        .filter(|artifact| artifact.served_difference.is_some())
        .filter(|artifact| !answered_install(&artifact.id))
        .filter(|artifact| {
            !receipt
                .left_out
                .iter()
                .any(|left_out| left_out.artifact_id == artifact.id)
        })
        // A changed installer tool has its own line below.
        .filter(|artifact| {
            !receipt
                .weidu_tools
                .iter()
                .any(|tool| tool.id == artifact.id && tool.reviewed.is_some())
        })
        .map(|artifact| artifact_name(&artifact.id))
        .collect::<Vec<_>>();
    if !changed_downloads.is_empty() {
        notes.push(format!(
            "Installed a newer or different download than the reviewed version: {}.",
            changed_downloads.join(", ")
        ));
    }
    let changed_tools = receipt
        .weidu_tools
        .iter()
        .filter(|tool| tool.reviewed.is_some())
        .filter(|tool| !answered_install(&tool.id))
        .map(|tool| format!("{} (WeiDU {})", artifact_name(&tool.id), tool.version))
        .collect::<Vec<_>>();
    if !changed_tools.is_empty() {
        notes.push(format!(
            "Used a newer or different installer tool than the reviewed version: {}.",
            changed_tools.join(", ")
        ));
    }
    notes
}

fn validate_report_receipt(
    receipt: &InstallReceipt,
    directory_name: &str,
    created: &CampaignCreated,
    frozen: &FrozenCliRecipe,
    replay: &SessionReplay,
) -> Result<(), String> {
    for (label, value) in [
        ("install id", receipt.install_id.as_str()),
        ("attempt id", receipt.attempt_id.as_str()),
        ("evidence attempt id", receipt.evidence_attempt_id.as_str()),
    ] {
        validate_cli_identifier(value, label)?;
    }
    if receipt.schema_version != RECEIPT_SCHEMA_VERSION {
        return Err(format!(
            "unsupported schema {}; expected {RECEIPT_SCHEMA_VERSION}",
            receipt.schema_version
        ));
    }
    if receipt.attempt_id != directory_name {
        return Err(format!(
            "attempt id {:?} does not match directory {:?}",
            receipt.attempt_id, directory_name
        ));
    }
    if receipt.install_id != created.install_id {
        return Err("install id differs from the frozen campaign".to_owned());
    }
    if receipt.evidence_attempt_id != created.attempt_id {
        return Err("evidence attempt id differs from the frozen campaign".to_owned());
    }
    if receipt.managed_root != created.managed_root
        || receipt.staged_bg1 != created.staged_bg1
        || receipt.staged_bg2 != created.staged_bg2
    {
        return Err("managed or staged paths differ from the frozen campaign".to_owned());
    }
    let started_at = replay
        .records
        .first()
        .ok_or_else(|| "campaign ledger has no creation record".to_owned())?
        .recorded_at;
    if receipt.started_at_millis != started_at
        || receipt.completed_at_millis < receipt.started_at_millis
    {
        return Err("receipt timestamps contradict the campaign ledger".to_owned());
    }
    validate_receipt_outcome_link(receipt, created, replay)?;

    if receipt.recipe_payload_sha256 != created.recipe_payload_sha256
        || receipt.recipe_envelope_sha256 != created.recipe_envelope_sha256
    {
        return Err("recipe digests differ from the frozen campaign".to_owned());
    }
    if receipt.normalized_selection != created.normalized_selection
        || receipt.selection_sha256 != created.selection_sha256
        || selection_digest(&receipt.normalized_selection).map_err(|error| error.to_string())?
            != created.selection_sha256
    {
        return Err("normalized selection differs from the frozen campaign".to_owned());
    }
    if receipt.plan != frozen.plan
        || receipt.plan_sha256 != created.plan_sha256
        || plan_digest(&receipt.plan).map_err(|error| error.to_string())? != created.plan_sha256
    {
        return Err("resolved plan differs from the frozen campaign".to_owned());
    }

    let expected_sources = frozen
        .sources()
        .into_iter()
        .map(FrozenSource::receipt)
        .collect::<Vec<_>>();
    if receipt.source_games != expected_sources {
        return Err("source-game evidence differs from the frozen campaign".to_owned());
    }
    if receipt.versions.application.trim().is_empty()
        || receipt.versions.engine.trim().is_empty()
        || receipt.versions.manifest_schema != frozen.collection.schema
        || receipt.versions.recipe != frozen.recipe_version(&created.recipe_payload_sha256)
    {
        return Err("receipt versions contradict the frozen recipe".to_owned());
    }

    let succeeded = matches!(receipt.outcome, ReceiptOutcome::Succeeded);
    validate_receipt_left_out(receipt, replay, succeeded)?;
    // A receipt names exactly the answers the ledger recorded up to it: a terminal receipt up to
    // the ledger record its attempt id names, a successful one all of them.
    let cutoff = if succeeded {
        replay.records.len()
    } else {
        terminal_receipt_sequence(&receipt.attempt_id)
            .and_then(|sequence| sequence.checked_add(1))
            .filter(|cutoff| *cutoff <= replay.records.len())
            .ok_or_else(|| "terminal receipt sequence is absent from the ledger".to_owned())?
    };
    let answered = crate::receipt::decision_receipts(
        &answered_decisions(&replay.records[..cutoff]),
        &receipt.artifacts,
    );
    if receipt.decisions != answered {
        return Err("answers to questions differ from the campaign ledger".to_owned());
    }
    let installed = receipt.effective_plan();
    for artifact in &receipt.artifacts {
        if let Some(difference) = &artifact.served_difference {
            if difference.served.length != artifact.length
                || !difference
                    .served
                    .sha256
                    .eq_ignore_ascii_case(&artifact.sha256)
            {
                return Err(format!(
                    "artifact evidence for {:?} contradicts its recorded served file",
                    artifact.id
                ));
            }
        }
    }
    validate_receipt_identities(
        "artifact",
        receipt.artifacts.iter().map(|item| {
            let (length, sha256) = item.reviewed_identity();
            (item.id.as_str(), item.version.as_str(), length, sha256)
        }),
        &created.artifact_identities,
        &crate::receipt::needed_identities(
            &created.artifact_identities,
            installed,
            !receipt.left_out.is_empty(),
            |run, id| run.artifact_id == id || run.weidu_artifact_id == id,
        ),
        succeeded,
    )?;
    validate_receipt_identities(
        "WeiDU tool",
        receipt.weidu_tools.iter().map(|item| {
            let (version, length, sha256) = item.reviewed_identity();
            (item.id.as_str(), version, length, sha256)
        }),
        &created.tool_identities,
        &crate::receipt::needed_identities(
            &created.tool_identities,
            installed,
            !receipt.left_out.is_empty(),
            |run, id| run.weidu_artifact_id == id,
        ),
        succeeded,
    )?;
    let mut seen_runs = BTreeSet::new();
    for run in &receipt.runs {
        let planned = installed
            .runs
            .iter()
            .find(|planned| planned.run_id == run.run_id);
        if !seen_runs.insert(run.run_id.as_str())
            || !planned.is_some_and(|planned| {
                run.target == planned.target && run.components == planned.components
            })
        {
            return Err(format!(
                "run evidence for {:?} differs from the frozen plan or is duplicated",
                run.run_id
            ));
        }
        crate::receipt::validate_run_attempt_sequence(
            run,
            planned.expect("matching planned run was established above"),
            &receipt.plan,
            succeeded,
        )?;
    }
    if receipt.runs.len() != installed.runs.len() {
        return Err("receipt does not have exactly one logical row per planned run".to_owned());
    }
    Ok(())
}

/// The mods a receipt says were left out must be the ones the ledger left out, in order, and
/// its installed plan the one recorded with the last of them. A successful receipt names all
/// of them; a failed one, written earlier, may name only those recorded before it.
fn validate_receipt_left_out(
    receipt: &InstallReceipt,
    replay: &SessionReplay,
    succeeded: bool,
) -> Result<(), String> {
    let recorded = replay
        .records
        .iter()
        .filter_map(|record| match &record.event {
            SessionEvent::ArtifactLeftOut {
                artifact_id,
                detail,
                plan_sha256,
                failed_run,
                ..
            } => Some((
                artifact_id,
                detail,
                plan_sha256,
                failed_run.as_ref().map(|failed| &failed.run_id),
            )),
            _ => None,
        })
        .collect::<Vec<_>>();
    if receipt.left_out.len() > recorded.len()
        || (succeeded && receipt.left_out.len() != recorded.len())
        || receipt.left_out.iter().zip(&recorded).any(
            |(left_out, (artifact_id, detail, _, failed_run))| {
                &left_out.artifact_id != *artifact_id
                    || &left_out.reason != *detail
                    || left_out.failed_run.as_ref() != *failed_run
            },
        )
    {
        return Err("left-out mods differ from the campaign ledger".to_owned());
    }
    match (&receipt.installed_plan, receipt.left_out.len()) {
        (None, 0) => Ok(()),
        (Some(plan), count) if count > 0 => {
            let (_, _, plan_sha256, _) = recorded[count - 1];
            if plan_digest(plan).map_err(|error| error.to_string())? != *plan_sha256 {
                return Err(
                    "installed plan differs from the one recorded when mods were left out"
                        .to_owned(),
                );
            }
            Ok(())
        }
        _ => Err("an installed plan must be recorded exactly when mods were left out".to_owned()),
    }
}

fn validate_cli_identifier(value: &str, label: &str) -> Result<(), String> {
    if value.is_empty()
        || value.len() > 128
        || matches!(value, "." | "..")
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
    {
        return Err(format!(
            "{label} must contain 1-128 ASCII letters, digits, '-', '_' or '.' and cannot be a dot path"
        ));
    }
    Ok(())
}

fn validate_receipt_outcome_link(
    receipt: &InstallReceipt,
    created: &CampaignCreated,
    replay: &SessionReplay,
) -> Result<(), String> {
    match &receipt.outcome {
        ReceiptOutcome::Succeeded => {
            if receipt.attempt_id != created.attempt_id || receipt.final_state.is_none() {
                return Err(
                    "successful receipt must use the campaign attempt and final state".to_owned(),
                );
            }
            if !replay
                .records
                .iter()
                .any(|record| record.recorded_at == receipt.completed_at_millis)
            {
                return Err("successful receipt timestamp is absent from the ledger".to_owned());
            }
        }
        ReceiptOutcome::Failed { step_id, detail } => {
            if receipt.final_state.is_some() {
                return Err("failed receipt unexpectedly contains final state".to_owned());
            }
            validate_terminal_receipt_link(
                receipt,
                replay,
                &format!("failed\0{step_id}\0{detail}"),
            )?;
        }
        ReceiptOutcome::FreshCopyRequired { step_id, detail } => {
            if receipt.final_state.is_some() {
                return Err("fresh-copy receipt unexpectedly contains final state".to_owned());
            }
            validate_terminal_receipt_link(
                receipt,
                replay,
                &format!("fresh-copy-required\0{step_id}\0{detail}"),
            )?;
        }
    }
    Ok(())
}

/// The ledger sequence that a terminal receipt's attempt id, `terminal-<sequence>-<digest>`,
/// names.
fn terminal_receipt_sequence(attempt_id: &str) -> Option<usize> {
    let (sequence, _) = attempt_id.strip_prefix("terminal-")?.split_once('-')?;
    if sequence.len() != 10 || !sequence.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    sequence.parse().ok()
}
fn validate_terminal_receipt_link(
    receipt: &InstallReceipt,
    replay: &SessionReplay,
    outcome_identity: &str,
) -> Result<(), String> {
    let suffix = receipt
        .attempt_id
        .strip_prefix("terminal-")
        .ok_or_else(|| "terminal receipt has no terminal attempt id".to_owned())?;
    let (sequence_text, digest) = suffix
        .split_once('-')
        .ok_or_else(|| "terminal receipt attempt id has invalid shape".to_owned())?;
    if sequence_text.len() != 10
        || !sequence_text.bytes().all(|byte| byte.is_ascii_digit())
        || digest.len() != 16
        || !digest.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return Err("terminal receipt attempt id has invalid shape".to_owned());
    }
    let sequence = sequence_text
        .parse::<usize>()
        .map_err(|_| "terminal receipt sequence does not fit this platform".to_owned())?;
    let expected = format!(
        "terminal-{sequence_text}-{}",
        &sha256_bytes(outcome_identity.as_bytes())[..16]
    );
    if receipt.attempt_id != expected {
        return Err("terminal receipt outcome digest does not match its attempt id".to_owned());
    }
    let record = replay
        .records
        .get(sequence)
        .filter(|record| record.sequence as usize == sequence)
        .ok_or_else(|| "terminal receipt sequence is absent from the ledger".to_owned())?;
    if record.recorded_at != receipt.completed_at_millis {
        return Err("terminal receipt timestamp differs from its ledger record".to_owned());
    }
    Ok(())
}

/// Each item, by the identity it was reviewed with, must match exactly one frozen identity,
/// at most once; a successful receipt covers every identity its installed plan needs, which
/// without left-out mods is every frozen identity.
fn validate_receipt_identities<'a>(
    label: &str,
    evidence: impl Iterator<Item = (&'a str, &'a str, u64, &'a str)>,
    frozen: &[FrozenIdentity],
    needed: &BTreeSet<&str>,
    require_complete: bool,
) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    for (id, version, length, sha256) in evidence {
        let matches = frozen.iter().filter(|identity| {
            id == identity.id
                && version == identity.version
                && length == identity.length
                && sha256.eq_ignore_ascii_case(&identity.sha256)
        });
        if !seen.insert(id) || matches.count() != 1 {
            return Err(format!(
                "{label} evidence for {id:?} differs from the frozen identity or is duplicated"
            ));
        }
    }
    if require_complete && needed.iter().any(|id| !seen.contains(id)) {
        return Err(format!(
            "successful receipt has incomplete {label} evidence"
        ));
    }
    Ok(())
}

/// Export diagnostics for the newest immutable terminal attempt. Without a readable terminal
/// receipt (the installation was interrupted before its first receipt or is still running),
/// export what the installation has recorded so far and say why no receipt summary exists.
pub fn diagnostics_for_managed_install(
    managed_root: &Path,
    output_path: &Path,
) -> Result<DiagnosticsBundle, CliError> {
    let redact_roots = std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .into_iter()
        .collect();
    let (managed_root, attempt_id, missing_receipt_reason) =
        match report_managed_install(managed_root) {
            Ok(report) => (report.managed_root, Some(report.receipt.attempt_id), None),
            Err(error) => (managed_root.to_path_buf(), None, Some(error.to_string())),
        };
    export_diagnostics(&DiagnosticsRequest {
        managed_root,
        attempt_id,
        output_path: output_path.to_path_buf(),
        redact_roots,
        redact_user_names: Vec::new(),
        redact_computer_names: Vec::new(),
        missing_receipt_reason,
    })
    .map_err(|error| CliError::new("diagnostics_failed", error.to_string()))
}

/// Lists saved games belonging to `managed_root`, newest first.
pub fn list_saves_for_managed_install(
    managed_root: &Path,
) -> Result<Vec<crate::save_debug::SaveSlotSummary>, CliError> {
    crate::save_debug::list_saves(managed_root)
        .map_err(|error| CliError::new("save_list_failed", error.to_string()))
}

/// Exports a sanitized save + gameplay debug bundle for `managed_root`.
pub fn export_save_debug_for_managed_install(
    managed_root: &Path,
    output_path: &Path,
    selection: crate::save_debug::SaveSelection,
    trigger_source: &str,
    live_state_path: Option<&Path>,
) -> Result<crate::save_debug::SaveDebugBundle, CliError> {
    let redact_roots = std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .into_iter()
        .collect();
    crate::save_debug::export_save_debug(&crate::save_debug::SaveDebugRequest {
        managed_root: managed_root.to_path_buf(),
        output_path: output_path.to_path_buf(),
        selection,
        trigger_source: trigger_source.to_owned(),
        live_state_path: live_state_path.map(Path::to_path_buf),
        redact_roots,
        redact_user_names: Vec::new(),
        redact_computer_names: Vec::new(),
    })
    .map_err(|error| CliError::new("save_debug_export_failed", error.to_string()))
}

/// What the `hotpatch` command does to one registered installation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HotpatchAction {
    /// Show what Updates shows; never writes the game.
    Check,
    /// Apply the next hotpatch that a check offered with `review_token`.
    Apply {
        review_token: String,
        full_backup: bool,
        save_backup: bool,
    },
    /// Undo the latest applied hotpatch or mod update.
    Undo,
    /// Finish restoring a hotpatch or mod update that did not finish.
    Restore,
}

/// Run `action` on the registered installation at `managed_root` with the hotpatch catalog
/// folder `catalog`, as the app's Updates screen does. The registry is the one of this
/// process's application data folder; downloads go to `cache`.
pub fn hotpatch_managed_install(
    managed_root: &Path,
    catalog: &Path,
    cache: &Path,
    action: &HotpatchAction,
) -> Result<crate::hotpatch::HotpatchPreview, CliError> {
    let failed = |error: String| CliError::new("hotpatch_failed", error);
    let catalog = crate::hotpatch::catalog::load(catalog)
        .map_err(|error| CliError::new("hotpatch_catalog_invalid", error))?;
    let (record, app_data, locks) = registered_install(managed_root)?;
    let ctx = crate::hotpatch::Context {
        record: &record,
        app_data: &app_data,
        locks: &locks,
        cache,
    };
    match action {
        HotpatchAction::Check => {
            let _lock = locks
                .try_acquire(&record.managed_root)
                .map_err(|error| failed(error.to_string()))?;
            crate::hotpatch::inspect(&ctx, &catalog)
        }
        HotpatchAction::Apply {
            review_token,
            full_backup,
            save_backup,
        } => crate::hotpatch::apply(&ctx, &catalog, review_token, *full_backup, *save_backup),
        HotpatchAction::Undo => crate::hotpatch::restore(&ctx, &catalog, true),
        HotpatchAction::Restore => crate::hotpatch::restore(&ctx, &catalog, false),
    }
    .map_err(failed)
}

/// What the `hotpatch update-check` and `update-apply` commands do for one mod.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModUpdateAction {
    /// Show what Updates shows; never writes the game.
    Check,
    /// Apply the update that a check offered with `review_token`.
    Apply {
        review_token: String,
        full_backup: bool,
        save_backup: bool,
    },
}

/// Run `action` for the mod `mod_id` on the registered installation at `managed_root`, as the
/// app's Updates screen does. Undo and Restore are the hotpatch ones: one history holds both.
pub fn mod_update_managed_install(
    managed_root: &Path,
    catalog: &Path,
    cache: &Path,
    mod_id: &str,
    action: &ModUpdateAction,
) -> Result<crate::hotpatch::update::ModUpdatePreview, CliError> {
    let failed = |error: String| CliError::new("mod_update_failed", error);
    let catalog = crate::hotpatch::catalog::load(catalog)
        .map_err(|error| CliError::new("hotpatch_catalog_invalid", error))?;
    let (record, app_data, locks) = registered_install(managed_root)?;
    let ctx = crate::hotpatch::Context {
        record: &record,
        app_data: &app_data,
        locks: &locks,
        cache,
    };
    match action {
        ModUpdateAction::Check => {
            let _lock = locks
                .try_acquire(&record.managed_root)
                .map_err(|error| failed(error.to_string()))?;
            crate::hotpatch::update::inspect(&ctx, &catalog, mod_id)
        }
        ModUpdateAction::Apply {
            review_token,
            full_backup,
            save_backup,
        } => crate::hotpatch::update::apply(
            &ctx,
            &catalog,
            mod_id,
            review_token,
            *full_backup,
            *save_backup,
        ),
    }
    .map_err(failed)
}

/// The completed installation at `managed_root` in this process's registry, with the
/// application data folder and the installation locks.
fn registered_install(
    managed_root: &Path,
) -> Result<
    (
        crate::registry::ManagedInstallRecord,
        PathBuf,
        crate::lock::TargetLockNamespace,
    ),
    CliError,
> {
    let local = local_application_data()?;
    let app_data = local.join(application_data_directory());
    let root = crate::reparse::canonicalize_flexible(managed_root).map_err(|error| {
        CliError::new(
            "managed_install_unavailable",
            format!("{}: {error}", managed_root.display()),
        )
    })?;
    let record = ManagedInstallRegistry::open_or_create(&app_data)
        .and_then(|registry| registry.list())
        .map_err(|error| CliError::new("registry_unavailable", error.to_string()))?
        .into_iter()
        .map(|card| card.record)
        .find(|record| crate::reparse::same_normalized_windows_path(&record.managed_root, &root))
        .ok_or_else(|| {
            CliError::new(
                "managed_install_unavailable",
                format!(
                    "{} is not a completed installation in the {:?} registry",
                    root.display(),
                    application_data_directory()
                ),
            )
        })?;
    let locks = crate::lock::TargetLockNamespace::in_local_application_data(local)
        .map_err(|error| CliError::new("application_data_unavailable", error.to_string()))?;
    Ok((record, app_data, locks))
}

impl FrozenSource {
    fn from_candidate(candidate: &GameCandidate, label: &str) -> Result<Self, CliError> {
        let fingerprint = candidate.fingerprint.clone().ok_or_else(|| {
            CliError::new(
                "source_fingerprint_unavailable",
                format!(
                    "{label} source {} could not produce a complete deterministic fingerprint",
                    candidate.root.display()
                ),
            )
        })?;
        Ok(Self {
            role: candidate.role,
            storefront: candidate.storefront,
            root: candidate.root.clone(),
            build: candidate.build.clone(),
            fingerprint,
        })
    }

    fn receipt(&self) -> SourceGameReceipt {
        SourceGameReceipt {
            role: self.role,
            storefront: self.storefront,
            version: self
                .build
                .clone()
                .unwrap_or_else(|| "unverified".to_owned()),
            fingerprint: self.fingerprint.clone(),
        }
    }
}

/// The envelope bytes recorded beside a frozen payload with digest `payload_sha256`.
fn frozen_recipe_envelope(payload_sha256: &str) -> Result<Vec<u8>, CliError> {
    serde_json::to_vec(&FrozenRecipeEnvelope {
        schema: CLI_FROZEN_RECIPE_SCHEMA,
        kind: "local-cli-frozen-recipe",
        payload_sha256,
    })
    .map_err(|error| CliError::new("recipe_freeze_failed", error.to_string()))
}

fn serialize_frozen_recipe(frozen: &FrozenCliRecipe) -> Result<Vec<u8>, CliError> {
    serde_json::to_vec(frozen)
        .map_err(|error| CliError::new("recipe_freeze_failed", error.to_string()))
}

fn new_campaign_seed(managed_root: &Path, recipe_sha256: &str) -> Result<String, CliError> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| CliError::new("campaign_identity_failed", "system clock is before epoch"))?;
    let sequence = CAMPAIGN_SEQUENCE.fetch_add(1, AtomicOrdering::Relaxed);
    Ok(sha256_bytes(
        format!(
            "{}\0{}\0{}\0{}\0{}",
            managed_root.display(),
            recipe_sha256,
            now.as_nanos(),
            std::process::id(),
            sequence
        )
        .as_bytes(),
    ))
}

fn validate_frozen_cli_recipe(
    created: &CampaignCreated,
    frozen: &FrozenCliRecipe,
) -> Result<(), CliError> {
    if !matches!(
        frozen.schema,
        LEGACY_CLI_FROZEN_RECIPE_SCHEMA | CLI_FROZEN_RECIPE_SCHEMA
    ) {
        return Err(CliError::new(
            "resume_unavailable",
            format!(
                "unsupported frozen CLI recipe schema {}; expected {LEGACY_CLI_FROZEN_RECIPE_SCHEMA} or {CLI_FROZEN_RECIPE_SCHEMA}",
                frozen.schema
            ),
        ));
    }
    if frozen.schema == CLI_FROZEN_RECIPE_SCHEMA && frozen.display_name.is_none() {
        return Err(CliError::new(
            "resume_unavailable",
            "schema-two frozen installation is missing its display name",
        ));
    }
    validate_display_name(frozen.effective_display_name()).map_err(|error| {
        CliError::new(
            "resume_unavailable",
            format!("frozen installation name is invalid: {error}"),
        )
    })?;
    let actual_plan = plan_digest(&frozen.plan)
        .map_err(|error| CliError::new("resume_unavailable", error.to_string()))?;
    if actual_plan != created.plan_sha256 {
        return Err(CliError::new(
            "resume_unavailable",
            "frozen CLI plan differs from the campaign plan digest",
        ));
    }
    let actual_selection = selection_digest(&frozen.normalized_selection)
        .map_err(|error| CliError::new("resume_unavailable", error.to_string()))?;
    if actual_selection != created.selection_sha256 {
        return Err(CliError::new(
            "resume_unavailable",
            "frozen CLI selection differs from the campaign selection digest",
        ));
    }
    if frozen.bg1.as_ref().map(|bg1| &bg1.fingerprint) != created.source_games.bg1.as_ref()
        || frozen.bg2.fingerprint != created.source_games.bg2
    {
        return Err(CliError::new(
            "resume_unavailable",
            "frozen CLI source identities differ from the campaign fingerprints",
        ));
    }
    let standalone_role = frozen.collection.game.standalone_role();
    if created.source_games.standalone_role != standalone_role {
        return Err(CliError::new(
            "resume_unavailable",
            "frozen CLI collection game differs from the campaign source roles",
        ));
    }
    let roles_match = match standalone_role {
        None => {
            frozen.bg1.as_ref().map(|bg1| bg1.role) == Some(GameRole::BgeeSod)
                && frozen.bg2.role == GameRole::Bg2ee
        }
        Some(role) => frozen.bg1.is_none() && frozen.bg2.role == role,
    };
    if !roles_match {
        return Err(CliError::new(
            "resume_unavailable",
            match standalone_role {
                None => {
                    "frozen CLI sources do not have the required BGEE+SoD/BG2EE roles".to_owned()
                }
                Some(role) => format!(
                    "frozen CLI source is not the one {} source this recipe requires",
                    role.display_name()
                ),
            },
        ));
    }
    if standalone_role.is_none() && frozen.recipe_id.is_some() {
        return Err(CliError::new(
            "resume_unavailable",
            "an Enhanced Edition Trilogy frozen recipe unexpectedly records a recipe id",
        ));
    }
    if standalone_role.is_some() != frozen.collection.application_data_directory.is_some() {
        return Err(CliError::new(
            "resume_unavailable",
            "a frozen recipe must name its own application data folder exactly when it installs a standalone game",
        ));
    }
    Ok(())
}

fn frozen_payload_identities(frozen: &FrozenCliRecipe) -> Result<Vec<FrozenIdentity>, CliError> {
    frozen
        .plan
        .runs
        .iter()
        .flat_map(|run| [run.artifact_id.as_str(), run.weidu_artifact_id.as_str()])
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(|id| frozen_identity(frozen, id))
        .collect()
}

fn frozen_tool_identities(frozen: &FrozenCliRecipe) -> Result<Vec<FrozenIdentity>, CliError> {
    selected_tool_ids(&frozen.plan)
        .into_iter()
        .map(|id| frozen_tool_identity(frozen, id))
        .collect()
}

fn selected_tool_ids(plan: &InstallPlan) -> BTreeSet<&str> {
    plan.runs
        .iter()
        .map(|run| run.weidu_artifact_id.as_str())
        .collect()
}

fn frozen_identity(frozen: &FrozenCliRecipe, id: &str) -> Result<FrozenIdentity, CliError> {
    let artifact = frozen.artifacts.get(id).ok_or_else(|| {
        CliError::new(
            "validation_failed",
            format!("selected plan references missing artifact {id:?}"),
        )
    })?;
    Ok(FrozenIdentity {
        id: artifact.id.clone(),
        version: artifact.version.clone(),
        sha256: artifact.source.sha256.to_ascii_lowercase(),
        length: artifact.source.expected_length.ok_or_else(|| {
            CliError::new(
                "validation_failed",
                format!("selected artifact {id:?} has no expected length"),
            )
        })?,
    })
}

fn frozen_tool_identity(frozen: &FrozenCliRecipe, id: &str) -> Result<FrozenIdentity, CliError> {
    let artifact = frozen.artifacts.get(id).ok_or_else(|| {
        CliError::new(
            "validation_failed",
            format!("selected plan references missing WeiDU artifact {id:?}"),
        )
    })?;
    let tool = artifact.tool.as_ref().ok_or_else(|| {
        CliError::new(
            "validation_failed",
            format!("selected WeiDU artifact {id:?} has no executable identity"),
        )
    })?;
    Ok(FrozenIdentity {
        id: artifact.id.clone(),
        version: tool.weidu_version.clone(),
        sha256: tool.sha256.to_ascii_lowercase(),
        length: tool.expected_length,
    })
}

fn inspect_source_for_campaign(
    profiles: &GameProfiles,
    role: GameRole,
    path: &Path,
    label: &str,
) -> Result<GameCandidate, CliError> {
    let storefront = detect_storefront(&SystemFileSystem, path);
    inspect_game_path(profiles, &SystemFileSystem, role, storefront, path).map_err(|error| {
        CliError::new(
            "game_inspection_failed",
            format!(
                "could not inspect {label} source {}: {error}",
                path.display()
            ),
        )
    })
}

fn inspect_frozen_source(
    profiles: &GameProfiles,
    source: &FrozenSource,
) -> Result<GameCandidate, CliError> {
    if fs::symlink_metadata(&source.root)
        .is_ok_and(|metadata| crate::reparse::metadata_is_link(&source.root, &metadata))
    {
        return Err(CliError::new(
            "game_inspection_failed",
            format!(
                "could not re-inspect frozen source {}: links and reparse points are not allowed",
                source.root.display()
            ),
        ));
    }
    inspect_game_path(
        profiles,
        &SystemFileSystem,
        source.role,
        source.storefront,
        &source.root,
    )
    .map_err(|error| {
        CliError::new(
            "game_inspection_failed",
            format!(
                "could not re-inspect frozen source {}: {error}",
                source.root.display()
            ),
        )
    })
}

/// Declares the folder under `LOCALAPPDATA` that this process expects to hold the installation
/// registry and evidence, instead of the default `Chriz BG Collection`.
///
/// The recipe decides the folder (`application_data_directory` in a standalone collection, the
/// default for EET); this declaration only guards it: installing, resuming or recovering a
/// collection whose folder differs fails with `application_data_mismatch` before anything is
/// written. Target locks never depend on it. The name must be one plain folder name. It can be
/// set once per process; setting the same name again is accepted.
pub fn set_application_data_directory(name: &str) -> Result<(), CliError> {
    validate_application_data_directory(name)?;
    let stored = APPLICATION_DATA_DIRECTORY_OVERRIDE.get_or_init(|| name.to_owned());
    if stored != name {
        return Err(CliError::new(
            "application_data_unavailable",
            format!("the application data folder is already set to {stored:?}"),
        ));
    }
    Ok(())
}

/// Folder name under `LOCALAPPDATA` this process was declared for: the value given to
/// [`set_application_data_directory`], or `Chriz BG Collection`. Each installation still uses
/// the folder its recipe requires.
pub fn application_data_directory() -> &'static str {
    APPLICATION_DATA_DIRECTORY_OVERRIDE
        .get()
        .map_or(APPLICATION_DATA_DIRECTORY, String::as_str)
}

fn validate_application_data_directory(name: &str) -> Result<(), CliError> {
    crate::registry::names::check_application_data_directory(name).map_err(|reason| {
        CliError::new(
            "application_data_unavailable",
            format!("application data folder {name:?} {reason}"),
        )
    })
}

fn local_application_data() -> Result<PathBuf, CliError> {
    let root = std::env::var_os("LOCALAPPDATA").ok_or_else(|| {
        CliError::new(
            "application_data_unavailable",
            "LOCALAPPDATA is unavailable; target locking cannot fail closed",
        )
    })?;
    let root = PathBuf::from(root);
    if !root.is_absolute() {
        return Err(CliError::new(
            "application_data_unavailable",
            format!("LOCALAPPDATA is not absolute: {}", root.display()),
        ));
    }
    Ok(root)
}

/// Target locks of every application and collection: the legacy Baldur's Gate `locks` folder,
/// whatever application data folder this process or recipe uses for its registry.
fn target_lock_root() -> Result<PathBuf, CliError> {
    crate::lock::TargetLockNamespace::in_local_application_data(local_application_data()?)
        .map(|locks| locks.root().to_path_buf())
        .map_err(|error| CliError::new("application_data_unavailable", error.to_string()))
}

/// The application data folder that holds the registry and evidence of `collection`: its own
/// folder for a standalone game, the Baldur's Gate folder for EET.
///
/// The recipe decides. A folder chosen explicitly for this process (`--app-data-directory` or
/// [`set_application_data_directory`]) must agree, otherwise this fails before anything is
/// written, so a standalone installation can never land in another application's registry.
fn collection_application_data_directory(collection: &Collection) -> Result<&str, CliError> {
    let required = collection
        .application_data_directory
        .as_deref()
        .unwrap_or(APPLICATION_DATA_DIRECTORY);
    match APPLICATION_DATA_DIRECTORY_OVERRIDE.get() {
        Some(chosen) if chosen != required => Err(CliError::new(
            "application_data_mismatch",
            format!(
                "this {} installation keeps its records in the application data folder {required:?}, but this process was started for {chosen:?}",
                collection.game.display_name()
            ),
        )),
        _ => Ok(required),
    }
}

/// The registry folder of `collection` below `LOCALAPPDATA`, after proving that writing it is
/// safe for the campaign at `managed_root`:
///
/// - A standalone collection's folder must not be, contain or lie inside the Baldur's Gate
///   folder under any name. Its final path is compared, so a DOS 8.3 alias (`CHRIZB~1`), a
///   junction or a symbolic link is caught, not only the literal name.
/// - Neither the registry folder nor the shared target-lock folder may overlap the managed
///   root: the registry would otherwise be written into the campaign before staging, which then
///   refuses those entries as unowned, and removal refuses the overlap, leaving a registered
///   campaign that needs manual cleanup.
///
/// Every operation that creates campaign state or publishes a registry record calls this first.
fn checked_application_data_root(
    collection: &Collection,
    managed_root: &Path,
) -> Result<PathBuf, CliError> {
    let directory = collection_application_data_directory(collection)?;
    let local = local_application_data()?;
    let registry = local.join(directory);
    if collection.game.is_standalone() {
        let shared = resolved_path_identity(&local.join(APPLICATION_DATA_DIRECTORY))?;
        let own = resolved_path_identity(&registry)?;
        if paths_overlap(&own, &shared) {
            return Err(CliError::new(
                "application_data_shared",
                format!(
                    "the {} application data folder {} resolves to {}, which is or overlaps the Baldur's Gate application data folder {}",
                    collection.game.display_name(),
                    registry.display(),
                    own.display(),
                    shared.display()
                ),
            ));
        }
    }
    let managed = resolved_path_identity(managed_root)?;
    for (label, folder) in [
        ("application data", registry.clone()),
        ("target lock", target_lock_root()?),
    ] {
        let resolved = resolved_path_identity(&folder)?;
        if paths_overlap(&managed, &resolved) {
            return Err(CliError::new(
                "application_data_overlap",
                format!(
                    "managed root {} overlaps the {label} folder {}; choose a destination outside {}",
                    managed_root.display(),
                    folder.display(),
                    local.display()
                ),
            ));
        }
    }
    Ok(registry)
}

/// The final path of `path`: its deepest existing ancestor resolved by the file system (long
/// names for 8.3 aliases, junction and link targets), followed by the components that do not
/// exist yet.
fn resolved_path_identity(path: &Path) -> Result<PathBuf, CliError> {
    let unavailable = |error: std::io::Error| {
        CliError::new(
            "application_data_unavailable",
            format!("could not resolve {}: {error}", path.display()),
        )
    };
    let absolute = std::path::absolute(path).map_err(unavailable)?;
    let mut existing = absolute.as_path();
    let mut missing = Vec::new();
    loop {
        match crate::reparse::canonicalize_flexible(existing) {
            Ok(mut resolved) => {
                for component in missing.iter().rev() {
                    resolved.push(component);
                }
                return Ok(resolved);
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let (Some(name), Some(parent)) = (existing.file_name(), existing.parent()) else {
                    return Err(unavailable(error));
                };
                missing.push(name.to_os_string());
                existing = parent;
            }
            Err(error) => return Err(unavailable(error)),
        }
    }
}

fn canonical_existing_directory(path: &Path, label: &str) -> Result<PathBuf, CliError> {
    let metadata = fs::symlink_metadata(path).map_err(|error| {
        CliError::new(
            "invalid_path",
            format!("could not inspect {label} {}: {error}", path.display()),
        )
    })?;
    if crate::reparse::metadata_is_link(path, &metadata) || !metadata.is_dir() {
        return Err(CliError::new(
            "invalid_path",
            format!("{label} is not a direct directory: {}", path.display()),
        ));
    }
    crate::reparse::canonicalize_flexible(path).map_err(|error| {
        CliError::new(
            "invalid_path",
            format!("could not canonicalize {label} {}: {error}", path.display()),
        )
    })
}

fn prospective_direct_path(path: &Path, label: &str) -> Result<PathBuf, CliError> {
    let absolute = std::path::absolute(path).map_err(|error| {
        CliError::new(
            "invalid_path",
            format!("could not resolve {label} {}: {error}", path.display()),
        )
    })?;
    let mut existing = absolute.as_path();
    let mut suffix = Vec::new();
    loop {
        match fs::symlink_metadata(existing) {
            Ok(metadata) => {
                if crate::reparse::metadata_is_link(existing, &metadata) || !metadata.is_dir() {
                    return Err(CliError::new(
                        "invalid_path",
                        format!(
                            "{label} ancestor is not a direct directory: {}",
                            existing.display()
                        ),
                    ));
                }
                let mut canonical =
                    crate::reparse::canonicalize_flexible(existing).map_err(|error| {
                        CliError::new(
                            "invalid_path",
                            format!(
                                "could not canonicalize {label} ancestor {}: {error}",
                                existing.display()
                            ),
                        )
                    })?;
                for component in suffix.iter().rev() {
                    canonical.push(component);
                }
                return Ok(canonical);
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let component = existing.file_name().ok_or_else(|| {
                    CliError::new(
                        "invalid_path",
                        format!(
                            "{label} has no existing directory ancestor: {}",
                            path.display()
                        ),
                    )
                })?;
                suffix.push(component.to_os_string());
                existing = existing.parent().ok_or_else(|| {
                    CliError::new(
                        "invalid_path",
                        format!(
                            "{label} has no existing directory ancestor: {}",
                            path.display()
                        ),
                    )
                })?;
            }
            Err(error) => {
                return Err(CliError::new(
                    "invalid_path",
                    format!("could not inspect {label} {}: {error}", existing.display()),
                ));
            }
        }
    }
}

fn reject_campaign_path_overlaps(
    managed_root: &Path,
    cache_root: &Path,
    sources: &[(&str, &Path)],
) -> Result<(), CliError> {
    for &(label, source_root) in sources {
        if paths_overlap(managed_root, source_root) {
            return Err(CliError::new(
                "source_target_overlap",
                format!(
                    "managed root {} overlaps the read-only {label} source {}",
                    managed_root.display(),
                    source_root.display()
                ),
            ));
        }
        if paths_overlap(cache_root, source_root) {
            return Err(CliError::new(
                "cache_source_overlap",
                format!(
                    "cache root {} overlaps the read-only {label} source {}",
                    cache_root.display(),
                    source_root.display()
                ),
            ));
        }
    }
    if paths_overlap(managed_root, cache_root) {
        return Err(CliError::new(
            "cache_target_overlap",
            format!(
                "cache root {} overlaps managed root {}",
                cache_root.display(),
                managed_root.display()
            ),
        ));
    }
    for (index, &(left_label, left)) in sources.iter().enumerate() {
        for &(right_label, right) in &sources[index + 1..] {
            if paths_overlap(left, right) {
                return Err(CliError::new(
                    "source_overlap",
                    format!(
                        "{left_label} source {} overlaps {right_label} source {}",
                        left.display(),
                        right.display()
                    ),
                ));
            }
        }
    }
    Ok(())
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
            .all(|(left, right)| path_component_eq(left.as_os_str(), right.as_os_str()))
}

fn path_component_eq(left: &std::ffi::OsStr, right: &std::ffi::OsStr) -> bool {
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

fn map_orchestrator_error(
    error: crate::orchestrator::OrchestratorError,
    created: &CampaignCreated,
) -> CliError {
    let code = match &error {
        crate::orchestrator::OrchestratorError::Lock(LockError::Contended { .. }) => {
            "target_locked"
        }
        crate::orchestrator::OrchestratorError::UnsafeTarget { .. } => "unsafe_target",
        crate::orchestrator::OrchestratorError::Engine(
            crate::error::EngineError::SessionIdentityMismatch { .. }
            | crate::error::EngineError::SessionAlreadyExists { .. },
        ) => "unsafe_target",
        _ => "campaign_error",
    };
    CliError::new(
        code,
        format!(
            "managed campaign {} at {}: {error}",
            created.install_id,
            created.managed_root.display()
        ),
    )
}

struct GuardedCliDependencies<'a, S> {
    created: &'a CampaignCreated,
    frozen: &'a FrozenCliRecipe,
    current_bg1: Option<GameCandidate>,
    current_bg2: GameCandidate,
    app_data: PathBuf,
    sink: &'a S,
    controls: RunnerControlHandle,
    /// Answers given for this run to the questions it may ask.
    preset_answers: PresetAnswers,
    /// The placement refusal behind a failed registry recheck, reported with its own code.
    placement_error: Option<CliError>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PreparedInvocationEvidence {
    run_id: String,
    attempt: u32,
    components: Vec<u32>,
    prompts: Vec<PromptReceipt>,
    prompt_identities: Vec<PromptAnswerEvidence>,
    invocation_sha256: String,
    prepared_at_millis: u64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PreSpawnFailureEvidence {
    run_id: String,
    attempt: u32,
    components: Vec<u32>,
    guard: String,
    failure: String,
    files_sha256: BTreeMap<String, String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum ProcessTerminal {
    Exited,
    Cancelled,
    SpawnFailed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ProcessEvidence {
    started_at_millis: u64,
    completed_at_millis: u64,
    exit_code: i32,
    terminal: ProcessTerminal,
}

struct ReconciledAttemptEvidence<'a> {
    process: &'a ProcessEvidence,
    before: &'a [u8],
    after: &'a [u8],
    debug: &'a [u8],
    terminal_evidence: &'a [u8],
    prompts: Vec<PromptReceipt>,
}

impl<'a, S: EventSink> GuardedCliDependencies<'a, S> {
    fn reviewed_ui_correction(&self, run: &PlannedRun) -> bool {
        let (Some(mod_file), Some(artifact), Some(tool)) = (
            self.frozen.mods.get(&run.mod_id),
            self.frozen.artifacts.get(&run.artifact_id),
            self.frozen.artifacts.get(&run.weidu_artifact_id),
        ) else {
            return false;
        };
        crate::weidu::ui_compat::reviewed(run, mod_file, artifact, tool)
    }

    fn new(
        created: &'a CampaignCreated,
        frozen: &'a FrozenCliRecipe,
        current_bg1: Option<GameCandidate>,
        current_bg2: GameCandidate,
        app_data: PathBuf,
        sink: &'a S,
        controls: RunnerControlHandle,
    ) -> Self {
        Self {
            created,
            frozen,
            current_bg1,
            current_bg2,
            app_data,
            sink,
            controls,
            preset_answers: PresetAnswers::none(),
            placement_error: None,
        }
    }

    /// The same dependencies, answering questions of this run with `answers`.
    fn with_preset_answers(self, answers: PresetAnswers) -> Self {
        Self {
            preset_answers: answers,
            ..self
        }
    }

    fn required_inputs(&self, identities: &[FrozenIdentity], tools: bool) -> Vec<RequiredInput> {
        identities
            .iter()
            .map(|identity| RequiredInput {
                id: identity.id.clone(),
                version: identity.version.clone(),
                sha256: identity.sha256.clone(),
                length: identity.length,
                obtainable: self
                    .frozen
                    .artifacts
                    .get(&identity.id)
                    .is_some_and(|artifact| {
                        artifact.acquisition != AcquisitionPolicy::Blocked
                            && if tools {
                                artifact.tool.as_ref().is_some_and(|tool| {
                                    tool.weidu_version == identity.version
                                        && tool.expected_length == identity.length
                                        && tool.sha256.eq_ignore_ascii_case(&identity.sha256)
                                })
                            } else {
                                artifact.source.expected_length == Some(identity.length)
                                    && artifact
                                        .source
                                        .sha256
                                        .eq_ignore_ascii_case(&identity.sha256)
                            }
                    }),
            })
            .collect()
    }

    fn ensure_source_fresh(
        candidate: &GameCandidate,
        frozen: &FrozenSource,
        label: &str,
    ) -> Result<(), StepFailure> {
        let findings = candidate
            .findings
            .iter()
            .map(|finding| finding.message.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        if !candidate.eligibility.is_usable()
            || candidate.fingerprint.as_deref() != Some(frozen.fingerprint.as_str())
        {
            return Err(StepFailure::new(format!(
                "source_not_fresh: {label} source {} can no longer be used or changed since the installation started. {findings}",
                candidate.root.display()
            )));
        }
        Ok(())
    }

    fn layout(&self) -> Result<ManagedLayout, StepFailure> {
        frozen_layout(&self.created.managed_root, self.frozen).map_err(stage_error)
    }

    fn primary_label(&self) -> &'static str {
        self.frozen.bg2.role.short_label()
    }

    /// Player-facing name of one staged root. Kept as the historical `Bg1`/`Bg2` spelling for
    /// EET so existing failure texts are unchanged.
    fn target_label(&self, target: GameRoot) -> String {
        if self.frozen.bg1.is_some() {
            format!("{target:?}")
        } else {
            self.frozen.bg2.role.display_name().to_owned()
        }
    }

    fn save_identity(&self, layout: &ManagedLayout) -> Result<ReservedSaveIdentity, StepFailure> {
        reserve_save_identity(
            &SystemDocuments,
            layout,
            self.frozen.effective_display_name(),
            &self.created.install_id,
        )
        .map_err(stage_error)
    }

    /// Stop ends waits for another download or extraction of the same cache entry, which may
    /// belong to a process that hangs or is suspended.
    fn stop_signal(&self) -> StopSignal {
        let controls = self.controls.clone();
        StopSignal::new(move || controls.cancel_requested())
    }

    fn artifact(&self, id: &str) -> Result<&Artifact, StepFailure> {
        self.frozen
            .artifacts
            .get(id)
            .ok_or_else(|| StepFailure::new(format!("frozen artifact {id:?} is missing")))
    }

    /// The download request of a fetched artifact.
    fn download_request(&self, artifact: &Artifact) -> Result<DownloadRequest, StepFailure> {
        let expected_length = artifact.source.expected_length.ok_or_else(|| {
            StepFailure::new(format!(
                "frozen artifact {:?} has no expected archive length",
                artifact.id
            ))
        })?;
        Ok(DownloadRequest {
            request_id: artifact.id.clone(),
            url: download_url(&artifact.source.url),
            expected_length,
            expected_sha256: artifact.source.sha256.clone(),
            redirect_hosts: artifact.source.redirect_hosts.clone(),
            max_attempts: DEFAULT_DOWNLOAD_ATTEMPTS,
            route: DownloadRoute::for_source(&artifact.source).map_err(step_error)?,
        })
    }

    /// Acquires an artifact and records its first acquisition, or checks a later one against
    /// that record.
    fn acquire_archive(
        &self,
        artifact: &Artifact,
    ) -> Result<(PathBuf, ArtifactReceipt), AcquisitionFailure> {
        let first = self.load_named_evidence::<ArtifactReceipt>("artifacts", &artifact.id)?;
        let fetched = self.fetch_archive(artifact, first.as_ref(), None)?;
        Ok(self.record_acquisition(artifact, first, fetched)?)
    }

    /// Gets an artifact's archive into the download folder, without recording anything. With
    /// `authorized`, only exactly that changed file, or the reviewed archive, is accepted:
    /// the file a player accepted, which the download folder may have lost.
    fn fetch_archive(
        &self,
        artifact: &Artifact,
        first: Option<&ArtifactReceipt>,
        authorized: Option<AuthorizedContent>,
    ) -> Result<FetchedArchive, AcquisitionFailure> {
        let expected_length = artifact.source.expected_length.ok_or_else(|| {
            StepFailure::new(format!(
                "frozen artifact {:?} has no expected archive length",
                artifact.id
            ))
        })?;
        let mut unreviewed_hosts = Vec::new();
        let mut hosts = Vec::new();
        let (archive_path, original_url, final_url, length, sha256, cache_outcome, difference) =
            match artifact.acquisition {
                AcquisitionPolicy::FetchOnly | AcquisitionPolicy::BundlePermitted => {
                    let request = self.download_request(artifact)?;
                    // Once this campaign accepted a changed download, every later step uses
                    // exactly that file again, even if the link has changed once more.
                    // Only that file is accepted from its link then, from whichever host it was
                    // accepted from, so that a lost download folder can be filled again.
                    let authorized = match authorized {
                        Some(authorized) => Some(authorized),
                        None => first
                            .filter(|first| first.served_difference.is_some())
                            .map(|first| AuthorizedContent::new(first.length, &first.sha256))
                            .transpose()
                            .map_err(step_error)?,
                    };
                    let accepted = authorized.map(|authorized| AcceptedContent {
                        length: authorized.length(),
                        sha256: authorized.sha256(),
                    });
                    let rules = ServedRules {
                        format: archive_format(artifact),
                        // A changed program that runs every mod comes only from where it was
                        // reviewed.
                        redirects: if artifact.tool.is_some() {
                            ServedRedirects::ReviewedHostsForChanges
                        } else {
                            ServedRedirects::AnyHttpsHost
                        },
                        limits: reviewed_limits(artifact).for_served_archive(),
                        authorized,
                    };
                    let served = ArtifactCache::open(&self.created.cache_root)
                        .and_then(|cache| {
                            cache.acquire_as_served(
                                &request,
                                accepted.as_ref(),
                                rules,
                                self.sink,
                                &self.stop_signal(),
                            )
                        })
                        .map_err(|error| {
                            if download_unavailable(&error) {
                                AcquisitionFailure::Unavailable(error)
                            } else {
                                AcquisitionFailure::Step(step_error(error))
                            }
                        })?;
                    let matches_pin = served.matches_pin(&request);
                    let acquired = served.artifact;
                    if let Some(repair) = &acquired.repaired {
                        self.record_cache_repair(
                            CacheRepairKind::Download,
                            &artifact.id,
                            &acquired.metadata.sha256,
                            repair,
                        )?;
                    }
                    let outcome = match acquired.disposition {
                        CacheDisposition::Hit => ArtifactCacheOutcome::Hit,
                        CacheDisposition::Downloaded => ArtifactCacheOutcome::Downloaded,
                    };
                    unreviewed_hosts = served.unreviewed_hosts;
                    hosts = served.hosts;
                    let difference = (!matches_pin).then(|| ServedDifference {
                        reviewed: DownloadIdentity {
                            filename: artifact.source.expected_filename.clone(),
                            length: expected_length,
                            sha256: artifact.source.sha256.to_ascii_lowercase(),
                        },
                        served: DownloadIdentity {
                            filename: served.served_filename,
                            length: acquired.metadata.length,
                            sha256: acquired.metadata.sha256.clone(),
                        },
                        unreviewed_hosts: unreviewed_hosts.clone(),
                    });
                    (
                        acquired.archive_path,
                        acquired.metadata.original_url,
                        acquired.metadata.final_url,
                        acquired.metadata.length,
                        acquired.metadata.sha256,
                        outcome,
                        difference,
                    )
                }
                AcquisitionPolicy::ManualUserSupplied => {
                    let filename =
                        artifact
                            .source
                            .expected_filename
                            .as_deref()
                            .ok_or_else(|| {
                                StepFailure::new(format!(
                                    "manual artifact {:?} has no exact expected filename",
                                    artifact.id
                                ))
                            })?;
                    if Path::new(filename).components().count() != 1 {
                        return Err(StepFailure::new(format!(
                            "manual artifact {:?} has an unsafe expected filename",
                            artifact.id
                        ))
                        .into());
                    }
                    let drop_dir = self.created.cache_root.join("manual");
                    ensure_directories(&drop_dir)?;
                    let path = drop_dir.join(filename);
                    if artifact.tool.is_none() && first.is_none() && authorized.is_none() {
                        if let Err(source) = fs::symlink_metadata(&path) {
                            if source.kind() == std::io::ErrorKind::NotFound {
                                return Err(AcquisitionFailure::Unavailable(AcquireError::Io {
                                    action: "find the supplied mod archive",
                                    path,
                                    source,
                                }));
                            }
                        }
                    }
                    if !path.is_file() {
                        self.sink.emit(EngineEvent::ManualDownloadNeeded {
                            mod_id: artifact.id.clone(),
                            page: artifact.source.url.clone(),
                            expected_sha256: artifact.source.sha256.clone(),
                            drop_dir: drop_dir.display().to_string(),
                        });
                    }
                    // The player chose this file. A newer or different one than the reviewed
                    // archive is installed and recorded under its own checksum, as a newer file
                    // under a mod's official link is; it is unpacked with the rules for served
                    // archives. Once recorded, only that file is used again.
                    let chosen = inspect_manual_archive(&path).map_err(step_error)?;
                    let reviewed = chosen.sha256.eq_ignore_ascii_case(&artifact.source.sha256)
                        && chosen.length == expected_length;
                    let recorded = authorized
                        .map(|authorized| (authorized.length(), authorized.sha256()))
                        .or_else(|| {
                            first
                                .filter(|first| first.served_difference.is_some())
                                .map(|first| (first.length, first.sha256.clone()))
                        });
                    if let Some((length, sha256)) = &recorded {
                        if chosen.length != *length || !chosen.sha256.eq_ignore_ascii_case(sha256) {
                            return Err(StepFailure::new(format!(
                                "the file chosen for {} changed after this installation recorded it; choose the recorded file ({length} bytes, SHA-256 {sha256}) again, or start a new installation",
                                artifact.name
                            ))
                            .into());
                        }
                    }
                    if !reviewed && chosen.length > served_length_limit(expected_length) {
                        return Err(StepFailure::new(format!(
                            "the file chosen for {} has {} bytes, more than a newer version of it may have",
                            artifact.name, chosen.length
                        ))
                        .into());
                    }
                    let difference = (!reviewed).then(|| ServedDifference {
                        reviewed: DownloadIdentity {
                            filename: artifact.source.expected_filename.clone(),
                            length: expected_length,
                            sha256: artifact.source.sha256.to_ascii_lowercase(),
                        },
                        served: DownloadIdentity {
                            filename: Some(filename.to_owned()),
                            length: chosen.length,
                            sha256: chosen.sha256.clone(),
                        },
                        unreviewed_hosts: Vec::new(),
                    });
                    (
                        chosen.path,
                        artifact.source.url.clone(),
                        artifact.source.url.clone(),
                        chosen.length,
                        chosen.sha256,
                        ArtifactCacheOutcome::Manual,
                        difference,
                    )
                }
                AcquisitionPolicy::Blocked => {
                    return Err(StepFailure::new(format!(
                        "frozen artifact {:?} is blocked and cannot be acquired",
                        artifact.id
                    ))
                    .into())
                }
            };
        Ok(FetchedArchive {
            path: archive_path,
            receipt: ArtifactReceipt {
                id: artifact.id.clone(),
                version: artifact.version.clone(),
                original_url,
                final_url,
                length,
                sha256,
                cache_outcome,
                served_difference: difference,
            },
            hosts,
            unreviewed_hosts,
        })
    }

    /// Records the first acquisition of an artifact and reports a changed download, or checks
    /// a later acquisition against the first one, which stays the record.
    fn record_acquisition(
        &self,
        artifact: &Artifact,
        first: Option<ArtifactReceipt>,
        fetched: FetchedArchive,
    ) -> Result<(PathBuf, ArtifactReceipt), StepFailure> {
        let FetchedArchive {
            path: archive_path,
            receipt: mut observed_receipt,
            unreviewed_hosts,
            ..
        } = fetched;
        let receipt = match first {
            Some(first) => {
                // Only a transfer sees the served file name and redirects, so a later cache
                // hit of the same changed file keeps the first record's description of it.
                if observed_receipt.served_difference.is_some()
                    && first.served_difference.is_some()
                    && observed_receipt.length == first.length
                    && observed_receipt.sha256 == first.sha256
                {
                    observed_receipt
                        .served_difference
                        .clone_from(&first.served_difference);
                }
                match retain_first_acquisition_receipt(&first, &observed_receipt)? {
                    LaterAcquisition::Identical => {}
                    LaterAcquisition::Reacquired => {
                        self.record_artifact_reacquisition(&observed_receipt)?;
                    }
                }
                first
            }
            None => {
                self.persist_named_evidence("artifacts", &artifact.id, &observed_receipt)?;
                self.report_served_download(artifact, &observed_receipt, &unreviewed_hosts);
                observed_receipt
            }
        };
        Ok((archive_path, receipt))
    }

    /// Tells the player, in the installation log, that a download differed from its reviewed
    /// pin or came from a host the recipe did not review. The receipt records the same.
    fn report_served_download(
        &self,
        artifact: &Artifact,
        receipt: &ArtifactReceipt,
        unreviewed_hosts: &[String],
    ) {
        let host = final_host(&receipt.final_url);
        let mut line = match &receipt.served_difference {
            Some(difference) if artifact.acquisition == AcquisitionPolicy::ManualUserSupplied => {
                format!(
                    "The file you chose for {} {} is newer or different than the reviewed version. \
                     Reviewed: {}. Installing the file you chose: {}.",
                    artifact.name,
                    artifact.version,
                    describe_download(&difference.reviewed),
                    describe_download(&difference.served),
                )
            }
            Some(difference) => format!(
                "The download of {} {} is newer or different than the reviewed version. \
                 Reviewed: {}. Installing what its official link serves: {}, from {host}.",
                artifact.name,
                artifact.version,
                describe_download(&difference.reviewed),
                describe_download(&difference.served),
            ),
            None if !unreviewed_hosts.is_empty() => format!(
                "The download of {} {} came from {host}, a host the recipe did not review; \
                 the file is the reviewed version.",
                artifact.name, artifact.version
            ),
            None => return,
        };
        if !unreviewed_hosts.is_empty() {
            line.push_str(&format!(
                " Its link redirected to hosts the recipe did not review: {}.",
                unreviewed_hosts.join(", ")
            ));
        }
        self.sink.emit(EngineEvent::ConsoleLine {
            step_id: format!("acquire:{}", artifact.id),
            stream: crate::events::Stream::Stdout,
            line,
        });
    }

    /// Unpacks an acquired archive. A changed download is unpacked with the rules for served
    /// archives: generous limits and a payload that may sit in a different folder.
    fn extract(&self, artifact: &Artifact) -> Result<ExtractedArtifact, StepFailure> {
        self.extract_checked(artifact).map_err(|error| match error {
            ExtractionFailure::Step(failure) => failure,
            ExtractionFailure::Unusable(error) => step_error(error),
        })
    }

    fn extract_checked(&self, artifact: &Artifact) -> Result<ExtractedArtifact, ExtractionFailure> {
        let (archive, receipt) =
            self.acquire_archive(artifact)
                .map_err(|failure| match failure {
                    AcquisitionFailure::Step(failure) => ExtractionFailure::Step(failure),
                    // Unpacking follows the artifact's acquisition step, so a link that now serves
                    // nothing usable can no longer leave the mod out; it stops this step.
                    AcquisitionFailure::Unavailable(error) => {
                        ExtractionFailure::Step(step_error(error))
                    }
                })?;
        self.extract_from(artifact, &archive, &receipt)
    }

    /// Unpacks `archive`, acquired for `artifact` as `receipt` describes.
    fn extract_from(
        &self,
        artifact: &Artifact,
        archive: &Path,
        receipt: &ArtifactReceipt,
    ) -> Result<ExtractedArtifact, ExtractionFailure> {
        let reviewed_limits = reviewed_limits(artifact);
        let served = receipt.served_difference.is_some();
        let requirements = ArchiveRequirements {
            artifact_sha256: if served {
                receipt.sha256.clone()
            } else {
                artifact.source.sha256.clone()
            },
            format: archive_format(artifact),
            expected_roots: artifact.archive.publish_roots.clone(),
            expected_tp2_paths: artifact.archive.tp2_paths.clone(),
            limits: if served {
                reviewed_limits.for_served_archive()
            } else {
                reviewed_limits
            },
            mode: ArchiveMode::Public,
        };
        let extraction_cache = self.created.cache_root.join("extracted");
        let extracted = if served {
            extract_served_archive(
                archive,
                &extraction_cache,
                &requirements,
                &self.stop_signal(),
            )
        } else {
            extract_archive_with_stop(
                archive,
                &extraction_cache,
                &requirements,
                &self.stop_signal(),
            )
        };
        let (extracted, repair) = extracted.map_err(|error| {
            if served && archive_content_error(&error) {
                ExtractionFailure::Unusable(error)
            } else {
                ExtractionFailure::Step(step_error(error))
            }
        })?;
        if let Some(repair) = &repair {
            self.record_cache_repair(
                CacheRepairKind::Extraction,
                &artifact.id,
                &extracted.artifact_sha256,
                repair,
            )?;
        }
        // The root rule describes the reviewed archive; a served archive may have gained or
        // lost a wrapper folder, which its own layout rule already resolved unambiguously.
        let wrapper_ok = served
            || match artifact.archive.root_rule {
                ArchiveRootRule::Direct => extracted.wrapper_directory.is_none(),
                ArchiveRootRule::SingleWrapper => extracted.wrapper_directory.is_some(),
                ArchiveRootRule::DirectOrSingleWrapper => true,
            };
        if !wrapper_ok {
            return Err(StepFailure::new(format!(
                "artifact {:?} archive root differs from its frozen root rule",
                artifact.id
            ))
            .into());
        }
        Ok(extracted)
    }

    fn run_tool(&self, run: &PlannedRun) -> Result<VerifiedWeidu, StepFailure> {
        #[cfg(any(debug_assertions, feature = "test-hooks"))]
        if std::env::var("CHRIZ_BG_COLLECTION_TEST_FAIL_TOOL")
            .ok()
            .as_deref()
            == Some(run.run_id.as_str())
        {
            return Err(StepFailure::new(
                "simulated failure to get the WeiDU executable",
            ));
        }
        self.verified_tool(&run.weidu_artifact_id)
    }

    fn verified_tool(&self, id: &str) -> Result<VerifiedWeidu, StepFailure> {
        let artifact = self.artifact(id)?;
        let contract = tool_contract(artifact)?;
        let extracted = self.extract(artifact)?;
        let served = self
            .load_named_evidence::<ArtifactReceipt>("artifacts", &artifact.id)?
            .is_some_and(|receipt| receipt.served_difference.is_some());
        let (verified, receipt) =
            check_tool(artifact, contract, &extracted, served).map_err(|error| {
                if served {
                    unusable_changed_tool(id, &error)
                } else {
                    step_error(error)
                }
            })?;
        self.persist_named_evidence("tools", &artifact.id, &receipt)?;
        Ok(verified)
    }

    /// Acquires and records the archive served by the official link. Changed archives
    /// are unpacked before staging; unusable mods leave only their dependency closure out.
    /// An explicit command-line answer remains authoritative. Recorded acquisitions remain
    /// fixed for the running campaign so a resumed run cannot mix two archives.
    fn acquire_payload(
        &self,
        artifact: &Artifact,
    ) -> Result<AcquisitionOutcome, AcquisitionFailure> {
        if self
            .load_named_evidence::<ArtifactReceipt>("artifacts", &artifact.id)?
            .is_some()
        {
            // A resumed step: the recorded file is the one to use.
            let (archive, receipt) = self.acquire_archive(artifact)?;
            let Some(difference) = &receipt.served_difference else {
                return Ok(AcquisitionOutcome::Ready);
            };
            return match self.extract_from(artifact, &archive, &receipt) {
                Ok(_) => Ok(AcquisitionOutcome::Ready),
                Err(ExtractionFailure::Unusable(error)) => {
                    if matches!(error, AcquireError::CorruptArchiveData { .. }) {
                        self.discard_download(artifact, &receipt.sha256)?;
                    }
                    Ok(AcquisitionOutcome::LeaveOut {
                        reason: UnusableDownload {
                            served: difference.served.clone(),
                            error,
                            attempts: None,
                        }
                        .reason(),
                    })
                }
                Err(ExtractionFailure::Step(failure)) => Err(failure.into()),
            };
        }
        match self.first_acquisition(artifact)? {
            FirstAcquisition::Reviewed(fetched) => {
                self.record_acquisition(artifact, None, fetched)?;
                Ok(AcquisitionOutcome::Ready)
            }
            // A changed archive from the same official link is installed and recorded.
            // first_acquisition already checked its archive structure and extraction safety.
            FirstAcquisition::Changed(fetched, _) => {
                if self
                    .preset_answers
                    .get(QuestionKind::ChangedDownload)
                    .is_some_and(|answer| answer != Answer::Yes)
                {
                    return Ok(AcquisitionOutcome::Ask {
                        kind: QuestionKind::ChangedDownload,
                        served: served_download(&fetched),
                    });
                }
                self.record_acquisition(artifact, None, fetched)?;
                Ok(AcquisitionOutcome::Ready)
            }
            FirstAcquisition::Unusable(unusable) => Ok(AcquisitionOutcome::LeaveOut {
                reason: unusable.reason(),
            }),
        }
    }

    /// Records exactly the changed file that the player accepted in `question`: from the
    /// download folder, or downloaded again when the folder lost it, accepting only the same
    /// length and SHA-256. A tool's program is checked again as a changed tool. When the
    /// reviewed archive is in the download folder now, or its link serves it again, the
    /// question no longer applies.
    fn acquire_answered_file(
        &self,
        artifact: &Artifact,
        question: &Question,
    ) -> Result<AnsweredAcquisition, StepFailure> {
        let served = question.served.as_ref().ok_or_else(|| {
            StepFailure::new(format!(
                "the question about {} names no served file",
                artifact.id
            ))
        })?;
        // An earlier run of this answered step may have recorded the file already.
        if let Some(first) =
            self.load_named_evidence::<ArtifactReceipt>("artifacts", &artifact.id)?
        {
            if first.length != served.length || !first.sha256.eq_ignore_ascii_case(&served.sha256) {
                return Err(StepFailure::new(format!(
                    "the download recorded for {} differs from the one the player accepted",
                    artifact.id
                )));
            }
            if artifact.tool.is_some() {
                self.verified_tool(&artifact.id)?;
            }
            return Ok(AnsweredAcquisition::Accepted);
        }
        if self.cached_reviewed_archive(artifact)?.is_some() {
            return Ok(AnsweredAcquisition::Withdrawn {
                why: format!(
                    "the reviewed version of {} is in the download folder now",
                    artifact.name
                ),
            });
        }
        let authorized =
            AuthorizedContent::new(served.length, &served.sha256).map_err(step_error)?;
        let fetched = match self.fetch_archive(artifact, None, Some(authorized)) {
            Ok(fetched) => fetched,
            Err(AcquisitionFailure::Unavailable(error)) => {
                return Ok(AnsweredAcquisition::LinkChanged {
                    detail: format!(
                        "The download of {} that you accepted is no longer in the download folder, and its link changed again: {}. The next attempt asks again.",
                        artifact.name,
                        unavailable_reason(&error).detail
                    ),
                })
            }
            Err(AcquisitionFailure::Step(failure)) => return Err(failure),
        };
        if fetched.receipt.served_difference.is_none() {
            return Ok(AnsweredAcquisition::Withdrawn {
                why: format!(
                    "the link of {} serves the reviewed version again",
                    artifact.name
                ),
            });
        }
        // The same bytes: the record describes them as the player saw them.
        let mut fetched = fetched;
        fetched.receipt.final_url.clone_from(&served.final_url);
        if let Some(difference) = fetched.receipt.served_difference.as_mut() {
            difference.served.filename.clone_from(&served.filename);
            difference
                .unreviewed_hosts
                .clone_from(&served.unreviewed_hosts);
        }
        fetched.hosts.clone_from(&served.hosts);
        fetched
            .unreviewed_hosts
            .clone_from(&served.unreviewed_hosts);
        let extracted = self
            .extract_from(artifact, &fetched.path, &fetched.receipt)
            .map_err(|failure| match failure {
                ExtractionFailure::Step(failure) => failure,
                ExtractionFailure::Unusable(error) => StepFailure::new(format!(
                    "the accepted download of {} cannot be unpacked any more: {error}",
                    artifact.name
                )),
            })?;
        match &artifact.tool {
            Some(contract) => {
                let (_, tool) = check_tool(artifact, contract, &extracted, true)
                    .map_err(|error| unusable_changed_tool(&artifact.id, &error))?;
                self.record_acquisition(artifact, None, fetched)?;
                #[cfg(any(debug_assertions, feature = "test-hooks"))]
                exit_after_accepted_for_test(&artifact.id);
                self.persist_named_evidence("tools", &artifact.id, &tool)?;
            }
            None => {
                self.record_acquisition(artifact, None, fetched)?;
                #[cfg(any(debug_assertions, feature = "test-hooks"))]
                exit_after_accepted_for_test(&artifact.id);
            }
        }
        Ok(AnsweredAcquisition::Accepted)
    }

    /// Gets an artifact's archive for its first acquisition, unpacking a changed download, and
    /// records nothing. A changed archive whose data turns out damaged is removed from the
    /// download folder and asked for again with the usual waits, as an answer without a usable
    /// file is: the link may serve an intact copy next time. When no attempt is left, or the
    /// archive cannot be used for another reason, it is [`FirstAcquisition::Unusable`].
    fn first_acquisition(
        &self,
        artifact: &Artifact,
    ) -> Result<FirstAcquisition, AcquisitionFailure> {
        let mut attempt = 1;
        loop {
            let fetched = self.fetch_archive(artifact, None, None)?;
            let Some(difference) = fetched.receipt.served_difference.clone() else {
                return Ok(FirstAcquisition::Reviewed(fetched));
            };
            match self.extract_from(artifact, &fetched.path, &fetched.receipt) {
                Ok(extracted) => return Ok(FirstAcquisition::Changed(fetched, extracted)),
                Err(ExtractionFailure::Unusable(
                    error @ AcquireError::CorruptArchiveData { .. },
                )) => {
                    self.discard_download(artifact, &fetched.receipt.sha256)?;
                    if attempt >= DEFAULT_DOWNLOAD_ATTEMPTS {
                        return Ok(FirstAcquisition::Unusable(UnusableDownload {
                            served: difference.served,
                            error,
                            attempts: Some(attempt),
                        }));
                    }
                    announce_and_wait_before_asking_again(
                        &artifact.id,
                        &format!("its archive is damaged ({error})"),
                        attempt,
                        DEFAULT_DOWNLOAD_ATTEMPTS,
                        self.sink,
                    );
                    attempt += 1;
                }
                Err(ExtractionFailure::Unusable(error)) => {
                    return Ok(FirstAcquisition::Unusable(UnusableDownload {
                        served: difference.served,
                        error,
                        attempts: None,
                    }))
                }
                Err(ExtractionFailure::Step(failure)) => return Err(failure.into()),
            }
        }
    }

    /// Removes a changed download whose archive data is damaged from the download folder, so
    /// that no later attempt or installation is given that file again.
    fn discard_download(&self, artifact: &Artifact, sha256: &str) -> Result<(), StepFailure> {
        let request = self.download_request(artifact)?;
        ArtifactCache::open(&self.created.cache_root)
            .and_then(|cache| cache.discard(&request, sha256, &self.stop_signal()))
            .map_err(step_error)
    }

    /// Acquires an installer tool. A changed download whose WeiDU program passed the checks
    /// for a changed tool is asked about, and recorded only once the player accepted it, so
    /// that a resumed campaign asks its link again instead of keeping a program nobody
    /// accepted. When a changed download cannot be used but the download folder holds the
    /// reviewed archive by now, as when another installation finished downloading it
    /// meanwhile, the reviewed tool is used. A changed tool from a host the recipe did not
    /// review, without a reviewed one to use instead, is asked about too: its file is not
    /// kept, so the answer "use it" downloads it again ([`Self::acquire_answered_file`]).
    fn acquire_tool(&self, artifact: &Artifact) -> Result<AcquisitionOutcome, AcquisitionFailure> {
        let contract = tool_contract(artifact)?;
        let first = self.load_named_evidence::<ArtifactReceipt>("artifacts", &artifact.id)?;
        if first.is_some() {
            let (_, receipt) = self.acquire_archive(artifact)?;
            if receipt.served_difference.is_some() {
                self.verified_tool(&artifact.id)?;
            }
            return Ok(AcquisitionOutcome::Ready);
        }
        let acquisition = match self.first_acquisition(artifact) {
            Ok(acquisition) => acquisition,
            Err(AcquisitionFailure::Unavailable(error)) => {
                if self.use_cached_reviewed_tool(artifact, &unavailable_reason(&error).detail)? {
                    return Ok(AcquisitionOutcome::Ready);
                }
                if let AcquireError::UnreviewedSource(refused) = error {
                    let refused = *refused;
                    return Ok(AcquisitionOutcome::Ask {
                        kind: QuestionKind::UnreviewedTool,
                        served: ServedDownload {
                            filename: refused.filename,
                            length: refused.length,
                            sha256: refused.sha256.to_ascii_lowercase(),
                            link: refused.url,
                            final_url: refused.final_url,
                            hosts: refused.hosts,
                            unreviewed_hosts: refused.unreviewed_hosts,
                        },
                    });
                }
                return Err(AcquisitionFailure::Unavailable(error));
            }
            Err(failure) => return Err(failure),
        };
        let problem = match acquisition {
            FirstAcquisition::Reviewed(fetched) => {
                self.record_acquisition(artifact, None, fetched)?;
                return Ok(AcquisitionOutcome::Ready);
            }
            FirstAcquisition::Changed(fetched, extracted) => {
                match check_tool(artifact, contract, &extracted, true) {
                    Ok(_) => {
                        return Ok(AcquisitionOutcome::Ask {
                            kind: QuestionKind::ChangedDownload,
                            served: served_download(&fetched),
                        });
                    }
                    Err(error) => error.to_string(),
                }
            }
            FirstAcquisition::Unusable(unusable) => unusable.problem(),
        };
        let reason = format!(
            "it is newer or different than the reviewed version, and its WeiDU program does not work: {problem}"
        );
        if !self.use_cached_reviewed_tool(artifact, &reason)? {
            return Err(unusable_changed_tool(&artifact.id, &problem).into());
        }
        Ok(AcquisitionOutcome::Ready)
    }

    /// Records the reviewed archive of `artifact` from the download folder instead of a changed
    /// download that cannot be used for `reason`, and says so. `false` when the folder does not
    /// hold it.
    fn use_cached_reviewed_tool(
        &self,
        artifact: &Artifact,
        reason: &str,
    ) -> Result<bool, StepFailure> {
        let Some(reviewed) = self.cached_reviewed_archive(artifact)? else {
            return Ok(false);
        };
        self.sink.emit(EngineEvent::ConsoleLine {
            step_id: format!("acquire:{}", artifact.id),
            stream: crate::events::Stream::Stdout,
            line: format!(
                "The download of {} {} cannot be used: {reason}. Using the reviewed {} from the \
                 download folder instead.",
                artifact.name, artifact.version, artifact.name
            ),
        });
        self.record_acquisition(artifact, None, reviewed)?;
        Ok(true)
    }

    /// The reviewed archive of a fetched artifact when the download folder holds it, without
    /// asking its link.
    fn cached_reviewed_archive(
        &self,
        artifact: &Artifact,
    ) -> Result<Option<FetchedArchive>, StepFailure> {
        let request = self.download_request(artifact)?;
        let Some(acquired) = ArtifactCache::open(&self.created.cache_root)
            .and_then(|cache| cache.cached(&request, &self.stop_signal()))
            .map_err(step_error)?
        else {
            return Ok(None);
        };
        if let Some(repair) = &acquired.repaired {
            self.record_cache_repair(
                CacheRepairKind::Download,
                &artifact.id,
                &acquired.metadata.sha256,
                repair,
            )?;
        }
        Ok(Some(FetchedArchive {
            path: acquired.archive_path,
            receipt: ArtifactReceipt {
                id: artifact.id.clone(),
                version: artifact.version.clone(),
                original_url: acquired.metadata.original_url,
                final_url: acquired.metadata.final_url,
                length: acquired.metadata.length,
                sha256: acquired.metadata.sha256,
                cache_outcome: ArtifactCacheOutcome::Hit,
                served_difference: None,
            },
            hosts: Vec::new(),
            unreviewed_hosts: Vec::new(),
        }))
    }

    fn target_root(&self, target: GameRoot) -> Result<&Path, StepFailure> {
        match target {
            GameRoot::Bg1 => self.created.staged_bg1.as_deref().ok_or_else(|| {
                StepFailure::new("this installation stages no Baldur's Gate: Enhanced Edition copy")
            }),
            GameRoot::Bg2 => Ok(&self.created.staged_bg2),
        }
    }

    fn evidence_root(&self) -> PathBuf {
        self.created
            .managed_root
            .join(STATE_DIRECTORY)
            .join(EVIDENCE_DIRECTORY)
    }

    fn named_evidence_path(
        &self,
        category: impl AsRef<Path>,
        id: &str,
    ) -> Result<PathBuf, StepFailure> {
        validate_cli_identifier(id, "evidence id").map_err(StepFailure::new)?;
        let directory =
            contained_evidence_directory(&self.created.managed_root, category.as_ref(), true)
                .map_err(StepFailure::new)?
                .ok_or_else(|| StepFailure::new("the installation has no state folder"))?;
        Ok(directory.join(format!("{id}.json")))
    }

    /// Records named evidence once, complete or not at all, so that an interruption never
    /// leaves a half-written record that would stop every resume, and only inside this
    /// installation's evidence folder ([`publish_contained_json`]).
    fn persist_named_evidence<T: Serialize>(
        &self,
        category: impl AsRef<Path>,
        id: &str,
        value: &T,
    ) -> Result<(), StepFailure> {
        publish_contained_json(
            &self.named_evidence_path(category, id)?,
            value,
            &self.evidence_root(),
        )
    }

    /// [`Self::persist_named_evidence`] for a record whose absence has a meaning, such as that a
    /// step has not begun to write.
    fn publish_named_evidence_once<T: Serialize>(
        &self,
        category: impl AsRef<Path>,
        id: &str,
        value: &T,
    ) -> Result<(), StepFailure> {
        self.persist_named_evidence(category, id, value)
    }

    fn load_named_evidence<T: for<'de> Deserialize<'de>>(
        &self,
        category: impl AsRef<Path>,
        id: &str,
    ) -> Result<Option<T>, StepFailure> {
        read_contained_json(
            &self.named_evidence_path(category, id)?,
            &self.evidence_root(),
        )
    }

    /// Keep the provenance of a later acquisition that was accepted against, but differs
    /// from, the write-once first acquisition evidence (for example a new single-use signed
    /// redirect URL after the download cache was lost). The first evidence stays the receipt
    /// of record; each distinct observation is stored once, named by its own digest, so
    /// repeated identical observations are idempotent.
    fn record_artifact_reacquisition(&self, observed: &ArtifactReceipt) -> Result<(), StepFailure> {
        validate_cli_identifier(&observed.id, "artifact id").map_err(StepFailure::new)?;
        let digest = sha256_bytes(&serde_json::to_vec(observed).map_err(step_error)?);
        self.persist_named_evidence(
            Path::new(ARTIFACT_REACQUISITIONS_EVIDENCE).join(&observed.id),
            &digest,
            observed,
        )
    }

    /// Keep a record of a damaged download or extraction cache entry that was set aside and
    /// rebuilt from the verified archive, so a later diagnosis can see it happened. Each
    /// distinct record is stored once, named by its own digest.
    fn record_cache_repair(
        &self,
        cache: CacheRepairKind,
        artifact_id: &str,
        artifact_sha256: &str,
        repair: &CacheRepair,
    ) -> Result<(), StepFailure> {
        validate_cli_identifier(artifact_id, "artifact id").map_err(StepFailure::new)?;
        let record = CacheRepairRecord {
            cache,
            artifact_id,
            artifact_sha256,
            reason: &repair.reason,
        };
        let digest = sha256_bytes(&serde_json::to_vec(&record).map_err(step_error)?);
        self.persist_named_evidence(
            Path::new(CACHE_REPAIRS_EVIDENCE).join(artifact_id),
            &digest,
            &record,
        )
    }

    /// The folder of the attempt records of `run_id`: every folder on the way a direct folder
    /// of this installation ([`contained_evidence_directory`]); `None` without `create` when it
    /// does not exist.
    fn run_evidence_directory(
        &self,
        run_id: &str,
        create: bool,
    ) -> Result<Option<PathBuf>, StepFailure> {
        validate_cli_identifier(run_id, "run id").map_err(StepFailure::new)?;
        contained_evidence_directory(
            &self.created.managed_root,
            &Path::new("runs").join(run_id),
            create,
        )
        .map_err(StepFailure::new)
    }

    fn run_attempt_path(&self, run_id: &str, attempt: u32) -> Result<PathBuf, StepFailure> {
        if attempt == 0 {
            return Err(StepFailure::new("run attempt number must be positive"));
        }
        let directory = self
            .run_evidence_directory(run_id, true)?
            .ok_or_else(|| StepFailure::new("the installation has no state folder"))?;
        Ok(directory.join(format!("attempt-{attempt:04}.json")))
    }

    /// Records one WeiDU attempt once, complete or not at all and only inside this
    /// installation's evidence ([`publish_contained_json`]).
    fn persist_run_attempt(
        &self,
        run_id: &str,
        receipt: &RunAttemptReceipt,
    ) -> Result<(), StepFailure> {
        publish_contained_json(
            &self.run_attempt_path(run_id, receipt.attempt)?,
            receipt,
            &self.evidence_root(),
        )
    }

    /// The record of attempt `attempt` of run `run_id`, when one was published.
    fn published_run_attempt(
        &self,
        run_id: &str,
        attempt: u32,
    ) -> Result<Option<RunAttemptReceipt>, StepFailure> {
        read_optional_json(&self.run_attempt_path(run_id, attempt)?)
    }

    fn load_run_receipt(&self, run: &PlannedRun) -> Result<RunReceipt, StepFailure> {
        let Some(directory) = self.run_evidence_directory(&run.run_id, false)? else {
            return Ok(RunReceipt {
                run_id: run.run_id.clone(),
                target: run.target,
                components: run.components.clone(),
                attempts: Vec::new(),
            });
        };
        let mut paths = fs::read_dir(&directory)
            .map_err(step_error)?
            .map(|entry| entry.map(|entry| entry.path()).map_err(step_error))
            .collect::<Result<Vec<_>, _>>()?;
        paths.sort();
        let mut attempts = Vec::new();
        for path in paths {
            let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                return Err(StepFailure::new(format!(
                    "run evidence filename is not Unicode: {}",
                    path.display()
                )));
            };
            // The temporary file of a record whose publication was interrupted, in exactly the
            // publisher's reserved format; nothing reads it. Every other entry is refused.
            if crate::contained::is_interrupted_publication(&directory, name) {
                continue;
            }
            if !name.starts_with("attempt-") || !name.ends_with(".json") {
                return Err(StepFailure::new(format!(
                    "unexpected run evidence file: {}",
                    path.display()
                )));
            }
            attempts.push(
                read_contained_json(&path, &self.evidence_root())?.ok_or_else(|| {
                    StepFailure::new(format!("{} disappeared while it was read", path.display()))
                })?,
            );
        }
        Ok(RunReceipt {
            run_id: run.run_id.clone(),
            target: run.target,
            components: run.components.clone(),
            attempts,
        })
    }
}

impl<S: EventSink> GuardedCliDependencies<'_, S> {
    /// Proves again, right before a registry write, that the registry folder is still this
    /// collection's own and outside the campaign: a folder replaced by an alias or link while
    /// the campaign ran must not receive its record.
    fn recheck_application_data(&mut self) -> Result<(), StepFailure> {
        let current = match checked_application_data_root(
            &self.frozen.collection,
            &self.created.managed_root,
        ) {
            Ok(current) => current,
            Err(error) => {
                let failure = StepFailure::new(error.to_string());
                // Reported with its own code rather than as a generic campaign error.
                self.placement_error = Some(error);
                return Err(failure);
            }
        };
        if current != self.app_data {
            return Err(StepFailure::new(format!(
                "the application data folder changed from {} to {} during the campaign",
                self.app_data.display(),
                current.display()
            )));
        }
        Ok(())
    }
}

impl<S: EventSink> CampaignRecorder for GuardedCliDependencies<'_, S> {
    fn before_campaign_state(&mut self, _created: &CampaignCreated) -> Result<(), StepFailure> {
        self.recheck_application_data()
    }

    fn record_campaign(&mut self, created: &CampaignCreated) -> Result<(), StepFailure> {
        self.recheck_application_data()?;
        ManagedInstallRegistry::open_or_create(&self.app_data)
            .map(|registry| {
                registry.with_default_display_name(
                    self.frozen.collection.game.default_installation_name(),
                )
            })
            .and_then(|registry| {
                registry.publish_campaign_named(created, self.frozen.effective_display_name())
            })
            .map(|_| ())
            .map_err(step_error)
    }
}

impl<S: EventSink> CampaignPreflight for GuardedCliDependencies<'_, S> {
    fn initial(
        &mut self,
        request: &CampaignRequest,
        replay: &SessionReplay,
    ) -> Result<(), StepFailure> {
        match (&self.current_bg1, &self.frozen.bg1) {
            (Some(current), Some(frozen)) => {
                Self::ensure_source_fresh(current, frozen, "BGEE+SoD")?;
            }
            (None, None) => {}
            _ => {
                return Err(StepFailure::new(
                    "the current BGEE+SoD source does not match the frozen campaign",
                ));
            }
        }
        Self::ensure_source_fresh(&self.current_bg2, &self.frozen.bg2, self.primary_label())?;
        let required_artifacts = self.required_inputs(&request.created.artifact_identities, false);
        let required_tools = self.required_inputs(&request.created.tool_identities, true);
        let staged_copies = self
            .frozen
            .sources()
            .into_iter()
            .try_fold(0_u64, |sum, source| {
                directory_bytes(&source.root).and_then(|bytes| {
                    sum.checked_add(bytes)
                        .ok_or_else(|| StepFailure::new("source game byte count overflowed u64"))
                })
            })?;
        let downloads = request
            .created
            .artifact_identities
            .iter()
            .try_fold(0_u64, |sum, identity| sum.checked_add(identity.length))
            .ok_or_else(|| StepFailure::new("artifact byte count overflowed u64"))?;
        let extraction = request
            .created
            .artifact_identities
            .iter()
            .try_fold(0_u64, |sum, identity| {
                self.frozen
                    .artifacts
                    .get(&identity.id)
                    .and_then(|artifact| {
                        sum.checked_add(artifact.archive.limits.max_total_uncompressed_bytes)
                    })
            })
            .ok_or_else(|| StepFailure::new("archive extraction byte count overflowed u64"))?;
        let subtotal = staged_copies
            .checked_add(downloads)
            .and_then(|sum| sum.checked_add(extraction))
            .ok_or_else(|| StepFailure::new("preflight byte count overflowed u64"))?;
        let report = initial_preflight(&InitialPreflight {
            bg1_source: self.current_bg1.as_ref(),
            bg2_source: &self.current_bg2,
            destination: &request.created.managed_root,
            space: SpaceRequirement {
                staged_copies,
                downloads,
                extraction,
                safety_margin: subtotal / 10,
            },
            frozen_campaign: replay,
            current_plan: &request.plan,
            expected_review_token: "cli-frozen-review",
            presented_review_token: "cli-frozen-review",
            required_artifacts: &required_artifacts,
            required_tools: &required_tools,
        })
        .map_err(|error| StepFailure::new(error.to_string()))?;
        for line in report.warnings {
            self.sink.emit(EngineEvent::ConsoleLine {
                step_id: "preflight".to_owned(),
                stream: crate::events::Stream::Stdout,
                line,
            });
        }
        Ok(())
    }

    fn recheck_before_mutation(&mut self, check: &MutationCheck) -> Result<(), StepFailure> {
        #[cfg(any(debug_assertions, feature = "test-hooks"))]
        if std::env::var("CHRIZ_BG_COLLECTION_TEST_FAIL_RECHECK")
            .ok()
            .as_deref()
            == Some(format!("{}:{}", check.kind.as_str(), check.step_id).as_str())
        {
            let executable = self
                .frozen
                .fallback_executable()
                .map_err(StepFailure::new)?;
            return Err(step_error(
                crate::preflight::PreflightError::TargetProcessRunning {
                    executable: self.target_root(check.target)?.join(executable),
                },
            ));
        }
        if matches!(check.kind, crate::orchestrator::MutationKind::Stage) {
            for source in self.frozen.sources() {
                let current =
                    inspect_frozen_source(&self.frozen.profiles, source).map_err(step_error)?;
                let label = if source.role == GameRole::BgeeSod {
                    "BGEE+SoD"
                } else {
                    source.role.short_label()
                };
                Self::ensure_source_fresh(&current, source, label)?;
            }
            recheck_staging_target_before_mutation(self.target_root(check.target)?, "en_US")
                .map_err(step_error)?;
            return Ok(());
        }
        recheck_target_before_mutation(self.target_root(check.target)?, "en_US").map_err(step_error)
    }
}

impl<S: EventSink> ArtifactAcquirer for GuardedCliDependencies<'_, S> {
    fn acquire(
        &mut self,
        identity: &FrozenIdentity,
        kind: ArtifactKind,
    ) -> Result<AcquisitionOutcome, StepFailure> {
        let artifact = self.artifact(&identity.id)?;
        if artifact.source.expected_length != Some(identity.length)
            || !artifact
                .source
                .sha256
                .eq_ignore_ascii_case(&identity.sha256)
        {
            return Err(StepFailure::new(format!(
                "frozen archive identity for {:?} differs from its executable recipe",
                identity.id
            )));
        }
        if matches!(kind, ArtifactKind::Tool) && artifact.tool.is_none() {
            return Err(StepFailure::new(format!(
                "frozen tool archive {:?} has no executable contract",
                identity.id
            )));
        }
        let acquired = if artifact.tool.is_some() {
            self.acquire_tool(artifact)
        } else {
            self.acquire_payload(artifact)
        };
        match acquired {
            Ok(outcome) => Ok(outcome),
            // The campaign then stops for a tool, or for a part it cannot do without.
            Err(AcquisitionFailure::Unavailable(error)) => Ok(AcquisitionOutcome::LeaveOut {
                reason: unavailable_reason(&error),
            }),
            Err(AcquisitionFailure::Step(failure)) => Err(failure),
        }
    }

    fn artifact_name(&self, artifact_id: &str) -> String {
        frozen_artifact_name(self.frozen, artifact_id)
    }

    fn describe_question(&self, question: &Question) -> String {
        question_summary(self.frozen, question)
    }

    fn decision_answer(
        &mut self,
        decision: &PendingDecision,
    ) -> Result<Option<(Answer, AnswerSource)>, StepFailure> {
        if let Some(record) =
            read_decision_answer(&self.created.managed_root, decision).map_err(StepFailure::new)?
        {
            return Ok(Some((record.answer, AnswerSource::Player)));
        }
        Ok(self
            .preset_answers
            .get(decision.question.kind)
            .or_else(|| {
                decision
                    .question
                    .kind
                    .installer_default(decision.question.artifact_kind)
            })
            .map(|answer| (answer, AnswerSource::Preset)))
    }

    fn reviewed_is_available(
        &mut self,
        identity: &FrozenIdentity,
        _kind: ArtifactKind,
    ) -> Result<bool, StepFailure> {
        let artifact = self.artifact(&identity.id)?;
        if artifact.acquisition == AcquisitionPolicy::ManualUserSupplied {
            return Ok(false);
        }
        Ok(self.cached_reviewed_archive(artifact)?.is_some())
    }

    fn acquire_answered(
        &mut self,
        identity: &FrozenIdentity,
        _kind: ArtifactKind,
        question: &Question,
    ) -> Result<AnsweredAcquisition, StepFailure> {
        let artifact = self.artifact(&identity.id)?;
        self.acquire_answered_file(artifact, question)
    }

    fn plan_without(
        &mut self,
        plan: &InstallPlan,
        left_out: &[String],
    ) -> Result<InstallPlan, StepFailure> {
        let manifest = Manifest {
            root: self
                .created
                .managed_root
                .join(STATE_DIRECTORY)
                .join("recipe"),
            collection: self.frozen.collection.clone(),
            artifacts: self.frozen.artifacts.clone(),
            mods: self.frozen.mods.clone(),
            presets: self.frozen.presets.clone(),
        };
        crate::recipe_view::plan_without_artifacts(
            &manifest,
            &self.frozen.normalized_selection,
            plan,
            &left_out.iter().cloned().collect(),
        )
        .map_err(step_error)
    }

    fn plan_without_parts(
        &mut self,
        plan: &InstallPlan,
        left_out: &[String],
        failed: &[(String, Vec<u32>)],
        in_game: &[(String, Vec<u32>)],
    ) -> Result<InstallPlan, StepFailure> {
        let manifest = Manifest {
            root: self
                .created
                .managed_root
                .join(STATE_DIRECTORY)
                .join("recipe"),
            collection: self.frozen.collection.clone(),
            artifacts: self.frozen.artifacts.clone(),
            mods: self.frozen.mods.clone(),
            presets: self.frozen.presets.clone(),
        };
        let recipe_parts = |planned: &[(String, Vec<u32>)]| {
            let mut parts = BTreeSet::new();
            for (planned_run_id, components) in planned {
                let run_id = crate::recipe_view::recipe_run_id(&manifest, planned_run_id)
                    .ok_or_else(|| {
                        StepFailure::new(format!(
                            "planned run {planned_run_id:?} is not in the frozen recipe"
                        ))
                    })?;
                parts.extend(components.iter().map(|component| ComponentRef {
                    run_id: run_id.clone(),
                    component: *component,
                }));
            }
            Ok::<_, StepFailure>(parts)
        };
        crate::recipe_view::plan_without_parts(
            &manifest,
            &self.frozen.normalized_selection,
            plan,
            &left_out.iter().cloned().collect(),
            &recipe_parts(failed)?,
            &recipe_parts(in_game)?,
        )
        .map_err(step_error)
    }
}

/// Why unpacking a served archive failed: it cannot be used at all, or a retryable step
/// problem such as a full disk or a stop.
enum ExtractionFailure {
    Step(StepFailure),
    Unusable(crate::acquire::AcquireError),
}

impl From<StepFailure> for ExtractionFailure {
    fn from(failure: StepFailure) -> Self {
        Self::Step(failure)
    }
}

/// Archive problems of the file's own content or layout, which a retry of this step cannot fix.
/// Damaged data is among them; a new download may still bring an intact file, which is why the
/// acquisition asks the link again before it leaves the mod out. A failure of this computer,
/// such as a full disk or an unreadable file, is an I/O error and never one of them.
fn archive_content_error(error: &crate::acquire::AcquireError) -> bool {
    matches!(
        error,
        crate::acquire::AcquireError::ArchiveFormat { .. }
            | crate::acquire::AcquireError::UnsafeArchiveEntry { .. }
            | crate::acquire::AcquireError::ArchiveLimitExceeded(_)
            | crate::acquire::AcquireError::CorruptArchiveData { .. }
            | crate::acquire::AcquireError::ArchiveLayout(_)
            | crate::acquire::AcquireError::PublicArchiveRejected(_)
    )
}

/// Why getting an artifact's archive failed: a step problem, such as a full disk, a stop or a
/// lost connection, after which a resume tries again; or an answer of its official link that
/// every attempt of this step got and that the installer cannot use.
enum AcquisitionFailure {
    Step(StepFailure),
    Unavailable(AcquireError),
}

impl From<StepFailure> for AcquisitionFailure {
    fn from(failure: StepFailure) -> Self {
        Self::Step(failure)
    }
}

/// An archive in the download folder, and what the campaign records about it once accepted.
struct FetchedArchive {
    path: PathBuf,
    receipt: ArtifactReceipt,
    /// Every host the download came through; empty without a transfer.
    hosts: Vec<String>,
    unreviewed_hosts: Vec<String>,
}

/// What the link served for `fetched`, a changed download, for a question.
fn served_download(fetched: &FetchedArchive) -> ServedDownload {
    let served = fetched
        .receipt
        .served_difference
        .as_ref()
        .map(|difference| difference.served.filename.clone())
        .unwrap_or_default();
    ServedDownload {
        filename: served,
        length: fetched.receipt.length,
        sha256: fetched.receipt.sha256.to_ascii_lowercase(),
        link: fetched.receipt.original_url.clone(),
        final_url: fetched.receipt.final_url.clone(),
        hosts: fetched.hosts.clone(),
        unreviewed_hosts: fetched.unreviewed_hosts.clone(),
    }
}

/// The first acquisition of a fetched artifact, before anything about it is recorded.
enum FirstAcquisition {
    /// The reviewed archive.
    Reviewed(FetchedArchive),
    /// A changed archive that unpacked.
    Changed(FetchedArchive, ExtractedArtifact),
    /// A changed archive that cannot be installed.
    Unusable(UnusableDownload),
}

/// A changed download that cannot be installed: what its link served, and why.
struct UnusableDownload {
    served: DownloadIdentity,
    error: AcquireError,
    /// For damaged archive data: how many downloads in a row were damaged.
    attempts: Option<u32>,
}

impl UnusableDownload {
    /// Why its mod cannot be installed, for the question, the ledger and the receipt.
    fn reason(&self) -> UnusableReason {
        let kind = match &self.error {
            AcquireError::CorruptArchiveData { entry, .. } => UnusableKind::Damaged {
                entry: Some(entry.clone()),
                attempts: self.attempts.unwrap_or(1),
            },
            other => UnusableKind::Layout {
                message: other.to_string(),
            },
        };
        UnusableReason::new(
            kind,
            format!(
                "its official link now serves a different archive ({}), which cannot be installed: {}",
                describe_download(&self.served),
                self.problem()
            ),
        )
    }

    /// Why the archive cannot be installed.
    fn problem(&self) -> String {
        match self.attempts {
            Some(attempts) => format!(
                "{}; it was still damaged on the last of {attempts} attempts",
                self.error
            ),
            None => self.error.to_string(),
        }
    }
}

fn archive_format(artifact: &Artifact) -> ArchiveFormat {
    match artifact.archive.kind {
        ManifestArchiveKind::Zip => ArchiveFormat::Zip,
        ManifestArchiveKind::Iemod => ArchiveFormat::Iemod,
        ManifestArchiveKind::SelfExtractingRar => ArchiveFormat::SelfExtractingRar,
    }
}

/// The archive limits the recipe reviewed for `artifact`.
fn reviewed_limits(artifact: &Artifact) -> ArchiveLimits {
    ArchiveLimits {
        max_depth: artifact.archive.limits.max_depth,
        max_entries: artifact.archive.limits.max_entries,
        max_entry_uncompressed_bytes: artifact.archive.limits.max_entry_uncompressed_bytes,
        max_total_uncompressed_bytes: artifact.archive.limits.max_total_uncompressed_bytes,
        max_compression_ratio: artifact.archive.limits.max_compression_ratio,
    }
}

fn tool_contract(artifact: &Artifact) -> Result<&crate::manifest::ToolSpec, StepFailure> {
    artifact.tool.as_ref().ok_or_else(|| {
        StepFailure::new(format!(
            "artifact {:?} has no WeiDU executable contract",
            artifact.id
        ))
    })
}

/// Checks the WeiDU program of an unpacked tool archive: against its reviewed contract, or, for
/// a changed download, with the checks for a changed tool. Returns what the receipt records.
fn check_tool(
    artifact: &Artifact,
    contract: &crate::manifest::ToolSpec,
    extracted: &ExtractedArtifact,
    served: bool,
) -> Result<(VerifiedWeidu, WeiDuToolReceipt), crate::weidu::invocation::InvocationError> {
    let executable = extracted.root.join(&contract.executable);
    let (verified, observed) = if served {
        verify_served_tool(&executable, contract)
    } else {
        verify_tool_contract(&executable, contract)
    }?;
    let reviewed = (served
        && (observed.weidu_version != contract.weidu_version
            || observed.length != contract.expected_length
            || !observed.sha256.eq_ignore_ascii_case(&contract.sha256)))
    .then(|| ReviewedTool {
        version: contract.weidu_version.clone(),
        length: contract.expected_length,
        sha256: contract.sha256.to_ascii_lowercase(),
    });
    let receipt = WeiDuToolReceipt {
        id: artifact.id.clone(),
        version: observed.weidu_version,
        length: observed.length,
        sha256: observed.sha256,
        reviewed,
    };
    Ok((verified, receipt))
}

fn unusable_changed_tool(id: &str, problem: &dyn std::fmt::Display) -> StepFailure {
    StepFailure::new(format!(
        "The download of the installer tool {id} is newer or different than the reviewed version, and its WeiDU program cannot be used: {problem}"
    ))
}

/// Answers of an official link that every attempt of a step got and that the installer cannot
/// use: a download it refuses, or no file at all. A mod is then left out. Transport problems,
/// other statuses, a full disk or a stop stop the step instead, so that a resume tries again:
/// they may be the player's connection, a rate limit or a passing server problem.
fn download_unavailable(error: &AcquireError) -> bool {
    matches!(
        error,
        AcquireError::ServedDownloadTooLarge { .. }
            | AcquireError::ServedNotArchive { .. }
            | AcquireError::RedirectDowngrade { .. }
            | AcquireError::UnreviewedRedirect { .. }
            | AcquireError::UnreviewedSource(_)
            | AcquireError::AuthorizedContentChanged { .. }
            | AcquireError::HttpStatus {
                status: 404 | 410,
                ..
            }
    )
}

/// The question, ledger and receipt reason for an official link whose answer cannot be used.
fn unavailable_reason(error: &AcquireError) -> UnusableReason {
    let other = |detail: String| {
        UnusableReason::new(
            UnusableKind::Other {
                message: error.to_string(),
            },
            detail,
        )
    };
    match error {
        AcquireError::ServedDownloadTooLarge { length, limit } => UnusableReason::new(
            UnusableKind::TooLarge {
                announced: *length,
                limit: *limit,
            },
            format!(
                "its official link now serves a download of at least {length} bytes, more than the {limit} bytes the installer accepts for a changed download"
            ),
        ),
        AcquireError::ServedNotArchive { url, problem } => UnusableReason::new(
            UnusableKind::NotArchive {
                problem: problem.clone(),
                attempts: DEFAULT_DOWNLOAD_ATTEMPTS,
            },
            format!(
                "its official link does not serve the archive ({problem}), and still did not on the last of {DEFAULT_DOWNLOAD_ATTEMPTS} attempts; the last answer came from {}",
                final_host(url)
            ),
        ),
        AcquireError::HttpStatus { url, status } => UnusableReason::new(
            UnusableKind::HttpStatus {
                status: *status,
                attempts: DEFAULT_DOWNLOAD_ATTEMPTS,
            },
            format!(
                "its official link answers HTTP {status} (no such file) from {}, and still did on the last of {DEFAULT_DOWNLOAD_ATTEMPTS} attempts",
                final_host(url)
            ),
        ),
        AcquireError::RedirectDowngrade { to, .. } => UnusableReason::new(
            UnusableKind::Downgrade,
            format!(
                "its official link redirects to plain HTTP ({}), which the installer never follows",
                final_host(to)
            ),
        ),
        AcquireError::UnreviewedRedirect { to, .. } => other(format!(
            "its official link now serves a different file from {}, a host the recipe did not review for it",
            final_host(to)
        )),
        AcquireError::UnreviewedSource(refused) => other(format!(
            "its official link now serves a different file ({} bytes, SHA-256 {}), at least in part through {}, which the recipe did not review for it",
            refused.length,
            refused.sha256,
            refused.unreviewed_hosts.join(", ")
        )),
        AcquireError::AuthorizedContentChanged { length, sha256, .. } => other(format!(
            "its official link now serves yet another file ({length} bytes, SHA-256 {sha256})"
        )),
        AcquireError::Io { action: "find the supplied mod archive", .. } =>
            other("the mod's manually supplied archive is missing".into()),
        error => other(format!("its official link cannot be used: {error}")),
    }
}

/// The address an artifact is downloaded from: its recipe URL. Test builds may serve the
/// `https://example.invalid/` links of test recipes from a local server named by
/// `CHRIZ_BG_COLLECTION_TEST_DOWNLOAD_ORIGIN`; that reserved domain never resolves.
fn download_url(recipe_url: &str) -> String {
    #[cfg(any(debug_assertions, feature = "test-hooks"))]
    if let Ok(origin) = std::env::var("CHRIZ_BG_COLLECTION_TEST_DOWNLOAD_ORIGIN") {
        if let Some(path) = recipe_url.strip_prefix("https://example.invalid/") {
            return format!("{}/{path}", origin.trim_end_matches('/'));
        }
    }
    recipe_url.to_owned()
}

/// Lowercase host of a download URL, for the installation log.
fn final_host(url: &str) -> String {
    url::Url::parse(url)
        .ok()
        .and_then(|url| url.host_str().map(str::to_ascii_lowercase))
        .unwrap_or_else(|| "an unknown host".to_owned())
}

/// Why the files of a changed archive cannot be placed, for the ledger and the receipt.
fn describe_collision(error: &AcquireError) -> String {
    match error {
        AcquireError::UndeclaredOverwrite { path } => format!(
            "its file `{path}` would overwrite different content that the game or an earlier mod already placed"
        ),
        AcquireError::DestinationKindConflict { path, message } => {
            format!("its file `{path}` cannot be placed: {message}")
        }
        other => other.to_string(),
    }
}

/// The kind of a collision found while planning to place a changed archive.
fn collision_kind(error: &AcquireError) -> UnusableKind {
    match error {
        AcquireError::UndeclaredOverwrite { path } => UnusableKind::Collision {
            path: path.clone(),
            message: describe_collision(error),
        },
        AcquireError::DestinationKindConflict { path, message }
        | AcquireError::CollisionRuleRejected { path, message } => UnusableKind::Collision {
            path: path.clone(),
            message: message.clone(),
        },
        other => UnusableKind::Other {
            message: other.to_string(),
        },
    }
}

/// "name, N bytes, SHA-256 x" for the installation log.
fn describe_download(identity: &DownloadIdentity) -> String {
    match &identity.filename {
        Some(filename) => format!(
            "{filename}, {} bytes, SHA-256 {}",
            identity.length, identity.sha256
        ),
        None => format!("{} bytes, SHA-256 {}", identity.length, identity.sha256),
    }
}

impl<S: EventSink> StagingService for GuardedCliDependencies<'_, S> {
    fn stage(&mut self, role: GameRole) -> Result<(), StepFailure> {
        let layout = self.layout()?;
        match role {
            GameRole::BgeeSod => {
                let identity = self.save_identity(&layout)?;
                stage_bgee_sod(&layout, &identity)
                    .map(|_| ())
                    .map_err(stage_error)
            }
            GameRole::Bg2ee => stage_game_copy(&layout, GameRole::Bg2ee)
                .map(|_| ())
                .map_err(stage_error),
            GameRole::Iwdee => {
                // Claim the isolated save folder before copying, as BG1 staging does, so a
                // collision is reported before the copy; the engine_name is patched once all
                // runs are complete, at final identity.
                self.save_identity(&layout)?;
                stage_game_copy(&layout, role)
                    .map(|_| ())
                    .map_err(stage_error)
            }
        }
    }

    fn source_question(&mut self, role: GameRole) -> Result<Option<Question>, StepFailure> {
        let (candidate, frozen) = match role {
            GameRole::BgeeSod => match (&self.current_bg1, &self.frozen.bg1) {
                (Some(candidate), Some(frozen)) => (candidate, frozen),
                _ => return Ok(None),
            },
            GameRole::Bg2ee | GameRole::Iwdee => (&self.current_bg2, &self.frozen.bg2),
        };
        // Clearly modded: files that mods change differ from a clean game, or files sit in
        // the override folder, which a clean game leaves empty. Leftovers alone that the copy
        // leaves out are no reason to ask.
        let modded = candidate
            .findings
            .iter()
            .any(|finding| finding.kind == crate::games::FindingKind::Modified);
        if !modded {
            return Ok(None);
        }
        let subject = crate::decision::source_subject(role).to_owned();
        Ok(Some(Question {
            kind: QuestionKind::ModdedSource,
            artifact_id: subject.clone(),
            artifact_kind: ArtifactKind::Payload,
            reviewed: FrozenIdentity {
                id: subject,
                version: frozen.build.clone().unwrap_or_else(|| "unknown".to_owned()),
                sha256: frozen.fingerprint.clone(),
                length: 0,
            },
            served: None,
            reason: None,
            leave_out: None,
            failed: None,
        }))
    }

    fn finalize_identity(&mut self) -> Result<(), StepFailure> {
        let layout = self.layout()?;
        let identity = self.save_identity(&layout)?;
        finalize_game_identity(&layout, &identity).map_err(stage_error)
    }
}

impl<S: EventSink> ArtifactMaterializer for GuardedCliDependencies<'_, S> {
    fn materialize(
        &mut self,
        task: &MaterializationTask,
    ) -> Result<MaterializationOutcome, StepFailure> {
        let artifact = self.artifact(&task.artifact_id)?;
        let extracted = self.extract(artifact)?;
        let request = MaterializationRequest {
            materialization_id: format!(
                "materialize-{}",
                &sha256_bytes(task.step_id().as_bytes())[..16]
            ),
            owner: artifact.id.clone(),
            roots: artifact.archive.publish_roots.clone(),
            tp2_paths: artifact.archive.tp2_paths.clone(),
            collision_rules: Vec::new(),
        };
        let fresh_copy = |error: AcquireError| match error {
            AcquireError::UndeclaredOverwrite { .. }
            | AcquireError::CollisionRuleRejected { .. }
            | AcquireError::PublicationMismatch { .. } => {
                Ok(MaterializationOutcome::FreshCopyRequired {
                    reason: error.to_string(),
                })
            }
            error => Err(step_error(error)),
        };
        let served = self
            .load_named_evidence::<ArtifactReceipt>("artifacts", &artifact.id)?
            .and_then(|receipt| receipt.served_difference);
        let publication = PublicationStart {
            step_id: task.step_id(),
            materialization_id: request.materialization_id.clone(),
        };
        let planned = match plan_materialization(
            &extracted,
            self.target_root(task.target)?,
            &request,
        ) {
            Ok(planned) => planned,
            // A collision found while planning proves that no attempt of this step wrote
            // anything, unless an earlier attempt began to place files: those may have changed
            // since, so the copy stays sealed as after any other write. Otherwise a changed
            // archive whose files would replace others can be left out, as when it cannot be
            // unpacked.
            Err(
                error @ (AcquireError::UndeclaredOverwrite { .. }
                | AcquireError::CollisionRuleRejected { .. }
                | AcquireError::DestinationKindConflict { .. }),
            ) => {
                let started = self
                    .load_named_evidence::<PublicationStart>(
                        PUBLICATIONS_EVIDENCE,
                        &publication.materialization_id,
                    )?
                    .is_some();
                return match served {
                    Some(difference) if !started => Ok(MaterializationOutcome::LeaveOut {
                        reason: UnusableReason::new(
                            collision_kind(&error),
                            format!(
                                "its official link now serves a different archive ({}), which cannot be installed: {}",
                                describe_download(&difference.served),
                                describe_collision(&error)
                            ),
                        ),
                    }),
                    _ => fresh_copy(error),
                };
            }
            Err(error) => return fresh_copy(error),
        };
        if served.is_some() {
            // Durable before the first file is written, so that a resume knows this step may
            // have placed files; and complete or absent, since a half-written record would stop
            // every resume of a step that never began to write.
            self.publish_named_evidence_once(
                PUBLICATIONS_EVIDENCE,
                &publication.materialization_id,
                &publication,
            )?;
        }
        match planned.publish() {
            Ok(_) => Ok(MaterializationOutcome::Complete),
            Err(error) => fresh_copy(error),
        }
    }
}

impl<S: EventSink> InvocationBuilder for GuardedCliDependencies<'_, S> {
    type Invocation = Invocation;

    fn build(
        &mut self,
        run: &PlannedRun,
        components: &[u32],
        attempt: &StepAttempt,
    ) -> Result<BuiltInvocation<Self::Invocation>, StepFailure> {
        ensure_directories(&attempt.evidence_root)?;
        let mod_file = self.frozen.mods.get(&run.mod_id).ok_or_else(|| {
            StepFailure::new(format!("frozen installer {:?} is missing", run.mod_id))
        })?;
        if mod_file.artifact_id != run.artifact_id
            || mod_file.weidu_artifact_id != run.weidu_artifact_id
        {
            return Err(StepFailure::new(format!(
                "frozen installer metadata for {:?} differs from its plan",
                run.run_id
            )));
        }
        // An old, exact Infinity recipe is corrected to the already-supported setup-name
        // invocation. No explicit-TP2 execution is enabled and its frozen plan is unchanged.
        let ui_correction = self.reviewed_ui_correction(run) && components == [0];
        if mod_file.invocation_mode == InvocationMode::ExplicitTp2 && !ui_correction {
            return Err(StepFailure::new(crate::weidu::ui_compat::LEGACY_FAILURE));
        }
        let authored_prompts = run
            .prompt_scripts
            .iter()
            .filter(|script| components.contains(&script.component.component))
            .flat_map(|script| script.steps.iter())
            .collect::<Vec<_>>();
        let prompts = authored_prompts
            .iter()
            .map(|prompt| ResolvedPrompt {
                expected_output: prompt.expected_output.as_bytes().to_vec(),
                answer: prompt.answer.as_bytes().to_vec(),
            })
            .collect();
        let prompt_receipts = authored_prompts
            .iter()
            .map(|prompt| PromptReceipt {
                expected_output: prompt.expected_output.clone(),
                answer: sanitize_prompt_answer(
                    &prompt.answer,
                    self.created.staged_bg1.as_deref(),
                    &self.created.staged_bg2,
                ),
                matched: false,
            })
            .collect();
        let prompt_identities = authored_prompts
            .iter()
            .enumerate()
            .map(|(index, prompt)| PromptAnswerEvidence {
                index,
                expected_output_sha256: sha256_bytes(prompt.expected_output.as_bytes()),
                answer_sha256: sha256_bytes(prompt.answer.as_bytes()),
            })
            .collect();
        // Nothing for this attempt is prepared before its WeiDU executable, so failing to get it,
        // for example after a failed download or a Stop while another program unpacks it,
        // leaves the run retryable.
        let tool = self
            .run_tool(run)
            .map_err(StepFailure::before_preparation)?;
        // Placing configuration files comes next and is retryable as well: it only creates
        // complete files and accepts identical ones, and its evidence is written after the last
        // file, so a failed placement leaves the attempt with its before.log alone.
        let config_files = mod_file
            .components
            .iter()
            .filter(|component| components.contains(&component.id))
            .flat_map(|component| {
                component
                    .config_files
                    .iter()
                    .map(move |file| (component.id, file))
            })
            .collect::<Vec<_>>();
        if !config_files.is_empty() {
            let evidence =
                crate::weidu::config_files::place(self.target_root(run.target)?, &config_files)
                    .map_err(|error| step_error(error).before_preparation())?;
            write_json_once(
                &attempt.evidence_root.join(CONFIG_FILES_EVIDENCE_FILE),
                &evidence,
            )?;
        }
        if ui_correction {
            crate::weidu::invocation::validate_setup_name_declarations(
                self.frozen
                    .mods
                    .values()
                    .filter(|item| {
                        item.invocation_mode == InvocationMode::SetupName || item.id == run.mod_id
                    })
                    .map(|item| item.tp2.as_str()),
            )
            .map_err(step_error)?;
            let evidence = crate::weidu::ui_compat::prepare(self.target_root(run.target)?)
                .map_err(step_error)?;
            write_json_once(
                &attempt
                    .evidence_root
                    .join("ui-invocation-compatibility.json"),
                &evidence,
            )?;
        }
        // Run here, not only during materialization, so retrying an older frozen EET
        // attempt receives the same narrowly hash-guarded Windows compatibility fix.
        let artifact = self.artifact(&run.artifact_id)?;
        // The staged files come from the archive this campaign acquired, which is the
        // reviewed one unless its official link served a different file.
        let acquired = self
            .load_named_evidence::<ArtifactReceipt>("artifacts", &run.artifact_id)?
            .filter(|receipt| receipt.served_difference.is_some());
        if let Some(compatibility) =
            crate::weidu::eet_compat::prepare(crate::weidu::eet_compat::EetCompatibilityInput {
                mod_id: &run.mod_id,
                artifact_id: &run.artifact_id,
                artifact_sha256: acquired
                    .as_ref()
                    .map_or(artifact.source.sha256.as_str(), |receipt| {
                        receipt.sha256.as_str()
                    }),
                archive_drifted: acquired.is_some(),
                target: run.target,
                tp2: &mod_file.tp2,
                components,
                target_root: self.target_root(run.target)?,
            })
            .map_err(step_error)?
        {
            write_json_once(
                &attempt.evidence_root.join("eet-compatibility.json"),
                &compatibility,
            )?;
        }
        let invocation = build_invocation(
            &InvocationInput {
                target: run.target,
                tp2: mod_file.tp2.clone(),
                mode: if ui_correction {
                    InvocationMode::SetupName
                } else {
                    mod_file.invocation_mode
                },
                explicit_tp2_tested: false,
                language: mod_file.language,
                remaining_components: components.to_vec(),
                run_args: run.args.clone(),
                prompts,
            },
            &StagedRoots {
                bg1: self.created.staged_bg1.clone(),
                bg2: self.created.staged_bg2.clone(),
            },
            &tool,
            &attempt.evidence_root,
        )
        .map_err(step_error)?;
        write_json_once(
            &attempt.evidence_root.join(INVOCATION_FILE),
            &PreparedInvocationEvidence {
                run_id: run.run_id.clone(),
                attempt: attempt.attempt,
                components: components.to_vec(),
                prompts: prompt_receipts,
                prompt_identities,
                invocation_sha256: invocation.identity_digest.clone(),
                prepared_at_millis: unix_millis()?,
            },
        )?;
        Ok(BuiltInvocation {
            identity_digest: invocation.identity_digest.clone(),
            invocation,
        })
    }
}

impl<S: EventSink + Sync> ProcessRunner<Invocation> for GuardedCliDependencies<'_, S> {
    fn run(
        &mut self,
        invocation: Invocation,
        attempt: &StepAttempt,
    ) -> Result<ProcessResult, StepFailure> {
        ensure_directories(&attempt.evidence_root)?;
        let debug_log = invocation.debug_path.clone();
        let expected_debug_log = attempt.evidence_root.join(DEBUG_LOG_FILE);
        if debug_log != expected_debug_log {
            return Err(StepFailure::new(format!(
                "invocation debug path {} differs from its attempt evidence path {}",
                debug_log.display(),
                expected_debug_log.display()
            )));
        }
        let output_log = attempt.evidence_root.join(PROCESS_OUTPUT_FILE);
        let started_at_millis = unix_millis()?;
        let result = run_controlled(
            RunnerRequest {
                invocation,
                step_id: attempt.step_id.clone(),
                output_log: output_log.clone(),
                silence_threshold: WEIDU_SILENCE_THRESHOLD,
            },
            &self.controls,
            BorrowedSink(self.sink),
        );
        let completed_at_millis = unix_millis()?;
        for path in [
            output_log,
            attempt.evidence_root.join(STDOUT_FILE),
            attempt.evidence_root.join(STDERR_FILE),
            attempt.evidence_root.join(PROMPT_RESULTS_FILE_NAME),
            debug_log,
        ] {
            ensure_empty_file(&path)?;
            sync_direct_file(&path)?;
        }
        #[cfg(any(debug_assertions, feature = "test-hooks"))]
        if std::env::var_os("CHRIZ_BG_COLLECTION_TEST_INTERRUPT_AFTER_WEIDU").is_some() {
            return Err(StepFailure::new(
                "simulated interruption after WeiDU exit and durable log synchronization",
            ));
        }
        let (exit_code, terminal) = match result {
            RunOutcome::Exited { code } => (code, ProcessTerminal::Exited),
            RunOutcome::Cancelled => (-1, ProcessTerminal::Cancelled),
            RunOutcome::SpawnFailed => (-1, ProcessTerminal::SpawnFailed),
        };
        write_json_once(
            &attempt.evidence_root.join(PROCESS_RESULT_FILE),
            &ProcessEvidence {
                started_at_millis,
                completed_at_millis,
                exit_code,
                terminal,
            },
        )?;
        match terminal {
            ProcessTerminal::Exited => Ok(ProcessResult { exit_code }),
            ProcessTerminal::Cancelled => Err(StepFailure::new(
                "installation cancelled by user after the WeiDU process tree terminated",
            )),
            ProcessTerminal::SpawnFailed => Err(StepFailure::new(
                "WeiDU could not be supervised; inspect the durable attempt diagnostics",
            )),
        }
    }
}

impl<S: EventSink> GuardedCliDependencies<'_, S> {
    fn recover_before_spawn(
        &self,
        run: &PlannedRun,
        attempt: &StepAttempt,
    ) -> Result<Option<InstallReconciliation>, StepFailure> {
        let marker_path = attempt.evidence_root.join(PRE_SPAWN_FAILURE_FILE);
        let marker: Option<PreSpawnFailureEvidence> = read_optional_json(&marker_path)?;
        if marker.is_none()
            && fs::symlink_metadata(attempt.evidence_root.join(INVOCATION_FILE)).is_ok()
        {
            // A prepared invocation without an explicit guard record follows the existing
            // strict process/rollback reconciliation, even when execution files are missing.
            return Ok(None);
        }
        let replay = SessionStore::open(&self.created.managed_root)
            .and_then(|store| store.replay())
            .map_err(step_error)?;
        let detail = match replay.records.last().map(|record| &record.event) {
            Some(SessionEvent::StepFailed {
                step_id,
                attempt: failed_attempt,
                detail,
            }) if step_id == &attempt.step_id
                && *failed_attempt == attempt.attempt
                && attempt.step_id == format!("install:{}", run.run_id) =>
            {
                detail
            }
            _ => {
                return Err(StepFailure::new(
                    "unstarted-run recovery requires its matching terminal ledger failure",
                ))
            }
        };

        let components = if let Some(marker) = marker {
            if marker.run_id != run.run_id
                || marker.attempt != attempt.attempt
                || marker.components.is_empty()
                || !run.components.ends_with(&marker.components)
                || detail
                    != &format!(
                        "{}\nPre-spawn evidence SHA-256: {}",
                        marker.failure,
                        sha256_bytes(&read_direct_file(&marker_path)?)
                    )
            {
                return Err(StepFailure::new(
                    "pre-spawn failure evidence differs from the terminal ledger or frozen run",
                ));
            }
            let kind = match marker.guard.as_str() {
                "invocation-build" => MutationKind::InvocationBuild,
                "process-spawn" => MutationKind::ProcessSpawn,
                _ => return Err(StepFailure::new("unknown pre-spawn safety guard")),
            };
            if pre_spawn_file_digests(attempt, kind, true)? != marker.files_sha256 {
                return Err(StepFailure::new(
                    "pre-spawn attempt files differ from the durable guard evidence",
                ));
            }
            if kind == MutationKind::ProcessSpawn {
                let prepared: PreparedInvocationEvidence =
                    read_required_json(&attempt.evidence_root.join(INVOCATION_FILE))?;
                if prepared.run_id != run.run_id
                    || prepared.attempt != attempt.attempt
                    || prepared.components != marker.components
                {
                    return Err(StepFailure::new(
                        "pre-spawn invocation differs from its guarded remaining suffix",
                    ));
                }
            }
            marker.components
        } else if attempt.attempt == 1
            && detail == crate::weidu::ui_compat::LEGACY_FAILURE
            && self.reviewed_ui_correction(run)
        {
            // The shipped alpha.19 guard returned before tool preparation/invocation.json.
            // Require its exact failure, first attempt, before.log alone and (below) an
            // unchanged live log. Missing evidence for any other failure remains unsafe.
            pre_spawn_file_digests(attempt, MutationKind::InvocationBuild, false)?;
            run.components.clone()
        } else {
            // Alpha.13 predates the structured guard record. Its synchronized invocation
            // file is a mandatory write barrier before runner entry. Accept only its first
            // attempt, before.log alone, and the exact terminal target-process diagnostic.
            // Missing evidence after launch, arbitrary build errors and interrupted starts
            // must never enter this compatibility path.
            let executable = detail
                .strip_prefix("a process executable under the managed target is active: ")
                .filter(|_| attempt.attempt == 1)
                .ok_or_else(|| {
                    StepFailure::new("missing invocation is not proof that WeiDU never started")
                })?;
            let executable = Path::new(executable);
            if !executable.is_absolute()
                || !path_is_within(
                    &crate::reparse::canonicalize_flexible(executable).map_err(step_error)?,
                    &crate::reparse::canonicalize_flexible(self.target_root(run.target)?)
                        .map_err(step_error)?,
                )
            {
                return Err(StepFailure::new(
                    "legacy pre-spawn process diagnostic does not identify this target",
                ));
            }
            pre_spawn_file_digests(attempt, MutationKind::InvocationBuild, false)?;
            run.components.clone()
        };
        let before = read_direct_file(&attempt.evidence_root.join(BEFORE_LOG_FILE))?;
        if before != read_optional_weidu_log(self.target_root(run.target)?)? {
            return Err(StepFailure::new(
                "WeiDU.log changed after the pre-spawn safety guard failed",
            ));
        }
        Ok(Some(InstallReconciliation::Retry {
            remaining: components,
        }))
    }

    fn reconcile_install_attempt(
        &self,
        run: &PlannedRun,
        attempt: &StepAttempt,
        observed_result: Option<ProcessResult>,
    ) -> Result<InstallReconciliation, StepFailure> {
        let prepared: PreparedInvocationEvidence =
            read_required_json(&attempt.evidence_root.join(INVOCATION_FILE))?;
        if prepared.run_id != run.run_id
            || prepared.attempt != attempt.attempt
            || prepared.components.is_empty()
            || !run.components.ends_with(&prepared.components)
        {
            return Err(StepFailure::new(format!(
                "invocation evidence for {:?} differs from the frozen run",
                run.run_id
            )));
        }
        let before = read_direct_file(&attempt.evidence_root.join(BEFORE_LOG_FILE))?;
        let after = read_optional_weidu_log(self.target_root(run.target)?)?;
        write_bytes_once(&attempt.evidence_root.join(AFTER_LOG_FILE), &after)?;
        let debug = read_direct_file(&attempt.evidence_root.join(DEBUG_LOG_FILE))?;
        let stdout = read_direct_file(&attempt.evidence_root.join(STDOUT_FILE))?;
        let terminal_evidence = select_terminal_evidence(&debug, &stdout);
        let prompts = self.verified_prompt_receipts(attempt, &prepared)?;
        let process: Option<ProcessEvidence> =
            read_optional_json(&attempt.evidence_root.join(PROCESS_RESULT_FILE))?;
        if let (Some(observed), Some(process)) = (observed_result, process.as_ref()) {
            if process.terminal != ProcessTerminal::Exited
                || process.exit_code != observed.exit_code
            {
                return Err(StepFailure::new(
                    "runner result differs from its synchronized process evidence",
                ));
            }
        }

        let statuses = parse_terminal_statuses(&String::from_utf8_lossy(terminal_evidence));
        let proven_no_process_change = before == after
            && statuses.is_empty()
            && process
                .as_ref()
                .is_some_and(|process| process.terminal != ProcessTerminal::Exited);
        let reconciliation = if proven_no_process_change {
            InstallReconciliation::Retry {
                remaining: prepared.components.clone(),
            }
        } else {
            let exit_code = process
                .as_ref()
                .map(|evidence| evidence.exit_code)
                .or_else(|| observed_result.map(|result| result.exit_code))
                .or_else(|| inferred_success_exit_code(&statuses))
                .unwrap_or(-1);
            let verdict = match reconcile_weidu(
                &String::from_utf8_lossy(&before),
                &String::from_utf8_lossy(&after),
                &String::from_utf8_lossy(terminal_evidence),
                &ExpectedRun {
                    tp2: self
                        .frozen
                        .mods
                        .get(&run.mod_id)
                        .ok_or_else(|| {
                            StepFailure::new(format!(
                                "frozen installer {:?} is missing",
                                run.mod_id
                            ))
                        })?
                        .tp2
                        .clone(),
                    language: self.frozen.mods[&run.mod_id].language,
                    components: prepared.components.clone(),
                    exit_code,
                },
            ) {
                Reconciliation::ProvenDone => InstallReconciliation::ProvenDone,
                Reconciliation::PartialPrefix { remaining } => {
                    InstallReconciliation::PartialPrefix { remaining }
                }
                Reconciliation::UnchangedRetryable => InstallReconciliation::Retry {
                    remaining: prepared.components.clone(),
                },
                Reconciliation::FailedAmong {
                    failed,
                    installed_after,
                } => InstallReconciliation::FailedAmong {
                    failed,
                    installed_after,
                },
                Reconciliation::StackDisturbed => stack_disturbed_reconciliation(
                    &String::from_utf8_lossy(&before),
                    &String::from_utf8_lossy(&after),
                    &run.run_id,
                    &run.mod_id,
                    &self.frozen.mods[&run.mod_id].tp2,
                    self.frozen.mods[&run.mod_id].language,
                    &prepared.components,
                ),
                Reconciliation::Ambiguous => InstallReconciliation::FreshCopyRequired {
                    reason: "WeiDU debug/log/exit evidence is incomplete or contradictory"
                        .to_owned(),
                },
            };
            // What the installer did not install it never asked about: only a prompt of a
            // component it installed must have been answered.
            let uninstalled = match &verdict {
                InstallReconciliation::Retry { remaining }
                | InstallReconciliation::PartialPrefix { remaining } => remaining.as_slice(),
                InstallReconciliation::FailedAmong { failed, .. } => failed.as_slice(),
                _ => &[],
            };
            if installed_prompts_answered(run, &prepared.components, uninstalled, &prompts) {
                verdict
            } else {
                InstallReconciliation::FreshCopyRequired {
                    reason: "WeiDU did not durably receive every authored prompt answer".to_owned(),
                }
            }
        };

        if !matches!(
            reconciliation,
            InstallReconciliation::FreshCopyRequired { .. }
        ) {
            let recovered_process = if process.is_none() && !statuses.is_empty() {
                // Reconciling an attempt again reads the same evidence and must publish the
                // same record, so the end time of its first recovery stands.
                let published = self.published_run_attempt(&run.run_id, attempt.attempt)?;
                Some(ProcessEvidence {
                    started_at_millis: prepared.prepared_at_millis,
                    completed_at_millis: match published {
                        Some(published) => published.timing.completed_at_millis,
                        None => unix_millis()?,
                    },
                    exit_code: observed_result.map_or(-1, |result| result.exit_code),
                    // This in-memory value supplies conservative timing/unknown-exit receipt
                    // evidence only; it is never persisted as process-result.json.
                    terminal: ProcessTerminal::SpawnFailed,
                })
            } else {
                None
            };
            if let Some(process) = process.as_ref().or(recovered_process.as_ref()) {
                let receipt = self.build_attempt_receipt(
                    attempt,
                    &prepared,
                    ReconciledAttemptEvidence {
                        process,
                        before: &before,
                        after: &after,
                        debug: &debug,
                        terminal_evidence,
                        prompts,
                    },
                )?;
                self.persist_run_attempt(&run.run_id, &receipt)?;
            }
        }
        Ok(reconciliation)
    }

    fn build_attempt_receipt(
        &self,
        attempt: &StepAttempt,
        prepared: &PreparedInvocationEvidence,
        evidence: ReconciledAttemptEvidence<'_>,
    ) -> Result<RunAttemptReceipt, StepFailure> {
        let ReconciledAttemptEvidence {
            process,
            before,
            after,
            debug,
            terminal_evidence,
            prompts,
        } = evidence;
        let before_entries =
            parse_active_entries(&String::from_utf8_lossy(before)).map_err(step_error)?;
        let after_entries =
            parse_active_entries(&String::from_utf8_lossy(after)).map_err(step_error)?;
        if after_entries.len() < before_entries.len()
            || !before_entries
                .iter()
                .zip(&after_entries)
                .all(|(left, right)| same_log_entry(left, right))
        {
            return Err(StepFailure::new(
                "cannot create run evidence for a disturbed WeiDU.log",
            ));
        }
        let stdout = read_direct_file(&attempt.evidence_root.join(STDOUT_FILE))?;
        let stderr = read_direct_file(&attempt.evidence_root.join(STDERR_FILE))?;
        let statuses = parse_terminal_statuses(&String::from_utf8_lossy(terminal_evidence));
        let warnings = statuses
            .iter()
            .enumerate()
            .filter(|(_, status)| **status == DebugStatus::InstalledWithWarnings)
            .map(|(index, _)| {
                format!(
                    "component {} installed with warnings",
                    prepared.components[index]
                )
            })
            .collect();
        Ok(RunAttemptReceipt {
            attempt: prepared.attempt,
            components: prepared.components.clone(),
            prompts,
            timing: RunTiming {
                started_at_millis: process.started_at_millis,
                completed_at_millis: process.completed_at_millis,
            },
            exit_code: process.exit_code,
            warnings,
            invocation_sha256: prepared.invocation_sha256.clone(),
            stdout_sha256: sha256_bytes(&stdout),
            stderr_sha256: sha256_bytes(&stderr),
            debug_sha256: sha256_bytes(debug),
            log_diff: LogDiffReceipt {
                before_sha256: sha256_bytes(before),
                after_sha256: sha256_bytes(after),
                added: after_entries[before_entries.len()..]
                    .iter()
                    .map(log_component_receipt)
                    .collect(),
                removed: Vec::new(),
            },
        })
    }

    fn verified_prompt_receipts(
        &self,
        attempt: &StepAttempt,
        prepared: &PreparedInvocationEvidence,
    ) -> Result<Vec<PromptReceipt>, StepFailure> {
        if prepared.prompts.len() != prepared.prompt_identities.len()
            || prepared
                .prompt_identities
                .iter()
                .enumerate()
                .any(|(index, identity)| identity.index != index)
        {
            return Err(StepFailure::new(
                "prepared prompt identities differ from the authored prompt sequence",
            ));
        }
        let bytes = read_direct_file(&attempt.evidence_root.join(PROMPT_RESULTS_FILE_NAME))?;
        let answered = parse_prompt_results(&bytes).map_err(step_error)?;
        // A component that failed may not have asked: the answers can leave gaps, but each is
        // the authored one of its place, in order.
        if answered
            .windows(2)
            .any(|pair| pair[0].index >= pair[1].index)
            || answered
                .iter()
                .any(|found| prepared.prompt_identities.get(found.index) != Some(found))
        {
            return Err(StepFailure::new(
                "runner prompt evidence differs from the prepared authored sequence",
            ));
        }
        Ok(prepared
            .prompts
            .iter()
            .cloned()
            .enumerate()
            .map(|(index, mut prompt)| {
                prompt.matched = answered.iter().any(|found| found.index == index);
                prompt
            })
            .collect())
    }
}

struct BorrowedSink<'a, S>(&'a S);

impl<S: EventSink + Sync> EventSink for BorrowedSink<'_, S> {
    fn emit(&self, event: EngineEvent) {
        self.0.emit(event);
    }
}

impl<S: EventSink> InstallLogVerifier for GuardedCliDependencies<'_, S> {
    fn manual_checkpoints(&self) -> Vec<crate::manual_checkpoint::FrozenCheckpoint> {
        self.frozen.manual_checkpoints.clone()
    }

    fn manual_checkpoint(
        &mut self,
        checkpoint: &crate::manual_checkpoint::FrozenCheckpoint,
        plan: &InstallPlan,
    ) -> Result<bool, StepFailure> {
        let root = &self.created.managed_root;
        if crate::manual_checkpoint::acceptance(root, checkpoint)
            .map_err(step_error)?
            .is_some()
        {
            crate::manual_checkpoint::check_manual_processes().map_err(step_error)?;
            for target in self.frozen.targets() {
                recheck_target_before_mutation(self.target_root(target)?, "en_US")
                    .map_err(step_error)?;
            }
            crate::manual_checkpoint::verify_accepted_current(
                root,
                checkpoint,
                &self.frozen.plan,
                &self.frozen.mods,
                &self.frozen.artifacts,
            )
            .map_err(step_error)?;
            Ok(true)
        } else {
            // Validate the complete managed prefix before freezing a hand-over baseline.
            let through = self
                .frozen
                .plan
                .runs
                .iter()
                .position(|run| run.run_id == checkpoint.after_run_id)
                .ok_or_else(|| StepFailure::new("Frozen checkpoint run is absent."))?;
            let frozen_prefix = InstallPlan {
                runs: self.frozen.plan.runs[..=through].to_vec(),
            };
            // Runs of left-out mods are absent from `plan`; the rest keep their frozen order.
            let installed_prefix = InstallPlan {
                runs: plan
                    .runs
                    .iter()
                    .filter(|run| {
                        frozen_prefix
                            .runs
                            .iter()
                            .any(|frozen| frozen.run_id == run.run_id)
                    })
                    .cloned()
                    .collect(),
            };
            if !crate::manual_checkpoint::has_baseline(root, checkpoint).map_err(step_error)? {
                verify_manual_prefix(root, &frozen_prefix, &installed_prefix, self.frozen)
                    .map_err(step_error)?;
            }
            crate::manual_checkpoint::begin(
                root,
                checkpoint,
                &self.frozen.plan,
                &self.frozen.mods,
                &self.frozen.artifacts,
            )
            .map_err(step_error)?;
            Ok(false)
        }
    }

    fn recover(
        &mut self,
        run: &PlannedRun,
        attempt: &StepAttempt,
    ) -> Result<InstallReconciliation, StepFailure> {
        match self.recover_before_spawn(run, attempt)? {
            Some(reconciliation) => Ok(reconciliation),
            None => self.reconcile_install_attempt(run, attempt, None),
        }
    }

    fn snapshot_before(
        &mut self,
        run: &PlannedRun,
        attempt: &StepAttempt,
    ) -> Result<(), StepFailure> {
        ensure_directories(&attempt.evidence_root)?;
        let before = read_optional_weidu_log(self.target_root(run.target)?)?;
        write_bytes_once(&attempt.evidence_root.join(BEFORE_LOG_FILE), &before)
    }

    fn record_pre_spawn_failure(
        &mut self,
        run: &PlannedRun,
        components: &[u32],
        attempt: &StepAttempt,
        kind: MutationKind,
        failure: &StepFailure,
    ) -> Result<String, StepFailure> {
        let evidence = PreSpawnFailureEvidence {
            run_id: run.run_id.clone(),
            attempt: attempt.attempt,
            components: components.to_vec(),
            guard: kind.as_str().to_owned(),
            failure: failure.to_string(),
            files_sha256: pre_spawn_file_digests(attempt, kind, false)?,
        };
        let path = attempt.evidence_root.join(PRE_SPAWN_FAILURE_FILE);
        write_json_once(&path, &evidence)?;
        Ok(sha256_bytes(&read_direct_file(&path)?))
    }

    fn record_invocation(
        &mut self,
        run: &PlannedRun,
        attempt: &StepAttempt,
        identity_digest: &str,
    ) -> Result<(), StepFailure> {
        let evidence: PreparedInvocationEvidence =
            read_required_json(&attempt.evidence_root.join(INVOCATION_FILE))?;
        if evidence.run_id != run.run_id
            || evidence.attempt != attempt.attempt
            || evidence.invocation_sha256 != identity_digest
        {
            return Err(StepFailure::new(
                "prepared invocation differs from its durable intent evidence",
            ));
        }
        sync_direct_file(&attempt.evidence_root.join(INVOCATION_FILE))
    }

    fn sync_and_reconcile(
        &mut self,
        run: &PlannedRun,
        attempt: &StepAttempt,
        result: ProcessResult,
    ) -> Result<InstallReconciliation, StepFailure> {
        for name in [
            PROCESS_OUTPUT_FILE,
            STDOUT_FILE,
            STDERR_FILE,
            PROMPT_RESULTS_FILE_NAME,
            DEBUG_LOG_FILE,
        ] {
            sync_direct_file(&attempt.evidence_root.join(name))?;
        }
        self.reconcile_install_attempt(run, attempt, Some(result))
    }

    fn failure_message(&mut self, attempt: &StepAttempt) -> Option<String> {
        let debug = read_direct_file(&attempt.evidence_root.join(DEBUG_LOG_FILE)).ok()?;
        let stdout = read_direct_file(&attempt.evidence_root.join(STDOUT_FILE)).ok()?;
        crate::weidu::log::failure_message(&String::from_utf8_lossy(select_terminal_evidence(
            &debug, &stdout,
        )))
    }

    fn attempt_left_evidence(&mut self, attempt: &StepAttempt) -> Result<bool, StepFailure> {
        match fs::symlink_metadata(&attempt.evidence_root) {
            Ok(_) => Ok(true),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(step_error(error)),
        }
    }

    fn verify_final(&mut self, plan: &InstallPlan) -> Result<(), StepFailure> {
        let layout = self.layout()?;
        let identity = self.save_identity(&layout)?;
        let bg1_engine_name = if layout.is_standalone() {
            None
        } else {
            Some(read_engine_name(layout.bg1_root()).map_err(step_error)?)
        };
        let bg2_engine_name = read_engine_name(layout.game_root()).map_err(step_error)?;
        crate::stage::verify_profile_settings(&layout, &identity).map_err(step_error)?;
        if bg1_engine_name
            .as_ref()
            .is_some_and(|name| *name != identity.engine_name)
            || bg2_engine_name != identity.engine_name
        {
            return Err(StepFailure::new(
                "staged game identities differ from the reserved managed save identity",
            ));
        }
        let mut logs = Vec::new();
        let mut bg2_entries = Vec::new();
        for target in self.frozen.targets() {
            let bytes = read_optional_weidu_log(self.target_root(target)?)?;
            let entries =
                parse_active_entries(&String::from_utf8_lossy(&bytes)).map_err(step_error)?;
            let expected = crate::manual_checkpoint::expected_components(
                &self.created.managed_root,
                &self.frozen.plan,
                plan,
                &self.frozen.mods,
                &self.frozen.manual_checkpoints,
                target,
            )
            .map_err(step_error)?;
            if entries.len() != expected.len()
                || !entries.iter().zip(&expected).all(|(actual, expected)| {
                    actual.tp2_key == expected.tp2.replace('\\', "/").to_ascii_lowercase()
                        && actual.language == expected.language
                        && actual.component == expected.component
                })
            {
                return Err(StepFailure::new(format!(
                    "final {} WeiDU.log does not exactly match the frozen plan",
                    self.target_label(target)
                )));
            }
            logs.push(FinalLogReceipt {
                target,
                sha256: sha256_bytes(&bytes),
                components: entries.iter().map(log_component_receipt).collect(),
            });
            if target == GameRoot::Bg2 {
                bg2_entries = entries;
            }
        }
        let fallback = self
            .frozen
            .fallback_executable()
            .map_err(StepFailure::new)?;
        let root_label = if self.frozen.bg1.is_some() {
            "staged BG2 root".to_owned()
        } else {
            format!("staged {} folder", self.frozen.bg2.role.display_name())
        };
        let launch_path = verified_launch_path(plan, layout.game_root(), &fallback, &root_label)?;
        let final_state = FinalReceiptState {
            logs,
            bg1_engine_name,
            bg2_engine_name,
            managed_save_root: identity.save_root,
            launch_path,
            verification_summary: if crate::manual_checkpoint::is_customized(
                &self.created.managed_root,
            )
            .map_err(step_error)?
            {
                format!("Frozen managed stack and explicitly accepted manual additions matched across {} planned runs.", plan.runs.len())
            } else {
                format!(
                    "exact frozen stack matched across {} planned WeiDU runs",
                    plan.runs.len()
                )
            },
        };
        if layout.primary_role() != GameRole::Iwdee {
            crate::cir_setup::apply_default_for_finished_game(
                layout.game_root(),
                &bg2_entries,
                None,
            )
            .map_err(StepFailure::new)?;
        }
        // Game updates later compare the folder with what the installer finished.
        let game_files =
            crate::game_files::capture(layout.game_root()).map_err(StepFailure::new)?;
        self.persist_named_evidence("final", "game-files", &game_files)?;
        self.persist_named_evidence("final", "state", &final_state)?;
        let short_name = if layout.primary_role() == GameRole::Iwdee {
            "CEIWD"
        } else {
            "CEBG"
        };
        let _ = crate::ingame_debug::sync_for_managed_install(
            &self.created.managed_root,
            None,
            short_name,
        );
        let _ = crate::ingame_qol::sync_for_managed_install(&self.created.managed_root);
        Ok(())
    }
}

impl<S: EventSink> ReceiptWriter for GuardedCliDependencies<'_, S> {
    fn write(&mut self, draft: &ReceiptDraft) -> Result<(), StepFailure> {
        let store = ReceiptStore::open(&self.created.managed_root, &self.created.install_id)
            .map_err(|error| StepFailure::new(error.to_string()))?;
        self.recheck_application_data()?;
        let registry = ManagedInstallRegistry::open_or_create(&self.app_data)
            .map_err(|error| StepFailure::new(error.to_string()))?;
        let artifacts = self
            .created
            .artifact_identities
            .iter()
            .map(|identity| self.load_named_evidence("artifacts", &identity.id))
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .flatten()
            .collect();
        let weidu_tools = self
            .created
            .tool_identities
            .iter()
            .map(|identity| self.load_named_evidence("tools", &identity.id))
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .flatten()
            .collect();
        let runs = draft
            .effective_plan()
            .runs
            .iter()
            .map(|run| self.load_run_receipt(run))
            .collect::<Result<Vec<_>, _>>()?;
        let final_state = self.load_named_evidence("final", "state")?;
        let evidence = ReceiptEvidence {
            versions: ReceiptVersions {
                application: self
                    .frozen
                    .application_version
                    .clone()
                    .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_owned()),
                engine: env!("CARGO_PKG_VERSION").to_owned(),
                manifest_schema: self.frozen.collection.schema,
                recipe: self
                    .frozen
                    .recipe_version(&self.created.recipe_payload_sha256),
            },
            source_games: self
                .frozen
                .sources()
                .into_iter()
                .map(FrozenSource::receipt)
                .collect(),
            artifacts,
            weidu_tools,
            runs,
            final_state,
        };
        ManagedReceiptWriter::new(
            store,
            registry,
            self.frozen.effective_display_name().to_owned(),
            evidence,
        )
        .with_recipe_id(self.frozen.recipe_id.clone())
        .write(draft)
    }
}

impl<S: EventSink> CampaignClock for GuardedCliDependencies<'_, S> {
    fn now_millis(&mut self) -> Result<u64, StepFailure> {
        unix_millis()
    }
}

fn step_error(error: impl std::fmt::Display) -> StepFailure {
    StepFailure::new(error.to_string())
}

// Preserve a stable folder category through the existing string-only campaign ledger.
// This affects explanation only; retry eligibility still comes from the durable checks.
fn stage_error(error: crate::error::EngineError) -> StepFailure {
    match error.folder_failure_code() {
        Some(code) => StepFailure::new(format!("[{code}] {error}")),
        None => step_error(error),
    }
}

fn folder_step_code(reason: &str) -> Option<&'static str> {
    [
        "folder_access_denied",
        "folder_unavailable",
        "folder_in_use",
        "folder_conflict",
        "folder_failed",
    ]
    .into_iter()
    .find(|code| reason.starts_with(&format!("[{code}] ")))
}

fn unix_millis() -> Result<u64, StepFailure> {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| StepFailure::new("system clock is earlier than the Unix epoch"))?
        .as_millis();
    u64::try_from(millis).map_err(|_| StepFailure::new("system timestamp does not fit u64"))
}

fn ensure_directories(path: &Path) -> Result<(), StepFailure> {
    let absolute = std::path::absolute(path).map_err(step_error)?;
    let mut missing = Vec::new();
    let mut cursor = absolute.as_path();
    loop {
        match fs::symlink_metadata(cursor) {
            Ok(metadata) => {
                if crate::reparse::metadata_is_link(cursor, &metadata) || !metadata.is_dir() {
                    return Err(StepFailure::new(format!(
                        "path ancestor is not a direct directory: {}",
                        cursor.display()
                    )));
                }
                break;
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                missing.push(cursor.to_path_buf());
                cursor = cursor.parent().ok_or_else(|| {
                    StepFailure::new(format!(
                        "path has no existing ancestor: {}",
                        absolute.display()
                    ))
                })?;
            }
            Err(error) => return Err(step_error(error)),
        }
    }
    for directory in missing.into_iter().rev() {
        match fs::create_dir(&directory) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(step_error(error)),
        }
        let metadata = fs::symlink_metadata(&directory).map_err(step_error)?;
        if crate::reparse::metadata_is_link(&directory, &metadata) || !metadata.is_dir() {
            return Err(StepFailure::new(format!(
                "created path is not a direct directory: {}",
                directory.display()
            )));
        }
    }
    Ok(())
}

fn pre_spawn_file_digests(
    attempt: &StepAttempt,
    kind: MutationKind,
    has_marker: bool,
) -> Result<BTreeMap<String, String>, StepFailure> {
    for directory in attempt.evidence_root.ancestors() {
        let metadata = fs::symlink_metadata(directory).map_err(step_error)?;
        if crate::reparse::metadata_is_link(directory, &metadata) || !metadata.is_dir() {
            return Err(StepFailure::new(format!(
                "pre-spawn evidence directory is not direct: {}",
                directory.display()
            )));
        }
    }
    let prepared = match kind {
        MutationKind::InvocationBuild => false,
        MutationKind::ProcessSpawn => true,
        _ => {
            return Err(StepFailure::new(
                "cannot record a non-install guard as pre-spawn evidence",
            ))
        }
    };
    let mut files = BTreeMap::new();
    let mut marker_found = false;
    for entry in fs::read_dir(&attempt.evidence_root).map_err(step_error)? {
        let entry = entry.map_err(step_error)?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| StepFailure::new("pre-spawn evidence filename is not Unicode"))?;
        if name == PRE_SPAWN_FAILURE_FILE && has_marker {
            read_direct_file(&entry.path())?;
            marker_found = true;
            continue;
        }
        if name != BEFORE_LOG_FILE
            && !(prepared
                && matches!(
                    name.as_str(),
                    INVOCATION_FILE
                        | DEBUG_LOG_FILE
                        | CONFIG_FILES_EVIDENCE_FILE
                        | "eet-compatibility.json"
                        | "ui-invocation-compatibility.json"
                ))
        {
            return Err(StepFailure::new(format!(
                "unexpected evidence in an unstarted WeiDU attempt: {name}"
            )));
        }
        let bytes = read_direct_file(&entry.path())?;
        if name == DEBUG_LOG_FILE && !bytes.is_empty() {
            return Err(StepFailure::new(
                "pre-spawn debug evidence contains possible WeiDU output",
            ));
        }
        files.insert(name, sha256_bytes(&bytes));
    }
    if !files.contains_key(BEFORE_LOG_FILE)
        || (prepared
            && (!files.contains_key(INVOCATION_FILE) || !files.contains_key(DEBUG_LOG_FILE)))
        || has_marker != marker_found
    {
        return Err(StepFailure::new(
            "required pre-spawn attempt evidence is missing",
        ));
    }
    Ok(files)
}

fn write_json_once<T: Serialize>(path: &Path, value: &T) -> Result<(), StepFailure> {
    let mut bytes = serde_json::to_vec_pretty(value).map_err(step_error)?;
    bytes.push(b'\n');
    write_bytes_once(path, &bytes)
}

fn write_bytes_once(path: &Path, bytes: &[u8]) -> Result<(), StepFailure> {
    let parent = path
        .parent()
        .ok_or_else(|| StepFailure::new(format!("path has no parent: {}", path.display())))?;
    ensure_directories(parent)?;
    if holds_once(path, bytes)? {
        return Ok(());
    }
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)
        .map_err(step_error)?;
    file.write_all(bytes).map_err(step_error)?;
    file.sync_all().map_err(step_error)
}

/// Whether the create-once file `path` exists already, which is only fine when it is a direct
/// file holding exactly `bytes`.
fn holds_once(path: &Path, bytes: &[u8]) -> Result<bool, StepFailure> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => {
            if crate::reparse::metadata_is_link(path, &metadata) || !metadata.is_file() {
                return Err(StepFailure::new(format!(
                    "evidence path is not a direct file: {}",
                    path.display()
                )));
            }
            let existing = fs::read(path).map_err(step_error)?;
            if existing != bytes {
                return Err(StepFailure::new(format!(
                    "create-once evidence differs at {}",
                    path.display()
                )));
            }
            Ok(true)
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(step_error(error)),
    }
}

/// Test builds end the process, as a crash would, right after the accepted changed download of
/// the artifact that `CHRIZ_BG_COLLECTION_TEST_EXIT_AFTER_ACCEPTED` names is recorded and before
/// its step completes.
#[cfg(any(debug_assertions, feature = "test-hooks"))]
fn exit_after_accepted_for_test(artifact_id: &str) {
    if std::env::var("CHRIZ_BG_COLLECTION_TEST_EXIT_AFTER_ACCEPTED")
        .ok()
        .as_deref()
        == Some(artifact_id)
    {
        std::process::exit(86);
    }
}
/// Test builds stop [`publish_contained_json`] halfway through a record in the evidence folder that
/// `CHRIZ_BG_COLLECTION_TEST_INTERRUPT_RECORD` names, as a crash would: half of the record is
/// written and its temporary file stays behind.
#[cfg(any(debug_assertions, feature = "test-hooks"))]
fn interrupt_record_for_test(
    mut temporary: tempfile::NamedTempFile,
    path: &Path,
    bytes: &[u8],
) -> Result<tempfile::NamedTempFile, StepFailure> {
    let folder = path
        .parent()
        .and_then(Path::file_name)
        .and_then(|name| name.to_str());
    if folder.is_none()
        || std::env::var("CHRIZ_BG_COLLECTION_TEST_INTERRUPT_RECORD")
            .ok()
            .as_deref()
            != folder
    {
        return Ok(temporary);
    }
    temporary
        .write_all(&bytes[..bytes.len() / 2])
        .map_err(step_error)?;
    temporary.keep().map_err(|error| step_error(error.error))?;
    Err(StepFailure::new(format!(
        "test interruption while recording {}",
        path.display()
    )))
}

fn ensure_empty_file(path: &Path) -> Result<(), StepFailure> {
    match fs::symlink_metadata(path) {
        Ok(metadata)
            if !crate::reparse::metadata_is_link(path, &metadata) && metadata.is_file() =>
        {
            Ok(())
        }
        Ok(_) => Err(StepFailure::new(format!(
            "process evidence is not a direct file: {}",
            path.display()
        ))),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => write_bytes_once(path, b""),
        Err(error) => Err(step_error(error)),
    }
}

fn read_required_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, StepFailure> {
    serde_json::from_slice(&read_direct_file(path)?).map_err(step_error)
}

fn read_optional_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<Option<T>, StepFailure> {
    match fs::symlink_metadata(path) {
        Ok(_) => read_required_json(path).map(Some),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(step_error(error)),
    }
}

fn read_direct_file(path: &Path) -> Result<Vec<u8>, StepFailure> {
    let metadata = fs::symlink_metadata(path).map_err(step_error)?;
    if crate::reparse::metadata_is_link(path, &metadata) || !metadata.is_file() {
        return Err(StepFailure::new(format!(
            "evidence is not a direct regular file: {}",
            path.display()
        )));
    }
    fs::read(path).map_err(step_error)
}

fn sync_direct_file(path: &Path) -> Result<(), StepFailure> {
    let metadata = fs::symlink_metadata(path).map_err(step_error)?;
    if crate::reparse::metadata_is_link(path, &metadata) || !metadata.is_file() {
        return Err(StepFailure::new(format!(
            "cannot sync non-direct evidence file: {}",
            path.display()
        )));
    }
    OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .and_then(|file| file.sync_all())
        .map_err(step_error)
}

fn read_optional_weidu_log(root: &Path) -> Result<Vec<u8>, StepFailure> {
    let path = root.join("WeiDU.log");
    match fs::symlink_metadata(&path) {
        Ok(_) => read_direct_file(&path),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(step_error(error)),
    }
}

fn directory_bytes(root: &Path) -> Result<u64, StepFailure> {
    let metadata = fs::symlink_metadata(root).map_err(step_error)?;
    if crate::reparse::metadata_is_link(root, &metadata) || !metadata.is_dir() {
        return Err(StepFailure::new(format!(
            "source tree root is not a direct directory: {}",
            root.display()
        )));
    }
    let mut total = 0_u64;
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(&directory).map_err(step_error)? {
            let entry = entry.map_err(step_error)?;
            let path = entry.path();
            let metadata = fs::symlink_metadata(&path).map_err(step_error)?;
            if crate::reparse::metadata_is_link(&path, &metadata) {
                return Err(StepFailure::new(format!(
                    "source tree contains a link or reparse point: {}",
                    path.display()
                )));
            }
            if metadata.is_dir() {
                pending.push(path);
            } else if metadata.is_file() {
                total = total
                    .checked_add(metadata.len())
                    .ok_or_else(|| StepFailure::new("source tree byte count overflowed u64"))?;
            } else {
                return Err(StepFailure::new(format!(
                    "source tree contains an unsupported filesystem entry: {}",
                    path.display()
                )));
            }
        }
    }
    Ok(total)
}

fn expected_log_components(
    plan: &InstallPlan,
    mods: &BTreeMap<String, ModFile>,
    target: GameRoot,
) -> Result<Vec<LogComponentReceipt>, StepFailure> {
    let mut expected = Vec::new();
    for run in plan.runs.iter().filter(|run| run.target == target) {
        let mod_file = mods.get(&run.mod_id).ok_or_else(|| {
            StepFailure::new(format!("frozen installer {:?} is missing", run.mod_id))
        })?;
        expected.extend(run.components.iter().map(|component| LogComponentReceipt {
            tp2: mod_file.tp2.replace('\\', "/").to_ascii_lowercase(),
            language: mod_file.language,
            component: *component,
        }));
    }
    Ok(expected)
}

fn non_prefix_component_diagnostic(
    before: &str,
    after: &str,
    run_id: &str,
    mod_id: &str,
    tp2: &str,
    language: u32,
    requested: &[u32],
) -> Option<String> {
    if requested.is_empty() || has_new_uninstall_comment(before, after) {
        return None;
    }
    let before_entries = parse_active_entries(before).ok()?;
    let after_entries = parse_active_entries(after).ok()?;
    if after_entries.len() < before_entries.len()
        || !before_entries
            .iter()
            .zip(&after_entries)
            .all(|(left, right)| same_log_entry(left, right))
    {
        return None;
    }

    let tp2_key = normalize_tp2_key(tp2);
    let appended = &after_entries[before_entries.len()..];
    if appended.is_empty()
        || appended
            .iter()
            .any(|entry| entry.tp2_key != tp2_key || entry.language != language)
    {
        return None;
    }

    // This is explanatory evidence only, never permission to resume. A missing
    // component and a different order can occur together; do not lose either
    // diagnosis by requiring the recorded subset to be an ordered subsequence.
    let requested_set = requested.iter().copied().collect::<BTreeSet<_>>();
    if requested_set.len() != requested.len() {
        return None;
    }
    let mut installed = Vec::with_capacity(appended.len());
    let mut installed_set = BTreeSet::new();
    for entry in appended {
        if !requested_set.contains(&entry.component)
            || !installed_set.insert(entry.component)
            || before_entries
                .iter()
                .any(|previous| same_log_entry(previous, entry))
        {
            return None;
        }
        installed.push(entry.component);
    }
    let missing = requested
        .iter()
        .copied()
        .filter(|component| !installed_set.contains(component))
        .collect::<Vec<_>>();
    let expected_installed = requested
        .iter()
        .copied()
        .filter(|component| installed_set.contains(component))
        .collect::<Vec<_>>();
    let order_differs = installed != expected_installed;
    if missing.is_empty() && !order_differs {
        return None;
    }

    let mut detail = format!(
        "For run {run_id:?} (mod {mod_id:?}), {} of {} requested components are recorded. Previously installed components are still recorded in the same order.",
        installed.len(),
        requested.len(),
    );
    if !missing.is_empty() {
        let missing = missing
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        detail.push_str(&format!(
            " Components {missing} are not recorded as installed. Missing rows do not identify the cause; see the attempt diagnostics."
        ));
    }
    if order_differs {
        detail.push_str(&format!(
            " Component order differs from the recipe: expected the recorded components in order {expected_installed:?}, found {installed:?}."
        ));
    }
    Some(detail)
}

/// Whether every prompt of `requested`, the components of an attempt at `run`, was answered,
/// apart from those of `uninstalled`, which it did not install. `prompts` follow the order in
/// which the attempt prepared them, the order of the run's scripts.
fn installed_prompts_answered(
    run: &PlannedRun,
    requested: &[u32],
    uninstalled: &[u32],
    prompts: &[PromptReceipt],
) -> bool {
    let mut prompts = prompts.iter();
    for script in run
        .prompt_scripts
        .iter()
        .filter(|script| requested.contains(&script.component.component))
    {
        let installed = !uninstalled.contains(&script.component.component);
        for _ in &script.steps {
            match prompts.next() {
                Some(prompt) if prompt.matched || !installed => {}
                _ => return false,
            }
        }
    }
    prompts.next().is_none()
}

fn stack_disturbed_reconciliation(
    before: &str,
    after: &str,
    run_id: &str,
    mod_id: &str,
    tp2: &str,
    language: u32,
    requested: &[u32],
) -> InstallReconciliation {
    let reason = non_prefix_component_diagnostic(
        before, after, run_id, mod_id, tp2, language, requested,
    )
    .map_or_else(
        || "WeiDU.log changed outside the exact frozen component suffix".to_owned(),
        |detail| {
            format!("The mod's recorded result does not match the installation recipe. {detail}")
        },
    );
    InstallReconciliation::FreshCopyRequired { reason }
}

fn same_log_entry(left: &LogEntry, right: &LogEntry) -> bool {
    left.tp2_key == right.tp2_key
        && left.language == right.language
        && left.component == right.component
}

fn log_component_receipt(entry: &LogEntry) -> LogComponentReceipt {
    LogComponentReceipt {
        tp2: entry.tp2_key.clone(),
        language: entry.language,
        component: entry.component,
    }
}

pub(crate) fn select_terminal_evidence<'a>(debug: &'a [u8], stdout: &'a [u8]) -> &'a [u8] {
    // Setup-name WeiDU can redirect its detailed log to SETUP-<MOD>.DEBUG beside the
    // executable even when --log names our attempt path. In that case the requested
    // debug file contains only a header, while the runner's synchronized per-attempt
    // stdout still contains WeiDU's terminal component results. Never replace partial
    // debug evidence: a single recognized marker keeps debug authoritative so missing
    // or contradictory component results continue to fail closed.
    if parse_terminal_statuses(&String::from_utf8_lossy(debug)).is_empty() {
        stdout
    } else {
        debug
    }
}

fn inferred_success_exit_code(statuses: &[DebugStatus]) -> Option<i32> {
    if statuses.is_empty()
        || statuses.iter().any(|status| {
            matches!(
                status,
                DebugStatus::NotInstalledDueToErrors | DebugStatus::Skipped
            )
        })
    {
        return None;
    }
    if statuses.contains(&DebugStatus::InstalledWithWarnings) {
        Some(3)
    } else {
        Some(0)
    }
}

/// How a later acquisition of an artifact relates to its accepted first acquisition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LaterAcquisition {
    /// The first acquisition evidence itself, or a cache hit on that same download: routine
    /// reuse that adds no provenance and is not recorded.
    Identical,
    /// The same pinned archive from the same authored source, observed with a different final
    /// URL (signed single-use redirects) or acquired anew (a re-download after the download
    /// cache was lost).
    Reacquired,
}

/// Decide whether `observed` may stand in for the write-once `first` acquisition.
///
/// The first acquisition always remains the receipt of record. A later acquisition is
/// accepted when it names the same artifact, version and authored source URL and its
/// verified bytes have the same length and SHA-256; its final URL and Hit/Downloaded outcome
/// are transport details. Manual import versus download is not: the acquisition policy is
/// frozen, so such a switch means the recipe changed.
fn retain_first_acquisition_receipt(
    first: &ArtifactReceipt,
    observed: &ArtifactReceipt,
) -> Result<LaterAcquisition, StepFailure> {
    let cache_hit_on_first_download = first.cache_outcome == ArtifactCacheOutcome::Downloaded
        && observed.cache_outcome == ArtifactCacheOutcome::Hit
        && ArtifactReceipt {
            cache_outcome: ArtifactCacheOutcome::Downloaded,
            ..observed.clone()
        } == *first;
    if first == observed || cache_hit_on_first_download {
        return Ok(LaterAcquisition::Identical);
    }
    let same_archive = first.id == observed.id
        && first.version == observed.version
        && first.original_url == observed.original_url
        && first.length == observed.length
        && first.sha256 == observed.sha256;
    let same_policy = (first.cache_outcome == ArtifactCacheOutcome::Manual)
        == (observed.cache_outcome == ArtifactCacheOutcome::Manual);
    if same_archive && same_policy {
        return Ok(LaterAcquisition::Reacquired);
    }
    // The download cache lost the file this installation started with, and the official link
    // now serves another one. Mixing the two releases in one installation is not safe.
    let same_source = first.id == observed.id
        && first.version == observed.version
        && first.original_url == observed.original_url;
    if same_source
        && same_policy
        && (first.served_difference.is_some() || observed.served_difference.is_some())
    {
        return Err(StepFailure::new(format!(
            "The download of {} changed while this installation was running: it started with \
             {}, and its official link now serves {}. The download folder no longer holds the \
             file this installation started with, so it cannot continue. Start a new \
             installation to install the current version.",
            first.id,
            acquired_file(first),
            acquired_file(observed)
        )));
    }
    Err(StepFailure::new(format!(
        "artifact {:?} differs from its first acquisition evidence",
        first.id
    )))
}

/// The acquired file of `receipt`, for messages.
fn acquired_file(receipt: &ArtifactReceipt) -> String {
    match &receipt.served_difference {
        Some(difference) => describe_download(&difference.served),
        None => format!(
            "the reviewed version ({} bytes, SHA-256 {})",
            receipt.length, receipt.sha256
        ),
    }
}

/// Prepares the managed layout recorded by a frozen recipe: EET with both sources, or one
/// standalone game.
fn frozen_layout(
    managed_root: &Path,
    frozen: &FrozenCliRecipe,
) -> crate::error::Result<ManagedLayout> {
    let mut layout = match &frozen.bg1 {
        Some(bg1) => ManagedLayout::prepare(managed_root, &bg1.root, &frozen.bg2.root),
        None => ManagedLayout::prepare_standalone(managed_root, frozen.bg2.role, &frozen.bg2.root),
    }?;
    for role in [GameRole::BgeeSod, frozen.bg2.role] {
        let mut patterns = Vec::<String>::new();
        for profile in frozen.profiles.iter().filter(|p| p.role == role) {
            for pattern in left_out_root_patterns(profile) {
                if !patterns
                    .iter()
                    .any(|known| known.eq_ignore_ascii_case(&pattern))
                {
                    patterns.push(pattern);
                }
            }
        }
        layout = layout.leaving_out(role, patterns);
    }
    Ok(layout)
}

fn sanitize_prompt_answer(answer: &str, bg1: Option<&Path>, bg2: &Path) -> String {
    match bg1 {
        Some(bg1) => answer
            .replace(&bg1.display().to_string(), "<staged-bg1>")
            .replace(&bg2.display().to_string(), "<staged-bg2>"),
        None => answer.replace(&bg2.display().to_string(), "<staged-game>"),
    }
}

/// The verified launch executable: InfinityLoader when EEex is selected or present, otherwise
/// the game's own executable named by `fallback` (`Baldur.exe` for EET, or the standalone
/// game's profile executable such as `icewind.exe`). `root_label` names the folder in errors.
fn verified_launch_path(
    plan: &InstallPlan,
    game_root: &Path,
    fallback: &str,
    root_label: &str,
) -> Result<PathBuf, StepFailure> {
    let infinity_loader = game_root.join("InfinityLoader.exe");
    if plan
        .runs
        .iter()
        .any(|run| run.mod_id.eq_ignore_ascii_case("eeex"))
    {
        return direct_regular_file(&infinity_loader)
            .then_some(infinity_loader)
            .ok_or_else(|| {
                StepFailure::new(format!(
                    "EEex is selected but InfinityLoader.exe is unavailable in the {root_label}"
                ))
            });
    }
    if direct_regular_file(&infinity_loader) {
        return Ok(infinity_loader);
    }
    let vanilla = game_root.join(fallback);
    if direct_regular_file(&vanilla) {
        return Ok(vanilla);
    }
    let role = if fallback.eq_ignore_ascii_case("icewind.exe") {
        GameRole::Iwdee
    } else {
        GameRole::Bg2ee
    };
    if let Some(resolved) = crate::games::resolve_game_executable(
        &crate::games::SystemFileSystem,
        game_root,
        role,
        fallback,
    ) {
        let candidate = game_root.join(resolved);
        if direct_regular_file(&candidate) {
            return Ok(candidate);
        }
    }
    Err(StepFailure::new(format!(
        "{root_label} has no verified launch executable"
    )))
}

fn direct_regular_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|metadata| {
        !crate::reparse::metadata_is_link(path, &metadata) && metadata.is_file()
    })
}

fn load_recipe(recipe: &Path) -> Result<Manifest, CliError> {
    Manifest::load(recipe).map_err(|error| {
        CliError::new(
            "recipe_load_failed",
            format!("could not load recipe {}: {error}", recipe.display()),
        )
    })
}

fn load_profiles(recipe: &Path) -> Result<GameProfiles, CliError> {
    let path = recipe.join(GAME_PROFILE_DIRECTORY);
    GameProfiles::load(&path).map_err(|error| {
        CliError::new(
            "game_profiles_failed",
            format!(
                "could not load game profiles from {}: {error}",
                path.display()
            ),
        )
    })
}

fn split_assignment<'a>(
    authored: &'a str,
    label: &'static str,
) -> Result<(&'a str, &'a str), CliError> {
    let Some((key, value)) = authored.split_once('=') else {
        return Err(CliError::new(
            "invalid_selection",
            format!("{label} {authored:?} must use key=value"),
        ));
    };
    if key.is_empty() || value.is_empty() {
        return Err(CliError::new(
            "invalid_selection",
            format!("{label} {authored:?} must use nonempty key=value"),
        ));
    }
    Ok((key, value))
}

fn canonical_direct_directory(path: &Path, label: &str) -> Result<PathBuf, CliError> {
    validate_direct_directory(path, label)?;
    crate::reparse::canonicalize_flexible(path).map_err(|source| {
        CliError::new(
            "report_unavailable",
            format!(
                "could not canonicalize {label} {}: {source}",
                path.display()
            ),
        )
    })
}

fn validate_direct_directory(path: &Path, label: &str) -> Result<(), CliError> {
    let metadata = fs::symlink_metadata(path).map_err(|source| {
        CliError::new(
            "report_unavailable",
            format!("could not inspect {label} {}: {source}", path.display()),
        )
    })?;
    if crate::reparse::metadata_is_link(path, &metadata) || !metadata.is_dir() {
        return Err(CliError::new(
            "report_unavailable",
            format!("{label} is not a direct directory: {}", path.display()),
        ));
    }
    Ok(())
}

/// Stable phase labels used by human CLI output.
pub fn human_plan_lines(report: &PlanReport) -> Vec<String> {
    let groups = report.evaluation.groups.iter().map(|group| {
        let title = report
            .evaluation
            .view
            .groups
            .iter()
            .find(|view| view.id == group.id)
            .map_or(group.id.as_str(), |view| view.title.as_str());
        let state = match group.state {
            FeatureGroupState::On => "on",
            FeatureGroupState::Off => "off",
            FeatureGroupState::Mixed => "mixed",
        };
        let variants = if group.variants.is_empty() {
            String::new()
        } else {
            format!(
                ", {} of {} available variants picked",
                group
                    .variants
                    .iter()
                    .filter(|variant| variant.selected)
                    .count(),
                group
                    .variants
                    .iter()
                    .filter(|variant| variant.available)
                    .count()
            )
        };
        format!(
            "Group {} ({title}): {state}, {} of {} available selected{variants}",
            group.id,
            group.selected_members.len(),
            group.available_members.len()
        )
    });
    let runs = report
        .evaluation
        .plan
        .runs
        .iter()
        .enumerate()
        .map(|(index, run)| {
            let components = run
                .components
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(",");
            format!(
                "{:03} {:?} {:?} {} {} [{}]",
                index + 1,
                run.phase,
                run.target,
                run.run_id,
                run.mod_id,
                components
            )
        });
    groups.chain(runs).collect()
}

/// Return preset choices with CLI overrides applied; useful to freeze new campaigns.
fn selection_choices(
    manifest: &Manifest,
    preset_id: &str,
    platform: &str,
    overrides: &SelectionOverrides,
) -> Result<BTreeMap<String, String>, CliError> {
    let preset = manifest.presets.get(preset_id).ok_or_else(|| {
        CliError::new("invalid_selection", format!("unknown preset {preset_id:?}"))
    })?;
    let mut choices = preset.selections.clone();
    // Explicit `--feature` overrides apply first, so group expansion sees them: a prerequisite
    // outside the group switched on by `--feature` makes a dependent member available to
    // `--group ...=on`. A prerequisite that is itself a member comes on with the group.
    let mut explicit_features = BTreeMap::new();
    for authored in &overrides.features {
        let (id, value) = split_assignment(authored, "feature override")?;
        if !matches!(value, "on" | "off" | "true" | "false") {
            return Err(CliError::new(
                "invalid_selection",
                format!(
                    "feature override {authored:?} must use on/off (true/false are accepted aliases)"
                ),
            ));
        }
        choices.insert(id.to_owned(), value.to_owned());
        explicit_features.insert(id.to_owned(), matches!(value, "on" | "true"));
    }
    // Groups then expand in command-line order against that state plus earlier groups. A group
    // never overwrites a feature chosen explicitly, so `--feature` always wins for a member. In a
    // variant's choice group, an explicit choice that disagrees with the group leaves the whole
    // choice to the explicit choices; one that agrees, such as the variant option itself, still
    // lets the group deselect the other options, so they never both stay requested.
    let choice_group_of = manifest
        .collection
        .features
        .iter()
        .filter_map(|feature| Some((feature.id.as_str(), feature.choice_group.as_deref()?)))
        .collect::<BTreeMap<_, _>>();
    for authored in &overrides.groups {
        let (id, value) = split_assignment(authored, "group override")?;
        let target = match value {
            "on" => FeatureGroupTarget::On,
            "off" => FeatureGroupTarget::Off,
            _ => {
                return Err(CliError::new(
                    "invalid_selection",
                    format!("group override {authored:?} must use on or off"),
                ))
            }
        };
        let changes = feature_group_changes(
            manifest,
            &Selection {
                platform: platform.to_owned(),
                choices: choices.clone(),
            },
            id,
            target,
        )
        .map_err(|error| CliError::new("invalid_selection", error.to_string()))?;
        let overridden_choices = changes
            .iter()
            .filter(|(feature_id, selected)| {
                explicit_features
                    .get(feature_id.as_str())
                    .is_some_and(|explicit| explicit != *selected)
            })
            .filter_map(|(feature_id, _)| choice_group_of.get(feature_id.as_str()).copied())
            .collect::<BTreeSet<_>>();
        for (feature_id, selected) in changes {
            let left_to_explicit = explicit_features.contains_key(&feature_id)
                || choice_group_of
                    .get(feature_id.as_str())
                    .is_some_and(|choice| overridden_choices.contains(choice));
            if !left_to_explicit {
                choices.insert(feature_id, if selected { "on" } else { "off" }.to_owned());
            }
        }
    }
    for authored in &overrides.inputs {
        let (id, value) = split_assignment(authored, "input override")?;
        let Some((feature_id, input_id)) = id.split_once('/') else {
            return Err(CliError::new(
                "invalid_selection",
                format!("input override {authored:?} must name feature-id/input-id"),
            ));
        };
        if feature_id.is_empty() || input_id.is_empty() || input_id.contains('/') {
            return Err(CliError::new(
                "invalid_selection",
                format!("input override {authored:?} must name feature-id/input-id"),
            ));
        }
        let _ = value;
        choices.insert(id.to_owned(), value.to_owned());
    }
    Ok(choices)
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use crate::digest::{plan_digest, selection_digest, sha256_bytes};
    use crate::games::{GameProfiles, GameRole, Storefront};
    use crate::receipt::{ArtifactCacheOutcome, ArtifactReceipt};
    use crate::recipe_view::evaluate;
    use crate::resolve::Selection;
    use crate::session::{CampaignCreated, SourceGameFingerprints};
    use crate::weidu::runner::{RunnerControl, RunnerControlHandle};
    use crate::Manifest;

    use super::{
        archive_content_error, download_unavailable, install_interrupt_handler_with,
        non_prefix_component_diagnostic, render_question, retain_first_acquisition_receipt,
        select_terminal_evidence, selection_choices, stack_disturbed_reconciliation,
        validate_frozen_cli_recipe, AcquireError, Answer, ArtifactKind, FrozenCliRecipe,
        FrozenIdentity, FrozenSource, GameRoot, InstallReconciliation, LaterAcquisition, Question,
        QuestionKind, SelectionOverrides, ServedDownload, CLI_FROZEN_RECIPE_SCHEMA,
    };

    fn downloaded_artifact_receipt() -> ArtifactReceipt {
        ArtifactReceipt {
            id: "test-mod".to_owned(),
            version: "1.0".to_owned(),
            original_url: "https://example.invalid/test-mod.zip".to_owned(),
            final_url: "https://cdn.example.invalid/test-mod.zip".to_owned(),
            length: 42,
            sha256: "ab".repeat(32),
            cache_outcome: ArtifactCacheOutcome::Downloaded,
            served_difference: None,
        }
    }

    /// A BG:EE copy with Siege of Dragonspear merged in (Beamdog) would make DLC Merger refuse
    /// with "already merged" and stop the installation; its merge is left out of the plan
    /// instead. Every other copy keeps the plan exactly.
    #[test]
    fn a_source_with_merged_sod_leaves_out_only_dlc_mergers_merge() {
        use crate::games::{Eligibility, FindingKind, GameCandidate, GameFinding};

        let manifest =
            Manifest::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../manifest")).unwrap();
        let run = |run_id: &str, mod_id: &str, components: Vec<u32>| crate::resolve::PlannedRun {
            run_id: run_id.to_owned(),
            mod_id: mod_id.to_owned(),
            target: GameRoot::Bg1,
            phase: crate::manifest::Phase::Bg1Preparation,
            components,
            args: Vec::new(),
            postconditions: Vec::new(),
            artifact_id: mod_id.to_owned(),
            weidu_artifact_id: "weidu".to_owned(),
            prompt_scripts: Vec::new(),
        };
        let other = manifest
            .mods
            .keys()
            .find(|id| id.as_str() != "dlcmerger")
            .unwrap()
            .clone();
        assert!(manifest.mods.contains_key("dlcmerger"));
        let plan = super::InstallPlan {
            runs: vec![
                run("dlcmerger-bg1", "dlcmerger", vec![1]),
                run("other-bg1", &other, vec![0, 1]),
            ],
        };
        let candidate = |findings: Vec<GameFinding>| GameCandidate {
            role: GameRole::BgeeSod,
            storefront: Storefront::Beamdog,
            root: PathBuf::from(r"C:\Games\00806"),
            build: Some("2.6.6.0".to_owned()),
            eligibility: Eligibility::Experimental,
            findings,
            fingerprint: Some("ab".repeat(32)),
        };

        let unchanged =
            super::without_runs_the_sources_provide(&plan, &manifest.mods, &candidate(Vec::new()));
        assert_eq!(unchanged, plan);

        let merged = candidate(vec![GameFinding {
            kind: FindingKind::SodMerged,
            message: "merged".to_owned(),
            paths: Vec::new(),
        }]);
        let adapted = super::without_runs_the_sources_provide(&plan, &manifest.mods, &merged);
        assert_eq!(adapted.runs, vec![plan.runs[1].clone()]);
    }

    #[test]
    fn frozen_infinity_retry_requires_exact_terminal_failure_and_unchanged_unstarted_evidence() {
        use super::{GuardedCliDependencies, StepAttempt};
        use crate::events::ChannelSink;
        use crate::games::{Eligibility, GameCandidate};
        use crate::manifest::InvocationMode;
        use crate::session::{SessionEvent, SessionStore};

        for case in [
            "valid",
            "wrong-reason",
            "wrong-pin",
            "wrong-run",
            "changed-log",
            "runner-output",
            "debug-output",
            "prepared-invocation",
            "wrong-attempt",
        ] {
            let temp = tempfile::tempdir().unwrap();
            let root = temp.path().canonicalize().unwrap();
            let manifest =
                Manifest::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../manifest")).unwrap();
            let authored = manifest
                .collection
                .runs
                .iter()
                .find(|run| run.run_id == "game-interface-infinity-bg2")
                .unwrap();
            let mut run = crate::resolve::PlannedRun {
                run_id: authored.run_id.clone(),
                mod_id: authored.mod_id.clone(),
                target: authored.phase.game_root(),
                phase: authored.phase,
                components: authored.components.clone(),
                args: authored.args.clone(),
                postconditions: authored.postconditions.clone(),
                artifact_id: "infinity-ui-1.28".into(),
                weidu_artifact_id: "weidu-249-amd64".into(),
                prompt_scripts: vec![],
            };
            if case == "wrong-run" {
                run.run_id = "other-run".into();
            }
            let mut frozen = frozen_recipe_fixture();
            frozen.mods = manifest.mods;
            frozen.artifacts = manifest.artifacts;
            frozen.mods.get_mut("infinity-ui").unwrap().invocation_mode =
                InvocationMode::ExplicitTp2;
            if case == "wrong-pin" {
                frozen
                    .artifacts
                    .get_mut("infinity-ui-1.28")
                    .unwrap()
                    .source
                    .sha256 = "00".repeat(32);
            }
            frozen.plan.runs = vec![run.clone()];
            let mut created =
                created_for_frozen_recipe(&frozen, serde_json::to_vec(&frozen).unwrap());
            created.managed_root = root.clone();
            created.cache_root = root.join("cache");
            created.staged_bg1 = Some(root.join("bg1"));
            created.staged_bg2 = root.join("game");
            for path in [
                &created.cache_root,
                created.staged_bg1.as_ref().unwrap(),
                &created.staged_bg2,
            ] {
                std::fs::create_dir(path).unwrap();
            }
            let store =
                SessionStore::create(&root, SessionEvent::Created(Box::new(created.clone())))
                    .unwrap();
            let step_id = format!("install:{}", run.run_id);
            store
                .append(SessionEvent::StepStarted {
                    step_id: step_id.clone(),
                    attempt: 1,
                })
                .unwrap();
            store
                .append(SessionEvent::StepFailed {
                    step_id: step_id.clone(),
                    attempt: 1,
                    detail: if case == "wrong-reason" {
                        "some unrelated build error".into()
                    } else {
                        crate::weidu::ui_compat::LEGACY_FAILURE.into()
                    },
                })
                .unwrap();
            let evidence_root = root.join("evidence");
            std::fs::create_dir(&evidence_root).unwrap();
            std::fs::write(evidence_root.join("before.log"), b"").unwrap();
            if case == "changed-log" {
                std::fs::write(created.staged_bg2.join("WeiDU.log"), b"changed").unwrap();
            }
            if case == "runner-output" {
                std::fs::write(evidence_root.join("stdout.log"), b"possible execution").unwrap();
            }
            if case == "debug-output" {
                std::fs::write(evidence_root.join("weidu.debug.log"), b"possible execution")
                    .unwrap();
            }
            if case == "prepared-invocation" {
                std::fs::write(evidence_root.join("invocation.json"), b"{}").unwrap();
            }
            let attempt = StepAttempt {
                step_id,
                attempt: if case == "wrong-attempt" { 2 } else { 1 },
                evidence_root,
            };
            let candidate = GameCandidate {
                role: GameRole::Bg2ee,
                storefront: Storefront::Steam,
                root: root.clone(),
                build: None,
                eligibility: Eligibility::Eligible,
                findings: vec![],
                fingerprint: None,
            };
            let (sink, _events) = ChannelSink::unbounded();
            let dependencies = GuardedCliDependencies::new(
                &created,
                &frozen,
                Some(candidate.clone()),
                candidate,
                root.join("app-data"),
                &sink,
                RunnerControlHandle::default(),
            );
            let result = dependencies.recover_before_spawn(&run, &attempt);
            if case == "valid" {
                assert_eq!(
                    result.unwrap(),
                    Some(InstallReconciliation::Retry { remaining: vec![0] })
                );
            } else {
                assert!(
                    !matches!(result, Ok(Some(InstallReconciliation::Retry { .. }))),
                    "unsafe retry for {case}"
                );
            }
            assert_eq!(
                store.replay().unwrap().records.len(),
                3,
                "inspection must not rewrite history"
            );
        }
    }

    fn frozen_recipe_fixture() -> FrozenCliRecipe {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/manifest");
        let manifest = Manifest::load(&root).expect("load frozen-recipe manifest fixture");
        let choices = selection_choices(
            &manifest,
            "recommended",
            "windows",
            &SelectionOverrides::default(),
        )
        .expect("select frozen-recipe fixture");
        let evaluation = evaluate(
            &manifest,
            &Selection {
                platform: "windows".to_owned(),
                choices,
            },
        )
        .expect("evaluate frozen-recipe fixture");
        let profiles = GameProfiles::load(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/games/profiles"),
        )
        .expect("load game-profile fixtures");
        FrozenCliRecipe {
            release_version: None,
            manual_checkpoints: Vec::new(),
            application_version: None,
            schema: CLI_FROZEN_RECIPE_SCHEMA,
            display_name: Some("Chriz Easy BG".to_owned()),
            collection: manifest.collection,
            artifacts: manifest.artifacts,
            mods: manifest.mods,
            presets: manifest.presets,
            profiles,
            plan: evaluation.plan,
            normalized_selection: evaluation.normalized_selection,
            preset: "recommended".to_owned(),
            bg1: Some(FrozenSource {
                role: GameRole::BgeeSod,
                storefront: Storefront::Steam,
                root: PathBuf::from(r"C:\Legacy BG1"),
                build: Some("2.7.3.0".to_owned()),
                fingerprint: "11".repeat(32),
            }),
            bg2: FrozenSource {
                role: GameRole::Bg2ee,
                storefront: Storefront::Steam,
                root: PathBuf::from(r"C:\Legacy BG2"),
                build: Some("2.7.3.0".to_owned()),
                fingerprint: "22".repeat(32),
            },
            recipe_id: None,
        }
    }

    fn created_for_frozen_recipe(frozen: &FrozenCliRecipe, payload: Vec<u8>) -> CampaignCreated {
        let managed = PathBuf::from(r"C:\Legacy Managed Install");
        let envelope = b"legacy-envelope".to_vec();
        CampaignCreated {
            install_id: "install-legacy".to_owned(),
            attempt_id: "attempt-legacy".to_owned(),
            managed_root: managed.clone(),
            cache_root: PathBuf::from(r"C:\Legacy Cache"),
            recipe_payload_sha256: sha256_bytes(&payload),
            recipe_payload: payload,
            recipe_envelope_sha256: sha256_bytes(&envelope),
            recipe_envelope: envelope,
            selection_sha256: selection_digest(&frozen.normalized_selection)
                .expect("digest frozen selection"),
            normalized_selection: frozen.normalized_selection.clone(),
            plan_sha256: plan_digest(&frozen.plan).expect("digest frozen plan"),
            source_games: SourceGameFingerprints {
                bg1: frozen.bg1.as_ref().map(|bg1| bg1.fingerprint.clone()),
                bg2: frozen.bg2.fingerprint.clone(),
                standalone_role: None,
            },
            artifact_identities: Vec::new(),
            tool_identities: Vec::new(),
            staged_bg1: frozen.bg1.as_ref().map(|_| managed.join("bg1")),
            staged_bg2: managed.join("game"),
        }
    }

    /// "Leave it out" names whole mods that depend on the mod in one sentence and mods that only
    /// lose parts in another, each when it applies and both when both do.
    #[test]
    fn leave_out_texts_name_dependent_mods_and_reduced_mods_where_each_applies() {
        let mut frozen = frozen_recipe_fixture();
        let run = |run_id: &str, mod_id: &str| crate::resolve::PlannedRun {
            run_id: run_id.to_owned(),
            mod_id: mod_id.to_owned(),
            target: GameRoot::Bg2,
            phase: crate::manifest::Phase::Main,
            components: vec![0],
            args: Vec::new(),
            postconditions: Vec::new(),
            artifact_id: mod_id.to_owned(),
            weidu_artifact_id: "weidu".to_owned(),
            prompt_scripts: Vec::new(),
        };
        frozen.plan.runs = vec![
            run("snowytoes-bg2", "snowytoes"),
            run("snowfall-bg2", "snowfall"),
            run("tweaks-bg2", "tweaks"),
        ];
        let question = |removed: &[&str], changed: &[&str]| Question {
            kind: QuestionKind::ChangedDownload,
            artifact_id: "snowytoes".to_owned(),
            artifact_kind: ArtifactKind::Payload,
            reviewed: FrozenIdentity {
                id: "snowytoes".to_owned(),
                version: "1.6".to_owned(),
                sha256: "11".repeat(32),
                length: 10,
            },
            served: Some(ServedDownload {
                filename: Some("snowytoes.zip".to_owned()),
                length: 12,
                sha256: "22".repeat(32),
                link: "https://example.invalid/snowytoes.zip".to_owned(),
                final_url: "https://example.invalid/snowytoes.zip".to_owned(),
                hosts: vec!["example.invalid".to_owned()],
                unreviewed_hosts: Vec::new(),
            }),
            reason: None,
            leave_out: Some(crate::decision::LeaveOutClosure {
                removed_runs: removed.iter().map(|id| (*id).to_owned()).collect(),
                changed_runs: changed.iter().map(|id| run(id, "tweaks")).collect(),
                plan_sha256: "33".repeat(32),
            }),
            failed: None,
        };
        let base = "A newer version of snowytoes was found. The reviewed version is no longer available at this link. Install it anyway?";
        let dependents =
            " If you leave it out, the mods that depend on it are left out too: snowfall.";
        let reduced = " Without it, these are installed without the parts that need it: tweaks.";
        for (removed, changed, expected) in [
            (&["snowytoes-bg2"][..], &[][..], base.to_owned()),
            (
                &["snowytoes-bg2", "snowfall-bg2"][..],
                &[][..],
                format!("{base}{dependents}"),
            ),
            (
                &["snowytoes-bg2"][..],
                &["tweaks-bg2"][..],
                format!("{base}{reduced}"),
            ),
            (
                &["snowytoes-bg2", "snowfall-bg2"][..],
                &["tweaks-bg2"][..],
                format!("{base}{dependents}{reduced}"),
            ),
        ] {
            let texts = render_question(
                &frozen,
                &question(removed, changed),
                &std::collections::BTreeSet::new(),
            );
            assert_eq!(texts.message, expected);
            assert_eq!(texts.focus, Answer::Yes);
        }
    }

    /// When WeiDU went on after the failure, each component it reports as failed is named, and
    /// "Try again" is not offered, because that would install them out of order.
    #[test]
    fn components_weidu_went_past_are_named_together_and_cannot_be_tried_again() {
        let mut frozen = frozen_recipe_fixture();
        frozen.plan.runs = vec![crate::resolve::PlannedRun {
            run_id: "tweaks-bg2".to_owned(),
            mod_id: "tweaks".to_owned(),
            target: GameRoot::Bg2,
            phase: crate::manifest::Phase::Main,
            components: vec![1, 2, 3],
            args: Vec::new(),
            postconditions: Vec::new(),
            artifact_id: "tweaks".to_owned(),
            weidu_artifact_id: "weidu".to_owned(),
            prompt_scripts: Vec::new(),
        }];
        let question = Question {
            kind: QuestionKind::FailedComponent,
            artifact_id: "tweaks".to_owned(),
            artifact_kind: ArtifactKind::Payload,
            reviewed: FrozenIdentity {
                id: "tweaks".to_owned(),
                version: "1".to_owned(),
                sha256: "11".repeat(32),
                length: 10,
            },
            served: None,
            reason: None,
            leave_out: Some(crate::decision::LeaveOutClosure {
                removed_runs: Vec::new(),
                changed_runs: Vec::new(),
                plan_sha256: "33".repeat(32),
            }),
            failed: Some(crate::decision::FailedPart {
                run_id: "tweaks-bg2".to_owned(),
                components: vec![1, 3],
                installed_after: vec![2],
                continues_with: Vec::new(),
                required: None,
                error: None,
                evidence_attempt: None,
            }),
        };

        let texts = render_question(&frozen, &question, &std::collections::BTreeSet::new());

        assert_eq!(
            texts.message,
            "Component 1 and Component 3 (tweaks) could not be installed. Leave them out and continue?"
        );
        assert_eq!(
            texts
                .answers
                .iter()
                .map(|answer| (answer.answer, answer.label.as_str()))
                .collect::<Vec<_>>(),
            [
                (Answer::LeaveOut, "Leave them out and continue"),
                (Answer::No, "Stop the installation"),
            ]
        );
        assert_eq!(texts.details[0], "Run tweaks-bg2, component 1, 3");
        assert_eq!(
            texts.details[1],
            "The installer went on after the error, so trying again would install them out of order."
        );
        assert_eq!(
            texts.after_no,
            "You chose to stop. Resume this installation to answer again."
        );
    }

    /// The question uses the names the player knows from the app: the source name of the mod
    /// and the feature's title, with its choice for an option of a choice.
    #[test]
    fn a_failed_component_is_named_as_the_app_names_it() {
        let mut frozen = frozen_recipe_fixture();
        let feature = |id: &str, title: &str, component: u32, choice: bool| {
            let mut feature = serde_json::json!({
                "id": id,
                "title": title,
                "description": "",
                "category": "rules",
                "source_label": "The Tweaks Anthology",
                "group_label": "Higher HP on Level Up",
                "decision": "default",
                "readiness": "ready",
                "components": [{ "run_id": "cdtweaks-bg2", "component": component }],
            });
            if choice {
                feature["choice_group"] = serde_json::json!("hp-on-level-up");
            }
            serde_json::from_value::<crate::manifest::Feature>(feature).unwrap()
        };
        frozen.collection.features = vec![
            feature("tweaks-hp", "Maximum", 3000, true),
            feature("tweaks-fog", "Disable Fog", 1000, false),
        ];
        frozen.collection.runs = vec![serde_json::from_value(serde_json::json!({
            "run_id": "cdtweaks-bg2",
            "mod_id": "cdtweaks",
            "phase": "main",
            "components": [3000, 1000],
            "args": [],
        }))
        .unwrap()];

        assert_eq!(
            crate::cli::component_title(&frozen, "cdtweaks-bg2", 3000),
            "Higher HP on Level Up: Maximum"
        );
        assert_eq!(
            crate::cli::component_title(&frozen, "cdtweaks-bg2--manual-1", 1000),
            "Disable Fog"
        );
        assert_eq!(
            crate::cli::component_title(&frozen, "cdtweaks-bg2", 7),
            "Component 7"
        );
        assert_eq!(
            crate::cli::mod_display_name(&frozen, "cdtweaks"),
            "The Tweaks Anthology"
        );
        assert_eq!(crate::cli::mod_display_name(&frozen, "unknown"), "unknown");
    }

    /// A component that fails before a later component's prompt leaves that prompt unanswered,
    /// which says nothing about what was installed. A prompt of an installed component that was
    /// not answered does: that installation cannot be trusted.
    #[test]
    fn only_the_prompts_of_installed_components_must_have_been_answered() {
        let script = |component: u32, steps: usize| crate::recipe_view::PromptScript {
            component: crate::manifest::ComponentRef {
                run_id: "bardic-bg2".to_owned(),
                component,
            },
            steps: (0..steps)
                .map(|step| crate::recipe_view::RenderedPromptStep {
                    expected_output: format!("question {step}"),
                    answer: "1".to_owned(),
                })
                .collect(),
        };
        let run = crate::resolve::PlannedRun {
            run_id: "bardic-bg2".to_owned(),
            mod_id: "bardic".to_owned(),
            target: GameRoot::Bg2,
            phase: crate::manifest::Phase::Main,
            components: vec![1, 2, 3],
            args: Vec::new(),
            postconditions: Vec::new(),
            artifact_id: "bardic".to_owned(),
            weidu_artifact_id: "weidu".to_owned(),
            prompt_scripts: vec![script(1, 1), script(3, 2)],
        };
        let prompts = |matched: &[bool]| {
            matched
                .iter()
                .map(|matched| crate::receipt::PromptReceipt {
                    expected_output: "question".to_owned(),
                    answer: "1".to_owned(),
                    matched: *matched,
                })
                .collect::<Vec<_>>()
        };
        let all = [1, 2, 3];

        // Everything was installed: every prompt must have been answered.
        assert!(crate::cli::installed_prompts_answered(
            &run,
            &all,
            &[],
            &prompts(&[true, true, true])
        ));
        assert!(!crate::cli::installed_prompts_answered(
            &run,
            &all,
            &[],
            &prompts(&[true, true, false])
        ));
        // The installer stopped at 2 and never reached the prompts of 3.
        assert!(crate::cli::installed_prompts_answered(
            &run,
            &all,
            &[2, 3],
            &prompts(&[true, false, false])
        ));
        // But 1 was installed without its answer.
        assert!(!crate::cli::installed_prompts_answered(
            &run,
            &all,
            &[2, 3],
            &prompts(&[false, false, false])
        ));
        // 1 failed before its prompt, and the installer went on to ask those of 3.
        assert!(crate::cli::installed_prompts_answered(
            &run,
            &all,
            &[1],
            &prompts(&[false, true, true])
        ));
        // The attempt's own components count, and its record must fit them.
        assert!(crate::cli::installed_prompts_answered(
            &run,
            &[3],
            &[3],
            &prompts(&[false, false])
        ));
        assert!(!crate::cli::installed_prompts_answered(
            &run,
            &[3],
            &[3],
            &prompts(&[false])
        ));
        assert!(!crate::cli::installed_prompts_answered(
            &run,
            &all,
            &[2, 3],
            &prompts(&[true, false, false, false])
        ));
    }

    /// A failed component is named with its mod. What leaves with it is named too, and a long
    /// list of its mod's parts is cut short in the question but kept whole in its details. The
    /// failed mod itself is never among the mods that lose parts.
    #[test]
    fn a_failed_component_question_names_the_mod_the_component_and_what_leaves_with_it() {
        let mut frozen = frozen_recipe_fixture();
        let run = |run_id: &str, mod_id: &str, components: Vec<u32>| crate::resolve::PlannedRun {
            run_id: run_id.to_owned(),
            mod_id: mod_id.to_owned(),
            target: GameRoot::Bg2,
            phase: crate::manifest::Phase::Main,
            components,
            args: Vec::new(),
            postconditions: Vec::new(),
            artifact_id: mod_id.to_owned(),
            weidu_artifact_id: "weidu".to_owned(),
            prompt_scripts: Vec::new(),
        };
        frozen.plan.runs = vec![
            run("tweaks-bg2", "tweaks", (1..=10).collect()),
            run("snowfall-bg2", "snowfall", vec![0]),
            run("rules-bg2", "rules", vec![0, 1]),
        ];
        let question = |continues_with: Vec<u32>| Question {
            kind: QuestionKind::FailedComponent,
            artifact_id: "tweaks".to_owned(),
            artifact_kind: ArtifactKind::Payload,
            reviewed: FrozenIdentity {
                id: "tweaks".to_owned(),
                version: "1".to_owned(),
                sha256: "11".repeat(32),
                length: 10,
            },
            served: None,
            reason: None,
            leave_out: Some(crate::decision::LeaveOutClosure {
                removed_runs: vec!["snowfall-bg2".to_owned()],
                changed_runs: vec![
                    run("tweaks-bg2", "tweaks", continues_with.clone()),
                    run("rules-bg2", "rules", vec![0]),
                ],
                plan_sha256: "33".repeat(32),
            }),
            failed: Some(crate::decision::FailedPart {
                run_id: "tweaks-bg2".to_owned(),
                components: (1..=10).collect(),
                installed_after: Vec::new(),
                continues_with,
                required: None,
                error: Some("cannot convert a variable".to_owned()),
                evidence_attempt: None,
            }),
        };

        let texts = render_question(
            &frozen,
            &question((2..=10).collect()),
            &std::collections::BTreeSet::new(),
        );
        assert_eq!(
            texts.message,
            "Component 1 (tweaks) could not be installed. Leave it out and continue? The mods that depend on it are left out too: snowfall. Installed without the parts that need it: rules."
        );
        assert_eq!(
            texts
                .answers
                .iter()
                .map(|answer| answer.answer)
                .collect::<Vec<_>>(),
            [Answer::LeaveOut, Answer::Retry, Answer::No]
        );
        assert_eq!(texts.focus, Answer::LeaveOut);
        assert_eq!(
            texts.details,
            [
                "Run tweaks-bg2, component 1",
                "The installer said: cannot convert a variable"
            ]
        );

        let texts = render_question(
            &frozen,
            &question(vec![10]),
            &std::collections::BTreeSet::new(),
        );
        assert_eq!(
            texts.message,
            "Component 1 (tweaks) could not be installed. Leave it out and continue? The parts of tweaks that need it are left out too: Component 2, Component 3, Component 4, Component 5, Component 6, Component 7 and 2 more. The mods that depend on it are left out too: snowfall. Installed without the parts that need it: rules."
        );
        assert_eq!(
            texts.details[2],
            "Also left out of tweaks: Component 2, Component 3, Component 4, Component 5, Component 6, Component 7, Component 8, Component 9"
        );
    }

    /// A mod that loses one of its runs, such as Modpack's interface compatibility run for a
    /// left-out interface mod, is still installed: it is named among the mods installed without
    /// some parts, not among those left out, unless no run of it remains.
    #[test]
    fn a_mod_that_keeps_other_runs_is_installed_without_parts_not_left_out() {
        let mut frozen = frozen_recipe_fixture();
        let run = |run_id: &str, mod_id: &str| crate::resolve::PlannedRun {
            run_id: run_id.to_owned(),
            mod_id: mod_id.to_owned(),
            target: GameRoot::Bg2,
            phase: crate::manifest::Phase::Main,
            components: vec![0],
            args: Vec::new(),
            postconditions: Vec::new(),
            artifact_id: mod_id.to_owned(),
            weidu_artifact_id: "weidu".to_owned(),
            prompt_scripts: Vec::new(),
        };
        frozen.plan.runs = vec![
            run("lefreut-bg2", "lefreut"),
            run("modpack-main-bg2", "modpack"),
            run("modpack-ui-bg2", "modpack"),
        ];
        let question = Question {
            kind: QuestionKind::UnusableDownload,
            artifact_id: "lefreut".to_owned(),
            artifact_kind: ArtifactKind::Payload,
            reviewed: FrozenIdentity {
                id: "lefreut".to_owned(),
                version: "1".to_owned(),
                sha256: "11".repeat(32),
                length: 10,
            },
            served: None,
            reason: Some(crate::decision::UnusableReason::new(
                crate::decision::UnusableKind::HttpStatus {
                    status: 410,
                    attempts: 5,
                },
                "its official link answers HTTP 410",
            )),
            leave_out: Some(crate::decision::LeaveOutClosure {
                removed_runs: vec!["lefreut-bg2".to_owned(), "modpack-ui-bg2".to_owned()],
                changed_runs: Vec::new(),
                plan_sha256: "33".repeat(32),
            }),
            failed: None,
        };
        let texts = render_question(&frozen, &question, &std::collections::BTreeSet::new());
        assert_eq!(
            texts.message,
            "lefreut can't be installed (its link no longer has the file). It will be left out. Installed without the parts that need it: modpack. Continue the installation?"
        );
        assert_eq!(texts.answers[0].label, "Continue without them");
        // With its other run left out earlier, Modpack goes along entirely.
        let earlier = std::collections::BTreeSet::from(["modpack-main-bg2".to_owned()]);
        let texts = render_question(&frozen, &question, &earlier);
        assert_eq!(
            texts.message,
            "lefreut can't be installed (its link no longer has the file). It and the mods that depend on it (modpack) will be left out. Continue the installation?"
        );
    }

    /// A mod that lost parts because one mod was left out, and was then left out itself, is
    /// not described as installed without those parts: by the final remaining runs it is not
    /// installed at all. While a run of it remains, it is.
    #[test]
    fn a_reduced_mod_left_out_later_is_not_named_as_installed() {
        let mut frozen = frozen_recipe_fixture();
        let run = |run_id: &str, mod_id: &str| crate::resolve::PlannedRun {
            run_id: run_id.to_owned(),
            mod_id: mod_id.to_owned(),
            target: GameRoot::Bg2,
            phase: crate::manifest::Phase::Main,
            components: vec![0],
            args: Vec::new(),
            postconditions: Vec::new(),
            artifact_id: mod_id.to_owned(),
            weidu_artifact_id: "weidu".to_owned(),
            prompt_scripts: Vec::new(),
        };
        frozen.plan.runs = vec![run("snowy-bg2", "snowy"), run("tweaks-bg2", "tweaks")];
        let removed = vec!["snowy-bg2".to_owned()];
        let changed = vec!["tweaks-bg2".to_owned()];
        let still_there = std::collections::BTreeSet::from(["tweaks-bg2".to_owned()]);
        assert_eq!(
            super::affected_mods(&frozen, "snowy", &removed, &changed, &still_there),
            (Vec::<String>::new(), vec!["tweaks".to_owned()])
        );
        let gone_later = std::collections::BTreeSet::new();
        assert_eq!(
            super::affected_mods(&frozen, "snowy", &removed, &changed, &gone_later),
            (Vec::<String>::new(), Vec::<String>::new())
        );
        // After a failed component its later line names only what failed then.
        assert_eq!(
            super::mods_gone_later(&frozen, "snowy", &changed, &gone_later),
            vec!["tweaks".to_owned()]
        );
        assert!(super::mods_gone_later(&frozen, "snowy", &changed, &still_there).is_empty());
        assert!(super::mods_gone_later(&frozen, "tweaks", &changed, &gone_later).is_empty());
    }

    #[test]
    fn schema_one_frozen_recipe_defaults_the_legacy_display_name_and_still_validates() {
        let current = frozen_recipe_fixture();
        let mut legacy = serde_json::to_value(&current).expect("serialize current frozen recipe");
        legacy["schema"] = serde_json::json!(1);
        legacy
            .as_object_mut()
            .expect("frozen recipe is an object")
            .remove("display_name");
        let payload = serde_json::to_vec(&legacy).expect("serialize legacy frozen recipe");

        let frozen: FrozenCliRecipe =
            serde_json::from_slice(&payload).expect("read schema-one frozen recipe");
        assert_eq!(frozen.schema, 1);
        assert!(frozen.display_name.is_none());
        assert_eq!(frozen.effective_display_name(), "Chriz BG Collection");

        let created = created_for_frozen_recipe(&frozen, payload);
        validate_frozen_cli_recipe(&created, &frozen)
            .expect("schema-one frozen recipe remains resumable and reportable");

        for unsupported in [0, 3] {
            let mut rejected = frozen.clone();
            rejected.schema = unsupported;
            let error = validate_frozen_cli_recipe(&created, &rejected)
                .expect_err("unsupported frozen schema must fail closed");
            assert_eq!(error.code(), "resume_unavailable");
        }
    }

    const LEGACY_EET_GOLDENS: &str = "tests/fixtures/compat/legacy-eet";

    fn legacy_eet_golden(name: &str) -> Vec<u8> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(LEGACY_EET_GOLDENS)
            .join(name);
        std::fs::read(&path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()))
    }

    fn pretty_record<T: serde::Serialize>(value: &T) -> Vec<u8> {
        let mut bytes = serde_json::to_vec_pretty(value).expect("serialize record");
        bytes.push(b'\n');
        bytes
    }

    fn reserialized_pretty<T: serde::Serialize + serde::de::DeserializeOwned>(
        bytes: &[u8],
    ) -> Vec<u8> {
        pretty_record(&serde_json::from_slice::<T>(bytes).expect("read legacy record"))
    }

    /// The records an Enhanced Edition Trilogy installation of the fixture recipe writes, built
    /// the same way the goldens in `tests/fixtures/compat/legacy-eet` were produced by the engine
    /// before standalone games existed (commit 5106b53). Those goldens are never regenerated
    /// from current code: they are the compatibility contract.
    fn legacy_eet_records() -> Vec<(&'static str, Vec<u8>)> {
        use crate::manifest::GameRoot;
        use crate::receipt::{
            FinalLogReceipt, FinalReceiptState, InstallReceipt, LogComponentReceipt,
            ReceiptOutcome, ReceiptVersions, RECEIPT_SCHEMA_VERSION,
        };
        use crate::registry::{ManagedInstallRecord, REGISTRY_SCHEMA_VERSION};
        use crate::session::{LedgerRecord, SessionEvent};

        let frozen = frozen_recipe_fixture();
        let payload = super::serialize_frozen_recipe(&frozen).expect("freeze fixture recipe");
        let created = created_for_frozen_recipe(&frozen, payload.clone());
        let ledger = pretty_record(&LedgerRecord {
            sequence: 0,
            previous_sha256: "0".repeat(64),
            recorded_at: 1_761_400_000_000,
            event: SessionEvent::Created(Box::new(created.clone())),
        });
        let review = serde_json::to_vec(&super::install_review_identity(
            &created,
            frozen.effective_display_name(),
        ))
        .expect("serialize review identity");
        let engine_name = "Chriz Easy BG - abc123def456".to_owned();
        let save_root = PathBuf::from(r"C:\Users\Player\Documents\Chriz Easy BG - abc123def456");
        let launch_path = created.staged_bg2.join("Baldur.exe");
        let component = |component| LogComponentReceipt {
            tp2: "ee_fixpack/ee_fixpack.tp2".to_owned(),
            language: 0,
            component,
        };
        let receipt = pretty_record(&InstallReceipt {
            schema_version: RECEIPT_SCHEMA_VERSION,
            install_id: created.install_id.clone(),
            attempt_id: created.attempt_id.clone(),
            evidence_attempt_id: created.attempt_id.clone(),
            managed_root: created.managed_root.clone(),
            staged_bg1: created.staged_bg1.clone(),
            staged_bg2: created.staged_bg2.clone(),
            started_at_millis: 1_761_400_000_000,
            completed_at_millis: 1_761_400_900_000,
            outcome: ReceiptOutcome::Succeeded,
            left_out: Vec::new(),
            installed_plan: None,
            decisions: Vec::new(),
            versions: ReceiptVersions {
                application: "0.1.0-alpha.20".to_owned(),
                engine: "0.1.0".to_owned(),
                manifest_schema: frozen.collection.schema,
                recipe: "0.1.0-alpha.20".to_owned(),
            },
            source_games: frozen
                .sources()
                .into_iter()
                .map(FrozenSource::receipt)
                .collect(),
            recipe_payload_sha256: created.recipe_payload_sha256.clone(),
            recipe_envelope_sha256: created.recipe_envelope_sha256.clone(),
            selection_sha256: created.selection_sha256.clone(),
            normalized_selection: created.normalized_selection.clone(),
            plan_sha256: created.plan_sha256.clone(),
            plan: frozen.plan.clone(),
            artifacts: Vec::new(),
            weidu_tools: Vec::new(),
            runs: Vec::new(),
            final_state: Some(FinalReceiptState {
                logs: vec![
                    FinalLogReceipt {
                        target: GameRoot::Bg1,
                        sha256: "33".repeat(32),
                        components: vec![component(0)],
                    },
                    FinalLogReceipt {
                        target: GameRoot::Bg2,
                        sha256: "44".repeat(32),
                        components: vec![component(0), component(1)],
                    },
                ],
                bg1_engine_name: Some(engine_name.clone()),
                bg2_engine_name: engine_name.clone(),
                managed_save_root: save_root.clone(),
                launch_path: launch_path.clone(),
                verification_summary: "exact frozen stack matched across 2 planned WeiDU runs"
                    .to_owned(),
            }),
        });
        let registry = pretty_record(&ManagedInstallRecord {
            schema_version: REGISTRY_SCHEMA_VERSION,
            install_id: created.install_id.clone(),
            display_name: "Chriz Easy BG".to_owned(),
            managed_root: created.managed_root.clone(),
            recipe_version: "0.1.0-alpha.20".to_owned(),
            recipe_sha256: created.recipe_payload_sha256.clone(),
            engine_name,
            managed_save_root: save_root,
            launch_path,
            receipt_sha256: "55".repeat(32),
            completed_at_millis: 1_761_400_900_000,
            recipe_id: None,
        });
        // The ledger fixture above records a literal envelope; the production envelope of the
        // same payload has its own golden.
        let envelope =
            super::frozen_recipe_envelope(&sha256_bytes(&payload)).expect("build envelope");
        vec![
            ("recipe-envelope.json", envelope),
            ("frozen-payload.json", payload),
            ("ledger-record-0.json", ledger),
            ("review-identity.json", review),
            ("install-receipt.json", receipt),
            ("registry-record.json", registry),
        ]
    }

    #[test]
    fn eet_installations_still_write_their_legacy_bytes_exactly() {
        for (name, current) in legacy_eet_records() {
            let golden = legacy_eet_golden(name);
            assert!(
                current == golden,
                "{name} changed for an Enhanced Edition Trilogy installation:\n--- legacy\n{}\n--- current\n{}",
                String::from_utf8_lossy(&golden),
                String::from_utf8_lossy(&current)
            );
        }
    }

    #[test]
    fn legacy_eet_records_read_back_and_reserialize_byte_for_byte() {
        use crate::receipt::InstallReceipt;
        use crate::registry::ManagedInstallRecord;
        use crate::session::{LedgerRecord, SessionEvent};

        let payload = legacy_eet_golden("frozen-payload.json");
        let frozen: FrozenCliRecipe =
            serde_json::from_slice(&payload).expect("read legacy frozen payload");
        assert!(frozen.bg1.is_some());
        assert!(frozen.recipe_id.is_none());
        assert_eq!(frozen.collection.game, crate::manifest::CollectionGame::Eet);
        assert_eq!(serde_json::to_vec(&frozen).unwrap(), payload);

        let ledger = legacy_eet_golden("ledger-record-0.json");
        assert_eq!(reserialized_pretty::<LedgerRecord>(&ledger), ledger);
        let record: LedgerRecord = serde_json::from_slice(&ledger).unwrap();
        let SessionEvent::Created(created) = record.event else {
            panic!("legacy ledger record 0 is not a campaign creation");
        };
        assert!(!created.is_standalone());
        assert_eq!(created.staged_bg1, Some(created.managed_root.join("bg1")));
        validate_frozen_cli_recipe(&created, &frozen).expect("legacy campaign stays resumable");

        let review = legacy_eet_golden("review-identity.json");
        let identity: super::InstallReviewIdentity = serde_json::from_slice(&review).unwrap();
        assert_eq!(serde_json::to_vec(&identity).unwrap(), review);

        let receipt = legacy_eet_golden("install-receipt.json");
        assert_eq!(reserialized_pretty::<InstallReceipt>(&receipt), receipt);
        let registry = legacy_eet_golden("registry-record.json");
        assert_eq!(
            reserialized_pretty::<ManagedInstallRecord>(&registry),
            registry
        );
    }

    /// The shipped recipe freezes without any standalone-only key, so its payload digest is
    /// unchanged by standalone support.
    #[test]
    fn shipped_eet_recipe_freezes_without_standalone_keys() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../recipes/curated-full-current");
        let manifest = Manifest::load(&root).expect("load the shipped recipe");
        assert_eq!(
            manifest.collection.game,
            crate::manifest::CollectionGame::Eet
        );
        let choices = selection_choices(
            &manifest,
            "chris-recommended",
            "windows",
            &SelectionOverrides::default(),
        )
        .expect("select the shipped preset");
        let evaluation = evaluate(
            &manifest,
            &Selection {
                platform: "windows".to_owned(),
                choices,
            },
        )
        .expect("evaluate the shipped preset");
        let mut frozen = frozen_recipe_fixture();
        frozen.collection = manifest.collection.clone();
        frozen.artifacts = manifest.artifacts.clone();
        frozen.mods = manifest.mods.clone();
        frozen.presets = manifest.presets.clone();
        frozen.profiles = super::load_profiles(&manifest.root).expect("load shipped profiles");
        frozen.plan = evaluation.plan;
        frozen.normalized_selection = evaluation.normalized_selection;
        frozen.preset = "chris-recommended".to_owned();

        let payload = super::serialize_frozen_recipe(&frozen).unwrap();
        let value: serde_json::Value = serde_json::from_slice(&payload).unwrap();
        assert!(value.get("recipe_id").is_none());
        assert!(value["collection"].get("game").is_none());
        assert!(value["bg1"].is_object());
        let text = String::from_utf8(payload.clone()).unwrap();
        assert!(!text.contains("\"standalone_role\""));
        assert!(!text.contains("\"iwdee\""));
        let reread: FrozenCliRecipe = serde_json::from_slice(&payload).unwrap();
        assert_eq!(reread, frozen);
        assert_eq!(serde_json::to_vec(&reread).unwrap(), payload);
    }

    fn standalone_frozen_recipe() -> FrozenCliRecipe {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/standalone-iwdee");
        let manifest = Manifest::load(&root).expect("load standalone recipe fixture");
        let choices = selection_choices(
            &manifest,
            "recommended",
            "windows",
            &SelectionOverrides::default(),
        )
        .expect("select standalone fixture");
        let evaluation = evaluate(
            &manifest,
            &Selection {
                platform: "windows".to_owned(),
                choices,
            },
        )
        .expect("evaluate standalone fixture");
        FrozenCliRecipe {
            release_version: Some("0.1.0".to_owned()),
            manual_checkpoints: Vec::new(),
            application_version: None,
            schema: CLI_FROZEN_RECIPE_SCHEMA,
            display_name: Some("Chriz Easy IWD".to_owned()),
            collection: manifest.collection,
            artifacts: manifest.artifacts,
            mods: manifest.mods,
            presets: manifest.presets,
            profiles: GameProfiles::load(
                Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/games/iwdee-profiles"),
            )
            .expect("load IWD:EE profile fixture"),
            plan: evaluation.plan,
            normalized_selection: evaluation.normalized_selection,
            preset: "recommended".to_owned(),
            bg1: None,
            bg2: FrozenSource {
                role: GameRole::Iwdee,
                storefront: Storefront::Steam,
                root: PathBuf::from(r"C:\Legacy IWD"),
                build: Some("2.7.3.0".to_owned()),
                fingerprint: "33".repeat(32),
            },
            recipe_id: Some("chriz-easy-iwd".to_owned()),
        }
    }

    fn standalone_created(frozen: &FrozenCliRecipe) -> CampaignCreated {
        let mut created =
            created_for_frozen_recipe(frozen, super::serialize_frozen_recipe(frozen).unwrap());
        created.source_games.standalone_role = Some(GameRole::Iwdee);
        created
    }

    #[test]
    fn standalone_frozen_recipe_round_trips_and_validates() {
        let frozen = standalone_frozen_recipe();
        let payload = super::serialize_frozen_recipe(&frozen).unwrap();
        let value: serde_json::Value = serde_json::from_slice(&payload).unwrap();
        assert!(value.get("bg1").is_none());
        assert_eq!(value["recipe_id"], "chriz-easy-iwd");
        assert_eq!(value["collection"]["game"], "iwdee");
        assert_eq!(value["bg2"]["role"], "iwdee");
        let reread: FrozenCliRecipe = serde_json::from_slice(&payload).unwrap();
        assert_eq!(reread, frozen);
        assert_eq!(reread.targets(), vec![crate::manifest::GameRoot::Bg2]);
        assert_eq!(reread.sources().len(), 1);

        let created = standalone_created(&frozen);
        assert!(created.staged_bg1.is_none());
        assert!(created.source_games.bg1.is_none());
        validate_frozen_cli_recipe(&created, &frozen).expect("standalone campaign validates");
    }

    #[test]
    fn standalone_frozen_recipe_rejects_mixed_source_identities() {
        let frozen = standalone_frozen_recipe();
        let created = standalone_created(&frozen);

        let mut eet_campaign = created.clone();
        eet_campaign.source_games.standalone_role = None;
        let mut with_bg1 = frozen.clone();
        with_bg1.bg1 = frozen_recipe_fixture().bg1;
        let mut with_bg1_campaign = created.clone();
        with_bg1_campaign.source_games.bg1 = Some("11".repeat(32));
        let mut wrong_role = frozen.clone();
        wrong_role.bg2.role = GameRole::Bg2ee;

        for (case, campaign, recipe) in [
            (
                "campaign without the standalone role",
                &eet_campaign,
                &frozen,
            ),
            ("recipe with a BG1 source", &with_bg1_campaign, &with_bg1),
            ("source with a Baldur's Gate role", &created, &wrong_role),
        ] {
            let error = validate_frozen_cli_recipe(campaign, recipe)
                .expect_err(&format!("{case} must not resume"));
            assert_eq!(error.code(), "resume_unavailable", "{case}");
        }

        let eet = frozen_recipe_fixture();
        let eet_created =
            created_for_frozen_recipe(&eet, super::serialize_frozen_recipe(&eet).unwrap());
        let mut eet_with_id = eet.clone();
        eet_with_id.recipe_id = Some("chriz-easy-bg".to_owned());
        let error = validate_frozen_cli_recipe(&eet_created, &eet_with_id)
            .expect_err("an EET recipe never carries a recipe id");
        assert!(error.message.contains("recipe id"), "{error:?}");
    }

    #[test]
    fn launch_falls_back_to_the_frozen_game_executable() {
        assert_eq!(
            frozen_recipe_fixture().fallback_executable().unwrap(),
            "Baldur.exe"
        );
        let frozen = standalone_frozen_recipe();
        assert_eq!(frozen.fallback_executable().unwrap(), "icewind.exe");
    }

    #[test]
    fn less_tested_iwd_sources_finalize_with_the_game_or_eeex_launcher() {
        let temp = tempfile::tempdir().unwrap();
        let vanilla = temp.path().join("vanilla");
        let eeex = temp.path().join("eeex");
        std::fs::create_dir(&vanilla).unwrap();
        std::fs::create_dir(&eeex).unwrap();
        std::fs::write(vanilla.join("icewind.exe"), b"fixture executable").unwrap();
        std::fs::write(eeex.join("InfinityLoader.exe"), b"fixture loader").unwrap();
        let mut frozen = standalone_frozen_recipe();
        let mut eeex_plan = frozen.plan.clone();
        eeex_plan.runs[0].mod_id = "eeex".to_owned();
        for store in [
            Storefront::Steam,
            Storefront::Gog,
            Storefront::Beamdog,
            Storefront::Microsoft,
            Storefront::Other,
        ] {
            for build in [Some("2.7.3.0"), Some("2.6.6.0"), Some("unreviewed"), None] {
                frozen.bg2.storefront = store;
                frozen.bg2.build = build.map(str::to_owned);
                let fallback = frozen.fallback_executable().unwrap();
                assert_eq!(fallback, "icewind.exe", "{store:?} {build:?}");
                assert_eq!(
                    super::verified_launch_path(&frozen.plan, &vanilla, &fallback, "IWD").unwrap(),
                    vanilla.join("icewind.exe")
                );
                assert_eq!(
                    super::verified_launch_path(&eeex_plan, &eeex, &fallback, "IWD").unwrap(),
                    eeex.join("InfinityLoader.exe")
                );
            }
        }
    }

    #[test]
    fn application_data_directory_defaults_and_accepts_only_plain_folder_names() {
        // The override is process-global, so library tests only read the default here; the CLI
        // end-to-end test sets it through `--app-data-directory` in its own process.
        assert_eq!(super::application_data_directory(), "Chriz BG Collection");
        for accepted in [
            "Chriz Easy IWD",
            "Chriz BG Collection",
            "IWD.v1",
            "COMX",
            "CON1",
            "A\u{20ac}",
            // Only superscript one to three are reserved, and only right after COM or LPT.
            "COM\u{2074}",
            "COM\u{b9}x",
            "\u{b9}COM",
            "Ich\u{b9}",
            "Eisw\u{fc}ste",
        ] {
            super::validate_application_data_directory(accepted)
                .unwrap_or_else(|error| panic!("{accepted:?} rejected: {error:?}"));
        }
        for rejected in [
            "",
            " ",
            ".",
            "..",
            "trailing.",
            "trailing ",
            " leading",
            r"nested\folder",
            "nested/folder",
            "drive:",
            "CON",
            "nul.txt",
            "COM1",
            "lpt9",
            "COM0",
            "LPT0.dat",
            // Windows also reserves COM and LPT with superscript digits one to three.
            "COM\u{b9}",
            "com\u{b2}",
            "COM\u{b3}.txt",
            "LPT\u{b9}",
            "lpt\u{b2}.log",
            "LPT\u{b3} ",
            "CONIN$",
            "conout$",
            "CONIN$.txt",
            "tab\there",
            &"x".repeat(65),
        ] {
            let error = super::validate_application_data_directory(rejected)
                .expect_err(&format!("{rejected:?} must be rejected"));
            assert_eq!(error.code(), "application_data_unavailable", "{rejected:?}");
        }
    }

    /// A deleted download cache is created again only for a campaign that this request may
    /// resume, only where its recorded path still leads to itself, and only where the campaign
    /// checks accept a cache, also next to source games that moved behind a link. Refusals
    /// create nothing, also not where a link points.
    #[cfg(windows)]
    #[test]
    fn a_deleted_download_cache_is_created_again_only_where_the_campaign_may_use_it() {
        use crate::session::{SessionEvent, SessionStore};

        let link = |link: &Path, target: &Path| {
            let output = std::process::Command::new("cmd.exe")
                .args(["/c", "mklink", "/J"])
                .arg(link)
                .arg(target)
                .output()
                .unwrap();
            assert!(output.status.success(), "{output:?}");
        };
        for case in [
            "valid",
            "linked-parent",
            "linked-ancestor",
            "other-install",
            "inside-source",
            "inside-managed",
            "linked-source",
            "source-behind-link",
        ] {
            let temp = tempfile::tempdir().unwrap();
            let root = std::fs::canonicalize(temp.path()).unwrap();
            let managed = root.join("managed");
            let elsewhere = root.join("elsewhere");
            let mut frozen = frozen_recipe_fixture();
            frozen.bg1.as_mut().unwrap().root = match case {
                "linked-source" => root.join("old-bg1"),
                "source-behind-link" => root.join("games").join("bg1"),
                _ => root.join("bg1-source"),
            };
            frozen.bg2.root = root.join("bg2-source");
            let parent = match case {
                "inside-source" => frozen.bg1.as_ref().unwrap().root.clone(),
                "inside-managed" => managed.clone(),
                "linked-ancestor" => root.join("downloads").join("nested"),
                "source-behind-link" => root.join("downloads").join("bg1"),
                _ => root.join("downloads"),
            };
            std::fs::create_dir_all(&managed).unwrap();
            std::fs::create_dir_all(&frozen.bg2.root).unwrap();
            if !matches!(case, "linked-source" | "source-behind-link") {
                std::fs::create_dir_all(&frozen.bg1.as_ref().unwrap().root).unwrap();
            }
            std::fs::create_dir_all(parent.join("cache")).unwrap();
            let mut created =
                created_for_frozen_recipe(&frozen, serde_json::to_vec(&frozen).unwrap());
            created.managed_root = managed.clone();
            created.cache_root = parent.join("cache");
            created.staged_bg1 = Some(managed.join("bg1"));
            created.staged_bg2 = managed.join("game");
            let store =
                SessionStore::create(&managed, SessionEvent::Created(Box::new(created.clone())))
                    .unwrap();
            // The cache is deleted; this test moves it away instead.
            std::fs::rename(&created.cache_root, root.join("deleted-cache")).unwrap();
            match case {
                "linked-parent" | "linked-ancestor" => {
                    // A folder on the cache's path is replaced with a link that leads elsewhere.
                    std::fs::create_dir_all(elsewhere.join("nested")).unwrap();
                    std::fs::rename(root.join("downloads"), root.join("old-downloads")).unwrap();
                    link(&root.join("downloads"), &elsewhere);
                }
                // The BG1 game moved to the folder that held the cache, and its recorded folder
                // now links there.
                "linked-source" => {
                    link(&frozen.bg1.as_ref().unwrap().root, &root.join("downloads"))
                }
                // A folder above the BG1 game links to the folder that holds it and the cache.
                "source-behind-link" => link(&root.join("games"), &root.join("downloads")),
                _ => {}
            }
            let expected_install_id = if case == "other-install" {
                "install-other"
            } else {
                created.install_id.as_str()
            };

            let result =
                super::recreate_deleted_cache_root(&store, &managed, Some(expected_install_id));

            if case == "valid" {
                result.expect("create the deleted cache again");
                assert!(created.cache_root.is_dir());
                continue;
            }
            let error = result.expect_err(case);
            let code = match case {
                "other-install" => "resume_identity_mismatch",
                "linked-source" => "game_inspection_failed",
                _ => "resume_unavailable",
            };
            assert_eq!(error.code(), code, "{case}: {error}");
            assert!(!created.cache_root.exists(), "{case}");
            assert!(!elsewhere.join("cache").exists(), "{case}");
            assert!(!elsewhere.join("nested").join("cache").exists(), "{case}");
        }
    }

    #[test]
    fn schema_two_frozen_recipe_rejects_a_missing_display_name() {
        let current = frozen_recipe_fixture();
        let mut missing = serde_json::to_value(&current).expect("serialize current frozen recipe");
        missing
            .as_object_mut()
            .expect("frozen recipe is an object")
            .remove("display_name");
        let payload = serde_json::to_vec(&missing).expect("serialize incomplete schema-two recipe");
        let frozen: FrozenCliRecipe =
            serde_json::from_slice(&payload).expect("parse incomplete schema-two recipe");
        let created = created_for_frozen_recipe(&frozen, payload);

        let error = validate_frozen_cli_recipe(&created, &frozen)
            .expect_err("schema two must require an explicit display name");

        assert_eq!(error.code(), "resume_unavailable");
        assert!(error.to_string().contains("display name"));
    }

    #[test]
    fn identical_later_acquisition_is_not_a_reacquisition() {
        for outcome in [
            ArtifactCacheOutcome::Downloaded,
            ArtifactCacheOutcome::Hit,
            ArtifactCacheOutcome::Manual,
        ] {
            let first = ArtifactReceipt {
                cache_outcome: outcome,
                ..downloaded_artifact_receipt()
            };

            assert_eq!(
                retain_first_acquisition_receipt(&first, &first.clone()).unwrap(),
                LaterAcquisition::Identical
            );
        }
    }

    #[test]
    fn cache_hit_on_the_first_download_is_routine_reuse() {
        let first = downloaded_artifact_receipt();
        let reused = ArtifactReceipt {
            cache_outcome: ArtifactCacheOutcome::Hit,
            ..first.clone()
        };

        assert_eq!(
            retain_first_acquisition_receipt(&first, &reused).unwrap(),
            LaterAcquisition::Identical
        );
    }

    #[test]
    fn same_archive_from_the_same_source_is_accepted_whatever_its_final_url_or_cache_outcome() {
        use ArtifactCacheOutcome::{Downloaded, Hit};
        let signed = "https://release-assets.githubusercontent.invalid/test-mod.zip?sig=2";
        for (first_outcome, later_outcome, later_final_url) in [
            // Cache lost and re-downloaded through a new single-use signed redirect.
            (Downloaded, Downloaded, Some(signed)),
            (Hit, Downloaded, None),
            (Hit, Downloaded, Some(signed)),
            // Cache entry re-populated through another redirect, then reused.
            (Downloaded, Hit, Some(signed)),
            (Hit, Hit, Some(signed)),
        ] {
            let first = ArtifactReceipt {
                cache_outcome: first_outcome,
                ..downloaded_artifact_receipt()
            };
            let mut later = first.clone();
            later.cache_outcome = later_outcome;
            if let Some(final_url) = later_final_url {
                later.final_url = final_url.to_owned();
            }

            assert_eq!(
                retain_first_acquisition_receipt(&first, &later).unwrap_or_else(|error| panic!(
                    "{first_outcome:?} -> {later_outcome:?} via {later_final_url:?}: {error}"
                )),
                LaterAcquisition::Reacquired,
                "{first_outcome:?} -> {later_outcome:?} via {later_final_url:?}"
            );
        }
    }

    #[test]
    fn later_acquisition_cannot_change_archive_identity_source_or_acquisition_policy() {
        type Change = fn(&mut ArtifactReceipt);
        let changes: [(&str, Change); 6] = [
            ("sha256", |receipt| receipt.sha256 = "cd".repeat(32)),
            ("length", |receipt| receipt.length += 1),
            ("original_url", |receipt| {
                receipt.original_url = "https://example.invalid/other-test-mod.zip".to_owned();
            }),
            ("version", |receipt| receipt.version = "1.1".to_owned()),
            ("id", |receipt| receipt.id = "other-mod".to_owned()),
            ("final_url and sha256", |receipt| {
                receipt.final_url = "https://other.invalid/test-mod.zip".to_owned();
                receipt.sha256 = "cd".repeat(32);
            }),
        ];
        for (outcome, later_outcome) in [
            (
                ArtifactCacheOutcome::Downloaded,
                ArtifactCacheOutcome::Downloaded,
            ),
            (ArtifactCacheOutcome::Downloaded, ArtifactCacheOutcome::Hit),
            (ArtifactCacheOutcome::Hit, ArtifactCacheOutcome::Downloaded),
            (ArtifactCacheOutcome::Manual, ArtifactCacheOutcome::Manual),
        ] {
            for (field, change) in changes {
                let first = ArtifactReceipt {
                    cache_outcome: outcome,
                    ..downloaded_artifact_receipt()
                };
                let mut changed = first.clone();
                changed.cache_outcome = later_outcome;
                change(&mut changed);

                let error = retain_first_acquisition_receipt(&first, &changed)
                    .expect_err(&format!("changed {field} must be refused"));

                assert_eq!(
                    error.to_string(),
                    "artifact \"test-mod\" differs from its first acquisition evidence",
                    "{field}"
                );
            }
        }
    }

    /// A failure of this computer while a changed archive is unpacked, such as a full disk,
    /// stops the step so that a resume tries again; only the archive's own content, damaged data
    /// included, makes a changed download unusable.
    #[test]
    fn local_unpacking_failures_never_make_a_changed_archive_unusable() {
        for source in [
            std::io::Error::from(std::io::ErrorKind::StorageFull),
            std::io::Error::other("UnRAR code 15"),
        ] {
            assert!(!archive_content_error(&AcquireError::Io {
                action: "write extracted RAR file",
                path: PathBuf::from("mod/data.bin"),
                source,
            }));
        }
        assert!(archive_content_error(&AcquireError::CorruptArchiveData {
            entry: "mod/data.bin".to_owned(),
            message: "Invalid checksum".to_owned(),
        }));
        assert!(!download_unavailable(&AcquireError::StoppedWhileChecking {
            path: PathBuf::from("snowytoes.part"),
        }));
    }

    #[test]
    fn a_changed_download_is_kept_across_acquisitions_and_a_second_change_is_explained() {
        use crate::receipt::{DownloadIdentity, ServedDifference};
        let reviewed = downloaded_artifact_receipt();
        let changed = |sha256: &str, filename: Option<&str>| ArtifactReceipt {
            length: 50,
            sha256: sha256.to_owned(),
            served_difference: Some(ServedDifference {
                reviewed: DownloadIdentity {
                    filename: Some("test-mod-1.0.zip".to_owned()),
                    length: reviewed.length,
                    sha256: reviewed.sha256.clone(),
                },
                served: DownloadIdentity {
                    filename: filename.map(str::to_owned),
                    length: 50,
                    sha256: sha256.to_owned(),
                },
                unreviewed_hosts: Vec::new(),
            }),
            ..downloaded_artifact_receipt()
        };
        let first = changed(&"cd".repeat(32), Some("test-mod-1.1.zip"));

        // The same changed file again, also after the cache lost it, is the same acquisition.
        let reused = ArtifactReceipt {
            cache_outcome: ArtifactCacheOutcome::Hit,
            ..first.clone()
        };
        assert_eq!(
            retain_first_acquisition_receipt(&first, &reused).unwrap(),
            LaterAcquisition::Identical
        );
        let refetched = ArtifactReceipt {
            final_url: "https://mirror.example.invalid/test-mod-1.1.zip".to_owned(),
            ..first.clone()
        };
        assert_eq!(
            retain_first_acquisition_receipt(&first, &refetched).unwrap(),
            LaterAcquisition::Reacquired
        );

        // A link that changed once more, or went back to the reviewed file, is explained.
        for (later, now) in [
            (
                changed(&"ef".repeat(32), Some("test-mod-1.2.zip")),
                format!("test-mod-1.2.zip, 50 bytes, SHA-256 {}", "ef".repeat(32)),
            ),
            (
                reviewed.clone(),
                format!(
                    "the reviewed version (42 bytes, SHA-256 {})",
                    "ab".repeat(32)
                ),
            ),
        ] {
            let error = retain_first_acquisition_receipt(&first, &later).unwrap_err();
            assert_eq!(
                error.to_string(),
                format!(
                    "The download of test-mod changed while this installation was running: it \
                     started with test-mod-1.1.zip, 50 bytes, SHA-256 {}, and its official link \
                     now serves {now}. The download folder no longer holds the file this \
                     installation started with, so it cannot continue. Start a new installation \
                     to install the current version.",
                    "cd".repeat(32)
                )
            );
        }
        let error = retain_first_acquisition_receipt(&reviewed, &first).unwrap_err();
        assert!(error.to_string().contains(&format!(
            "it started with the reviewed version (42 bytes, SHA-256 {}), and its official link now serves test-mod-1.1.zip",
            "ab".repeat(32)
        )));
    }

    #[test]
    fn later_acquisition_cannot_switch_between_manual_import_and_download() {
        use ArtifactCacheOutcome::{Downloaded, Hit, Manual};
        for (first_outcome, later_outcome) in [
            (Manual, Downloaded),
            (Manual, Hit),
            (Downloaded, Manual),
            (Hit, Manual),
        ] {
            let first = ArtifactReceipt {
                cache_outcome: first_outcome,
                ..downloaded_artifact_receipt()
            };
            let mut later = first.clone();
            later.cache_outcome = later_outcome;

            let error = retain_first_acquisition_receipt(&first, &later)
                .expect_err("acquisition policy is frozen");

            assert!(
                error
                    .to_string()
                    .contains("differs from its first acquisition evidence"),
                "{first_outcome:?} -> {later_outcome:?}"
            );
        }
    }

    #[test]
    fn terminal_evidence_uses_stdout_only_for_a_marker_free_debug_stub() {
        let debug = b"WeiDU v 24900 Log\ncommand line only\n";
        let stdout = b"SUCCESSFULLY INSTALLED component 1\n";

        assert!(std::ptr::eq(
            select_terminal_evidence(debug, stdout),
            stdout
        ));
    }

    #[test]
    fn partial_debug_terminal_evidence_cannot_be_replaced_by_stdout() {
        let debug = b"SUCCESSFULLY INSTALLED component 1\n";
        let stdout = b"SUCCESSFULLY INSTALLED component 1\nSUCCESSFULLY INSTALLED component 2\n";

        assert!(std::ptr::eq(select_terminal_evidence(debug, stdout), debug));
    }

    #[test]
    fn non_prefix_modpack_completion_names_unrecorded_requested_components() {
        let requested = [
            110, 130, 140, 170, 190, 192, 193, 194, 195, 196, 197, 198, 410, 430, 440, 450,
        ];
        let installed = [
            110, 130, 140, 190, 193, 194, 195, 196, 197, 198, 410, 430, 440, 450,
        ];
        let before = "~EARLIER/SETUP-EARLIER.TP2~ #0 #1 // earlier\n";
        let mut after = before.to_owned();
        for component in installed {
            after.push_str(&format!(
                "~CHRIZ-BG-MODPACK/SETUP-CHRIZ-BG-MODPACK.TP2~ #0 #{component} // selected\n"
            ));
        }

        let detail = non_prefix_component_diagnostic(
            before,
            &after,
            "modpack-main",
            "chriz-bg-modpack",
            "chriz-bg-modpack/setup-chriz-bg-modpack.tp2",
            0,
            &requested,
        )
        .expect("ordered non-prefix completion should produce bounded context");

        assert!(detail.contains("run \"modpack-main\" (mod \"chriz-bg-modpack\")"));
        assert!(detail.contains("14 of 16 requested components"));
        assert!(detail.contains("170, 192"));
        assert!(detail.contains("not recorded as installed"));
        assert!(detail.contains("Missing rows do not identify the cause"));

        assert!(matches!(
            stack_disturbed_reconciliation(
                before,
                &after,
                "modpack-main",
                "chriz-bg-modpack",
                "chriz-bg-modpack/setup-chriz-bg-modpack.tp2",
                0,
                &requested,
            ),
            InstallReconciliation::FreshCopyRequired { reason }
                if reason.contains("170, 192")
        ));
    }

    fn diagnostic_log(before: &str, components: &[u32]) -> String {
        let mut after = before.to_owned();
        for component in components {
            after.push_str(&format!(
                "~SETUP-CHRIZ-BG-REBALANCE.TP2~ #0 #{component} // selected\n"
            ));
        }
        after
    }

    #[test]
    fn non_prefix_diagnostic_reports_missing_components_and_reordered_subset_separately() {
        let requested = [
            100, 101, 110, 111, 120, 121, 301, 302, 400, 401, 404, 405, 407, 408,
        ];
        let installed = [
            100, 101, 111, 120, 121, 301, 400, 401, 404, 405, 407, 408, 302,
        ];
        let before = "~EARLIER/SETUP-EARLIER.TP2~ #0 #1 // earlier\n";
        let after = diagnostic_log(before, &installed);

        let detail = non_prefix_component_diagnostic(
            before,
            &after,
            "chriz-bg-rebalance-bg2",
            "chriz-bg-rebalance",
            "setup-chriz-bg-rebalance.tp2",
            0,
            &requested,
        )
        .expect("missing component and reordered tail should both be explained");

        assert!(detail.contains("13 of 14 requested components"));
        assert!(detail.contains("Components 110 are not recorded as installed"));
        assert!(
            detail.contains("Previously installed components are still recorded in the same order")
        );
        assert!(detail.contains("Component order differs from the recipe"));
        assert!(
            detail.contains("[100, 101, 111, 120, 121, 301, 302, 400, 401, 404, 405, 407, 408]")
        );
        assert!(
            detail.contains("[100, 101, 111, 120, 121, 301, 400, 401, 404, 405, 407, 408, 302]")
        );
        assert!(matches!(
            stack_disturbed_reconciliation(
                before,
                &after,
                "chriz-bg-rebalance-bg2",
                "chriz-bg-rebalance",
                "setup-chriz-bg-rebalance.tp2",
                0,
                &requested,
            ),
            InstallReconciliation::FreshCopyRequired { reason }
                if reason.contains("Components 110")
                    && reason.contains("Component order differs")
                    && !reason.contains("changed outside")
        ));
    }

    #[test]
    fn non_prefix_diagnostic_explains_complete_but_reordered_run_without_permitting_resume() {
        use crate::weidu::verify::{reconcile, ExpectedRun, Reconciliation};

        let requested = [301, 302, 400];
        let before = "~EARLIER/SETUP-EARLIER.TP2~ #0 #1 // earlier\n";
        let after = diagnostic_log(before, &[301, 400, 302]);
        let detail = non_prefix_component_diagnostic(
            before,
            &after,
            "rebalance",
            "chriz-bg-rebalance",
            "setup-chriz-bg-rebalance.tp2",
            0,
            &requested,
        )
        .expect("full but reordered result should explain the order discrepancy");

        assert!(detail.contains("3 of 3 requested components"));
        assert!(detail.contains("Component order differs from the recipe"));
        assert!(!detail.contains("not recorded as installed"));
        let debug = "SUCCESSFULLY INSTALLED component\n".repeat(3);
        assert_eq!(
            reconcile(
                before,
                &after,
                &debug,
                &ExpectedRun {
                    tp2: "setup-chriz-bg-rebalance.tp2".into(),
                    language: 0,
                    components: requested.into(),
                    exit_code: 0,
                },
            ),
            Reconciliation::StackDisturbed,
        );
        assert!(matches!(
            stack_disturbed_reconciliation(
                before,
                &after,
                "rebalance",
                "chriz-bg-rebalance",
                "setup-chriz-bg-rebalance.tp2",
                0,
                &requested,
            ),
            InstallReconciliation::FreshCopyRequired { .. }
        ));
    }

    #[test]
    fn non_prefix_diagnostic_does_not_explain_untrusted_or_unchanged_results_as_partial_success() {
        let before = "~EARLIER/SETUP-EARLIER.TP2~ #0 #1 // earlier\n";
        let tail = diagnostic_log("", &[301, 400]);
        let changed_prefix = "~EARLIER/SETUP-EARLIER.TP2~ #0 #2 // changed\n";
        let earlier_same_component = diagnostic_log(before, &[301]);
        let cases = [
            (
                "empty result",
                before.to_owned(),
                before.to_owned(),
                vec![301, 302, 400],
            ),
            (
                "exact result",
                before.to_owned(),
                diagnostic_log(before, &[301, 302, 400]),
                vec![301, 302, 400],
            ),
            (
                "duplicate requested",
                before.to_owned(),
                diagnostic_log(before, &[301, 400]),
                vec![301, 302, 400, 301],
            ),
            (
                "duplicate recorded",
                before.to_owned(),
                diagnostic_log(before, &[301, 400, 301]),
                vec![301, 302, 400],
            ),
            (
                "duplicate earlier component",
                earlier_same_component.clone(),
                diagnostic_log(&earlier_same_component, &[301, 400]),
                vec![301, 302, 400],
            ),
            (
                "unrequested component",
                before.to_owned(),
                diagnostic_log(before, &[301, 999]),
                vec![301, 302, 400],
            ),
            (
                "changed earlier component",
                before.to_owned(),
                format!("{changed_prefix}{tail}"),
                vec![301, 302, 400],
            ),
            (
                "removed earlier component",
                before.to_owned(),
                tail.clone(),
                vec![301, 302, 400],
            ),
            (
                "wrong mod",
                before.to_owned(),
                format!(
                    "{before}{}",
                    tail.replace("SETUP-CHRIZ-BG-REBALANCE", "SETUP-OTHER")
                ),
                vec![301, 302, 400],
            ),
            (
                "wrong path",
                before.to_owned(),
                format!("{before}{}", tail.replace("~SETUP-", "~OTHER/SETUP-")),
                vec![301, 302, 400],
            ),
            (
                "wrong language",
                before.to_owned(),
                format!("{before}{}", tail.replace("#0", "#1")),
                vec![301, 302, 400],
            ),
            (
                "new uninstall",
                before.to_owned(),
                format!(
                    "{before}{tail}// Recently Uninstalled: ~EARLIER/SETUP-EARLIER.TP2~ #0 #1\n"
                ),
                vec![301, 302, 400],
            ),
            (
                "malformed result",
                before.to_owned(),
                format!("{before}{tail}~BROKEN\n"),
                vec![301, 302, 400],
            ),
            (
                "malformed before",
                "~BROKEN\n".to_owned(),
                format!("{before}{tail}"),
                vec![301, 302, 400],
            ),
            (
                "empty request",
                before.to_owned(),
                format!("{before}{tail}"),
                vec![],
            ),
        ];

        for (name, before, after, requested) in cases {
            assert!(
                non_prefix_component_diagnostic(
                    &before,
                    &after,
                    "rebalance",
                    "chriz-bg-rebalance",
                    "setup-chriz-bg-rebalance.tp2",
                    0,
                    &requested,
                )
                .is_none(),
                "unexpected bounded diagnosis for {name}"
            );
        }
    }

    #[test]
    fn unrelated_stack_addition_is_not_attributed_to_missing_requested_components() {
        let before = "~EARLIER/SETUP-EARLIER.TP2~ #0 #1 // earlier\n";
        let after = concat!(
            "~EARLIER/SETUP-EARLIER.TP2~ #0 #1 // earlier\n",
            "~OTHER/SETUP-OTHER.TP2~ #0 #7 // unrelated\n"
        );

        assert!(non_prefix_component_diagnostic(
            before,
            after,
            "modpack-main",
            "chriz-bg-modpack",
            "chriz-bg-modpack/setup-chriz-bg-modpack.tp2",
            0,
            &[110, 170],
        )
        .is_none());
        assert_eq!(
            stack_disturbed_reconciliation(
                before,
                after,
                "modpack-main",
                "chriz-bg-modpack",
                "chriz-bg-modpack/setup-chriz-bg-modpack.tp2",
                0,
                &[110, 170],
            ),
            InstallReconciliation::FreshCopyRequired {
                reason: "WeiDU.log changed outside the exact frozen component suffix".to_owned(),
            }
        );
    }

    #[test]
    fn interrupt_handler_forwards_cancel_to_the_active_runner_channel() {
        type InterruptHandler = Box<dyn FnMut() + Send + 'static>;

        let controls = RunnerControlHandle::new();
        let captured = Arc::new(Mutex::new(None::<InterruptHandler>));
        let captured_for_registration = Arc::clone(&captured);
        install_interrupt_handler_with(&controls, move |handler| {
            *captured_for_registration
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(handler);
            Ok::<_, &'static str>(())
        })
        .expect("register interrupt handler");

        let registration = controls.register().expect("register active runner");
        let mut handler = captured
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take()
            .expect("interrupt handler was captured");
        handler();

        assert_eq!(
            registration
                .receiver()
                .recv_timeout(Duration::from_secs(1))
                .expect("cancel was not forwarded"),
            RunnerControl::Cancel
        );
    }

    /// A one-entry ZIP holding `mod/setup-mod.tp2`, and a fetch-only artifact pinned to it.
    fn pinned_test_archive(frozen: &FrozenCliRecipe) -> (Vec<u8>, crate::manifest::Artifact) {
        use std::io::Write;

        let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        writer
            .start_file(
                "mod/setup-mod.tp2",
                zip::write::SimpleFileOptions::default()
                    .compression_method(zip::CompressionMethod::Stored),
            )
            .unwrap();
        writer.write_all(b"BACKUP ~mod/backup~\n").unwrap();
        let bytes = writer.finish().unwrap().into_inner();
        let mut artifact = frozen.artifacts["eefixpack"].clone();
        artifact.acquisition = crate::manifest::AcquisitionPolicy::FetchOnly;
        artifact.source.url = "https://example.invalid/stop-test.zip".to_owned();
        artifact.source.expected_length = Some(bytes.len() as u64);
        artifact.source.sha256 = sha256_bytes(&bytes);
        artifact.archive.kind = crate::manifest::ArchiveKind::Zip;
        artifact.archive.root_rule = crate::manifest::ArchiveRootRule::Direct;
        artifact.archive.publish_roots = vec!["mod".to_owned()];
        artifact.archive.tp2_paths = vec!["mod/setup-mod.tp2".to_owned()];
        artifact.archive.limits = crate::manifest::ArchiveLimitsSpec {
            max_depth: 8,
            max_entries: 8,
            max_entry_uncompressed_bytes: 1024,
            max_total_uncompressed_bytes: 1024,
            max_compression_ratio: 100,
        };
        (bytes, artifact)
    }

    /// Stop ends a wait for a download or unpacked mod whose cache lock another process holds
    /// and never releases, for example because it hangs or is suspended. Without a stop, the
    /// wait continues, because the other process may still be working.
    #[test]
    fn stop_ends_waits_for_cache_entries_another_process_never_releases() {
        use fs4::fs_std::FileExt;

        use super::GuardedCliDependencies;
        use crate::acquire::ArtifactMetadata;
        use crate::events::ChannelSink;
        use crate::games::{Eligibility, GameCandidate};

        let temp = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(temp.path()).unwrap();
        let frozen = frozen_recipe_fixture();
        let (bytes, artifact) = pinned_test_archive(&frozen);
        let digest = sha256_bytes(&bytes);
        // The verified download, published the way a finished download publishes it.
        let downloads = root.join("cache/sha256").join(&digest[..2]);
        std::fs::create_dir_all(&downloads).unwrap();
        std::fs::write(downloads.join(format!("{digest}.archive")), &bytes).unwrap();
        let metadata = ArtifactMetadata {
            original_url: artifact.source.url.clone(),
            final_url: artifact.source.url.clone(),
            etag: None,
            last_modified: None,
            length: bytes.len() as u64,
            sha256: digest.clone(),
            completed_at_unix_seconds: 1,
        };
        std::fs::write(
            downloads.join(format!("{digest}.json")),
            serde_json::to_vec(&metadata).unwrap(),
        )
        .unwrap();
        let mut created = created_for_frozen_recipe(&frozen, Vec::new());
        created.cache_root = root.join("cache");
        created.managed_root = root.join("managed");
        std::fs::create_dir(&created.managed_root).unwrap();
        let candidate = GameCandidate {
            role: GameRole::Bg2ee,
            storefront: Storefront::Steam,
            root: root.join("game"),
            build: None,
            eligibility: Eligibility::Eligible,
            findings: vec![],
            fingerprint: None,
        };
        let (sink, _events) = ChannelSink::unbounded();
        let dependencies = |controls: &RunnerControlHandle| {
            GuardedCliDependencies::new(
                &created,
                &frozen,
                Some(candidate.clone()),
                candidate.clone(),
                root.join("app-data"),
                &sink,
                controls.clone(),
            )
        };
        let contract = dependencies(&RunnerControlHandle::new())
            .extract(&artifact)
            .expect("unpack the verified download once")
            .extraction_contract_sha256;

        for lock in [
            root.join("cache/locks").join(format!("{digest}.lock")),
            root.join("cache/extracted/locks")
                .join(format!("{digest}.{contract}.lock")),
        ] {
            let holder = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(&lock)
                .unwrap();
            holder.lock_exclusive().unwrap();
            let controls = RunnerControlHandle::new();
            let worker = dependencies(&controls);
            std::thread::scope(|scope| {
                let waiting = scope.spawn(|| worker.extract(&artifact));
                std::thread::sleep(Duration::from_millis(400));
                assert!(
                    !waiting.is_finished(),
                    "{} must be waited for",
                    lock.display()
                );

                controls.cancel();
                let deadline = std::time::Instant::now() + Duration::from_secs(5);
                while !waiting.is_finished() && std::time::Instant::now() < deadline {
                    std::thread::sleep(Duration::from_millis(20));
                }
                let stopped = waiting.is_finished();
                // Release the lock so that a wait that ignored Stop still ends this test.
                FileExt::unlock(&holder).unwrap();
                assert!(stopped, "Stop did not end the wait for {}", lock.display());
                let error = waiting.join().unwrap().unwrap_err().to_string();
                assert!(error.contains("stopped by the user"), "{error}");
            });
        }
        let extracted = root
            .join("cache/extracted/sha256-v3")
            .join(&digest[..2])
            .join(&digest)
            .join(&contract);
        assert!(extracted.join("mod/setup-mod.tp2").is_file());
        assert!(!root.join("cache/damaged").exists());
    }

    #[test]
    fn read_managed_install_choices_reads_frozen_ledger_and_rejects_mismatch() {
        let temp = tempfile::tempdir().unwrap();
        let managed = crate::reparse::canonicalize_flexible(temp.path()).unwrap();
        let mut frozen = frozen_recipe_fixture();
        frozen.release_version = Some("0.1.27".to_owned());
        let payload = serde_json::to_vec(&frozen).unwrap();
        let mut created = created_for_frozen_recipe(&frozen, payload.clone());
        let cache = managed.join("cache");
        std::fs::create_dir_all(&cache).unwrap();
        created.managed_root = managed.clone();
        created.cache_root = cache;
        created.staged_bg1 = Some(managed.join("bg1"));
        created.staged_bg2 = managed.join("game");
        let expected_sha = created.recipe_payload_sha256.clone();
        let _store = crate::session::SessionStore::create(
            &managed,
            crate::session::SessionEvent::Created(Box::new(created)),
        )
        .unwrap();

        let exported = crate::cli::read_managed_install_choices(
            &managed,
            "install-legacy",
            Some(&expected_sha),
            r"C:\Users\Alice\My Run",
            "bg",
            "Chriz Easy BG",
            "2026-12-29T00:00:00Z",
        )
        .expect("read choices from ledger");
        assert_eq!(exported.flavor, "bg");
        assert_eq!(exported.recipe_version, "0.1.27");
        assert_eq!(
            exported.source_name.as_deref(),
            Some("C Users Alice My Run")
        );
        assert_eq!(exported.selection, frozen.normalized_selection);

        let err = crate::cli::read_managed_install_choices(
            &managed,
            "other-install",
            Some(&expected_sha),
            "My Run",
            "bg",
            "Chriz Easy BG",
            "2026-12-29T00:00:00Z",
        )
        .unwrap_err();
        assert_eq!(err.code, "mod_choices_unavailable");
    }
}

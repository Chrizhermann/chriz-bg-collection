//! Narrow Tauri command surface. Synchronous engine work always leaves the UI thread.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use bg_engine::games::GameRole;
use bg_engine::recipe_view::NormalizedSelection;
use tauri::ipc::{Channel, JavaScriptChannelId};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::{DialogExt, FilePath};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::bridge::{
    BootstrapResponse, DesktopShortcutResponse, DestinationEvaluationResponse,
    DiagnosticsExportResponse, EvaluateBuildResponse, FrozenReviewResponse, GameCandidateResponse,
    GameDiscoveryResponse, GameLogStatusResponse, IngameQolStatusResponse,
    InstallationDefaultsResponse, LaunchInstallResponse, ManagedInstallationResponse,
    ManualArchiveResponse, ManualDownloadRequirementResponse, NativeBridge, ReportIssueResponse,
    RunEventEnvelope, RunSnapshotResponse, SaveSelectionInput, SaveSlotResponse,
    StartBuildResponse,
};
use crate::error::CommandError;
use crate::updates::UpdateCenterResponse;

/// Managed bridge state shared by native commands.
#[derive(Clone)]
pub struct BridgeState {
    bridge: Arc<Mutex<NativeBridge>>,
    application_update: Arc<Mutex<Option<Update>>>,
}

impl BridgeState {
    pub(crate) fn file_update_active(&self) -> bool {
        self.bridge
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .file_update_active()
    }
    /// Creates state for one immutable bridge configuration.
    pub fn new(bridge: NativeBridge) -> Self {
        Self {
            bridge: Arc::new(Mutex::new(bridge)),
            application_update: Arc::new(Mutex::new(None)),
        }
    }

    pub(crate) fn active_run_id(&self) -> Option<String> {
        self.bridge
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .active_run_id()
    }

    pub(crate) fn pause_run_now(&self, run_id: &str) {
        let _ = self
            .bridge
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .pause_run(run_id);
    }

    pub(crate) fn cancel_run_now(&self, run_id: &str) {
        let _ = self
            .bridge
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .cancel_run(run_id);
    }
}

async fn background<T, F>(operation: F) -> Result<T, CommandError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, CommandError> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(operation)
        .await
        .map_err(CommandError::background_task)?
}

fn report_progress(
    channel: &Option<Channel<bg_engine::operation_progress::OperationProgress>>,
    progress: bg_engine::operation_progress::OperationProgress,
) {
    if let Some(channel) = channel {
        let _ = channel.send(progress);
    }
}

#[tauri::command]
pub async fn inspect_mod_upgrade(
    state: State<'_, BridgeState>,
    install_id: String,
) -> Result<bg_engine::mod_upgrades::ModUpgradePreview, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    background(move || bridge.inspect_mod_upgrade(&install_id)).await
}

#[tauri::command]
pub async fn restore_mod_upgrade(
    state: State<'_, BridgeState>,
    install_id: String,
    undo: bool,
    webview: tauri::Webview,
    on_progress: Option<JavaScriptChannelId>,
) -> Result<bg_engine::mod_upgrades::ModUpgradePreview, CommandError> {
    let on_progress = on_progress.map(|id| id.channel_on(webview));
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    background(move || {
        bridge.restore_mod_upgrade_with_progress(&install_id, undo, &|progress| {
            report_progress(&on_progress, progress)
        })
    })
    .await
}

#[tauri::command]
pub async fn inspect_install_patches(
    state: State<'_, BridgeState>,
    install_id: String,
) -> Result<bg_engine::patches::PatchPreview, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    background(move || bridge.inspect_install_patches(&install_id)).await
}
#[tauri::command]
pub async fn apply_install_patch(
    state: State<'_, BridgeState>,
    install_id: String,
    review_token: String,
    full_backup: bool,
    save_backup: bool,
    webview: tauri::Webview,
    on_progress: Option<JavaScriptChannelId>,
) -> Result<bg_engine::patches::PatchPreview, CommandError> {
    let on_progress = on_progress.map(|id| id.channel_on(webview));
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    background(move || {
        bridge.apply_install_patch_with_progress(
            &install_id,
            &review_token,
            full_backup,
            save_backup,
            &|progress| report_progress(&on_progress, progress),
        )
    })
    .await
}
#[tauri::command]
pub async fn undo_install_patch(
    state: State<'_, BridgeState>,
    install_id: String,
    webview: tauri::Webview,
    on_progress: Option<JavaScriptChannelId>,
) -> Result<bg_engine::patches::PatchPreview, CommandError> {
    let on_progress = on_progress.map(|id| id.channel_on(webview));
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    background(move || {
        bridge.restore_install_patch_with_progress(&install_id, true, &|progress| {
            report_progress(&on_progress, progress)
        })
    })
    .await
}
#[tauri::command]
pub async fn restore_install_patch(
    state: State<'_, BridgeState>,
    install_id: String,
    webview: tauri::Webview,
    on_progress: Option<JavaScriptChannelId>,
) -> Result<bg_engine::patches::PatchPreview, CommandError> {
    let on_progress = on_progress.map(|id| id.channel_on(webview));
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    background(move || {
        bridge.restore_install_patch_with_progress(&install_id, false, &|progress| {
            report_progress(&on_progress, progress)
        })
    })
    .await
}

#[tauri::command]
pub async fn inspect_hotpatch(
    state: State<'_, BridgeState>,
    install_id: String,
) -> Result<bg_engine::hotpatch::HotpatchPreview, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    background(move || bridge.inspect_hotpatch(&install_id)).await
}

#[tauri::command]
pub async fn apply_hotpatch(
    state: State<'_, BridgeState>,
    install_id: String,
    review_token: String,
    full_backup: bool,
    save_backup: bool,
    webview: tauri::Webview,
    on_progress: Option<JavaScriptChannelId>,
) -> Result<bg_engine::hotpatch::HotpatchPreview, CommandError> {
    let on_progress = on_progress.map(|id| id.channel_on(webview));
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    background(move || {
        bridge.apply_hotpatch_with_progress(
            &install_id,
            &review_token,
            full_backup,
            save_backup,
            &|progress| report_progress(&on_progress, progress),
        )
    })
    .await
}

/// Undo the latest hotpatch (`undo`), or finish restoring one that did not finish.
#[tauri::command]
pub async fn restore_hotpatch(
    state: State<'_, BridgeState>,
    install_id: String,
    undo: bool,
    webview: tauri::Webview,
    on_progress: Option<JavaScriptChannelId>,
) -> Result<bg_engine::hotpatch::HotpatchPreview, CommandError> {
    let on_progress = on_progress.map(|id| id.channel_on(webview));
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    background(move || {
        bridge.restore_hotpatch_with_progress(&install_id, undo, &|progress| {
            report_progress(&on_progress, progress)
        })
    })
    .await
}

#[tauri::command]
pub async fn inspect_mod_update(
    state: State<'_, BridgeState>,
    install_id: String,
    mod_id: String,
) -> Result<bg_engine::hotpatch::update::ModUpdatePreview, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    background(move || bridge.inspect_mod_update(&install_id, &mod_id)).await
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn apply_mod_update(
    state: State<'_, BridgeState>,
    install_id: String,
    mod_id: String,
    review_token: String,
    full_backup: bool,
    save_backup: bool,
    webview: tauri::Webview,
    on_progress: Option<JavaScriptChannelId>,
) -> Result<bg_engine::hotpatch::update::ModUpdatePreview, CommandError> {
    let on_progress = on_progress.map(|id| id.channel_on(webview));
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    background(move || {
        bridge.apply_mod_update_with_progress(
            &install_id,
            &mod_id,
            &review_token,
            full_backup,
            save_backup,
            &|progress| report_progress(&on_progress, progress),
        )
    })
    .await
}

/// Undo the latest change when it is this mod's update (`undo`), or finish restoring a change
/// that did not finish. Updates and hotpatches share one history.
#[tauri::command]
pub async fn restore_mod_update(
    state: State<'_, BridgeState>,
    install_id: String,
    mod_id: String,
    undo: bool,
    webview: tauri::Webview,
    on_progress: Option<JavaScriptChannelId>,
) -> Result<bg_engine::hotpatch::update::ModUpdatePreview, CommandError> {
    let on_progress = on_progress.map(|id| id.channel_on(webview));
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    background(move || {
        bridge.restore_mod_update_with_progress(&install_id, &mod_id, undo, &|progress| {
            report_progress(&on_progress, progress)
        })
    })
    .await
}

fn local_path(selected: Option<FilePath>) -> Result<Option<PathBuf>, CommandError> {
    selected
        .map(|path| {
            path.simplified().into_path().map_err(|error| {
                CommandError::new(
                    "local_choice_invalid",
                    "The selected item could not be read as a local Windows path.",
                    "Choose a local file or folder and try again.",
                    error.to_string(),
                )
            })
        })
        .transpose()
}

#[tauri::command]
pub async fn bootstrap(state: State<'_, BridgeState>) -> Result<BootstrapResponse, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.bootstrap()).await
}

#[tauri::command]
pub async fn installation_defaults(
    app: AppHandle,
    state: State<'_, BridgeState>,
) -> Result<InstallationDefaultsResponse, CommandError> {
    let home = app.path().home_dir().map_err(|error| {
        CommandError::new(
            "home_path_unavailable",
            "The default installation location could not be found.",
            "Choose an installation location manually.",
            error.to_string(),
        )
    })?;
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    background(move || bridge.suggest_installation_defaults(&home)).await
}

#[tauri::command]
pub async fn rename_installation(
    state: State<'_, BridgeState>,
    install_id: String,
    name: String,
) -> Result<crate::bridge::InstallationNameResponse, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    background(move || bridge.rename_installation(&install_id, &name)).await
}

#[tauri::command]
pub async fn select_profile(
    state: State<'_, BridgeState>,
    profile_id: String,
) -> Result<BootstrapResponse, CommandError> {
    let shared = Arc::clone(&state.bridge);
    background(move || {
        let mut active = shared
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let selected = active.select_profile(&profile_id)?;
        let summary = selected.bootstrap()?;
        *active = selected;
        Ok(summary)
    })
    .await
}

#[tauri::command]
pub async fn discover_games(
    state: State<'_, BridgeState>,
) -> Result<GameDiscoveryResponse, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.discover_games()).await
}

#[tauri::command]
pub async fn choose_game_folder(
    app: AppHandle,
    state: State<'_, BridgeState>,
    role: GameRole,
) -> Result<Option<GameCandidateResponse>, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || {
        let title = match role {
            GameRole::BgeeSod => "Choose Baldur's Gate: Enhanced Edition with SoD",
            GameRole::Bg2ee => "Choose Baldur's Gate II: Enhanced Edition",
            GameRole::Iwdee => "Choose Icewind Dale: Enhanced Edition",
        };
        let selected = local_path(app.dialog().file().set_title(title).blocking_pick_folder())?;
        bridge.choose_game_folder(role, selected)
    })
    .await
}

#[tauri::command]
pub async fn inspect_game_path(
    state: State<'_, BridgeState>,
    role: GameRole,
    path: String,
) -> Result<GameCandidateResponse, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.inspect_game_path(role, &PathBuf::from(path))).await
}

#[tauri::command]
pub async fn evaluate_build(
    state: State<'_, BridgeState>,
    selection: NormalizedSelection,
) -> Result<EvaluateBuildResponse, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.evaluate_build(&selection)).await
}

#[tauri::command]
pub async fn inspect_manual_downloads(
    state: State<'_, BridgeState>,
    selection: NormalizedSelection,
) -> Result<Vec<ManualDownloadRequirementResponse>, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.inspect_manual_downloads(&selection)).await
}

#[tauri::command]
pub async fn inspect_destination(
    state: State<'_, BridgeState>,
    path: String,
    bg1_candidate_id: String,
    bg2_candidate_id: String,
) -> Result<DestinationEvaluationResponse, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || {
        bridge.inspect_destination(&PathBuf::from(path), &bg1_candidate_id, &bg2_candidate_id)
    })
    .await
}

#[tauri::command]
pub async fn choose_destination_folder(
    app: AppHandle,
    state: State<'_, BridgeState>,
    bg1_candidate_id: String,
    bg2_candidate_id: String,
) -> Result<Option<DestinationEvaluationResponse>, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || {
        let selected = local_path(
            app.dialog()
                .file()
                .set_title("Choose an install location")
                .blocking_pick_folder(),
        )?;
        bridge.choose_destination_folder(selected, &bg1_candidate_id, &bg2_candidate_id)
    })
    .await
}

#[tauri::command]
pub async fn supply_manual_archive(
    app: AppHandle,
    state: State<'_, BridgeState>,
    artifact_id: String,
) -> Result<Option<ManualArchiveResponse>, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || {
        let extensions = bridge.manual_archive_filter_extensions(&artifact_id)?;
        let extension_refs = extensions.iter().map(String::as_str).collect::<Vec<_>>();
        let selected = local_path(
            app.dialog()
                .file()
                .set_title(format!("Choose official download for {artifact_id}"))
                .add_filter("Official mod download", &extension_refs)
                .blocking_pick_file(),
        )?;
        bridge.supply_manual_archive(&artifact_id, selected)
    })
    .await
}

#[tauri::command]
pub async fn open_manual_source(
    state: State<'_, BridgeState>,
    artifact_id: String,
) -> Result<(), CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.open_manual_source(&artifact_id)).await
}

#[tauri::command]
pub async fn list_managed_installations(
    state: State<'_, BridgeState>,
) -> Result<Vec<ManagedInstallationResponse>, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.list_managed_installations()).await
}

#[tauri::command]
pub async fn installation_summary(
    state: State<'_, BridgeState>,
    install_id: String,
) -> Result<Vec<String>, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.installation_summary(&install_id)).await
}

#[tauri::command]
pub async fn preview_installation_removal(
    state: State<'_, BridgeState>,
    install_id: String,
) -> Result<crate::bridge::InstallationRemovalPreview, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.preview_installation_removal(&install_id)).await
}

#[tauri::command]
pub async fn remove_installation(
    state: State<'_, BridgeState>,
    install_id: String,
    confirmation_token: String,
) -> Result<crate::bridge::InstallationRemovalResult, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.remove_installation(&install_id, &confirmation_token)).await
}

#[tauri::command]
pub async fn export_diagnostics(
    app: AppHandle,
    state: State<'_, BridgeState>,
    install_id: String,
) -> Result<Option<DiagnosticsExportResponse>, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || {
        let file_name = crate::report::diagnostics_file_name(
            crate::flavor::CURRENT.product_name,
            time::OffsetDateTime::now_utc(),
        );
        let mut dialog = app
            .dialog()
            .file()
            .set_title("Save installer diagnostics")
            .set_file_name(&file_name)
            .add_filter("ZIP archive", &["zip"]);
        if let Some(folder) = bridge.diagnostics_start_folder(
            &install_id,
            &file_name,
            [app.path().download_dir(), app.path().desktop_dir()]
                .into_iter()
                .flatten(),
        ) {
            dialog = dialog.set_directory(folder);
        }
        let selected = local_path(dialog.blocking_save_file())?;
        bridge.export_diagnostics(&install_id, selected)
    })
    .await
}

#[tauri::command]
pub async fn list_installation_saves(
    state: State<'_, BridgeState>,
    install_id: String,
) -> Result<Vec<SaveSlotResponse>, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.list_installation_saves(&install_id)).await
}

#[tauri::command]
pub async fn export_save_debug(
    app: AppHandle,
    state: State<'_, BridgeState>,
    install_id: String,
    selection: SaveSelectionInput,
) -> Result<Option<DiagnosticsExportResponse>, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || {
        let selected = local_path(
            app.dialog()
                .file()
                .set_title("Save game + debug ZIP")
                .set_file_name(crate::report::save_debug_file_name(
                    crate::flavor::CURRENT.product_name,
                    time::OffsetDateTime::now_utc(),
                ))
                .add_filter("ZIP archive", &["zip"])
                .blocking_save_file(),
        )?;
        bridge.export_save_debug(&install_id, selection, selected)
    })
    .await
}

#[tauri::command]
pub async fn show_diagnostics_export(state: State<'_, BridgeState>) -> Result<(), CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.show_diagnostics_export()).await
}

#[tauri::command]
pub async fn redact_report_text(
    state: State<'_, BridgeState>,
    text: String,
) -> Result<String, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || Ok(bridge.redact_report_text(&text))).await
}

#[tauri::command]
pub async fn open_report_issue(
    state: State<'_, BridgeState>,
    title: String,
    body: String,
) -> Result<ReportIssueResponse, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.open_report_issue(&title, &body)).await
}

#[tauri::command]
pub async fn open_report_chat(state: State<'_, BridgeState>) -> Result<(), CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.open_report_chat()).await
}

#[tauri::command]
pub async fn launch_install(
    state: State<'_, BridgeState>,
    install_id: String,
    start_radar: Option<bool>,
) -> Result<LaunchInstallResponse, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.launch_install(&install_id, start_radar.unwrap_or(false))).await
}

#[tauri::command]
pub async fn game_log_status(
    state: State<'_, BridgeState>,
    install_id: String,
) -> Result<GameLogStatusResponse, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.game_log_status(&install_id)).await
}

#[tauri::command]
pub async fn set_game_log(
    state: State<'_, BridgeState>,
    install_id: String,
    enabled: bool,
) -> Result<GameLogStatusResponse, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.set_game_log(&install_id, enabled)).await
}

#[tauri::command]
pub async fn ingame_qol_status(
    state: State<'_, BridgeState>,
    install_id: String,
) -> Result<IngameQolStatusResponse, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.ingame_qol_status(&install_id)).await
}

#[tauri::command]
pub async fn install_ingame_qol(
    state: State<'_, BridgeState>,
    install_id: String,
) -> Result<IngameQolStatusResponse, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.install_ingame_qol(&install_id)).await
}

#[tauri::command]
pub async fn remove_ingame_qol(
    state: State<'_, BridgeState>,
    install_id: String,
) -> Result<IngameQolStatusResponse, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.remove_ingame_qol(&install_id)).await
}

#[tauri::command]
pub async fn install_radar(
    state: State<'_, BridgeState>,
    install_id: String,
) -> Result<bg_engine::radar::RadarInstallResult, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.install_radar(&install_id)).await
}

#[tauri::command]
pub async fn open_install_folder(
    state: State<'_, BridgeState>,
    install_id: String,
) -> Result<(), CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.open_install_folder(&install_id)).await
}

#[tauri::command]
pub async fn open_profile_folder(
    state: State<'_, BridgeState>,
    install_id: String,
) -> Result<(), CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.open_profile_folder(&install_id)).await
}

#[tauri::command]
pub async fn open_cir_configurator(
    state: State<'_, BridgeState>,
    install_id: String,
) -> Result<String, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.open_cir_configurator(&install_id)).await
}

#[tauri::command]
pub async fn create_desktop_shortcut(
    state: State<'_, BridgeState>,
    install_id: String,
) -> Result<DesktopShortcutResponse, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.create_desktop_shortcut(&install_id)).await
}

#[tauri::command]
pub async fn check_updates(
    app: AppHandle,
    state: State<'_, BridgeState>,
) -> Result<UpdateCenterResponse, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    let mut summary =
        background(move || bridge.unconfigured_update_center(crate::flavor::APP_VERSION)).await?;
    // The overlay has its own releases, also in an app without an update feed.
    let radar_check = crate::flavor::CURRENT.radar.then(|| {
        let radar_bridge = state
            .bridge
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone();
        tauri::async_runtime::spawn_blocking(move || radar_bridge.radar_update())
    });
    // An app without its own signed update feed has no updater to ask; its collection
    // arrives only with a new app download.
    if !crate::flavor::CURRENT.app_updates {
        if let Some(radar_check) = radar_check {
            summary.radar = radar_check.await.ok();
        }
        crate::installation_lookup_trace::updates_returned(&summary);
        return Ok(summary);
    }
    let updater = app
        .updater_builder()
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(update_error)?;
    let candidate = updater.check().await;
    summary.checked_at = time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .ok();
    summary.recipe.current_version = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .recipe_version()?
        .unwrap_or_else(|| "bundled".to_owned());
    summary.recipe.state = crate::updates::RecipeUpdateState::UpToDate;
    summary.recipe.detail = format!(
        "The collection is included with your {} version.",
        crate::flavor::CURRENT.short_name
    );
    summary.recipe.disposition = "up-to-date".to_owned();
    match candidate {
        Ok(candidate) => {
            summary.network_state = "online".to_owned();
            summary.application.state = if candidate.is_some() {
                "available"
            } else {
                "up-to-date"
            }
            .to_owned();
            summary.application.detail = if candidate.is_some() {
                format!(
                    "A newer {} version is available.",
                    crate::flavor::CURRENT.short_name
                )
            } else {
                format!(
                    "You're using the latest {} version.",
                    crate::flavor::CURRENT.short_name
                )
            };
            if let Some(update) = &candidate {
                summary.application.available_version = Some(update.version.clone());
                summary.application.release_notes = update.body.clone();
                if let Some(recipe_version) = update
                    .raw_json
                    .get("recipe_version")
                    .and_then(|value| value.as_str())
                {
                    if recipe_version != summary.recipe.current_version {
                        summary.recipe.state = crate::updates::RecipeUpdateState::RequiresApp;
                        summary.recipe.available_version = Some(recipe_version.to_owned());
                        summary.recipe.disposition = "app-update-required".to_owned();
                        summary.recipe.detail = format!("Install the {} update to get this collection. Existing games remain on their recorded version.", crate::flavor::CURRENT.short_name);
                    }
                }
            }
            *state
                .application_update
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()) = candidate;
        }
        Err(error) => {
            summary.network_state = "offline".to_owned();
            summary.application.state = "offline".to_owned();
            summary.application.detail = format!(
                "Could not check for {} updates: {error}",
                crate::flavor::CURRENT.short_name
            );
            summary.recipe.state = crate::updates::RecipeUpdateState::Offline;
            summary.recipe.detail = "Collection updates could not be checked.".to_owned();
            *state
                .application_update
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
        }
    }
    if let Some(radar_check) = radar_check {
        summary.radar = radar_check.await.ok();
    }
    for copy in &mut summary.managed_copies {
        if copy.state != "stale" {
            copy.state = if copy.installed_recipe_version.as_deref()
                == Some(summary.recipe.current_version.as_str())
            {
                "up-to-date"
            } else {
                "update-available"
            }
            .to_owned();
            copy.detail = if copy.state == "up-to-date" { "Built with this collection version." } else { "A newer setup can be installed separately. Your current game and saves stay unchanged." }.to_owned();
        }
    }
    crate::installation_lookup_trace::updates_returned(&summary);
    Ok(summary)
}

#[tauri::command]
pub async fn record_install_lookup_client(
    report: crate::installation_lookup_trace::ClientUpdateTrace,
) -> Result<(), CommandError> {
    background(move || crate::installation_lookup_trace::client_received(report)).await
}

#[tauri::command]
pub async fn inspect_installed_update(
    state: State<'_, BridgeState>,
    install_id: String,
) -> Result<bg_engine::installed_updates::InstalledUpdatePlan, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.inspect_installed_update(&install_id)).await
}

#[tauri::command]
pub async fn install_app_update(
    state: State<'_, BridgeState>,
    version: String,
    webview: tauri::Webview,
    on_progress: Option<JavaScriptChannelId>,
) -> Result<(), CommandError> {
    let on_progress = on_progress.map(|id| id.channel_on(webview));
    if !crate::flavor::CURRENT.app_updates {
        return Err(CommandError::new(
            "update_not_checked",
            format!(
                "{} updates arrive as a new download.",
                crate::flavor::CURRENT.product_name
            ),
            "Download the new version and install it over this one.",
            "this app has no signed update feed",
        ));
    }
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    let update = state
        .application_update
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .as_ref()
        .filter(|update| update.version == version)
        .cloned()
        .ok_or_else(|| {
            CommandError::new(
                "update_not_checked",
                "Check for updates first.",
                "Check for updates, then select the available version.",
                "No checked application update matches the requested version.",
            )
        })?;
    let _guard = bridge.begin_app_update()?;
    let mut downloaded = 0u64;
    let mut reported = std::time::Instant::now();
    bg_engine::operation_progress::stage(&|p| report_progress(&on_progress, p), "downloading");
    update
        .download_and_install(
            |chunk, total| {
                downloaded = downloaded.saturating_add(chunk as u64);
                if reported.elapsed() >= Duration::from_millis(250) || total == Some(downloaded) {
                    report_progress(
                        &on_progress,
                        bg_engine::operation_progress::OperationProgress {
                            stage: "downloading".into(),
                            completed: Some(downloaded.to_string()),
                            total: total.map(|n| n.to_string()),
                            unit: Some("bytes".into()),
                        },
                    );
                    reported = std::time::Instant::now();
                }
            },
            || {
                bg_engine::operation_progress::stage(
                    &|p| report_progress(&on_progress, p),
                    "applying",
                )
            },
        )
        .await
        .map_err(update_error)
}

fn update_error(error: impl std::fmt::Display) -> CommandError {
    CommandError::new(
        "application_update_failed",
        format!(
            "The {} update could not be installed.",
            crate::flavor::CURRENT.short_name
        ),
        "Check your connection and try again.",
        error.to_string(),
    )
}

#[tauri::command]
pub async fn activate_recipe_update(
    state: State<'_, BridgeState>,
    version: String,
) -> Result<(), CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || {
        bridge.ensure_update_idle()?;
        Err(CommandError::new(
            "recipe_requires_app_update",
            format!("This collection is delivered with a {} update.", crate::flavor::CURRENT.short_name),
            "Install the application update, then create a new installation.",
            format!("requested recipe version {version}; collection replacement requires the signed app package"),
        ))
    })
    .await
}

#[tauri::command]
pub async fn freeze_review(
    state: State<'_, BridgeState>,
    display_name: String,
    selection: NormalizedSelection,
    destination: String,
    bg1_candidate_id: String,
    bg2_candidate_id: String,
    manual_breakpoints: Option<Vec<bg_engine::manual_checkpoint::ManualBreakpoint>>,
) -> Result<FrozenReviewResponse, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || {
        bridge.freeze_review_with_breakpoints(
            &display_name,
            &selection,
            &PathBuf::from(destination),
            &bg1_candidate_id,
            &bg2_candidate_id,
            &manual_breakpoints.unwrap_or_default(),
        )
    })
    .await
}

#[tauri::command]
pub async fn get_manual_checkpoint(
    state: State<'_, BridgeState>,
    install_id: String,
) -> Result<Option<bg_engine::manual_checkpoint::ManualCheckpointStatus>, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    background(move || bridge.inspect_manual_checkpoint(&install_id, false)).await
}

#[tauri::command]
pub async fn check_manual_checkpoint(
    state: State<'_, BridgeState>,
    install_id: String,
) -> Result<bg_engine::manual_checkpoint::ManualCheckpointStatus, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    background(move || {
        bridge
            .inspect_manual_checkpoint(&install_id, true)?
            .ok_or_else(|| {
                CommandError::new(
                    "manual_checkpoint_unavailable",
                    "This installation is not paused for manual mods.",
                    "Refresh the installation status.",
                    "No pending manual checkpoint exists.",
                )
            })
    })
    .await
}

#[tauri::command]
pub async fn open_manual_checkpoint_folder(
    state: State<'_, BridgeState>,
    install_id: String,
) -> Result<(), CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    background(move || bridge.open_manual_checkpoint_folder(&install_id)).await
}

#[tauri::command]
pub async fn get_pending_decision(
    state: State<'_, BridgeState>,
    install_id: String,
) -> Result<Option<crate::bridge::PendingDecisionResponse>, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    background(move || bridge.get_pending_decision(&install_id)).await
}

#[tauri::command]
pub async fn answer_decision(
    state: State<'_, BridgeState>,
    install_id: String,
    decision_id: String,
    token: String,
    answer: bg_engine::decision::Answer,
) -> Result<(), CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    background(move || bridge.answer_decision(&install_id, &decision_id, &token, answer)).await
}

#[tauri::command]
pub async fn accept_manual_checkpoint(
    state: State<'_, BridgeState>,
    install_id: String,
    review_token: String,
    accept_additions: bool,
) -> Result<(), CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    background(move || {
        bridge.accept_manual_checkpoint(&install_id, &review_token, accept_additions)
    })
    .await
}

#[tauri::command]
pub async fn start_build(
    state: State<'_, BridgeState>,
    review_token: String,
    on_event: Channel<RunEventEnvelope>,
) -> Result<StartBuildResponse, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || {
        bridge.start_build(&review_token, move |event| {
            let _ = on_event.send(event);
        })
    })
    .await
}

#[tauri::command]
pub async fn resume_build(
    state: State<'_, BridgeState>,
    install_id: String,
    on_event: Channel<RunEventEnvelope>,
) -> Result<StartBuildResponse, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || {
        bridge.resume_build(&install_id, move |event| {
            let _ = on_event.send(event);
        })
    })
    .await
}

#[tauri::command]
pub async fn get_run_snapshot(
    state: State<'_, BridgeState>,
    run_id: String,
) -> Result<RunSnapshotResponse, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.get_run_snapshot(&run_id)).await
}

#[tauri::command]
pub async fn continue_waiting(
    state: State<'_, BridgeState>,
    run_id: String,
) -> Result<(), CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.continue_waiting(&run_id)).await
}

#[tauri::command]
pub async fn cancel_run(state: State<'_, BridgeState>, run_id: String) -> Result<(), CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.cancel_run(&run_id)).await
}

#[tauri::command]
pub async fn pause_run(state: State<'_, BridgeState>, run_id: String) -> Result<(), CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.pause_run(&run_id)).await
}

#[tauri::command]
pub async fn export_mod_choices(
    app: AppHandle,
    state: State<'_, BridgeState>,
    selection: NormalizedSelection,
    manual_breakpoints: Option<Vec<bg_engine::manual_checkpoint::ManualBreakpoint>>,
    label: Option<String>,
) -> Result<Option<crate::bridge::ModChoicesExportResponse>, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || {
        let selected = local_path(
            app.dialog()
                .file()
                .set_title("Save mod choices")
                .set_file_name(bridge.default_mod_choices_file_name(label.as_deref()))
                .add_filter("Mod choices JSON", &["json"])
                .blocking_save_file(),
        )?;
        bridge.export_mod_choices(
            &selection,
            &manual_breakpoints.unwrap_or_default(),
            label.as_deref(),
            selected,
        )
    })
    .await
}

#[tauri::command]
pub async fn export_installation_choices(
    app: AppHandle,
    state: State<'_, BridgeState>,
    install_id: String,
) -> Result<Option<crate::bridge::ModChoicesExportResponse>, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || {
        let selected = local_path(
            app.dialog()
                .file()
                .set_title("Save mod choices")
                .set_file_name(bridge.default_installation_choices_file_name(&install_id))
                .add_filter("Mod choices JSON", &["json"])
                .blocking_save_file(),
        )?;
        bridge.export_installation_choices(&install_id, selected)
    })
    .await
}

#[tauri::command]
pub async fn import_mod_choices(
    app: AppHandle,
    state: State<'_, BridgeState>,
) -> Result<Option<crate::bridge::ModChoicesImportResponse>, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || {
        let selected = local_path(
            app.dialog()
                .file()
                .set_title("Load mod choices")
                .add_filter("Mod choices JSON", &["json"])
                .blocking_pick_file(),
        )?;
        bridge.import_mod_choices(selected)
    })
    .await
}

#[tauri::command]
pub async fn load_installation_choices(
    state: State<'_, BridgeState>,
    install_id: String,
) -> Result<crate::bridge::ModChoicesImportResponse, CommandError> {
    let bridge = state
        .bridge
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    background(move || bridge.load_installation_choices(&install_id)).await
}

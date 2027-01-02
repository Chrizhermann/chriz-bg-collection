import { BackendCommandError, type Backend } from "./backend";
import { createAppShell } from "./components/app-shell";
import type { TechnicalLogState } from "./components/technical-log";
import type { BackendStatus, BuildSnapshot, DestinationEvaluation, GameCandidate, GameDiscovery, IngameQolStatus, InstallationRemovalPreview, InstalledUpdatePlan, ManagedInstallation, ManualDownloadRequirement, ModUpgradePreview, Route, RunEventEnvelope, SaveSelection, UpdateSummary, PatchPreview, HotpatchPreview, ModUpdatePreview } from "./contracts";
import { buildScreen } from "./screens/build";
import { updateBuildPhase } from "./build-progress";
import { destinationScreen } from "./screens/destination";
import { gamesScreen } from "./screens/games";
import { homeScreen, type AddonFeedback, type HomeChoicesFeedback, type ShortcutFeedback } from "./screens/home";
import { reviewScreen } from "./screens/review";
import { featureGroupControlId } from "./components/feature-group-card";
import { installScreen } from "./screens/install";
import { loadingScreen, startupFailureScreen } from "./screens/loading";
import { setupScreen, type SavedChoicesFeedback, type SetupViewState } from "./screens/setup";
import { selectedUpdateCopy, updatesScreen } from "./screens/updates";
import { updateUpdatesControl } from "./components/update-notification";
import { appendPatchAvailability } from "./components/install-patches";
import {
  automaticInstallationPath,
  initialState,
  installationReadiness,
  reduce,
  type AppAction,
  type AppState,
} from "./state";
import { statusCard } from "./components/status-card";
import { errorDetails } from "./components/error-details";
import { clearSetupDraft, loadSetupDraft, saveSetupDraft } from "./setup-draft";
import { installationRemovalDialog, installationRemovalNotice } from "./components/installation-removal";
import { operationFeedback } from "./components/operation-feedback";
import { clearAppUpdate, completedAppUpdate, rememberAppUpdate, type OperationFeedback } from "./operation-feedback";
import type { OperationProgress } from "./contracts";
import type { InputValue } from "./contracts";
import { installationNameNote, savedInstallationName, type NamedInstallation } from "./components/installation-name";
import type { DecisionAnswer, ManualBreakpoint, ManualCheckpointStatus, PendingDecision } from "./contracts";
import { downloadDecisionDialog, focusDownloadDecision } from "./components/download-decision";
import type { GameLogStatus, LaunchInstallResult } from "./contracts";
import type { GameLogView } from "./components/game-log";
import { RadarLaunchPreferences } from "./radar-launch-preference";
import { collectionMismatch, flavor, sourceFor, sourceSlots, type SourceSlot } from "./flavor";
import { copyText, createReportDialog, type ReportDialog, type ReportDialogModel, type ReportDiagnostics } from "./components/report-dialog";
import { createSaveDebugDialog, type SaveDebugDialog } from "./components/save-debug-dialog";
import { environmentFacts, failedComponentSubject, failedInstallationSubject, gameProblemSubject, generalSubject, leftOutSubject, reportBody, reportTitle, type ReportKind, type ReportSubject } from "./report";

export interface AppHandle {
  navigate(route: Route): Promise<void>;
}

const LAST_INSTALL_STORAGE_KEY = "cebg.last-install-id";
const LOG_RENDER_INTERVAL_MS = 100;
/** The card state of an installation that waits for an answer about a download. */
const WAITING_FOR_ANSWER = "Waiting for your answer";
const ENGINE_REPORT_HINT = "If something does not work as expected, please report it so the collection can be fixed.";
const APP_REPORT_HINT = "If something does not work as expected, please report it so the collection can be fixed: use Report this below, or Feedback at the top at any time.";

/** The report dialog while it is open: what it is about and what its actions have done so far. */
interface ReportSession {
  readonly subject: ReportSubject;
  /** App, collection and game versions; they hold no paths. */
  readonly environment: readonly string[];
  readonly dialog: ReportDialog;
  kind: ReportKind;
  details: string | null;
  diagnostics: ReportDiagnostics;
  readonly canSaveGameDebug: boolean;
  status: ReportDialogModel["status"];
  manualCopy: string | null;
  busy: boolean;
}

function readRememberedInstallId(): string | null {
  try {
    return window.localStorage.getItem(LAST_INSTALL_STORAGE_KEY);
  } catch {
    return null;
  }
}

function rememberInstallId(installId: string): void {
  try {
    window.localStorage.setItem(LAST_INSTALL_STORAGE_KEY, installId);
  } catch {
    // Local preferences are optional and never grant filesystem authority.
  }
}

function preferredInstallation(
  installations: readonly ManagedInstallation[],
  startupInstallId: string | null,
  rememberedId: string | null,
): ManagedInstallation | null {
  const available = installations.filter((installation) => installation.available);
  const resumable = installations.filter((installation) => installation.resumable);
  const candidates = available.length > 0 ? available : resumable.length > 0 ? resumable : installations;
  const startup = candidates.find((installation) => installation.id === startupInstallId);
  if (startup !== undefined) return startup;
  const remembered = candidates.find((installation) => installation.id === rememberedId);
  if (remembered !== undefined) return remembered;
  return candidates.reduce<ManagedInstallation | null>((newest, installation) => {
    if (newest === null) return installation;
    return (installation.completedAtMillis ?? Number.NEGATIVE_INFINITY)
      > (newest.completedAtMillis ?? Number.NEGATIVE_INFINITY)
      ? installation
      : newest;
  }, null);
}

class AppController implements AppHandle {
  #state: AppState = initialState();
  #status!: BackendStatus;
  #discovery: GameDiscovery | null = null;
  #destination: DestinationEvaluation = {
    path: "",
    safe: false,
    title: "Choose an install location",
    detail: flavor.text.destinationPending,
  };
  #defaultInstallationPath = "";
  #installations: readonly ManagedInstallation[] = [];
  #installPreparation: Promise<void> | null = null;
  #draftReady = false;
  #savedSourcePaths: { bg1: string | null; bg2: string | null } = { bg1: null, bg2: null };
  #sourceRestoreNotices: Partial<Record<SourceSlot, string>> = {};
  #setupNotices: string[] = [];
  #updates: UpdateSummary = {
    checkedAt: null,
    networkState: "unconfigured",
    application: { state: "unavailable", currentVersion: "0.1.0-alpha.1", availableVersion: null, detail: "Application updates have not been checked." },
    recipe: { state: "unavailable", currentVersion: "0.1.0-alpha.1", availableVersion: null, disposition: "unknown-applicability", detail: "Recipe updates have not been checked.", changes: [] },
    managedCopies: [],
  };
  #revision = 0;
  #destinationRevision = 0;
  #identityRevision = 0;
  #manualDownloadRevision = 0;
  #starting = false;
  #resuming = false;
  #runRevision = 0;
  #activeStepId: string | null = null;
  #stepProgressFinished = false;
  #manualDownloads: readonly ManualDownloadRequirement[] = [];
  #manualDownloadGateVisible = false;
  #manualDownloadCheckingArtifactId: string | null = null;
  #manualDownloadError: { readonly artifactId: string; readonly message: string } | null = null;
  #manualCheckpoint: ManualCheckpointStatus | null = null;
  #manualCheckpointExpected = false;
  #manualCheckpointBusy = false;
  #manualCheckpointError: string | undefined;
  #manualCheckpointRevision = 0;
  // A question that the installation waits for.
  #decision: PendingDecision | null = null;
  #decisionExpected = false;
  #decisionBusy = false;
  #decisionError: string | undefined;
  #decisionRevision = 0;
  #decisionDetailsOpen = false;
  // After "Stop the installation", the resumed step fails on purpose; show it as the player's choice.
  #stopAnswer: { readonly installId: string; readonly stepId: string; readonly afterNo: string } | null = null;
  #runId: string | null = null;
  #installId: string | null = null;
  #retryAvailable = false;
  #commandError: BackendCommandError | null = null;
  #logState: TechnicalLogState = { paused: false, open: false };
  #createDesktopShortcutAfterInstall = true;
  #shortcutFeedback: ShortcutFeedback | null = null;
  #checkingUpdates = false;
  #installingUpdate = false;
  #liveTypingDepth = 0;
  #operationFeedback: OperationFeedback | null = null;
  #operationRevision = 0;
  #setupView: SetupViewState = { search: "", category: "" };
  #setupChoicesBusy = false;
  #setupChoicesFeedback: SavedChoicesFeedback | null = null;
  #homeChoicesFeedback: HomeChoicesFeedback | null = null;
  #selectedCopyInstallId = "";
  #changingProfile = false;
  #radarAttempts = new Set<string>();
  #addonFeedback: AddonFeedback | null = null;
  readonly #radarLaunchPreferences = new RadarLaunchPreferences();
  readonly #launchPending = new Set<string>();
  readonly #launchFeedback = new Map<string, LaunchInstallResult>();
  // The game log in the collapsed Troubleshooting section: read only when the player opens it.
  readonly #gameLogStatus = new Map<string, GameLogStatus>();
  readonly #gameLogBusy = new Set<string>();
  readonly #gameLogErrors = new Map<string, NonNullable<GameLogView["error"]>>();
  #troubleshootingOpen = false;
  #logRenderTimer: number | null = null;
  #report: ReportSession | null = null;
  #saveDebug: { readonly installId: string; readonly returnFocusId: string; readonly dialog: SaveDebugDialog; busy: boolean } | null = null;
  // What the finished installation left out or changed; its completion message offers to report it.
  #completionNotes: { readonly installId: string; readonly notes: readonly string[] } | null = null;
  #removalPreview: InstallationRemovalPreview | null = null;
  #removalBusy = false;
  #removalError: string | null = null;
  #removalNotice: string | null = null;
  #patchPreview: PatchPreview | null = null;
  #patchInstallId = "";
  #patchBusy = false;
  #patchError: string | undefined;
  #hotpatch: HotpatchPreview | null = null;
  #hotpatchInstallId = "";
  #hotpatchBusy = false;
  #hotpatchError: string | undefined;
  // Whole-mod updates (flavor.modUpdates) share the hotpatch history: results of explicit checks
  // by mod id, all for #modUpdateInstallId.
  #modUpdates: Readonly<Record<string, ModUpdatePreview | undefined>> = {};
  #modUpdateErrors: Readonly<Record<string, string | undefined>> = {};
  #modUpdateInstallId = "";
  #ingameQolStatus: IngameQolStatus | null = null;
  #ingameQolInstallId = "";
  #ingameQolBusy = false;
  #ingameQolError: string | undefined;
  #ingameQolRevision = 0;
  /** The mod whose update operation runs. */
  #modUpdateBusyId: string | null = null;
  #installedUpdatePlan: InstalledUpdatePlan | null = null;
  #installedUpdateInstallId = "";
  #installedUpdateBusy = false;
  #installedUpdateError: string | undefined;
  #installedUpdateErrorDetail: string | undefined;
  #installedUpdateRevision = 0;
  #modUpgrade: ModUpgradePreview | null = null;
  #modUpgradeBusy = false;
  #modUpgradeError: string | undefined;
  #modUpgradeErrorDetail: string | undefined;
  // Session-only results of explicit checks, never a reason to scan games at startup.
  readonly #checkedPatches = new Map<string, PatchPreview>();

  constructor(private readonly root: HTMLElement, private readonly backend: Backend) {}

  async initialize(): Promise<void> {
    this.root.replaceChildren(loadingScreen("startup"));
    const [status, installations] = await Promise.all([
      this.backend.getStatus(),
      this.backend.listManagedInstallations(),
    ]);
    const mismatch = collectionMismatch(status);
    if (mismatch !== null) {
      throw new BackendCommandError({
        code: "collection_mismatch",
        message: `${flavor.productName} can't use the game collection it was started with.`,
        recovery_action: `Reinstall ${flavor.productName} from its official download, then start it again.`,
        technical_detail: mismatch,
      });
    }
    this.#status = status;
    this.#operationFeedback = completedAppUpdate(status.applicationVersion ?? status.engineVersion);
    this.#updates = { ...this.#updates,
      application: { ...this.#updates.application, currentVersion: status.applicationVersion ?? status.engineVersion },
      recipe: { ...this.#updates.recipe, currentVersion: status.recipeVersion ?? "bundled" },
    };
    this.#installations = installations;
    const selected = preferredInstallation(installations, status.startupInstallId, readRememberedInstallId());
    this.#installId = selected?.id ?? null;
    if (installations.length > 0) {
      this.#dispatch({ type: "navigate", route: "home", remember: false });
      if (selected?.resumable && selected.status === "Paused for your mods") {
        this.#showManualPause();
        this.#dispatch({ type: "navigate", route: "build", remember: false });
        await this.#loadManualCheckpoint(selected.id);
      } else if (selected?.resumable && selected.status === WAITING_FOR_ANSWER && this.backend.getPendingDecision) {
        this.#showDecisionWait();
        this.#dispatch({ type: "navigate", route: "build", remember: false });
        await this.#loadDecision(selected.id);
      }
    } else {
      await this.#prepareInstallFlow();
    }
    this.#render();
    if (status.mode === "native") void this.#checkUpdates(false).catch(() => {
      // Offline startup must not block setup or Play; Updates offers an explicit retry.
    });
  }

  async #prepareInstallFlow(): Promise<void> {
    if (this.#discovery !== null && this.#state.evaluation !== null) return;
    if (this.#installPreparation === null) {
      this.root.replaceChildren(loadingScreen("games"));
      this.#installPreparation = (async () => {
        const loaded = this.#status.mode === "native" ? loadSetupDraft(this.#status) : { draft: null, notice: null };
        let draft = loaded.draft;
        this.#setupNotices = loaded.notice === null ? [] : [loaded.notice];
        if (draft !== null && draft.profileId !== null && draft.profileId !== (this.#status.selectedProfile ?? null)) {
          try {
            this.#status = await this.backend.selectProfile(draft.profileId);
            if (this.#status.selectedProfile !== draft.profileId || this.#status.recipeVersion !== draft.recipeVersion) {
              throw new Error("Saved profile recipe changed");
            }
          } catch {
            clearSetupDraft();
            draft = null;
            this.#setupNotices.push("Your saved setup belongs to a different collection version or an unavailable mod setup. Check the current recommended choices before installing.");
          }
        }
        const [discovery, defaults] = await Promise.all([
          this.backend.discoverGames(),
          this.backend.getInstallationDefaults(),
        ]);
        this.#discovery = discovery;
        this.root.replaceChildren(loadingScreen("setup"));
        this.#defaultInstallationPath = defaults.path;
        this.#dispatch({ type: "select-game", game: "bg1", id: discovery.selectedBg1Id });
        this.#dispatch({ type: "select-game", game: "bg2", id: discovery.selectedBg2Id });
        this.#dispatch({ type: "set-installation-defaults", name: defaults.name, path: defaults.path });
        if (draft !== null) {
          this.#dispatch({ type: "set-installation-name", name: draft.installationName });
          this.#dispatch({ type: "set-destination", path: draft.destinationPath, automatic: draft.destinationAutomatic });
          this.#dispatch({ type: "restore-selection", selection: draft.selection });
          this.#dispatch({ type: "set-manual-breakpoints", breakpoints: draft.manualBreakpoints ?? [] });
          this.#createDesktopShortcutAfterInstall = draft.createDesktopShortcut;
          this.#savedSourcePaths = { ...draft.sourcePaths };
          await Promise.all(sourceSlots.map(slot => this.#restoreSource(slot, draft.sourcePaths[slot])));
        }
        await Promise.all([
          this.#inspectDestination(this.#state.destinationPath, this.#state.destinationAutomatic, false),
          this.#evaluate(false).catch(async (error: unknown) => {
            if (draft === null) throw error;
            this.#dispatch({ type: "reset-selection" });
            this.#setupNotices.push("Your saved choices could not be checked. Review the current recommended choices before installing.");
            await this.#evaluate(false);
          }),
        ]);
        this.#draftReady = true;
        if (draft !== null) this.#saveDraft();
      })();
    }
    try {
      await this.#installPreparation;
    } catch (error) {
      this.#installPreparation = null;
      throw error;
    }
  }

  async #restoreSource(game: SourceSlot, path: string | null): Promise<void> {
    const source = sourceFor(game);
    if (path === null || this.#discovery === null || source === undefined) return;
    try {
      const candidate = await this.backend.inspectGamePath(source.role, path);
      const key = game === "bg1" ? "bg1Candidates" : "bg2Candidates";
      this.#discovery = { ...this.#discovery, [key]: [
        ...this.#discovery[key].filter(entry => entry.id !== candidate.id), candidate,
      ] };
      this.#dispatch({ type: "select-game", game, id: candidate.id });
    } catch {
      this.#dispatch({ type: "select-game", game, id: "" });
      this.#sourceRestoreNotices[game] = `The saved ${source.name} source at ${path} could not be checked. Choose that source again before installing.`;
    }
  }

  #saveDraft(): void {
    if (!this.#draftReady || this.#status.mode !== "native" || this.#status.recipeVersion === null) return;
    const bg1 = this.#discovery?.bg1Candidates.find(candidate => candidate.id === this.#state.selectedBg1Id);
    const bg2 = this.#discovery?.bg2Candidates.find(candidate => candidate.id === this.#state.selectedBg2Id);
    this.#savedSourcePaths = {
      bg1: bg1?.path ?? this.#savedSourcePaths.bg1,
      bg2: bg2?.path ?? this.#savedSourcePaths.bg2,
    };
    saveSetupDraft({
      version: 1, recipeVersion: this.#status.recipeVersion, profileId: this.#status.selectedProfile ?? null,
      installationName: this.#state.installationName, destinationPath: this.#state.destinationPath,
      destinationAutomatic: this.#state.destinationAutomatic, sourcePaths: this.#savedSourcePaths,
      selection: this.#state.selection, createDesktopShortcut: this.#createDesktopShortcutAfterInstall,
      manualBreakpoints: this.#state.manualBreakpoints,
    });
  }

  /** `focusTargetId` names the control to focus on the new screen instead of its heading. */
  async navigate(route: Route, focusTargetId?: string): Promise<void> {
    if ((this.#manualCheckpointBusy || this.#resuming) && route !== "build") return;
    if ((this.#modUpgradeBusy || this.#modUpdateBusy || this.#ingameQolBusy) && route !== "updates") return;
    const buildNeedsControls = this.#state.build !== null
      && (["running", "attention", "waiting-manual", "pausing"].includes(this.#state.build.state)
        || (this.#state.build.state === "failed" && this.#retryAvailable));
    if (this.#status.mode === "native"
      && route !== "build"
      && buildNeedsControls) {
      route = "build";
    }
    if (route === "welcome") await this.#prepareInstallFlow();
    if (route === "complete") route = "home";
    if (route === this.#state.route) return;
    if (route === "updates") {
      this.#dispatch({ type: "navigate", route });
      await this.#checkUpdates();
      return;
    }
    if (route === "build" && this.#status.mode === "fixture") {
      this.#dispatch({ type: "build-updated", build: await this.backend.getBuildSnapshot() });
    }
    this.#dispatch({ type: "navigate", route });
    this.#render(focusTargetId);
  }

  #dispatch(action: AppAction): void {
    this.#state = reduce(this.#state, action);
    if (action.type === "select-game" && action.id !== "") delete this.#sourceRestoreNotices[action.game];
    if (["select-game", "set-installation-name", "set-destination", "set-feature", "set-features", "set-input", "set-manual-breakpoints", "reset-selection", "evaluation-resolved"].includes(action.type)) {
      this.#saveDraft();
    }
  }

  #back(): void {
    if (this.#modUpgradeBusy) return;
    this.#dispatch({ type: "back" });
    this.#render();
  }

  async #evaluate(render = true, focusTargetId?: string): Promise<void> {
    const revision = ++this.#revision;
    this.#dispatch({ type: "evaluation-requested", revision });
    const evaluation = await this.backend.evaluateBuild(this.#state.selection);
    this.#dispatch({ type: "evaluation-resolved", revision, evaluation });
    if (render && revision === this.#state.evaluationRevision) this.#render(focusTargetId);
  }

  async #toggleFeature(id: string, selected: boolean): Promise<void> {
    await this.#changeFeatures({ [id]: selected }, `feature-${id}`);
  }

  async #changeInput(featureId: string, inputId: string, value: InputValue, focusId: string): Promise<void> {
    if (!this.#beginIdentityEdit()) return;
    this.#dispatch({ type: "set-input", featureId, inputId, value });
    await this.#evaluate(true, focusId);
  }

  async #changeFeatures(changes: Record<string, boolean>, focusId: string): Promise<void> {
    if (!this.#beginIdentityEdit()) return;
    const before = this.#state.evaluation;
    this.#dispatch({ type: "set-features", changes });
    const previousRevision = this.#revision;
    await this.#evaluate(false);
    if (this.#revision !== previousRevision + 1) return;
    this.#setupView.adjustedChoices = this.#state.evaluation?.view.controls.filter(control => {
      const previous = before?.view.controls.find(c => c.id === control.id);
      return previous && previous.selected !== control.selected && !(control.id in changes);
    }).map(control => `${control.selected ? "Included" : "Left out"}: ${control.title}`) ?? [];
    this.#render(focusId);
  }

  async #resetChoices(): Promise<void> {
    if (!this.#beginIdentityEdit()) return;
    this.#dispatch({ type: "reset-selection" });
    if (this.#status.selectedProfile === "qol-only") this.#setupView = { search: "", category: "" };
    this.#setupView.adjustedChoices = [];
    this.#setupChoicesFeedback = null;
    await this.#evaluate();
  }

  #copyableInstallations(): { readonly id: string; readonly name: string }[] {
    return this.#installations
      .filter(installation => installation.available || installation.resumable)
      .map(installation => ({ id: installation.id, name: installation.name }));
  }

  #choicesCountText(selectedCount: number, customizedCount: number): string {
    return customizedCount === 0
      ? `${selectedCount} choices included · Matches recommended defaults.`
      : `${selectedCount} choices included · ${customizedCount} customized from default.`;
  }

  async #exportCurrentChoices(): Promise<void> {
    if (this.#setupChoicesBusy || !this.backend.exportModChoices) return;
    this.#setupChoicesBusy = true;
    this.#render("export-mod-choices");
    try {
      const result = await this.backend.exportModChoices(
        this.#state.selection,
        this.#state.manualBreakpoints,
        this.#state.installationName,
      );
      if (result !== null) {
        this.#setupChoicesFeedback = {
          tone: "ok",
          title: "Saved mod choices",
          detail: this.#choicesCountText(result.selectedChoiceCount, result.customizedCount),
          path: result.path,
        };
      }
    } catch (error: unknown) {
      const failure = error instanceof BackendCommandError ? error : null;
      this.#setupChoicesFeedback = {
        tone: "warning",
        title: failure?.message ?? "Your mod choices could not be saved.",
        detail: failure?.recoveryAction ?? "Choose a folder outside your game installation and try again.",
        technicalDetail: failure?.technicalDetail ?? (error instanceof Error ? error.message : String(error)),
      };
    } finally {
      this.#setupChoicesBusy = false;
      this.#render("export-mod-choices");
    }
  }

  async #exportInstalledChoices(installId: string): Promise<void> {
    if (this.#setupChoicesBusy || !this.backend.exportInstallationChoices) return;
    this.#setupChoicesBusy = true;
    try {
      const result = await this.backend.exportInstallationChoices(installId);
      if (result !== null) {
        this.#homeChoicesFeedback = {
          installId,
          tone: "ok",
          title: "Saved mod choices",
          detail: this.#choicesCountText(result.selectedChoiceCount, result.customizedCount),
          path: result.path,
        };
      }
    } catch (error: unknown) {
      const failure = error instanceof BackendCommandError ? error : null;
      this.#homeChoicesFeedback = {
        installId,
        tone: "warning",
        title: failure?.message ?? "This installation's mod choices could not be exported.",
        detail: failure?.recoveryAction ?? "Check that the installation folder is accessible and try again.",
        technicalDetail: failure?.technicalDetail ?? (error instanceof Error ? error.message : String(error)),
      };
    } finally {
      this.#setupChoicesBusy = false;
      this.#render("export-installed-choices");
    }
  }

  async #applyImportedChoices(
    load: () => Promise<import("./contracts").ModChoicesImportResult | null>,
    focusId: string,
  ): Promise<void> {
    if (this.#setupChoicesBusy || !this.#beginIdentityEdit()) return;
    this.#setupChoicesBusy = true;
    this.#render(focusId);
    try {
      const imported = await load();
      if (imported === null) return;
      const revision = ++this.#revision;
      this.#dispatch({ type: "restore-selection", selection: imported.evaluation.normalizedSelection });
      this.#dispatch({ type: "set-manual-breakpoints", breakpoints: imported.manualBreakpoints });
      this.#dispatch({ type: "evaluation-requested", revision });
      this.#dispatch({ type: "evaluation-resolved", revision, evaluation: imported.evaluation });
      this.#setupView.bundleMemory = {};
      if (this.#status.selectedProfile === "qol-only") this.#setupView = { search: "", category: "", allMods: true };
      this.#setupView.adjustedChoices = [];
      const version = this.#status.recipeVersion ?? "current";
      this.#setupChoicesFeedback = {
        tone: "ok",
        title: `Loaded choices from “${imported.sourceLabel}”`,
        detail: this.#choicesCountText(imported.evaluation.selectedChoiceCount, imported.customizedCount),
        notes: imported.notes,
        notesHeading: imported.notes.length > 0
          ? `${imported.notes.length} ${imported.notes.length === 1 ? "note" : "notes"} for Collection ${version}`
          : undefined,
      };
    } catch (error: unknown) {
      const failure = error instanceof BackendCommandError ? error : null;
      this.#setupChoicesFeedback = {
        tone: "warning",
        title: failure?.message ?? "The mod choices could not be loaded.",
        detail: failure?.recoveryAction ?? "Choose a mod choices JSON file exported from Customize and try again.",
        technicalDetail: failure?.technicalDetail ?? (error instanceof Error ? error.message : String(error)),
      };
    } finally {
      this.#setupChoicesBusy = false;
      this.#render(focusId);
    }
  }

  async #selectProfile(profileId: string): Promise<void> {
    if (profileId === this.#status.selectedProfile || this.#changingProfile || !this.#beginIdentityEdit()) return;
    this.#changingProfile = true;
    this.#render();
    try {
      this.#status = await this.backend.selectProfile(profileId);
      this.#dispatch({ type: "reset-selection" });
      this.#setupView = { search: "", category: "" };
      this.#setupChoicesFeedback = null;
      await this.#evaluate(false);
    } finally {
      this.#changingProfile = false;
      this.#render();
    }
  }

  async #backFromSecondary(): Promise<void> {
    if (this.#modUpgradeBusy) return;
    const route = this.#state.history.at(-1) ?? "welcome";
    if (route === "welcome") await this.#prepareInstallFlow();
    if (this.#state.history.length > 0) this.#dispatch({ type: "back" });
    else this.#dispatch({ type: "navigate", route, remember: false });
    this.#render();
  }

  async #checkUpdates(render = true): Promise<void> {
    if (this.#checkingUpdates) return;
    this.#checkingUpdates = true;
    if (render) this.#render();
    try {
      this.#updates = await this.backend.getUpdates();
    } finally {
      this.#checkingUpdates = false;
      if (render) this.#render();
      this.#updateBadge();
    }
    if (render && this.#state.route === "updates") {
      const selected = selectedUpdateCopy(this.#updates.managedCopies, this.#installedUpdateInstallId || this.#installId || undefined);
      if (selected && selected.state !== "stale") {
        void this.#refreshIngameQol(selected.installId);
      }
    }
  }

  #selectInstalledUpdate(installId: string): void {
    if (this.#modUpgradeBusy || this.#patchBusy || this.#hotpatchBusy || this.#modUpdateBusy || this.#installingUpdate || this.#ingameQolBusy) return;
    if (!this.#updates.managedCopies.some(copy => copy.installId === installId)) return;
    ++this.#installedUpdateRevision;
    this.#installedUpdateInstallId = installId;
    this.#installedUpdatePlan = null;
    this.#installedUpdateError = undefined;
    this.#installedUpdateErrorDetail = undefined;
    this.#installedUpdateBusy = false;
    this.#modUpgrade = null;
    this.#modUpgradeError = undefined;
    this.#modUpgradeErrorDetail = undefined;
    this.#patchInstallId = installId;
    this.#patchPreview = null;
    this.#patchError = undefined;
    this.#hotpatchInstallId = installId;
    this.#hotpatch = null;
    this.#hotpatchError = undefined;
    this.#modUpdateInstallId = installId;
    this.#modUpdates = {};
    this.#modUpdateErrors = {};
    this.#ingameQolInstallId = installId;
    this.#ingameQolStatus = null;
    this.#ingameQolError = undefined;
    this.#render("updates-installation");
    const copy = this.#updates.managedCopies.find(item => item.installId === installId);
    if (copy && copy.state !== "stale") {
      void this.#refreshIngameQol(installId);
    }
  }

  async #refreshIngameQol(installId: string): Promise<void> {
    if (!this.backend.ingameQolStatus) return;
    const revision = ++this.#ingameQolRevision;
    this.#ingameQolInstallId = installId;
    this.#ingameQolError = undefined;
    try {
      const status = await this.backend.ingameQolStatus(installId);
      if (revision !== this.#ingameQolRevision) return;
      this.#ingameQolStatus = status;
      this.#ingameQolError = undefined;
    } catch (error: unknown) {
      if (revision !== this.#ingameQolRevision) return;
      this.#ingameQolError = error instanceof Error ? error.message : "Could not check in-game Quality of Life status.";
    } finally {
      if (revision === this.#ingameQolRevision) this.#render();
    }
  }

  async #ingameQolOperation(installId: string, action: "install" | "remove"): Promise<void> {
    const installation = this.#installations.find((item) => item.id === installId && item.available);
    const runner = action === "install" ? this.backend.installIngameQol : this.backend.removeIngameQol;
    if (installation === undefined || !runner || this.#ingameQolBusy || this.#installingUpdate || this.#modUpgradeBusy || this.#patchBusy || this.#hotpatchBusy || this.#modUpdateBusy || this.#installedUpdateBusy) return;
    this.#ingameQolBusy = true;
    this.#ingameQolInstallId = installId;
    this.#ingameQolError = undefined;
    this.#beginOperation(action === "install" ? "Updating in-game Quality of Life" : "Removing in-game Quality of Life", installId);
    this.#render();
    try {
      const status = await runner.call(this.backend, installId);
      this.#ingameQolStatus = status;
      this.#ingameQolError = undefined;
      this.#finishOperation(
        action === "install" ? "In-game Quality of Life ready" : "In-game Quality of Life removed",
        action === "install"
          ? `Open Options → EEex Options → Quality of Life in ${installation.name}.`
          : `In-game Quality of Life was removed from ${installation.name}.`,
        true,
        installId,
      );
    } catch (error: unknown) {
      const message = error instanceof Error ? error.message : "In-game Quality of Life could not be updated.";
      this.#ingameQolError = message;
      this.#finishOperation("In-game Quality of Life could not finish", "Close the game and try again.", false, installId);
      throw error;
    } finally {
      this.#ingameQolBusy = false;
      this.#render();
    }
  }

  async #checkInstalledUpdate(installId: string): Promise<void> {
    if (this.#installedUpdateBusy || this.#modUpgradeBusy || this.#patchBusy || this.#hotpatchBusy || this.#modUpdateBusy || this.#installingUpdate || !this.backend.inspectInstalledUpdate) return;
    if (!this.#updates.managedCopies.some(copy => copy.installId === installId && copy.state !== "stale")) return;
    const revision = ++this.#installedUpdateRevision;
    this.#installedUpdateInstallId = installId;
    this.#installedUpdatePlan = null;
    this.#installedUpdateError = undefined;
    this.#installedUpdateErrorDetail = undefined;
    this.#modUpgrade = null;
    this.#modUpgradeError = undefined;
    this.#modUpgradeErrorDetail = undefined;
    this.#installedUpdateBusy = true;
    this.#render();
    try {
      const plan = await this.backend.inspectInstalledUpdate(installId);
      if (revision !== this.#installedUpdateRevision) return;
      if (plan.installId !== installId) throw new Error("The comparison belongs to a different installation. Check installed mods again.");
      this.#installedUpdatePlan = plan;
    } catch (error: unknown) {
      if (revision !== this.#installedUpdateRevision) return;
      this.#installedUpdateError = error instanceof BackendCommandError
        ? `${error.message} ${error.recoveryAction}`
        : error instanceof Error ? error.message : "The installed mods could not be compared. Try checking again.";
      this.#installedUpdateErrorDetail = error instanceof BackendCommandError ? error.technicalDetail : undefined;
    } finally {
      // Inspect supported upgrades even if the whole-collection comparison failed:
      // an interrupted update must still offer its explicit recovery action.
      // Sequential calls also avoid competing for the same native target lock.
      if (revision === this.#installedUpdateRevision && flavor.features.modUpgrades && this.backend.inspectModUpgrade) {
        try {
          const upgrade = await this.backend.inspectModUpgrade(installId);
          if (revision === this.#installedUpdateRevision) {
            if (upgrade.installId !== installId) throw new Error("The BuffBot update belongs to another installation. Check installed mods again.");
            this.#modUpgrade = upgrade;
          }
        } catch (error: unknown) {
          if (revision === this.#installedUpdateRevision) this.#setModUpgradeError(error);
        }
      }
      if (revision === this.#installedUpdateRevision) {
        this.#installedUpdateBusy = false;
        this.#render();
      }
    }
  }

  #setModUpgradeError(error: unknown): void {
    this.#modUpgradeError = error instanceof BackendCommandError
      ? `${error.message} ${error.recoveryAction}`
      : error instanceof Error ? error.message : "The BuffBot update could not finish. Check this installation again.";
    this.#modUpgradeErrorDetail = error instanceof BackendCommandError ? error.technicalDetail : undefined;
  }

  #beginOperation(title: string, installId?: string): (progress: OperationProgress) => void {
    const revision = ++this.#operationRevision;
    this.#completionNotes = null;
    this.#operationFeedback = { title, installId, state: "working", detail: `Keep ${flavor.shortName} open and the game closed.` };
    return (progress) => {
      if (revision !== this.#operationRevision || this.#operationFeedback?.state !== "working") return;
      this.#operationFeedback = { ...this.#operationFeedback, progress };
      this.#render();
    };
  }

  #finishOperation(title: string, detail: string, success: boolean, installId?: string): void {
    ++this.#operationRevision;
    this.#completionNotes = null;
    this.#operationFeedback = { title, detail, installId, state: success ? "success" : "error" };
  }

  async #modUpgradeOperation(kind: "undo" | "restore"): Promise<void> {
    if (!flavor.features.modUpgrades) return;
    if (this.#hotpatchBusy || this.#modUpgradeBusy || this.#modUpdateBusy || this.#installedUpdateBusy || this.#patchBusy || this.#installingUpdate || this.#installationActive()) return;
    const preview = this.#modUpgrade;
    const installId = this.#installedUpdateInstallId;
    if (!preview || preview.installId !== installId) return;
    if (kind === "undo" && (preview.state !== "applied" || !preview.canUndo || !this.backend.restoreModUpgrade)) return;
    if (kind === "restore" && (preview.state !== "needs-recovery" || !preview.canRestore || !this.backend.restoreModUpgrade)) return;
    ++this.#installedUpdateRevision;
    this.#modUpgradeBusy = true;
    this.#modUpgradeError = undefined;
    this.#modUpgradeErrorDetail = undefined;
    this.#installedUpdatePlan = null;
    this.#installedUpdateError = undefined;
    this.#installedUpdateErrorDetail = undefined;
    // All earlier mutation previews are stale once an update starts.
    this.#patchPreview = null;
    this.#checkedPatches.delete(installId);
    const progress = this.#beginOperation("Restoring BuffBot", installId);
    this.#render();
    try {
      const result = await this.backend.restoreModUpgrade!(installId, kind === "undo", progress);
      if (result.installId !== installId) throw new Error("The BuffBot update returned another installation. Check installed mods again.");
      this.#modUpgrade = result;
      const complete = result.state === "retired";
      this.#finishOperation(complete ? kind === "undo" ? "BuffBot update undone" : "BuffBot backup restored" : "BuffBot update needs attention",
        complete ? `BuffBot ${result.installedVersion ?? ""} is installed. Your other mods and saves are unchanged.` : "Keep the game closed. Review the recovery options below.", complete, installId);
    } catch (error: unknown) {
      this.#modUpgrade = null;
      this.#setModUpgradeError(error);
      this.#finishOperation("BuffBot update could not finish", "Keep the game closed and check the error below before trying again.", false, installId);
    } finally {
      // Refresh the durable recovery state after every restoration attempt.
      if (flavor.features.modUpgrades && this.backend.inspectModUpgrade) {
        try {
          const result = await this.backend.inspectModUpgrade(installId);
          if (result.installId !== installId) throw new Error("The BuffBot update belongs to another installation. Check installed mods again.");
          this.#modUpgrade = result;
        } catch (error: unknown) {
          this.#modUpgrade = null;
          if (!this.#modUpgradeError) this.#setModUpgradeError(error);
        }
      }
      if (this.backend.inspectInstalledUpdate) {
        try {
          const result = await this.backend.inspectInstalledUpdate(installId);
          if (result.installId !== installId) throw new Error("The comparison belongs to another installation.");
          this.#installedUpdatePlan = result;
        } catch (error: unknown) {
          this.#installedUpdateError = error instanceof BackendCommandError ? `${error.message} ${error.recoveryAction}` : String(error);
          this.#installedUpdateErrorDetail = error instanceof BackendCommandError ? error.technicalDetail : undefined;
        }
      }
      try { this.#installations = await this.backend.listManagedInstallations(); }
      catch { /* Preserve update/recovery controls when the launcher cannot refresh. */ }
      this.#modUpgradeBusy = false;
      this.#render();
    }
  }

  async #patchOperation(kind: "check" | "apply" | "undo" | "restore", installId = this.#patchInstallId, fullBackup = true, saveBackup = false): Promise<void> {
    if (!flavor.features.installPatches) return;
    if (this.#patchBusy || this.#hotpatchBusy || this.#modUpdateBusy || this.#installingUpdate || this.#installedUpdateBusy || this.#modUpgradeBusy) return;
    if (kind !== "check") {
      this.#installedUpdatePlan = null;
      this.#modUpgrade = null;
      this.#modUpgradeError = undefined;
      this.#modUpgradeErrorDetail = undefined;
    }
    this.#patchInstallId = installId;
    this.#patchBusy = true;
    this.#patchError = undefined;
    const progress = kind === "check" ? undefined : this.#beginOperation(kind === "apply" ? "Applying game fix" : "Restoring game fix", installId);
    this.#render();
    try {
      if (kind === "check") this.#patchPreview = await this.backend.inspectInstallPatches!(installId);
      else if (kind === "apply" && this.#patchPreview?.installId === installId && this.#patchPreview.reviewToken) {
        this.#patchPreview = await this.backend.applyInstallPatch!(installId, this.#patchPreview.reviewToken, fullBackup, saveBackup, progress);
      } else if (kind === "undo") this.#patchPreview = await this.backend.undoInstallPatch!(installId, progress);
      else if (kind === "restore") this.#patchPreview = await this.backend.restoreInstallPatch!(installId, progress);
      else throw new Error("Check this installation again before applying a fix.");
      if (this.#patchPreview?.installId !== installId) throw new Error("The fix result belongs to another installation.");
      if (kind !== "check") {
        const complete = kind === "apply" ? ["applied", "already-fixed"].includes(this.#patchPreview.state) : this.#patchPreview.state === "available";
        this.#finishOperation(complete ? kind === "apply" ? "Game fix applied" : kind === "undo" ? "Game fix undone" : "Game fix backup restored" : "Game fix needs attention",
          complete ? "The selected fix finished. Saved games were not edited." : "Keep the game closed. Review the recovery options below.", complete, installId);
      }
      try { this.#installations = await this.backend.listManagedInstallations(); } catch { /* The verified result remains visible. */ }
    } catch (error) {
      this.#patchError = error instanceof BackendCommandError ? `${error.message} ${error.technicalDetail}` : String(error);
      if (kind !== "check") this.#finishOperation("Game fix could not finish", "Keep the game closed and check the error below before trying again.", false, installId);
      // A failed apply may have entered durable recovery. Never leave its old Apply button active.
      this.#patchPreview = null;
      try { this.#patchPreview = await this.backend.inspectInstallPatches!(installId); } catch { /* Keep the diagnostic and explicit Check action. */ }
    } finally {
      this.#patchBusy = false;
      if (this.#patchPreview?.installId === installId) this.#checkedPatches.set(installId, this.#patchPreview);
      else this.#checkedPatches.delete(installId);
      this.#render();
    }
  }

  async #hotpatchOperation(kind: "check" | "apply" | "undo" | "restore", installId = this.#hotpatchInstallId, fullBackup = true, saveBackup = false): Promise<void> {
    if (!flavor.features.hotpatches || !this.backend.inspectHotpatch) return;
    if (this.#hotpatchBusy || this.#modUpdateBusy || this.#patchBusy || this.#installingUpdate || this.#installedUpdateBusy || this.#modUpgradeBusy || this.#installationActive()) return;
    const preview = this.#hotpatch?.installId === installId ? this.#hotpatch : null;
    if (kind === "apply" && (preview?.state !== "available" || !preview.reviewToken || !this.backend.applyHotpatch)) return;
    if (kind === "undo" && (!preview?.canUndo || !this.backend.restoreHotpatch)) return;
    if (kind === "restore" && (preview?.state !== "needs-recovery" || !preview.canRestore || !this.backend.restoreHotpatch)) return;
    if (kind !== "check") {
      this.#installedUpdatePlan = null;
      // One history: a hotpatch change makes every checked mod update (and its Undo) stale.
      this.#modUpdates = {};
    }
    this.#hotpatchInstallId = installId;
    this.#hotpatchBusy = true;
    this.#hotpatchError = undefined;
    const progress = kind === "check" ? undefined
      : this.#beginOperation(kind === "apply" ? "Applying hotpatch" : kind === "undo" ? "Undoing hotpatch" : "Restoring game files", installId);
    this.#render();
    try {
      if (kind === "check") this.#hotpatch = await this.backend.inspectHotpatch(installId);
      else if (kind === "apply") this.#hotpatch = await this.backend.applyHotpatch!(installId, preview!.reviewToken!, fullBackup, saveBackup, progress);
      else this.#hotpatch = await this.backend.restoreHotpatch!(installId, kind === "undo", progress);
      if (this.#hotpatch.installId !== installId) throw new Error("The hotpatch result belongs to another installation.");
      if (kind !== "check") {
        const complete = this.#hotpatch.state !== "needs-recovery";
        this.#finishOperation(complete ? kind === "apply" ? "Hotpatch applied" : kind === "undo" ? "Hotpatch undone" : "Game files restored" : "Hotpatch needs attention",
          complete ? "Finished. Your saves were not edited." : "Keep the game closed. Review the restore option below.", complete, installId);
      }
      try { this.#installations = await this.backend.listManagedInstallations(); } catch { /* The verified result remains visible. */ }
    } catch (error) {
      this.#hotpatchError = error instanceof BackendCommandError ? `${error.message} ${error.technicalDetail}` : String(error);
      if (kind !== "check") this.#finishOperation("Hotpatch could not finish", "Keep the game closed and check the error below before trying again.", false, installId);
      // A failed apply may need restoring. Never leave its old Apply button active.
      this.#hotpatch = null;
      if (kind !== "check") {
        try { this.#hotpatch = await this.backend.inspectHotpatch(installId); } catch { /* Keep the diagnostic and the explicit Check action. */ }
      }
    } finally {
      this.#hotpatchBusy = false;
      this.#render();
    }
  }

  get #modUpdateBusy(): boolean {
    return this.#modUpdateBusyId !== null;
  }

  async #modUpdateOperation(kind: "check" | "apply" | "undo" | "restore", modId: string, installId = this.#modUpdateInstallId, fullBackup = true, saveBackup = false): Promise<void> {
    const offer = flavor.modUpdates.find(entry => entry.modId === modId);
    if (offer === undefined || !this.backend.inspectModUpdate) return;
    // Hotpatches and mod updates share one history: neither starts while the other runs.
    if (this.#modUpdateBusy || this.#hotpatchBusy || this.#patchBusy || this.#installingUpdate || this.#installedUpdateBusy || this.#modUpgradeBusy || this.#installationActive()) return;
    const checked = this.#modUpdateInstallId === installId ? this.#modUpdates[modId] : undefined;
    const preview = checked?.installId === installId && checked.modId === modId ? checked : null;
    if (kind === "apply" && (preview?.state !== "available" || !preview.reviewToken || !this.backend.applyModUpdate)) return;
    if (kind === "undo" && (!preview?.canUndo || !this.backend.restoreModUpdate)) return;
    if (kind === "restore" && (preview?.state !== "needs-recovery" || !preview.canRestore || !this.backend.restoreModUpdate)) return;
    if (this.#modUpdateInstallId !== installId) {
      this.#modUpdates = {};
      this.#modUpdateErrors = {};
    }
    if (kind !== "check") {
      this.#installedUpdatePlan = null;
      // One history: a change makes every other checked result stale, the hotpatch's Undo included.
      this.#hotpatch = null;
      this.#modUpdates = {};
    }
    this.#modUpdateInstallId = installId;
    this.#modUpdateBusyId = modId;
    this.#modUpdateErrors = { ...this.#modUpdateErrors, [modId]: undefined };
    const progress = kind === "check" ? undefined
      : this.#beginOperation(kind === "apply" ? `Updating ${offer.title}` : kind === "undo" ? `Undoing ${offer.title} update` : "Restoring game files", installId);
    this.#render();
    const store = (result: ModUpdatePreview | undefined): void => { this.#modUpdates = { ...this.#modUpdates, [modId]: result }; };
    try {
      const result = kind === "check" ? await this.backend.inspectModUpdate(installId, modId)
        : kind === "apply" ? await this.backend.applyModUpdate!(installId, modId, preview!.reviewToken!, fullBackup, saveBackup, progress)
        : await this.backend.restoreModUpdate!(installId, modId, kind === "undo", progress);
      if (result.installId !== installId || result.modId !== modId) throw new Error(`The ${offer.title} result belongs to another installation.`);
      store(result);
      if (kind !== "check") {
        const complete = result.state !== "needs-recovery";
        this.#finishOperation(complete ? kind === "apply" ? `${offer.title} updated` : kind === "undo" ? `${offer.title} update undone` : "Game files restored" : "Update needs attention",
          complete ? "Finished. Your saves were not edited." : "Keep the game closed. Review the restore option below.", complete, installId);
      }
      try { this.#installations = await this.backend.listManagedInstallations(); } catch { /* The verified result remains visible. */ }
    } catch (error) {
      this.#modUpdateErrors = { ...this.#modUpdateErrors, [modId]: error instanceof BackendCommandError ? `${error.message} ${error.technicalDetail}` : String(error) };
      if (kind !== "check") this.#finishOperation("Update could not finish", "Keep the game closed and check the error below before trying again.", false, installId);
      // A failed update may need restoring. Never leave its old Update button active.
      store(undefined);
      if (kind !== "check") {
        try {
          const result = await this.backend.inspectModUpdate(installId, modId);
          if (result.installId === installId && result.modId === modId) store(result);
        } catch { /* Keep the diagnostic and the explicit Check action. */ }
      }
    } finally {
      this.#modUpdateBusyId = null;
      this.#render();
    }
  }

  #updateBadge(): void {
    const button = this.root.querySelector<HTMLButtonElement>('[data-action="updates"]');
    if (button) {
      updateUpdatesControl(button, this.#updates);
      appendPatchAvailability(button, [...this.#checkedPatches.values()]);
    }
  }

  async #backToSetup(): Promise<void> {
    this.#dispatch({ type: "build-cleared" });
    this.#dispatch({ type: "review-cleared" });
    this.#runId = null;
    this.#installId = null;
    this.#commandError = null;
    await this.#prepareInstallFlow();
    await this.#inspectDestination(this.#state.destinationPath);
    await this.navigate("welcome");
  }

  async #inspectDestination(
    path: string,
    automatic = this.#state.destinationAutomatic,
    render = true,
    liveTyping = false,
  ): Promise<void> {
    if (liveTyping) ++this.#liveTypingDepth;
    try {
      const revision = ++this.#destinationRevision;
      this.#dispatch({ type: "set-destination", path, automatic });
      if (this.#selectedGames().length !== sourceSlots.length) {
        this.#destination = {
          path,
          safe: false,
          title: flavor.text.sourcesMissingTitle,
          detail: flavor.text.sourcesMissingDetail,
        };
        if (render) this.#render();
        return;
      }
      this.#destination = {
        path,
        safe: false,
        title: "Checking this location",
        detail: "The folder has not completed native safety inspection yet.",
      };
      if (render) this.#render();
      let inspected: DestinationEvaluation;
      try {
        inspected = await this.backend.inspectDestination(
          path,
          this.#sourceCandidateId("bg1"),
          this.#sourceCandidateId("bg2"),
        );
      } catch (error: unknown) {
        if (revision !== this.#destinationRevision) return;
        this.#destination = error instanceof BackendCommandError
          ? { path, safe: false, title: error.message, detail: error.recoveryAction }
          : { path, safe: false, title: "This install location could not be checked", detail: "Choose another folder or try this location again." };
        this.#dispatch({ type: "set-destination", path, automatic });
        if (render) this.#render();
        return;
      }
      if (revision !== this.#destinationRevision) return;
      this.#destination = inspected;
      this.#dispatch({ type: "set-destination", path: inspected.path, automatic });
      if (render) this.#render();
    } finally {
      if (liveTyping) --this.#liveTypingDepth;
    }
  }

  #selectedGames(): readonly GameCandidate[] {
    return sourceSlots.map(slot => this.#selectedCandidate(slot))
      .filter((candidate): candidate is GameCandidate => candidate !== undefined);
  }

  #selectedCandidate(slot: SourceSlot): GameCandidate | undefined {
    const candidates = slot === "bg1" ? this.#discovery?.bg1Candidates : this.#discovery?.bg2Candidates;
    const selectedId = slot === "bg1" ? this.#state.selectedBg1Id : this.#state.selectedBg2Id;
    return candidates?.find((candidate) => candidate.id === selectedId);
  }

  /** The selected candidate of a slot this build installs from; "" for a slot it does not use. */
  #sourceCandidateId(slot: SourceSlot): string {
    if (sourceFor(slot) === undefined) return "";
    return slot === "bg1" ? this.#state.selectedBg1Id : this.#state.selectedBg2Id;
  }

  async #freezeReview(render = true, identityRevision = this.#identityRevision): Promise<void> {
    try {
      const displayedEvaluation = this.#state.evaluation;
      const review = await this.backend.freezeReview(
        this.#state.installationName,
        this.#state.selection,
        this.#destination.path,
        this.#sourceCandidateId("bg1"),
        this.#sourceCandidateId("bg2"),
        this.#state.manualBreakpoints,
      );
      if (identityRevision !== this.#identityRevision) {
        throw new BackendCommandError({
          code: "installation_identity_changed",
          message: "Installation details changed while starting.",
          recovery_action: `Review the current installation details, then choose Install ${flavor.productName} again.`,
          technical_detail: "An installation identity control changed after freezeReview began and before startBuild.",
        });
      }
      if (this.#status.mode === "native"
        && JSON.stringify(review.evaluation) !== JSON.stringify(displayedEvaluation)) {
        const revision = ++this.#revision;
        this.#dispatch({ type: "evaluation-requested", revision });
        this.#dispatch({ type: "evaluation-resolved", revision, evaluation: review.evaluation });
        this.#dispatch({ type: "review-cleared" });
        throw new BackendCommandError({
          code: "review_display_changed",
          message: "The selected options changed while Review was open.",
          recovery_action: "Read the refreshed Review, then freeze it again.",
          technical_detail: "The server-frozen evaluation did not equal the evaluation displayed before Start.",
        });
      }
      this.#dispatch({ type: "review-frozen", review });
      this.#retryAvailable = false;
      this.#dispatch({ type: "build-updated", build: this.#initialNativeBuild() });
      const started = await this.backend.startBuild(review.reviewToken, this.#runEventListener());
      this.#runId = started.runId;
      if (this.#status.mode === "fixture" && this.#installId === null) this.#installId = "fixture-install";
      if (render && this.#state.build?.state !== "complete") await this.navigate("build");
    } catch (error: unknown) {
      this.#dispatch({ type: "review-cleared" });
      this.#dispatch({ type: "build-cleared" });
      throw error;
    }
  }

  async #advanceBuild(): Promise<void> {
    if (this.#status.mode === "native") {
      if (this.#runId === null) return;
      await this.backend.continueWaiting(this.#runId);
      const build = this.#state.build;
      if (build !== null) {
        this.#dispatch({ type: "build-updated", build: { ...build, state: "running", headline: "Installation in progress", detail: "Continuing your installation…" } });
      }
      this.#render();
      return;
    }
    const build = await this.backend.advanceBuild();
    this.#dispatch({ type: "build-updated", build });
    if (build.state === "complete") {
      await this.#finishInstallation(this.#installId ?? "fixture-install");
      return;
    }
    this.#render();
  }

  async #retryBuild(): Promise<void> {
    if (this.#status.mode === "native") {
      if (this.#installId === null || this.#resumeBlocked()) return;
      const installId = this.#installId;
      this.#resuming = true;
      this.#render();
      try {
        if (this.#manualCheckpointExpected || this.#manualCheckpoint) {
          await this.#loadManualCheckpoint(installId);
          return;
        }
        if (this.#decisionExpected && await this.#loadDecision(installId) !== "none") return;
        await this.#launchResume(installId);
      } finally {
        this.#resuming = false;
        this.#render();
      }
      return;
    }
    this.#dispatch({ type: "build-updated", build: await this.backend.retryBuild() });
    this.#render();
  }

  async #supplyManualArchive(): Promise<void> {
    const artifactId = this.#state.build?.manualArchiveName;
    if (artifactId === null || artifactId === undefined) return;
    const supplied = await this.backend.supplyManualArchive(artifactId);
    if (supplied === null) return;
    await this.#retryBuild();
  }

  async #openManualSource(): Promise<void> {
    const artifactId = this.#state.build?.manualArchiveName;
    if (artifactId === null || artifactId === undefined) return;
    await this.backend.openManualSource(artifactId);
  }

  async #chooseGameFolder(game: SourceSlot): Promise<void> {
    const source = sourceFor(game);
    if (this.#discovery === null || source === undefined) return;
    if (!this.#beginIdentityEdit()) return;
    const candidate = await this.backend.chooseGameFolder(source.role);
    if (candidate === null) return;
    if (this.#starting) {
      ++this.#identityRevision;
      return;
    }
    const key = game === "bg1" ? "bg1Candidates" : "bg2Candidates";
    const candidates = this.#discovery[key].filter((entry) => entry.id !== candidate.id);
    this.#discovery = { ...this.#discovery, [key]: [...candidates, candidate] };
    this.#dispatch({ type: "select-game", game, id: candidate.id });
    this.#dispatch({ type: "review-cleared" });
    await this.#inspectDestination(this.#state.destinationPath);
  }

  async #selectGame(game: "bg1" | "bg2", id: string): Promise<void> {
    if (!this.#beginIdentityEdit()) return;
    this.#dispatch({ type: "select-game", game, id });
    this.#dispatch({ type: "review-cleared" });
    await this.#inspectDestination(this.#state.destinationPath);
  }

  async #changeInstallationName(name: string, liveTyping = false): Promise<void> {
    if (!this.#beginIdentityEdit()) return;
    if (liveTyping) ++this.#liveTypingDepth;
    try {
      this.#dispatch({ type: "set-installation-name", name });
      this.#dispatch({ type: "review-cleared" });
      if (this.#state.destinationAutomatic) {
        // The folder takes the name CEBG will save, which is always usable as a folder name.
        const saved = savedInstallationName(name, this.#namedInstallations());
        await this.#inspectDestination(automaticInstallationPath(this.#defaultInstallationPath, saved), true, true, liveTyping);
        return;
      }
      this.#render();
    } finally {
      if (liveTyping) --this.#liveTypingDepth;
    }
  }

  async #changeInstallLocation(path: string, liveTyping = false): Promise<void> {
    if (!this.#beginIdentityEdit()) return;
    if (liveTyping) ++this.#liveTypingDepth;
    try {
      this.#dispatch({ type: "review-cleared" });
      await this.#inspectDestination(path, false, true, liveTyping);
    } finally {
      if (liveTyping) --this.#liveTypingDepth;
    }
  }

  async #chooseDestinationFolder(): Promise<void> {
    if (!this.#beginIdentityEdit()) return;
    const evaluation = await this.backend.chooseDestinationFolder(
      this.#sourceCandidateId("bg1"),
      this.#sourceCandidateId("bg2"),
    );
    if (evaluation === null) return;
    if (this.#starting) {
      ++this.#identityRevision;
      return;
    }
    ++this.#destinationRevision;
    this.#destination = evaluation;
    this.#dispatch({ type: "set-destination", path: evaluation.path, automatic: false });
    this.#dispatch({ type: "review-cleared" });
    this.#render();
  }

  async #customizeInstallation(focusTargetId?: string): Promise<void> {
    if (!this.#beginIdentityEdit()) return;
    if (focusTargetId && this.#status.selectedProfile === "qol-only") this.#setupView.allMods = true;
    await this.navigate("setup", focusTargetId);
  }

  #beginIdentityEdit(): boolean {
    ++this.#identityRevision;
    this.#clearManualDownloadGate();
    return !this.#starting;
  }

  #clearManualDownloadGate(): void {
    ++this.#manualDownloadRevision;
    this.#manualDownloads = [];
    this.#manualDownloadGateVisible = false;
    this.#manualDownloadCheckingArtifactId = null;
    this.#manualDownloadError = null;
  }

  async #inspectManualDownloads(identityRevision = this.#identityRevision): Promise<readonly ManualDownloadRequirement[] | null> {
    const revision = ++this.#manualDownloadRevision;
    const requirements = await this.backend.inspectManualDownloads(this.#state.selection);
    if (revision !== this.#manualDownloadRevision || identityRevision !== this.#identityRevision) return null;
    this.#manualDownloads = requirements;
    return requirements;
  }

  #manualDownloadErrorMessage(error: unknown): string {
    if (error instanceof BackendCommandError) return `${error.message} ${error.recoveryAction}`;
    return "That file could not be checked. Choose the official downloaded file again.";
  }

  async #chooseUpfrontManualArchive(artifactId: string): Promise<void> {
    if (this.#starting || this.#manualDownloadCheckingArtifactId !== null) return;
    const identityRevision = this.#identityRevision;
    this.#manualDownloadCheckingArtifactId = artifactId;
    this.#manualDownloadError = null;
    this.#render();
    try {
      const supplied = await this.backend.supplyManualArchive(artifactId);
      if (supplied === null || identityRevision !== this.#identityRevision) return;
      const requirements = await this.#inspectManualDownloads(identityRevision);
      const pending = requirements?.find((requirement) => requirement.artifactId === artifactId && !requirement.ready);
      if (pending !== undefined) {
        this.#manualDownloadError = { artifactId, message: pending.detail ?? "That file did not match the official download. Choose it again." };
      }
    } catch (error: unknown) {
      if (identityRevision === this.#identityRevision) {
        this.#manualDownloadError = { artifactId, message: this.#manualDownloadErrorMessage(error) };
      }
    } finally {
      if (identityRevision === this.#identityRevision) {
        this.#manualDownloadCheckingArtifactId = null;
        this.#render();
      }
    }
  }

  async #openUpfrontManualSource(artifactId: string): Promise<void> {
    if (this.#starting || this.#manualDownloadCheckingArtifactId !== null) return;
    await this.backend.openManualSource(artifactId);
  }

  async #skipManualDownload(requirement: ManualDownloadRequirement): Promise<void> {
    if (!this.#beginIdentityEdit()) return;
    const identityRevision = this.#identityRevision;
    const changes = Object.fromEntries(requirement.modIds.map((modId) => [modId.includes(":") ? modId : `mod:${modId}`, false]));
    this.#dispatch({ type: "set-features", changes });
    await this.#evaluate(false);
    if (identityRevision !== this.#identityRevision) return;
    const requirements = await this.#inspectManualDownloads(identityRevision);
    if (requirements === null) return;
    this.#manualDownloadGateVisible = requirements.length > 0;
    this.#render();
  }

  #canInstall(): boolean {
    if (this.#changingProfile) return false;
    return installationReadiness({
      starting: this.#starting,
      bg1: this.#selectedCandidate("bg1"),
      bg2: this.#selectedCandidate("bg2"),
      destination: this.#destination,
      evaluation: this.#state.evaluation,
      evaluationPending: this.#state.evaluationPending,
      manualBreakpoints: this.#state.manualBreakpoints,
      requiredSlots: sourceSlots,
    });
  }

  #namedInstallations(): readonly NamedInstallation[] {
    return this.#installations.map(copy => ({ installId: copy.id, name: copy.name }));
  }

  async #renameInstallation(installId: string, name: string): Promise<void> {
    if (!this.backend.renameInstallation || this.#installationActive() || this.#installingUpdate || this.#patchBusy || this.#hotpatchBusy || this.#modUpdateBusy || this.#modUpgradeBusy || this.#removalBusy) {
      throw new Error("Wait for the current operation to finish before renaming.");
    }
    const result = await this.backend.renameInstallation(installId, name);
    this.#installations = this.#installations.map(copy => copy.id === installId ? { ...copy, name: result.name } : copy);
    this.#updates = { ...this.#updates, managedCopies: this.#updates.managedCopies.map(copy => copy.installId === installId ? { ...copy, name: result.name } : copy) };
    this.#finishOperation("Installation renamed", `Now called “${result.name}”. Game and save folders are unchanged.`, true, installId);
    this.#render();
  }

  async #startInstallation(): Promise<void> {
    if (!this.#canInstall() || this.#resuming || this.#campaignRunning()) return;
    this.#saveDraft();
    const identityRevision = this.#identityRevision;
    this.#starting = true;
    this.#render();
    try {
      const requirements = await this.#inspectManualDownloads(identityRevision);
      if (requirements === null) {
        if (identityRevision !== this.#identityRevision) {
          throw new BackendCommandError({
            code: "installation_identity_changed",
            message: "Installation details changed while starting.",
            recovery_action: `Review the current installation details, then choose Install ${flavor.productName} again.`,
            technical_detail: "An installation identity control changed while manual downloads were being inspected.",
          });
        }
        return;
      }
      if (requirements.some((requirement) => !requirement.ready)) {
        this.#manualDownloadGateVisible = true;
        if (this.#state.route === "review") {
          this.#dispatch({ type: "navigate", route: "welcome", remember: false });
        }
        return;
      }
      await this.#freezeReview(true, identityRevision);
    } finally {
      this.#starting = false;
      if (this.#state.route === "welcome" || this.#state.route === "review") this.#render();
    }
  }

  async #cancelBuild(): Promise<void> {
    if (this.#resuming || this.#manualCheckpointBusy) return;
    if (this.#runId !== null) await this.backend.cancelRun(this.#runId);
  }

  async #pauseBuild(): Promise<void> {
    if (this.#resuming || this.#manualCheckpointBusy) return;
    if (this.#runId === null || this.#state.build === null) return;
    const runId = this.#runId;
    const current = this.#state.build;
    this.#dispatch({ type: "build-updated", build: {
      ...current,
      state: "pausing",
      headline: "Pausing after the current mod…",
      detail: `The current operation may take a while. ${flavor.shortName} will stop only after its result and recovery checkpoint are safely recorded.`,
    } });
    this.#render();
    await this.backend.pauseRun(runId);
    await this.#waitForPause(runId);
  }

  async #waitForPause(runId: string): Promise<void> {
    const revision = this.#runRevision;
    while (runId === this.#runId && revision === this.#runRevision) {
      const snapshot = await this.backend.getRunSnapshot(runId).catch(error => {
        if (runId !== this.#runId || revision !== this.#runRevision) return null;
        throw error;
      });
      if (snapshot === null || runId !== this.#runId || revision !== this.#runRevision) return;
      if (snapshot.status === "paused") {
        if (snapshot.report !== null) this.#installId = snapshot.report.install_id;
        this.#retryAvailable = true;
        const current = this.#state.build;
        if (current !== null) this.#dispatch({ type: "build-updated", build: {
          ...current,
          state: "paused",
          headline: `Paused — safe to close ${flavor.shortName}`,
          detail: "The completed work is recorded. Resume this installation to continue with the next pipeline step.",
        } });
        if (this.#installId !== null && this.backend.getManualCheckpoint) await this.#loadManualCheckpoint(this.#installId);
        this.#render();
        return;
      }
      if (snapshot.status === "decision_required") {
        // The run stopped for a question before the pause point: show the question.
        if (snapshot.report !== null) this.#installId = snapshot.report.install_id;
        if (this.#installId !== null) {
          this.#showDecisionWait();
          await this.#loadDecision(this.#installId);
        }
        this.#render();
        return;
      }
      if (snapshot.status === "failed" || snapshot.status === "complete") {
        await this.#refreshRetryAvailability(runId);
        return;
      }
      await new Promise(resolve => window.setTimeout(resolve, 250));
    }
  }

  #safely(operation: () => Promise<void>): void {
    this.#commandError = null;
    void operation().catch((error: unknown) => {
      this.#commandError = error instanceof BackendCommandError
        ? error
        : new BackendCommandError({
          code: "ui_operation_failed",
          message: error instanceof Error ? error.message : "The installer could not complete that action.",
          recovery_action: "Review the current screen and try again.",
          technical_detail: String(error),
        });
      this.#render();
    });
  }

  #initialNativeBuild(): BuildSnapshot {
    const phases = this.#state.evaluation?.plan.phases ?? [];
    return {
      state: "running",
      headline: "Installation in progress",
      detail: "Preparing your game folder…",
      phases: phases.map((phase, index) => ({ ...phase, state: index === 0 ? "current" : "pending" })),
      logTail: [],
      manualArchiveName: null,
    };
  }

  #campaignRunning(): boolean {
    const state = this.#state.build?.state;
    return this.#runId !== null && (state === "running" || state === "attention" || state === "pausing"
      || (state === "waiting-manual" && !this.#retryAvailable));
  }

  #resumeBlocked(): boolean {
    return this.#starting || this.#resuming || this.#manualCheckpointBusy || this.#decisionBusy || this.#modUpgradeBusy || this.#modUpdateBusy || this.#campaignRunning();
  }

  #runEventListener(): (event: RunEventEnvelope) => void {
    const revision = ++this.#runRevision;
    this.#activeStepId = null;
    this.#stepProgressFinished = false;
    return event => {
      if (revision === this.#runRevision) this.#handleRunEvent(event);
    };
  }

  // Callers hold either the resume or manual-checkpoint guard before their first await.
  async #launchResume(installId: string): Promise<void> {
    const previous = this.#state.build;
    const previousRunId = this.#runId;
    const previousRetry = this.#retryAvailable;
    this.#runId = null;
    this.#retryAvailable = false;
    this.#commandError = null;
    const onEvent = this.#runEventListener();
    let receivedEvent = false;
    this.#dispatch({ type: "build-updated", build: {
      ...this.#initialNativeBuild(),
      phases: previous?.phases ?? [],
      logTail: previous?.logTail ?? [],
      headline: "Resuming installation",
      detail: "Preparing to continue…",
    } });
    this.#render();
    try {
      const started = await this.backend.resumeBuild(installId, event => {
        receivedEvent = true;
        onEvent(event);
      });
      this.#runId = started.runId;
      // Events can arrive before the command response, including failure or completion.
      // Never replace their newer snapshot or retry decision with a starting state.
    } catch (error) {
      if (!receivedEvent) {
        this.#runId = previousRunId;
        this.#retryAvailable = previousRetry;
        if (previous !== null) this.#dispatch({ type: "build-updated", build: previous });
      }
      throw error;
    }
  }

  #handleRunEvent(envelope: RunEventEnvelope): void {
    this.#runId = envelope.runId;
    const current = this.#state.build ?? this.#initialNativeBuild();
    let next: BuildSnapshot = current;
    const event = envelope.event;
    const attentionWasActive = current.state === "attention";
    const log = (line: string): readonly string[] => [...current.logTail, line].slice(-200);
    switch (event.type) {
      case "campaign_started":
        this.#activeStepId = null;
        this.#stepProgressFinished = false;
        this.#manualCheckpoint = null;
        this.#manualCheckpointExpected = false;
        this.#decision = null;
        this.#decisionExpected = false;
        this.#decisionError = undefined;
        if (this.#stopAnswer?.installId !== event.install_id) this.#stopAnswer = null;
        this.#installId = event.install_id;
        next = { ...current, state: "running", stoppedByAnswer: undefined, headline: event.resumed ? "Resuming installation" : "Installation in progress", detail: "Setting up your selected mods…", progress: undefined, failureReason: undefined, commandError: undefined, recoveryAction: undefined, freshCopyRequired: undefined, logTail: log(`${envelope.sequenceAsString}: installation ${event.install_id} started`), manualArchiveName: null };
        break;
      case "phase_started": {
        next = { ...current, phases: updateBuildPhase(current.phases, event.name), logTail: log(`${envelope.sequenceAsString}: ${event.name}`) };
        break;
      }
      case "step_started":
        this.#activeStepId = event.id;
        this.#stepProgressFinished = false;
        next = { ...current, progress: undefined };
        next = attentionWasActive
          ? { ...next, state: "running", headline: "Installation in progress", detail: event.label, logTail: log(`${envelope.sequenceAsString}: ${event.label}`) }
          : { ...next, detail: event.label, logTail: log(`${envelope.sequenceAsString}: ${event.label}`) };
        break;
      case "step_progress":
        // Archive downloads identify the artifact; the pipeline prefixes it with acquire:.
        if (this.#stepProgressFinished || (this.#activeStepId !== null
          && event.id !== this.#activeStepId && `acquire:${event.id}` !== this.#activeStepId)) return;
        next = { ...current, progress: { stage: "applying", completed: String(event.done), total: String(event.total), unit: "items" }, logTail: log(`${envelope.sequenceAsString}: ${event.id} ${event.done}/${event.total}`) };
        break;
      case "console_line":
        next = attentionWasActive
          ? { ...current, state: "running", headline: "Installation in progress", detail: "WeiDU is producing output again. The installation is still running.", logTail: log(event.line) }
          : { ...current, logTail: log(event.line) };
        break;
      case "attention_required":
        next = { ...current, state: "attention", headline: "Your attention is needed", detail: event.reason, logTail: log(event.last_output) };
        break;
      case "step_finished":
        next = event.outcome === "failed" && current.manualArchiveName !== null
          ? { ...current, state: "waiting-manual", headline: "Manual archive needed", logTail: log(`${event.id}: failed`) }
          : event.outcome === "failed"
          ? { ...current, state: "running", headline: "Stopping installation", detail: "Saving progress before retry becomes available…", logTail: log(`${event.id}: failed`) }
          : attentionWasActive
          ? { ...current, state: "running", headline: "Installation in progress", detail: "The previous installation step finished.", logTail: log(`${event.id}: ${event.outcome}`) }
          : { ...current, logTail: log(`${event.id}: ${event.outcome}`) };
        if (this.#activeStepId === event.id) {
          next = { ...next, progress: undefined };
          this.#activeStepId = null;
          this.#stepProgressFinished = true;
        }
        break;
      case "manual_download_needed":
        next = { ...current, state: "waiting-manual", headline: "Manual archive needed", detail: `Download ${event.mod_id} from ${event.page}. Then choose the downloaded archive; the installer will verify it before resuming.`, manualArchiveName: event.mod_id, logTail: log(`Expected SHA-256: ${event.expected_sha256}`) };
        break;
      case "artifact_left_out": {
        const notInstalled = event.runs.length > 0 ? ` Not installed: ${event.runs.join(", ")}.` : "";
        const fewerParts = event.changed_runs.length > 0 ? ` Installed with fewer parts: ${event.changed_runs.join(", ")}.` : "";
        const why = event.failed_run === undefined ? "its download cannot be used" : "its installer stopped with an error, so the installation continues without the parts that failed";
        next = { ...current, logTail: log(`Leaving out ${event.artifact_id}: ${why} (${event.reason}).${notInstalled}${fewerParts}`) };
        break;
      }
      case "error":
        if (event.step_id === null) {
          next = current.manualArchiveName !== null
            ? { ...current, state: "waiting-manual", headline: "Manual archive needed", logTail: log(event.message) }
            : { ...current, state: "failed", headline: "The build stopped safely", detail: event.message, logTail: log(event.message) };
          if (this.#status.mode === "native") void this.#refreshRetryAvailability(envelope.runId);
        } else {
          next = { ...current, state: "running", headline: "Stopping installation", detail: event.message, logTail: log(event.message) };
        }
        break;
      case "decision_required":
        this.#installId = event.install_id;
        this.#stopAnswer = null;
        this.#activeStepId = null;
        next = { ...current, logTail: log(`${envelope.sequenceAsString}: ${event.step_id} waits for your answer`) };
        break;
      case "campaign_finished":
        this.#stopAnswer = null;
        this.#installId = event.install_id;
        next = { ...current, state: "complete", headline: "Installation verified", detail: "The game folder and its installation record are complete.", phases: current.phases.map((phase) => ({ ...phase, state: "done" })), logTail: log(`${envelope.sequenceAsString}: installation complete`) };
        break;
      case "campaign_paused":
        this.#installId = event.install_id;
        this.#retryAvailable = true;
        next = { ...current, state: "paused", headline: `Paused — safe to close ${flavor.shortName}`, detail: "The completed work is recorded. Resume this installation to continue with the next pipeline step.", logTail: log(`${envelope.sequenceAsString}: paused after ${event.after_step_id}`) };
        this.#manualCheckpointExpected = event.after_step_id.startsWith("checkpoint:manual-");
        break;
    }
    this.#dispatch({ type: "build-updated", build: next });
    if (event.type === "campaign_paused" && this.#manualCheckpointExpected) {
      this.#showManualPause();
      void this.#loadManualCheckpoint(event.install_id);
    }
    if (event.type === "decision_required") {
      // A question instead of a failure: the run ends resumably and waits for the answer.
      this.#showDecisionWait();
      void this.#loadDecisionAfterRun(envelope.runId, event.install_id);
      return;
    }
    if (event.type === "campaign_finished") {
      this.#render();
      void this.#finishInstallation(event.install_id);
      return;
    }
    if (event.type === "step_progress" || (event.type === "console_line" && !attentionWasActive)) {
      this.#scheduleLogRender(event.type === "step_progress");
      return;
    }
    this.#render();
  }

  #scheduleLogRender(progressChanged = false): void {
    if ((!this.#logState.open && !progressChanged) || this.#logRenderTimer !== null) return;
    this.#logRenderTimer = window.setTimeout(() => {
      this.#logRenderTimer = null;
      this.#render();
    }, LOG_RENDER_INTERVAL_MS);
  }

  async #finishInstallation(installId: string): Promise<void> {
    try {
      const installations = await this.backend.listManagedInstallations();
      this.#installations = installations;
      const completed = installations.find((installation) => installation.id === installId);
      if (completed?.available === true) clearSetupDraft(completed.path);
      const selected = completed ?? preferredInstallation(installations, null, readRememberedInstallId());
      this.#installId = selected?.id ?? null;
      if (selected !== null) rememberInstallId(selected.id);
      this.#dispatch({ type: "navigate", route: "home", remember: false });
      if (completed?.available === true) {
        const progress = this.#beginOperation("Finishing installation", completed.id);
        progress({ stage: "finishing" });
        const summary = await this.#installationSummary(completed.id);
        await this.#installCompletionRadar(completed);
        if (this.#createDesktopShortcutAfterInstall) await this.#createDesktopShortcut(completed.id);
        const extrasFailed = this.#addonFeedback?.state === "failed" || this.#shortcutFeedback?.state === "failed";
        this.#finishOperation("Installation complete", `${completed.name} is ready to play.${summary.text}${extrasFailed ? " An optional finishing step needs attention below." : ""}`, true, completed.id);
        if (summary.findings.length > 0) this.#completionNotes = { installId: completed.id, notes: summary.findings };
      }
    } catch (error: unknown) {
      ++this.#operationRevision;
      this.#operationFeedback = null; // The persistent launcher error below supplies this result.
      this.#commandError = error instanceof BackendCommandError
        ? error
        : new BackendCommandError({
          code: "installation_registry_refresh_failed",
          message: "The installation finished, but its launcher record could not be refreshed.",
          recovery_action: `Open My installs again after restarting ${flavor.shortName}.`,
          technical_detail: String(error),
        });
    }
    this.#render();
  }

  /**
   * The end summary of a completed installation, as sentences to append to its completion
   * message: mods left out because their downloads could not be used, and downloads that
   * differed from their reviewed versions. Empty when there is nothing to report. `findings`
   * are those sentences without the closing hint, for a report.
   */
  async #installationSummary(installId: string): Promise<{ readonly text: string; readonly findings: readonly string[] }> {
    if (!this.backend.installationSummary) return { text: "", findings: [] };
    try {
      const notes = await this.backend.installationSummary(installId);
      return {
        // The engine's closing hint, in the app's own words: it names where to report.
        text: notes.map((note) => ` ${note === ENGINE_REPORT_HINT ? APP_REPORT_HINT : note}`).join(""),
        findings: notes.filter((note) => note !== ENGINE_REPORT_HINT),
      };
    } catch {
      return { text: " Its summary of left-out mods and changed downloads could not be read; export diagnostics from My installs to see it.", findings: [] };
    }
  }

  async #installCompletionRadar(installation: ManagedInstallation): Promise<void> {
    if (!flavor.features.radar || installation.radarVersion || this.#radarAttempts.has(installation.id)) return;
    this.#radarAttempts.add(installation.id);
    this.#addonFeedback = { installId: installation.id, state: "installing" };
    this.#render();
    try {
      await this.backend.installRadar(installation.id);
      this.#installations = await this.backend.listManagedInstallations();
      this.#addonFeedback = null;
    } catch {
      this.#addonFeedback = { installId: installation.id, state: "failed" };
    }
    this.#render();
  }

  async #refreshRetryAvailability(runId: string): Promise<void> {
    const revision = this.#runRevision;
    try {
      const snapshot = await this.backend.getRunSnapshot(runId);
      if (runId !== this.#runId || revision !== this.#runRevision) return;
      const freshCopyRequired = snapshot.status === "failed"
        && snapshot.report?.status.status === "fresh_copy_required";
      this.#retryAvailable = snapshot.status === "failed"
        && snapshot.report !== null
        && !freshCopyRequired;
      const failureReason = snapshot.status === "failed"
        ? snapshot.report?.status.reason?.trim() || undefined
        : undefined;
      if (this.#state.build !== null && (freshCopyRequired || snapshot.error !== null || failureReason !== undefined)) {
        const current = this.#state.build;
        const diagnostic = snapshot.error === null
          ? null
          : `${snapshot.error.code}: ${snapshot.error.technical_detail}`;
        this.#dispatch({ type: "build-updated", build: {
          ...current,
          failureReason,
          commandError: snapshot.error ?? undefined,
          ...(freshCopyRequired ? {
            state: "failed" as const,
            headline: "This installation needs attention",
            detail: `${flavor.shortName} cannot automatically resume this copy safely. Its failure evidence has been preserved.`,
            recoveryAction: "Keep this installation folder unchanged and export diagnostics. A supervised targeted repair may be possible after the reported problem is fixed; otherwise, start a new installation in a new empty folder.",
            manualArchiveName: null,
            freshCopyRequired: true,
          } : current.state === "waiting-manual" || snapshot.error === null ? {} : {
            detail: snapshot.error.message,
            recoveryAction: snapshot.error.recovery_action,
          }),
          logTail: diagnostic === null || current.logTail.includes(diagnostic)
            ? current.logTail
            : [...current.logTail, diagnostic].slice(-200),
        } });
      }
      const stop = this.#stopAnswer;
      if (stop !== null && snapshot.status === "failed" && !freshCopyRequired && this.#state.build !== null
        && snapshot.report?.install_id === stop.installId && snapshot.report.status.step_id === stop.stepId) {
        // The step stopped because the player chose "Stop the installation", not because it broke.
        this.#stopAnswer = null;
        this.#dispatch({ type: "build-updated", build: {
          ...this.#state.build, state: "failed", headline: "You stopped the installation", detail: stop.afterNo,
          commandError: undefined, recoveryAction: undefined, stoppedByAnswer: true,
        } });
      }
      this.#render();
    } catch (error: unknown) {
      if (runId !== this.#runId || revision !== this.#runRevision) return;
      this.#commandError = error instanceof BackendCommandError ? error : null;
      this.#render();
    }
  }

  async #exportDiagnostics(installId: string | null = this.#installId): Promise<void> {
    if (installId === null) return;
    const result = await this.backend.exportDiagnostics(installId);
    if (result === null) return;
    this.#announceExportResult(`Diagnostics exported to ${result.path}`);
  }

  #announceExportResult(message: string): void {
    const announcement = document.createElement("p");
    announcement.className = "diagnostics-result";
    announcement.textContent = message;
    announcement.tabIndex = -1;
    const show = document.createElement("button");
    show.type = "button";
    show.className = "button quiet compact";
    show.id = "show-diagnostics-export";
    show.textContent = "Show in folder";
    show.addEventListener("click", () => this.#safely(() => this.backend.showDiagnosticsExport()));
    this.root.querySelector("main")?.append(announcement, show);
    announcement.focus();
  }

  async #openSaveDebugDialog(installId: string, returnFocusId: string): Promise<void> {
    if (this.#saveDebug !== null || !this.backend.exportSaveDebug) return;
    const installation = this.#installations.find((candidate) => candidate.id === installId);
    if (!installation?.available) return;
    const saves = this.backend.listInstallationSaves
      ? await this.backend.listInstallationSaves(installId)
      : [];
    if (this.#saveDebug !== null) return;
    const dialog = createSaveDebugDialog({
      installationName: installation.name,
      saves,
      onExport: (selection) => void this.#confirmSaveDebugExport(selection),
      onClose: () => this.#closeSaveDebugDialog(),
    });
    this.#saveDebug = { installId, returnFocusId, dialog, busy: false };
    this.#render();
    dialog.focus();
  }

  async #confirmSaveDebugExport(selection: SaveSelection): Promise<void> {
    const session = this.#saveDebug;
    if (session === null || session.busy || !this.backend.exportSaveDebug) return;
    session.busy = true;
    session.dialog.setBusy(true, null);
    try {
      const result = await this.backend.exportSaveDebug(session.installId, selection);
      if (this.#saveDebug !== session) return;
      if (result === null) {
        session.busy = false;
        session.dialog.setBusy(false, null);
        return;
      }
      this.#saveDebug = null;
      session.dialog.overlay.remove();
      this.#render();
      this.#announceExportResult(`Save & debug ZIP exported to ${result.path}`);
    } catch (error: unknown) {
      if (this.#saveDebug !== session) return;
      session.busy = false;
      const message = error instanceof BackendCommandError
        ? `${error.message} ${error.recoveryAction}`.trim()
        : error instanceof Error ? error.message : String(error);
      session.dialog.setBusy(false, message);
    }
  }

  #closeSaveDebugDialog(): void {
    const session = this.#saveDebug;
    if (session === null || session.busy) return;
    this.#saveDebug = null;
    session.dialog.overlay.remove();
    this.#render(session.returnFocusId);
  }

  /** Opens the report dialog over the current screen. The installation behind it keeps running. */
  #openReport(subject: ReportSubject): void {
    if (this.#report !== null) return;
    const installation = this.#installations.find(candidate => candidate.id === subject.installId) ?? null;
    // The games chosen for a new installation; an earlier installation does not record its sources here.
    const games = installation?.available ? [] : sourceSlots.flatMap((slot) => {
      const candidate = this.#selectedCandidate(slot);
      return candidate === undefined ? [] : [{ slot, candidate }];
    });
    const session = {
      subject,
      environment: environmentFacts(this.#status, games, installation),
      kind: subject.kind ?? "problem",
      details: null,
      diagnostics: subject.installId === null ? { state: "none" } : { state: "ready" },
      canSaveGameDebug: Boolean(installation?.available && this.backend.exportSaveDebug),
      status: null,
      manualCopy: null,
      busy: false,
    } satisfies Omit<ReportSession, "dialog">;
    const dialog = createReportDialog(this.#reportModel(session), {
      setKind: (kind) => this.#updateReport({ kind }),
      openIssue: (text) => void this.#reportOpenIssue(text),
      copy: (text) => void this.#reportCopy(text),
      openChat: () => void this.#reportOpenChat(),
      saveDiagnostics: () => void this.#reportSaveDiagnostics(),
      saveGameDebug: () => void this.#reportSaveGameDebug(),
      showDiagnostics: () => void this.#reportShowDiagnostics(),
      close: () => this.#closeReport(),
    });
    this.#report = { ...session, dialog };
    this.#render();
    dialog.focus();
    void this.#prepareReportDetails();
  }

  #reportModel(session: Omit<ReportSession, "dialog">): ReportDialogModel {
    return {
      kind: session.kind,
      kindSelectable: session.subject.kind === null,
      details: session.details,
      diagnostics: session.diagnostics,
      canSaveGameDebug: session.canSaveGameDebug,
      status: session.status,
      manualCopy: session.manualCopy,
      busy: session.busy,
    };
  }

  #updateReport(changes: Partial<Pick<ReportSession, "kind" | "details" | "diagnostics" | "status" | "manualCopy" | "busy">>): void {
    const report = this.#report;
    if (report === null) return;
    Object.assign(report, changes);
    report.dialog.update(this.#reportModel(report));
  }

  #closeReport(): void {
    const report = this.#report;
    if (report === null || report.busy) return;
    this.#report = null;
    report.dialog.overlay.remove();
    this.#render();
    Array.from(this.root.querySelectorAll<HTMLElement>("[id]"))
      .find(candidate => candidate.id === report.subject.returnFocusId)?.focus({ preventScroll: true });
  }

  /** The details as they will be shared: private paths, names and secrets removed by the backend. */
  async #prepareReportDetails(): Promise<void> {
    const report = this.#report;
    if (report === null) return;
    let details: string;
    try {
      details = (await this.backend.redactReportText([...report.subject.facts, ...report.environment].join("\n"))).trim();
    } catch {
      // Without the redaction, only the facts that never hold a path are shared.
      details = [
        ...(report.subject.facts.length > 0 ? ["What happened: the details could not be prepared; please describe it in your own words."] : []),
        ...report.environment,
      ].join("\n");
    }
    if (this.#report === report) this.#updateReport({ details });
  }

  #reportFailure(error: unknown): NonNullable<ReportDialogModel["status"]> {
    return {
      tone: "warning",
      text: error instanceof BackendCommandError ? `${error.message} ${error.recoveryAction}`.trim()
        : error instanceof Error ? error.message : String(error),
    };
  }

  /** The whole report: its title line, then the player's words and the details. */
  #reportText(report: ReportSession, text: string): { readonly title: string; readonly body: string; readonly whole: string } {
    const title = reportTitle(report.kind, report.subject.summary, text);
    const body = reportBody(report.kind, text, report.details ?? "", report.diagnostics.state !== "none");
    return { title, body, whole: `${title}\n\n${body}` };
  }

  async #reportOpenIssue(text: string): Promise<void> {
    const report = this.#report;
    if (report === null || report.details === null || report.busy) return;
    const { title, body, whole } = this.#reportText(report, text);
    this.#updateReport({ busy: true, status: null, manualCopy: null });
    let status: ReportDialogModel["status"];
    let manualCopy: string | null = null;
    try {
      const { shortened } = await this.backend.openReportIssue(title, body);
      if (!shortened) {
        status = { tone: "ok", text: "Your browser opens the GitHub issue page. Check the text there, then submit it." };
      } else if (await copyText(whole)) {
        status = { tone: "ok", text: "The report was too long for the link, so the whole text is on your clipboard: paste it into the issue with Ctrl+V, then submit it." };
      } else {
        manualCopy = whole;
        status = { tone: "warning", text: "The report was too long for the link. Copy the whole text below and paste it into the issue." };
      }
    } catch (error: unknown) {
      status = this.#reportFailure(error);
    }
    if (this.#report === report) this.#updateReport({ busy: false, status, manualCopy });
  }

  async #reportCopy(text: string): Promise<void> {
    const report = this.#report;
    if (report === null || report.details === null || report.busy) return;
    const { whole } = this.#reportText(report, text);
    const copied = await copyText(whole);
    if (this.#report !== report) return;
    this.#updateReport(copied
      ? { status: { tone: "ok", text: "Report text copied. Paste it where you want to send it." }, manualCopy: null }
      : { status: { tone: "warning", text: "The text couldn't be copied for you. It is selected below: press Ctrl+C." }, manualCopy: whole });
  }

  async #reportOpenChat(): Promise<void> {
    const report = this.#report;
    if (report === null || report.busy) return;
    this.#updateReport({ busy: true, status: null });
    let status: ReportDialogModel["status"];
    try {
      await this.backend.openReportChat();
      status = { tone: "ok", text: `Your browser opens the invitation to ${flavor.report.chatLabel}.` };
    } catch (error: unknown) {
      status = this.#reportFailure(error);
    }
    if (this.#report === report) this.#updateReport({ busy: false, status });
  }

  async #reportSaveDiagnostics(): Promise<void> {
    const report = this.#report;
    const installId = report?.subject.installId ?? null;
    if (report === null || installId === null || report.busy) return;
    const before = report.diagnostics;
    this.#updateReport({ busy: true, status: null, diagnostics: { state: "saving" } });
    let diagnostics = before;
    let status: ReportDialogModel["status"] = null;
    try {
      const result = await this.backend.exportDiagnostics(installId);
      if (result !== null) {
        diagnostics = { state: "saved", path: result.path };
        status = { tone: "ok", text: "Diagnostics ZIP saved. Attach it to your report yourself." };
      }
    } catch (error: unknown) {
      status = this.#reportFailure(error);
    }
    if (this.#report === report) this.#updateReport({ busy: false, status, diagnostics });
  }

  async #reportSaveGameDebug(): Promise<void> {
    const report = this.#report;
    const installId = report?.subject.installId ?? null;
    if (report === null || installId === null || report.busy || !this.backend.exportSaveDebug) return;
    const before = report.diagnostics;
    this.#updateReport({ busy: true, status: null, diagnostics: { state: "saving" } });
    let diagnostics = before;
    let status: ReportDialogModel["status"] = null;
    try {
      const result = await this.backend.exportSaveDebug(installId, { kind: "latest" });
      if (result !== null) {
        diagnostics = { state: "saved", path: result.path };
        status = { tone: "ok", text: "Game + debug ZIP saved. Attach it to your report yourself." };
      }
    } catch (error: unknown) {
      status = this.#reportFailure(error);
    }
    if (this.#report === report) this.#updateReport({ busy: false, status, diagnostics });
  }

  async #reportShowDiagnostics(): Promise<void> {
    const report = this.#report;
    if (report === null || report.busy) return;
    try {
      await this.backend.showDiagnosticsExport();
    } catch (error: unknown) {
      if (this.#report === report) this.#updateReport({ status: this.#reportFailure(error) });
    }
  }

  async #launchInstall(installId: string, startRadar: boolean): Promise<void> {
    if (this.#modUpgradeBusy || this.#modUpdateBusy || this.#launchPending.has(installId)) return;
    const installation = this.#installations.find(copy => copy.id === installId);
    if (!installation?.available || installation.patchRecoveryNeeded) return;
    this.#launchPending.add(installId);
    this.#launchFeedback.delete(installId);
    this.#render();
    try {
      const result = await this.backend.launchInstall(installId, flavor.features.radar && Boolean(installation.radarVersion) && startRadar);
      this.#launchFeedback.set(installId, result);
    } finally {
      this.#launchPending.delete(installId);
      this.#render();
    }
  }

  #toggleTroubleshooting(installId: string, open: boolean): void {
    if (open === this.#troubleshootingOpen) return;
    this.#troubleshootingOpen = open;
    if (open) void this.#gameLogOperation(installId, undefined, "troubleshooting");
    else this.#render("troubleshooting");
  }

  /**
   * Check the game log of one installation, or turn it on or off when `enabled` is given. Focus
   * returns to the control that started it, which is disabled meanwhile, unless another
   * installation is shown by then.
   */
  async #gameLogOperation(installId: string, enabled?: boolean, focusTarget = this.#focusedId()): Promise<void> {
    const { gameLogStatus, setGameLog } = this.backend;
    if (this.#gameLogBusy.has(installId) || !gameLogStatus || !setGameLog) return;
    this.#gameLogBusy.add(installId);
    this.#render(focusTarget);
    try {
      const status = enabled === undefined
        ? await gameLogStatus.call(this.backend, installId)
        : await setGameLog.call(this.backend, installId, enabled);
      this.#gameLogStatus.set(installId, status);
      this.#gameLogErrors.delete(installId);
    } catch (error: unknown) {
      const failure = error instanceof BackendCommandError ? error : null;
      this.#gameLogErrors.set(installId, {
        message: failure?.message ?? (enabled === undefined ? "The game log couldn't be checked." : "The game log setting wasn't changed."),
        recoveryAction: failure?.recoveryAction ?? "Try again.",
        technicalDetail: failure?.technicalDetail ?? (error instanceof Error ? error.message : String(error)),
      });
    } finally {
      this.#gameLogBusy.delete(installId);
      this.#render(this.#installId === installId ? focusTarget : this.#focusedId());
    }
  }

  #focusedId(): string | undefined {
    const active = document.activeElement;
    return active instanceof HTMLElement && this.root.contains(active) && active.id ? active.id : undefined;
  }

  #gameLogView(installation: ManagedInstallation | undefined): GameLogView | null {
    if (installation === undefined || !installation.available || !this.backend.gameLogStatus || !this.backend.setGameLog) return null;
    return {
      open: this.#troubleshootingOpen,
      status: this.#gameLogStatus.get(installation.id) ?? null,
      busy: this.#gameLogBusy.has(installation.id),
      error: this.#gameLogErrors.get(installation.id) ?? null,
      blockedReason: installation.patchRecoveryNeeded
        ? "Finish patch recovery in Updates before changing the game log."
        : this.#launchPending.has(installation.id)
          ? "Wait until the game has started."
          : this.#removalBusy || this.#installationActive() || this.#installingUpdate || this.#patchBusy || this.#hotpatchBusy || this.#modUpdateBusy
            ? "Wait until the current installation task has finished."
            : null,
    };
  }

  async #openInstallFolder(installId: string): Promise<void> {
    await this.backend.openInstallFolder(installId);
  }

  async #openProfileFolder(installId: string): Promise<void> {
    await this.backend.openProfileFolder(installId);
  }

  async #openCirConfigurator(installId: string): Promise<void> {
    await this.backend.openCirConfigurator?.(installId);
  }

  async #createDesktopShortcut(installId: string): Promise<void> {
    if (!this.#installations.some((installation) => installation.id === installId && installation.available)) return;
    try {
      const result = await this.backend.createDesktopShortcut(installId);
      this.#shortcutFeedback = { installId, state: "created", path: result.path };
    } catch (error: unknown) {
      const technicalDetail = error instanceof BackendCommandError ? error.technicalDetail
        : error instanceof Error ? error.message : String(error);
      this.#shortcutFeedback = { installId, state: "failed", technicalDetail };
    }
    this.#render();
  }

  async #installAppUpdate(version: string): Promise<void> {
    if (!flavor.features.appUpdates || this.#hotpatchBusy || this.#installingUpdate || this.#modUpgradeBusy || this.#modUpdateBusy) return;
    this.#installingUpdate = true;
    const progress = this.#beginOperation(`Updating ${flavor.shortName}`);
    rememberAppUpdate(this.#status.applicationVersion ?? this.#status.engineVersion, version);
    this.#render();
    try {
      await this.backend.installAppUpdate(version, progress);
      this.#operationFeedback = { title: `Restart ${flavor.shortName} to finish`, detail: `Close and reopen ${flavor.shortName} to use the downloaded version.`, state: "notice" };
    } catch (error) {
      clearAppUpdate();
      this.#finishOperation(`${flavor.shortName} update could not finish`, "Your game installations are unchanged. Check the error below and try again.", false);
      throw error;
    } finally {
      this.#installingUpdate = false;
      this.#render();
    }
  }

  async #installRadar(installId: string): Promise<void> {
    const installation = this.#installations.find((item) => item.id === installId && item.available);
    if (!flavor.features.radar || installation === undefined || this.#installingUpdate || this.#modUpgradeBusy || this.#patchBusy || this.#hotpatchBusy || this.#modUpdateBusy || this.#installedUpdateBusy || this.#ingameQolBusy) return;
    this.#installingUpdate = true;
    this.#beginOperation("Updating BG Radar Overlay", installId);
    this.#render();
    try {
      await this.backend.installRadar(installation.id);
      this.#finishOperation("BG Radar Overlay update complete", `BG Radar Overlay is ready for ${installation.name}.`, true, installId);
      try { this.#installations = await this.backend.listManagedInstallations(); } catch { /* Preserve the completed result. */ }
      if (this.#addonFeedback?.installId === installation.id) this.#addonFeedback = null;
      await this.#checkUpdates().catch(() => { /* A feed refresh failure does not undo the update. */ });
    } catch (error) {
      this.#finishOperation("BG Radar Overlay update could not finish", "Check the error below and try again.", false, installId);
      throw error;
    } finally {
      this.#installingUpdate = false;
      this.#render();
    }
  }

  async #buildUpdatedCopy(version: string): Promise<void> {
    if (this.#modUpgradeBusy) return;
    const usesCurrentRecipe = version === this.#updates.recipe.currentVersion
      && this.#updates.managedCopies.some((copy) => copy.state === "update-available");
    if (!usesCurrentRecipe) await this.backend.activateRecipeUpdate(version);
    await this.#beginNewInstallation();
  }

  async #beginNewInstallation(): Promise<void> {
    if (this.#modUpgradeBusy) return;
    this.#removalNotice = null;
    this.#dispatch({ type: "review-cleared" });
    this.#dispatch({ type: "build-cleared" });
    this.#clearManualDownloadGate();
    this.#createDesktopShortcutAfterInstall = true;
    this.#shortcutFeedback = null;
    this.#addonFeedback = null;
    this.#setupChoicesFeedback = null;
    await this.#prepareInstallFlow();
    const samePath = (a: string, b: string) => a.replaceAll("\\", "/").replace(/\/+$/, "").toLowerCase() === b.replaceAll("\\", "/").replace(/\/+$/, "").toLowerCase();
    if (this.#installations.some(copy => samePath(copy.path, this.#state.destinationPath))) {
      const defaults = await this.backend.getInstallationDefaults();
      this.#defaultInstallationPath = defaults.path;
      this.#dispatch({ type: "set-installation-defaults", name: defaults.name, path: defaults.path });
      await this.#inspectDestination(defaults.path, true, false);
    }
    this.#dispatch({ type: "navigate", route: "welcome" });
    this.#render();
  }

  #selectManagedInstallation(installId: string): void {
    if (!this.#installations.some((installation) => installation.id === installId)) return;
    this.#installId = installId;
    this.#troubleshootingOpen = false;
    rememberInstallId(installId);
    this.#render();
  }

  async #resumeManagedInstall(installId: string): Promise<void> {
    if (this.#resumeBlocked()) return;
    this.#resuming = true;
    this.#installId = installId;
    this.#runId = null;
    this.#retryAvailable = false;
    this.#manualCheckpoint = null;
    this.#manualCheckpointExpected = false;
    this.#dispatch({ type: "build-updated", build: {
      ...this.#initialNativeBuild(), phases: [], state: "paused", headline: "Ready to resume",
      detail: "Your previous progress is saved.",
    } });
    this.#dispatch({ type: "navigate", route: "build" });
    this.#render();
    try {
      if (this.backend.getManualCheckpoint && await this.#loadManualCheckpoint(installId)) return;
      // A waiting question is shown first; an answer already stored is applied by the resume.
      if (this.backend.getPendingDecision && await this.#loadDecision(installId) !== "none") return;
      await this.#launchResume(installId);
    } finally {
      this.#resuming = false;
      this.#render();
    }
  }

  #showManualPause(): void {
    this.#manualCheckpointExpected = true;
    this.#dispatch({ type: "build-updated", build: {
      ...(this.#state.build ?? this.#initialNativeBuild()), state: "paused", headline: "Paused for your mods",
      detail: "Your progress is saved. Check and explicitly accept any manual additions before continuing.",
    } });
  }

  async #loadManualCheckpoint(installId: string): Promise<boolean> {
    if (!this.backend.getManualCheckpoint) return false;
    const revision = ++this.#manualCheckpointRevision;
    this.#manualCheckpointBusy = true;
    this.#manualCheckpointError = undefined;
    this.#manualCheckpoint = null;
    this.#render();
    try {
      const status = await this.backend.getManualCheckpoint(installId);
      if (revision !== this.#manualCheckpointRevision || installId !== this.#installId) return true;
      this.#manualCheckpoint = status;
      this.#manualCheckpointExpected = status !== null;
      if (status) this.#showManualPause();
      else if (this.#state.build?.state === "paused") this.#dispatch({ type: "build-updated", build: {
        ...this.#state.build, headline: `Paused — safe to close ${flavor.shortName}`,
        detail: "Resume this installation to continue with the next pipeline step.",
      } });
      return status !== null;
    } catch (error) {
      if (revision === this.#manualCheckpointRevision) {
        this.#showManualPause();
        this.#manualCheckpointError = this.#checkpointError(error);
      }
      return true;
    } finally {
      if (revision === this.#manualCheckpointRevision) {
        this.#manualCheckpointBusy = false;
        this.#render();
      }
    }
  }

  #checkpointError(error: unknown): string {
    return error instanceof BackendCommandError ? `${error.message} ${error.recoveryAction}`
      : error instanceof Error ? error.message : "The checkpoint could not be checked. Keep the installation paused and try again.";
  }

  #showDecisionWait(): void {
    this.#decisionExpected = true;
    this.#retryAvailable = false;
    this.#dispatch({ type: "build-updated", build: {
      ...(this.#state.build ?? this.#initialNativeBuild()), state: "decision", headline: WAITING_FOR_ANSWER,
      detail: "Your progress is saved. The installation continues after you answer the question.",
      progress: undefined, failureReason: undefined, commandError: undefined, recoveryAction: undefined, stoppedByAnswer: undefined,
    } });
  }

  /**
   * Loads the question the installation waits for and shows it. "none" means no question is
   * waiting, or its answer is already stored and the next resume applies it.
   */
  async #loadDecision(installId: string): Promise<"question" | "error" | "none"> {
    if (!this.backend.getPendingDecision) return "none";
    const revision = ++this.#decisionRevision;
    this.#decisionBusy = true;
    this.#decisionError = undefined;
    this.#decision = null;
    this.#render();
    try {
      const decision = await this.backend.getPendingDecision(installId);
      if (revision !== this.#decisionRevision || installId !== this.#installId) return "error";
      if (decision === null || decision.answered !== null) {
        this.#decisionExpected = false;
        if (this.#state.build?.state === "decision") {
          this.#retryAvailable = true;
          this.#dispatch({ type: "build-updated", build: {
            ...this.#state.build, state: "paused", headline: "Ready to resume",
            detail: decision === null
              ? "Your progress is saved. Resume this installation to continue."
              : "Your answer is saved. Resume this installation to continue.",
          } });
        }
        return "none";
      }
      this.#decision = decision;
      this.#decisionDetailsOpen = false;
      this.#showDecisionWait();
      return "question";
    } catch (error) {
      if (revision === this.#decisionRevision) {
        this.#showDecisionWait();
        this.#decisionError = this.#decisionErrorText(error, "The question could not be loaded. Your progress is saved; try again.");
      }
      return "error";
    } finally {
      if (revision === this.#decisionRevision) {
        this.#decisionBusy = false;
        this.#render();
      }
    }
  }

  /**
   * The run announces its question while it still holds the installation's lock, which the
   * question's reading needs. Wait until the run has ended, then load the question.
   */
  async #loadDecisionAfterRun(runId: string, installId: string): Promise<void> {
    const revision = this.#runRevision;
    this.#decisionBusy = true;
    this.#render();
    let status: string | null = null;
    try {
      for (;;) {
        status = (await this.backend.getRunSnapshot(runId)).status;
        if (runId !== this.#runId || revision !== this.#runRevision) return;
        if (status !== "running" && status !== "pausing") break;
        await new Promise(resolve => window.setTimeout(resolve, 100));
      }
    } catch {
      // Without a snapshot the question is still loaded; a busy lock shows a retry.
      status = null;
    } finally {
      this.#decisionBusy = false;
    }
    if (runId !== this.#runId || revision !== this.#runRevision) {
      this.#render();
      return;
    }
    if (status === null || status === "decision_required") {
      await this.#loadDecision(installId);
      return;
    }
    // The run ended otherwise; its terminal event reports that.
    this.#render();
  }

  #decisionErrorText(error: unknown, fallback: string): string {
    return error instanceof BackendCommandError ? `${error.message} ${error.recoveryAction}`
      : error instanceof Error ? error.message : fallback;
  }

  /**
   * Closes the question without an answer. The installation keeps waiting; its card in My
   * installs offers "Answer the question" to open it again.
   */
  async #decideLater(): Promise<void> {
    if (this.#decisionBusy || this.#decision === null) return;
    const installId = this.#installId;
    ++this.#decisionRevision;
    this.#decision = null;
    this.#decisionError = undefined;
    try {
      this.#installations = await this.backend.listManagedInstallations();
    } catch {
      // The card list is refreshed again on the next visit; the question stays stored.
    }
    if (installId !== null && this.#installations.some(installation => installation.id === installId)) {
      this.#installId = installId;
      rememberInstallId(installId);
    }
    this.#dispatch({ type: "navigate", route: "home", remember: false });
    this.#render();
  }

  /** Stores the player's answer, then resumes the installation, which applies it. */
  async #answerDecision(answer: DecisionAnswer): Promise<void> {
    const installId = this.#installId;
    const decision = this.#decision;
    if (!installId || !decision || this.#resumeBlocked() || !this.backend.answerDecision) return;
    if (!decision.answers.some(offered => offered.answer === answer)) return;
    const revision = ++this.#decisionRevision;
    this.#decisionBusy = true;
    this.#decisionError = undefined;
    this.#render();
    try {
      try {
        await this.backend.answerDecision(installId, decision.decisionId, decision.token, answer);
      } catch (error) {
        if (revision === this.#decisionRevision) {
          this.#decisionError = this.#decisionErrorText(error, "Your answer could not be saved. Try again.");
        }
        return;
      }
      const label = decision.answers.find(offered => offered.answer === answer)?.label ?? answer;
      this.#decision = null;
      this.#decisionExpected = false;
      this.#stopAnswer = answer === "no" ? { installId, stepId: decision.stepId, afterNo: decision.afterNo } : null;
      const build = this.#state.build;
      if (build !== null) this.#dispatch({ type: "build-updated", build: {
        ...build, logTail: [...build.logTail, `${decision.stepId}: you answered "${label}"`].slice(-200),
      } });
      try {
        await this.#launchResume(installId);
      } catch (error) {
        // The answer is stored; a later resume applies it.
        this.#retryAvailable = true;
        this.#dispatch({ type: "build-updated", build: {
          ...(this.#state.build ?? this.#initialNativeBuild()), state: "paused", headline: "Ready to resume",
          detail: "Your answer is saved. Resume this installation to continue.",
        } });
        throw error;
      }
    } finally {
      if (revision === this.#decisionRevision) this.#decisionBusy = false;
      this.#render();
    }
  }

  async #checkManualCheckpoint(expectUnchanged = false): Promise<void> {
    const installId = this.#installId;
    if (!installId || this.#manualCheckpointBusy || !this.backend.checkManualCheckpoint) return;
    this.#manualCheckpointBusy = true;
    this.#manualCheckpointError = undefined;
    if (this.#manualCheckpoint) this.#manualCheckpoint = { ...this.#manualCheckpoint, reviewToken: "", additions: [] };
    this.#render();
    try {
      const status = await this.backend.checkManualCheckpoint(installId);
      if (installId !== this.#installId) return;
      this.#manualCheckpoint = status;
      if (expectUnchanged && status.additions.length) this.#manualCheckpointError = "Manual additions were found. Review and accept them explicitly before continuing.";
    } catch (error) {
      this.#manualCheckpointError = this.#checkpointError(error);
    } finally {
      this.#manualCheckpointBusy = false;
      this.#render(this.#manualCheckpointError ? "manual-checkpoint-error" : "manual-checkpoint-review");
    }
  }

  async #acceptManualCheckpoint(): Promise<void> {
    const installId = this.#installId;
    const status = this.#manualCheckpoint;
    if (!installId || !status?.reviewToken || this.#resumeBlocked() || !this.backend.acceptManualCheckpoint) return;
    this.#manualCheckpointBusy = true;
    this.#manualCheckpointError = undefined;
    // Every attempt consumes the displayed authority; a failure requires a fresh check.
    this.#manualCheckpoint = { ...status, reviewToken: "" };
    this.#render();
    try {
      await this.backend.acceptManualCheckpoint(installId, status.reviewToken, status.additions.length > 0);
      this.#manualCheckpoint = null;
      this.#manualCheckpointExpected = false;
      if (status.additions.length) this.#installations = this.#installations.map(copy => copy.id === installId ? { ...copy, customized: true } : copy);
      await this.#launchResume(installId);
    } catch (error) {
      this.#manualCheckpointError = this.#checkpointError(error);
      this.#showManualPause();
    } finally {
      this.#manualCheckpointBusy = false;
      this.#render(this.#manualCheckpointError ? "manual-checkpoint-error" : undefined);
    }
  }

  #changeManualBreakpoints(breakpoints: readonly ManualBreakpoint[]): void {
    if (!this.#beginIdentityEdit()) return;
    this.#dispatch({ type: "set-manual-breakpoints", breakpoints });
    this.#render("manual-breakpoint-search");
  }

  #installationActive(): boolean {
    return this.#manualCheckpointBusy || this.#decisionBusy || this.#modUpgradeBusy || this.#starting || this.#resuming || (this.#state.build !== null && ["running", "attention", "waiting-manual", "pausing"].includes(this.#state.build.state));
  }

  async #previewInstallationRemoval(installId: string): Promise<void> {
    if (this.#removalBusy || this.#installationActive()) return;
    this.#removalBusy = true;
    this.#removalError = null;
    this.#render();
    try {
      this.#removalPreview = await this.backend.previewInstallationRemoval(installId);
    } finally {
      this.#removalBusy = false;
      this.#render();
    }
  }

  async #confirmInstallationRemoval(): Promise<void> {
    const preview = this.#removalPreview;
    if (preview === null || this.#removalBusy || this.#installationActive()) return;
    if (this.#removalError !== null) {
      // Every execution consumes its token. Recheck and visibly confirm again, never retry
      // destructive work using authority from before a failed or partial removal.
      this.#removalBusy = true;
      this.#render();
      try {
        this.#removalPreview = await this.backend.previewInstallationRemoval(preview.installId);
        this.#removalError = null;
      } catch (error: unknown) {
        this.#removalError = error instanceof BackendCommandError ? `${error.message} ${error.recoveryAction}`
          : error instanceof Error ? error.message : "The remaining installation could not be checked. Try again later.";
      } finally {
        this.#removalBusy = false;
        this.#render();
      }
      return;
    }
    this.#removalBusy = true;
    this.#removalError = null;
    this.#render();
    let result;
    try {
      result = await this.backend.removeInstallation(preview.installId, preview.confirmationToken);
    } catch (error: unknown) {
      this.#removalError = error instanceof BackendCommandError
        ? `${error.message} ${error.recoveryAction}`
        : error instanceof Error ? error.message : "The installation could not be removed. Close the game and try again.";
      this.#removalBusy = false;
      this.#render();
      return;
    }
    this.#removalPreview = null;
    this.#removalBusy = false;
    this.#removalNotice = installationRemovalNotice(preview, result);
    this.#checkedPatches.delete(preview.installId);
    if (this.#patchPreview?.installId === preview.installId) this.#patchPreview = null;
    if (this.#installedUpdateInstallId === preview.installId) {
      ++this.#installedUpdateRevision;
      this.#installedUpdateInstallId = "";
      this.#installedUpdatePlan = null;
      this.#installedUpdateError = undefined;
      this.#installedUpdateErrorDetail = undefined;
      this.#installedUpdateBusy = false;
      this.#modUpgrade = null;
      this.#modUpgradeError = undefined;
      this.#modUpgradeErrorDetail = undefined;
    }
    this.#commandError = null;
    this.#installations = this.#installations.filter((item) => item.id !== preview.installId);
    this.#updates = { ...this.#updates, managedCopies: this.#updates.managedCopies.filter((item) => item.installId !== preview.installId) };
    clearSetupDraft(preview.managedRoot);
    this.#dispatch({ type: "build-cleared" });
    this.#dispatch({ type: "review-cleared" });
    this.#runId = null;
    this.#retryAvailable = false;
    this.#shortcutFeedback = null;
    this.#addonFeedback = null;
    this.#logState = { paused: false, open: false };
    try {
      this.#installations = await this.backend.listManagedInstallations();
    } catch {
      this.#removalNotice += " Reopen My installs if another installation is missing from the list.";
    }
    const selected = preferredInstallation(this.#installations, null, null);
    this.#installId = selected?.id ?? null;
    try { window.localStorage.removeItem(LAST_INSTALL_STORAGE_KEY); } catch { /* Optional preference. */ }
    if (selected !== null) rememberInstallId(selected.id);
    this.#state = { ...this.#state, route: "home", history: [] };
    this.#render();
  }

  #render(focusTargetId?: string): void {
    if (this.#logRenderTimer !== null) {
      window.clearTimeout(this.#logRenderTimer);
      this.#logRenderTimer = null;
    }
    const previousRoute = this.root.querySelector<HTMLElement>(".app-shell")?.dataset.route;
    const sameRoute = previousRoute === this.#state.route;
    const activeInput = sameRoute && this.#liveTypingDepth > 0 && document.activeElement instanceof HTMLInputElement
      && (document.activeElement.id === "install-name"
        || document.activeElement.id === "install-location"
        || document.activeElement.id === "destination-path")
      ? {
          id: document.activeElement.id,
          value: document.activeElement.value,
          selectionStart: document.activeElement.selectionStart,
          selectionEnd: document.activeElement.selectionEnd,
        }
      : null;
    const scrollTop = sameRoute ? this.root.querySelector("main")?.scrollTop ?? 0 : 0;
    const liveLog = this.root.querySelector<HTMLDetailsElement>(".technical-log");
    const previousDialog = this.root.querySelector(".decision-dialog");
    const decisionFocusId = previousDialog !== null && previousDialog.contains(document.activeElement)
      ? document.activeElement?.id || undefined : undefined;
    if (sameRoute && liveLog) this.#logState = { ...this.#logState, open: liveLog.open };
    const evaluation = this.#state.evaluation;
    const navigate = (route: Route): Promise<void> => this.navigate(route);
    const safely = (operation: () => Promise<void>): void => this.#safely(operation);
    const renderHome = (): HTMLElement => homeScreen(
      this.#installations,
      this.#installations.find((installation) => installation.id === this.#installId) ?? null,
      {
        begin: () => safely(() => this.#beginNewInstallation()),
        launch: (installId, startRadar) => safely(() => this.#launchInstall(installId, startRadar)),
        setStartRadar: flavor.features.radar ? (installId, enabled) => this.#radarLaunchPreferences.set(installId, enabled) : undefined,
        openFolder: (installId) => safely(() => this.#openInstallFolder(installId)),
        openProfileFolder: (installId) => safely(() => this.#openProfileFolder(installId)),
        openCirConfigurator: flavor.features.randomiserConfigurator && this.backend.openCirConfigurator
          ? (installId) => safely(() => this.#openCirConfigurator(installId))
          : undefined,
        resume: (installId) => safely(() => this.#resumeManagedInstall(installId)),
        select: (installId) => this.#selectManagedInstallation(installId),
        createShortcut: (installId) => this.#createDesktopShortcut(installId),
        diagnostics: (installId) => safely(() => this.#exportDiagnostics(installId)),
        exportChoices: this.backend.exportInstallationChoices
          ? (installId) => safely(() => this.#exportInstalledChoices(installId))
          : undefined,
        saveDebug: this.backend.exportSaveDebug
          ? (installId) => safely(() => this.#openSaveDebugDialog(installId, "export-save-debug"))
          : undefined,
        remove: (installId) => safely(() => this.#previewInstallationRemoval(installId)),
        rename: this.backend.renameInstallation ? (installId, name) => this.#renameInstallation(installId, name) : undefined,
        removalDisabled: this.#removalBusy || this.#installationActive() || this.#installingUpdate || this.#patchBusy || this.#hotpatchBusy || this.#modUpdateBusy || this.#ingameQolBusy,
        gameLog: {
          toggle: (installId, open) => this.#toggleTroubleshooting(installId, open),
          set: (installId, enabled) => this.#gameLogOperation(installId, enabled),
          refresh: (installId) => this.#gameLogOperation(installId),
          report: (installId) => {
            const installation = this.#installations.find(candidate => candidate.id === installId);
            if (installation !== undefined) this.#openReport(gameProblemSubject(installation, this.#gameLogStatus.get(installId) ?? null));
          },
        },
      },
      this.#shortcutFeedback,
      this.#addonFeedback,
      {
        startRadar: flavor.features.radar && this.#installId !== null && this.#radarLaunchPreferences.get(this.#installId),
        pending: this.#installId !== null && this.#launchPending.has(this.#installId),
        feedback: this.#installId === null ? undefined : this.#launchFeedback.get(this.#installId),
      },
      this.#gameLogView(this.#installations.find((installation) => installation.id === this.#installId)),
      this.#homeChoicesFeedback,
    );
    let content: HTMLElement;
    switch (this.#state.route) {
      case "home":
        content = renderHome();
        break;
      case "updates": {
        const selected = selectedUpdateCopy(this.#updates.managedCopies, this.#installedUpdateInstallId || this.#installId || undefined);
        const selectedInstallation = this.#installations.find(item => item.id === selected?.installId && item.available);
        content = updatesScreen(this.#updates, {
          installedUpdatePlan: this.#installedUpdatePlan,
          installedUpdateInstallId: selected?.installId,
          installedUpdateBusy: this.#installedUpdateBusy,
          installedUpdateError: this.#installedUpdateInstallId === selected?.installId ? this.#installedUpdateError : undefined,
          installedUpdateErrorDetail: this.#installedUpdateInstallId === selected?.installId ? this.#installedUpdateErrorDetail : undefined,
          modUpgrade: this.#modUpgrade,
          modUpgradeBusy: this.#modUpgradeBusy,
          modUpgradeError: this.#installedUpdateInstallId === selected?.installId ? this.#modUpgradeError : undefined,
          modUpgradeErrorDetail: this.#installedUpdateInstallId === selected?.installId ? this.#modUpgradeErrorDetail : undefined,
          onUndoModUpgrade: flavor.features.modUpgrades && this.backend.restoreModUpgrade ? () => this.#modUpgradeOperation("undo") : undefined,
          onRestoreModUpgrade: flavor.features.modUpgrades && this.backend.restoreModUpgrade ? () => this.#modUpgradeOperation("restore") : undefined,
          onCheckInstalledUpdate: this.backend.inspectInstalledUpdate ? (id) => this.#checkInstalledUpdate(id) : undefined,
          onSelectInstalledUpdate: (id) => this.#selectInstalledUpdate(id),
          patches: this.#patchPreview,
          patchInstallId: selected?.installId,
          patchBusy: this.#patchBusy,
          patchError: this.#patchInstallId === selected?.installId ? this.#patchError : undefined,
          onCheckPatches: flavor.features.installPatches && this.backend.inspectInstallPatches ? (id) => this.#patchOperation("check", id) : undefined,
          onApplyPatch: flavor.features.installPatches && this.backend.applyInstallPatch ? (full, saves) => this.#patchOperation("apply", this.#patchInstallId, full, saves) : undefined,
          onUndoPatch: flavor.features.installPatches && this.backend.undoInstallPatch ? () => this.#patchOperation("undo") : undefined,
          onRestorePatch: flavor.features.installPatches && this.backend.restoreInstallPatch ? () => this.#patchOperation("restore") : undefined,
          hotpatch: this.#hotpatchInstallId === selected?.installId ? this.#hotpatch : null,
          hotpatchBusy: this.#hotpatchBusy,
          hotpatchError: this.#hotpatchInstallId === selected?.installId ? this.#hotpatchError : undefined,
          onCheckHotpatch: flavor.features.hotpatches && this.backend.inspectHotpatch ? (id) => this.#hotpatchOperation("check", id) : undefined,
          onApplyHotpatch: flavor.features.hotpatches && this.backend.applyHotpatch ? (full, saves) => this.#hotpatchOperation("apply", this.#hotpatchInstallId, full, saves) : undefined,
          onUndoHotpatch: flavor.features.hotpatches && this.backend.restoreHotpatch ? () => this.#hotpatchOperation("undo") : undefined,
          onRestoreHotpatch: flavor.features.hotpatches && this.backend.restoreHotpatch ? () => this.#hotpatchOperation("restore") : undefined,
          modUpdates: this.#modUpdateInstallId === selected?.installId ? this.#modUpdates : {},
          modUpdateErrors: this.#modUpdateInstallId === selected?.installId ? this.#modUpdateErrors : {},
          modUpdateBusy: this.#modUpdateBusy,
          modUpdateBusyId: this.#modUpdateBusyId ?? undefined,
          onCheckModUpdate: flavor.modUpdates.length > 0 && this.backend.inspectModUpdate ? (id, modId) => this.#modUpdateOperation("check", modId, id) : undefined,
          onApplyModUpdate: flavor.modUpdates.length > 0 && this.backend.applyModUpdate ? (modId, full, saves) => this.#modUpdateOperation("apply", modId, this.#modUpdateInstallId, full, saves) : undefined,
          onUndoModUpdate: flavor.modUpdates.length > 0 && this.backend.restoreModUpdate ? (modId) => this.#modUpdateOperation("undo", modId) : undefined,
          onRestoreModUpdate: flavor.modUpdates.length > 0 && this.backend.restoreModUpdate ? (modId) => this.#modUpdateOperation("restore", modId) : undefined,
          onCheckAllGameUpdates: selected && selected.state !== "stale" ? (id) => safely(async () => {
            const customized = this.#installations.find(item => item.id === id)?.customized === true;
            if (flavor.features.hotpatches && this.backend.inspectHotpatch) await this.#hotpatchOperation("check", id);
            if (this.backend.inspectModUpdate) {
              for (const offer of flavor.modUpdates) await this.#modUpdateOperation("check", offer.modId, id);
            }
            if (!customized && this.backend.inspectInstalledUpdate) await this.#checkInstalledUpdate(id);
            if (!customized && flavor.features.installPatches && this.backend.inspectInstallPatches) await this.#patchOperation("check", id);
            if (this.backend.ingameQolStatus) await this.#refreshIngameQol(id);
          }) : undefined,
          checkAgain: () => safely(() => this.#checkUpdates()),
          installApplication: (version) => safely(() => this.#installAppUpdate(version)),
          buildUpdatedCopy: (version) => safely(() => this.#buildUpdatedCopy(version)),
          installRadar: flavor.features.radar && selectedInstallation && selected?.state !== "stale" ? () => safely(() => this.#installRadar(selectedInstallation.id)) : undefined,
          installationName: selectedInstallation?.name,
          radarVersion: selectedInstallation?.radarVersion ?? null,
          ingameQol: this.#ingameQolInstallId === selected?.installId ? this.#ingameQolStatus : null,
          ingameQolBusy: this.#ingameQolBusy,
          ingameQolError: this.#ingameQolInstallId === selected?.installId ? this.#ingameQolError : undefined,
          onInstallIngameQol: selectedInstallation && selected?.state !== "stale" && this.backend.installIngameQol
            ? (id) => safely(() => this.#ingameQolOperation(id, "install"))
            : undefined,
          onRemoveIngameQol: selectedInstallation && selected?.state !== "stale" && this.backend.removeIngameQol
            ? (id) => safely(() => this.#ingameQolOperation(id, "remove"))
            : undefined,
          customized: this.#installations.find(item => item.id === selected?.installId)?.customized,
        }, this.#checkingUpdates, this.#installingUpdate);
        break;
      }
      case "welcome":
        if (this.#discovery === null || evaluation === null) {
          content = statusCard("Preparing your installation", flavor.text.findingGamesAndSetup, "ok");
          break;
        }
        content = installScreen({
          discovery: this.#discovery,
          selectedBg1Id: this.#state.selectedBg1Id,
          selectedBg2Id: this.#state.selectedBg2Id,
          installationName: this.#state.installationName,
          installationNameNote: installationNameNote(this.#state.installationName, this.#namedInstallations()),
          destination: this.#destination,
          evaluation,
          evaluationPending: this.#state.evaluationPending || this.#changingProfile,
          starting: this.#starting,
          createDesktopShortcut: this.#createDesktopShortcutAfterInstall,
          profiles: this.#status.profiles,
          selectedProfile: this.#status.selectedProfile,
          changingProfile: this.#changingProfile,
          manualDownloads: this.#manualDownloads,
          manualDownloadGateVisible: this.#manualDownloadGateVisible,
          manualDownloadCheckingArtifactId: this.#manualDownloadCheckingArtifactId,
          manualDownloadError: this.#manualDownloadError,
          manualBreakpoints: this.#state.manualBreakpoints,
        }, {
          selectSource: (game, id) => safely(() => this.#selectGame(game, id)),
          browseSource: (game) => safely(() => this.#chooseGameFolder(game)),
          changeName: (name, liveTyping) => safely(() => this.#changeInstallationName(name, liveTyping)),
          changeLocation: (path, liveTyping) => safely(() => this.#changeInstallLocation(path, liveTyping)),
          browseLocation: () => safely(() => this.#chooseDestinationFolder()),
          customize: () => safely(() => this.#customizeInstallation()),
          changeFeatures: (changes, focusId) => safely(() => this.#changeFeatures(changes, focusId)),
          showGroupDetails: (group) => safely(() => this.#customizeInstallation(featureGroupControlId(group))),
          selectProfile: (profileId) => safely(() => this.#selectProfile(profileId)),
          install: () => safely(() => this.#startInstallation()),
          openManualSource: (artifactId) => safely(() => this.#openUpfrontManualSource(artifactId)),
          chooseManualArchive: (artifactId) => safely(() => this.#chooseUpfrontManualArchive(artifactId)),
          skipManualDownload: (requirement) => safely(() => this.#skipManualDownload(requirement)),
          changeDesktopShortcut: (selected) => {
            if (!this.#starting) {
              this.#createDesktopShortcutAfterInstall = selected;
              this.#saveDraft();
            }
          },
        });
        break;
      case "games":
        if (this.#discovery === null) {
          content = statusCard(flavor.sources.length === 1 ? "Preparing game source" : "Preparing game sources", flavor.text.findingOriginalGames, "ok");
          break;
        }
        content = gamesScreen(
          this.#discovery,
          this.#state.selectedBg1Id,
          this.#state.selectedBg2Id,
          (game, id) => this.#dispatch({ type: "select-game", game, id }),
          (game) => safely(() => this.#chooseGameFolder(game)),
          () => this.#back(),
          () => safely(() => navigate("destination")),
        );
        break;
      case "destination":
        content = destinationScreen(
          this.#destination,
          (path, liveTyping) => safely(() => this.#inspectDestination(path, this.#state.destinationAutomatic, true, liveTyping)),
          () => safely(() => this.#chooseDestinationFolder()),
          () => this.#back(),
          () => safely(() => navigate("setup")),
        );
        break;
      case "setup":
        if (evaluation === null) {
          content = statusCard("Preparing setup", `${flavor.shortName} is loading the recommended choices.`, "ok");
          break;
        }
        content = setupScreen(evaluation, (id, selected) => safely(() => this.#toggleFeature(id, selected)), () => safely(() => navigate("welcome")), () => safely(() => navigate("welcome")), this.#setupView, {
          toggleQolView: this.#status.selectedProfile === "qol-only" ? () => {
            this.#setupView.allMods = !this.#setupView.allMods;
            this.#setupView.category = "";
            this.#setupView.search = "";
            this.#setupView.advancedOpen = true;
            this.#render("qol-view");
          } : undefined,
          change: (changes, focusId) => safely(() => this.#changeFeatures(changes, focusId)),
          reset: () => safely(() => this.#resetChoices()),
          input: (featureId, inputId, value, focusId) => safely(() => this.#changeInput(featureId, inputId, value, focusId)),
          manualBreakpoints: flavor.features.manualPauses && (evaluation.manualCheckpointOptions || this.#state.manualBreakpoints.length) ? {
            options: evaluation.manualCheckpointOptions ?? [], selected: this.#state.manualBreakpoints,
            disabled: this.#state.evaluationPending, onChange: anchors => this.#changeManualBreakpoints(anchors),
          } : undefined,
          savedChoices: (this.backend.exportModChoices || this.backend.importModChoices || this.backend.loadInstallationChoices) ? {
            installations: this.#copyableInstallations(),
            selectedInstallId: this.#selectedCopyInstallId,
            onSelectInstall: (id) => { this.#selectedCopyInstallId = id; },
            onCopyFromInstall: this.backend.loadInstallationChoices
              ? (id) => safely(() => this.#applyImportedChoices(() => this.backend.loadInstallationChoices!(id), "copy-installed-choices"))
              : undefined,
            onImport: this.backend.importModChoices
              ? () => safely(() => this.#applyImportedChoices(() => this.backend.importModChoices!(), "import-mod-choices"))
              : undefined,
            onExport: this.backend.exportModChoices
              ? () => safely(() => this.#exportCurrentChoices())
              : undefined,
            busy: this.#setupChoicesBusy || this.#state.evaluationPending,
            feedback: this.#setupChoicesFeedback,
          } : undefined,
        });
        break;
      case "review":
        if (evaluation === null) {
          content = statusCard("Preparing review", `${flavor.shortName} is checking the selected setup.`, "ok");
          break;
        }
        content = reviewScreen(evaluation, this.#destination, this.#selectedGames(), () => this.#back(), () => safely(() => this.#startInstallation()));
        break;
      case "build":
        content = buildScreen(this.#state.build ?? { state: "running", headline: "Build in progress", detail: "Loading fixture snapshot.", phases: (evaluation?.plan.phases ?? []).map((phase, index) => ({ ...phase, state: index === 0 ? "current" : "pending" })), logTail: [], manualArchiveName: null }, {
          backToSetup: () => safely(() => this.#backToSetup()),
          advance: () => safely(() => this.#advanceBuild()),
          retry: () => safely(() => this.#retryBuild()),
          supplyManual: () => safely(() => this.#supplyManualArchive()),
          openManualSource: () => safely(() => this.#openManualSource()),
          pause: () => safely(() => this.#pauseBuild()),
          stopNow: () => safely(() => this.#cancelBuild()),
          diagnostics: () => safely(() => this.#exportDiagnostics()),
          diagnosticsAvailable: this.#installId !== null,
          report: this.#state.build === null ? undefined
            : () => this.#openReport(failedInstallationSubject(this.#state.build!, this.#activeStepId, this.#installId)),
          fixture: this.#status.mode === "fixture",
          retryAvailable: this.#status.mode === "fixture" || this.#retryAvailable,
          resuming: this.#resuming || this.#manualCheckpointBusy || this.#decisionBusy,
          logState: this.#logState,
          updateLogState: (state) => { this.#logState = state; },
          remove: this.#installId === null ? undefined : () => safely(() => this.#previewInstallationRemoval(this.#installId!)),
          removalDisabled: this.#removalBusy || this.#installationActive(),
          manualCheckpoint: this.#manualCheckpointExpected || this.#manualCheckpoint ? {
            status: this.#manualCheckpoint, busy: this.#manualCheckpointBusy, error: this.#manualCheckpointError,
            openFolder: () => { if (this.#installId && this.backend.openManualCheckpointFolder) safely(() => this.backend.openManualCheckpointFolder!(this.#installId!)); },
            reload: () => { if (this.#installId) void this.#loadManualCheckpoint(this.#installId); },
            check: () => { void this.#checkManualCheckpoint(); },
            continueUnchanged: () => { void this.#checkManualCheckpoint(true); },
            accept: () => { void this.#acceptManualCheckpoint(); },
          } : undefined,
          decision: this.#state.build?.state === "decision" ? {
            busy: this.#decisionBusy,
            shown: this.#decision !== null,
            // An answer's error shows in the dialog; a loading error here.
            error: this.#decision === null ? this.#decisionError : undefined,
            reload: () => { if (this.#installId) void this.#loadDecision(this.#installId); },
          } : undefined,
        });
        break;
      case "complete": {
        content = renderHome();
        break;
      }
    }
    if (["welcome", "games", "destination", "setup", "review"].includes(this.#state.route)) {
      for (const notice of [...this.#setupNotices, ...Object.values(this.#sourceRestoreNotices)]) {
        const card = statusCard("Review your saved setup", notice, "warning");
        card.setAttribute("role", "status");
        content.prepend(card);
      }
    }
    if (this.#commandError !== null) {
      const alert = statusCard(this.#commandError.message, this.#commandError.recoveryAction, "danger");
      alert.setAttribute("role", "alert");
      if (this.#commandError.technicalDetail.trim().length > 0) {
        alert.append(errorDetails(this.#commandError.technicalDetail, this.#commandError.code === "unsafe_target"));
      }
      content.prepend(alert);
    }
    if (this.#removalNotice !== null && this.#state.route === "home") {
      const notice = document.createElement("p");
      notice.className = "removal-notice";
      notice.setAttribute("role", "status");
      notice.textContent = this.#removalNotice;
      content.prepend(notice);
    }
    const feedback = this.#operationFeedback;
    const selectedFeedbackId = this.#state.route === "updates"
      ? selectedUpdateCopy(this.#updates.managedCopies, this.#installedUpdateInstallId || this.#installId || undefined)?.installId
      : this.#installId;
    if (feedback && (!feedback.installId || feedback.installId === selectedFeedbackId)) {
      const leftOut = feedback.state === "success" && this.#completionNotes?.installId === feedback.installId ? this.#completionNotes : null;
      content.prepend(operationFeedback(feedback, () => {
        this.#operationFeedback = null;
        this.#completionNotes = null;
        clearAppUpdate();
        this.#render();
      }, leftOut === null ? undefined : {
        id: "report-summary",
        label: "Report this",
        run: () => this.#openReport(leftOutSubject(leftOut.notes, leftOut.installId)),
      }));
    }
    const shell = createAppShell(
      this.#state.route,
      content,
      (route) => safely(() => navigate(route)),
      this.#status.mode,
      (this.#state.route === "updates" || (this.#state.route === "home" && this.#state.history.length > 0))
        ? () => safely(() => this.#backFromSecondary())
        : undefined,
      this.#status.applicationVersion ?? this.#status.engineVersion,
      // The selected installation's diagnostics are offered where that installation is in view.
      () => this.#openReport(generalSubject(["home", "updates", "build", "complete"].includes(this.#state.route) ? this.#installId : null)),
    );
    const reportOverlay = this.#report?.dialog.overlay ?? null;
    const saveDebugOverlay = this.#saveDebug?.dialog.overlay ?? null;
    const keptOverlays = new Set<HTMLElement>(
      [reportOverlay, saveDebugOverlay].filter((overlay): overlay is HTMLElement => overlay !== null),
    );
    if (Array.from(keptOverlays).some((overlay) => overlay.parentElement === this.root)) {
      // Open modal dialogs keep their DOM nodes across background renders so input and focus stay.
      for (const child of Array.from(this.root.children)) {
        if (!keptOverlays.has(child as HTMLElement)) child.remove();
      }
      const firstOverlay = Array.from(this.root.children).find((child) => keptOverlays.has(child as HTMLElement)) ?? null;
      this.root.insertBefore(shell, firstOverlay);
      if (saveDebugOverlay !== null && saveDebugOverlay.parentElement !== this.root) {
        this.root.insertBefore(saveDebugOverlay, reportOverlay);
      }
      if (reportOverlay !== null && reportOverlay.parentElement !== this.root) {
        this.root.append(reportOverlay);
      }
    } else {
      this.root.replaceChildren(shell);
      if (saveDebugOverlay !== null) this.root.append(saveDebugOverlay);
      if (reportOverlay !== null) this.root.append(reportOverlay);
    }
    if (saveDebugOverlay !== null && reportOverlay !== null) {
      saveDebugOverlay.inert = true;
    } else if (saveDebugOverlay !== null) {
      saveDebugOverlay.inert = false;
    }
    if (reportOverlay !== null || saveDebugOverlay !== null) shell.inert = true;
    // Other dialogs go below an open report dialog, which the player closes first.
    const addOverlay = (overlay: HTMLElement): void => {
      if (reportOverlay === null) this.root.append(overlay);
      else {
        overlay.inert = true;
        this.root.insertBefore(overlay, reportOverlay);
      }
    };
    if (reportOverlay !== null) shell.inert = true;
    if (this.#modUpgradeBusy) {
      this.root.querySelectorAll<HTMLButtonElement>(".header-actions button, .screen-navigation button")
        .forEach(button => { button.disabled = true; });
    }
    this.#updateBadge();
    const main = this.root.querySelector("main");
    if (main !== null) main.scrollTop = scrollTop;
    if (reportOverlay === null && saveDebugOverlay === null && (focusTargetId || !sameRoute)) {
      // Recipe IDs contain CSS punctuation. Match the literal ID inside this
      // app root instead of interpreting it as a selector or searching globally.
      const target = focusTargetId
        ? Array.from(this.root.querySelectorAll<HTMLElement>("[id]")).find(element => element.id === focusTargetId)
        : this.root.querySelector<HTMLElement>("h1");
      target?.focus({ preventScroll: true });
      // A control opened from another screen (a main choice's Details) may sit below the fold.
      if (focusTargetId && !sameRoute) target?.closest("section")?.scrollIntoView?.({ block: "nearest" });
    } else if (reportOverlay === null && saveDebugOverlay === null && activeInput !== null) {
      const target = Array.from(this.root.querySelectorAll<HTMLInputElement>("input[id]"))
        .find(element => element.id === activeInput.id);
      if (target !== undefined && !target.disabled) {
        target.value = activeInput.value;
        target.focus({ preventScroll: true });
        if (activeInput.selectionStart !== null && activeInput.selectionEnd !== null) {
          target.setSelectionRange(activeInput.selectionStart, activeInput.selectionEnd);
        }
      }
    }
    if (this.#removalPreview !== null) {
      shell.inert = true;
      addOverlay(installationRemovalDialog(this.#removalPreview, this.#removalBusy, this.#removalError,
        () => { void this.#confirmInstallationRemoval(); },
        () => { this.#removalPreview = null; this.#removalError = null; this.#render("remove-installation"); }));
      if (reportOverlay === null) this.root.querySelector<HTMLButtonElement>('[data-action="cancel-removal"]')?.focus({ preventScroll: true });
    } else if (this.#decision !== null && this.#state.route === "build" && this.#state.build?.state === "decision") {
      // The installation waits for this answer: the question is modal.
      shell.inert = true;
      const decision = this.#decision;
      const model = { decision, busy: this.#decisionBusy, error: this.#decisionError };
      addOverlay(downloadDecisionDialog({
        ...model,
        detailsOpen: this.#decisionDetailsOpen,
        onDetailsOpen: (open) => { this.#decisionDetailsOpen = open; },
        answer: (answer) => this.#safely(() => this.#answerDecision(answer)),
        later: () => this.#safely(() => this.#decideLater()),
        report: () => this.#openReport(failedComponentSubject(decision)),
      }));
      if (reportOverlay === null) focusDownloadDecision(this.root, model, decisionFocusId);
    }
  }
}

export async function mountApp(root: HTMLElement, backend: Backend): Promise<AppHandle> {
  const controller = new AppController(root, backend);
  try {
    await controller.initialize();
  } catch (error) {
    root.replaceChildren(startupFailureScreen(error, () => {
      // Each failure renders its own recovery controls; no unhandled retry rejection.
      void mountApp(root, backend).catch(() => {});
    }));
    throw error;
  }
  return controller;
}

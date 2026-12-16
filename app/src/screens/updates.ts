import type { IngameQolStatus, ManagedCopyUpdate, UpdateSummary } from "../contracts";
import { actionButton, element, screenIntro } from "../components/app-shell";
import { installPatchesSection, type InstallPatchActions } from "../components/install-patches";
import { hotpatchSection, type HotpatchActions } from "../components/hotpatch";
import { modUpdateSection, type ModUpdateActions } from "../components/mod-update";
import { installedUpdateSection, type InstalledUpdateActions } from "../components/installed-update-plan";
import { flavor } from "../flavor";

export interface UpdateActions extends InstallPatchActions, InstalledUpdateActions, HotpatchActions, ModUpdateActions {
  readonly customized?: boolean;
  readonly checkAgain: () => void | Promise<void>;
  readonly onCheckAllGameUpdates?: (installId: string) => void | Promise<void>;
  readonly installApplication: (version: string) => void | Promise<void>;
  readonly buildUpdatedCopy: (version: string) => void | Promise<void>;
  readonly installRadar?: () => void | Promise<void>;
  readonly installationName?: string;
  readonly radarVersion?: string | null;
  readonly ingameQol?: IngameQolStatus | null;
  readonly ingameQolBusy?: boolean;
  readonly ingameQolError?: string;
  readonly onInstallIngameQol?: (installId: string) => void | Promise<void>;
  readonly onRemoveIngameQol?: (installId: string) => void | Promise<void>;
}

/** A single target for every game-specific control on Updates. */
export function selectedUpdateCopy(copies: readonly ManagedCopyUpdate[], requestedId?: string): ManagedCopyUpdate | undefined {
  return copies.find(copy => copy.installId === requestedId)
    ?? copies.find(copy => copy.state !== "stale") ?? copies[0];
}

function installationSelection(copies: readonly ManagedCopyUpdate[], selected: ManagedCopyUpdate | undefined, actions: UpdateActions, disabled: boolean): HTMLElement {
  const section = element("section", "update-selection");
  section.setAttribute("aria-label", "Selected game installation");
  if (!selected) {
    section.append(element("p", "update-selection-status", flavor.features.appUpdates
      ? "No game installation yet. App updates are still available below."
      : "No game installation yet."));
    return section;
  }
  const row = element("div", "update-selection-row");
  const label = element("label", "update-selection-label", "Game installation");
  label.htmlFor = "updates-installation";
  const selector = element("select");
  selector.id = label.htmlFor;
  selector.disabled = disabled;
  const folderName = (path: string): string => path.replace(/[\\/]+$/, "").split(/[\\/]/).at(-1) ?? path;
  const names = copies.map(copy => / — incomplete installation$/.test(copy.name) ? folderName(copy.path) : copy.name);
  const usedLabels = new Set<string>();
  copies.forEach((copy, index) => {
    const name = names[index];
    const base = names.filter(value => value === name).length > 1 ? `${name} — ${folderName(copy.path)}` : name;
    let display = base;
    for (let suffix = 2; usedLabels.has(display); suffix++) display = `${base} (${suffix})`;
    usedLabels.add(display);
    const option = element("option", undefined, display);
    option.value = copy.installId;
    option.selected = copy.installId === selected.installId;
    selector.append(option);
  });
  selector.addEventListener("change", () => {
    if (!disabled) actions.onSelectInstalledUpdate?.(selector.value);
  });
  row.append(label, selector);
  if (actions.onCheckAllGameUpdates !== undefined) {
    const checkAll = actionButton("Check all for this game", () => actions.onCheckAllGameUpdates!(selected.installId), "quiet compact");
    checkAll.disabled = disabled || selected.state === "stale" || actions.installedUpdateBusy === true;
    row.append(checkAll);
  }
  const status = element("p", "update-selection-status", selected.state === "stale"
    ? "Needs attention. Open My installs to check or remove this entry."
    : `Collection ${selected.installedRecipeVersion ?? "version not recorded"}`);
  const details = element("details", "update-selection-details");
  details.append(element("summary", undefined, "Folder and installation details"),
    element("p", "path", selected.path), element("p", "path", `ID: ${selected.installId}`));
  if (selected.detail) details.append(element("p", "update-note", selected.detail));
  section.append(row, status, details);
  return section;
}

const stateLabels: Readonly<Record<string, string>> = {
  "up-to-date": "Up to date", available: "Update available",
  "local-available": "New installation available",
  "requires-app": `Update ${flavor.shortName} first`, offline: "Could not connect",
  invalid: "Could not verify update", replayed: "Outdated update ignored",
  unavailable: "Not available yet", "not-installed": "Not installed",
};

function versionRow(
  title: string, currentVersion: string | null, availableVersion: string | null,
  state: string, changelog: HTMLElement, action?: HTMLButtonElement, note?: string, currentLabel = "Installed",
): HTMLElement {
  const row = element("article", "update-row");
  if (["available", "requires-app", "local-available"].includes(state) && availableVersion !== null) row.classList.add("available");
  const installed = element("div", "update-installed");
  installed.append(
    element("h2", undefined, title),
    element("p", undefined, currentVersion === null
      ? "Not installed"
      : currentVersion === "bundled"
        ? `Bundled with ${flavor.shortName}`
        : `${currentLabel}: ${currentVersion}`),
  );
  if (note !== undefined) installed.append(element("p", "update-purpose", note));
  const latest = element("div", "update-latest");
  if (availableVersion !== null) {
    changelog.hidden = true;
    changelog.id = `changelog-${title.toLowerCase().replaceAll(" ", "-")}`;
    const version = actionButton(availableVersion, () => {
      changelog.hidden = !changelog.hidden;
      version.setAttribute("aria-expanded", String(!changelog.hidden));
    }, "version-link");
    version.setAttribute("aria-label", `${title} ${availableVersion} changelog`);
    version.setAttribute("aria-expanded", "false");
    version.setAttribute("aria-controls", changelog.id);
    latest.append(element("span", "update-version-label", "Latest version"), version);
  } else if (state === "up-to-date" && currentVersion !== null) {
    latest.append(element("span", "update-version-label", `Latest: ${currentVersion}`));
  }
  latest.append(element("span", `update-state ${state}`, stateLabels[state] ?? state));
  row.append(installed, latest);
  if (action !== undefined) row.append(action);
  if (availableVersion !== null) row.append(changelog);
  return row;
}

const qolStateLabels: Readonly<Record<IngameQolStatus["state"], string>> = {
  "up-to-date": "Up to date",
  "update-available": "Update available",
  "not-installed": "Not installed",
  unavailable: "Requires EEex",
};

function ingameQolSection(copy: ManagedCopyUpdate, actions: UpdateActions, disabled: boolean): HTMLElement {
  const status = actions.ingameQol?.installId === copy.installId ? actions.ingameQol : null;
  const row = element("article", "update-row update-qol");
  row.dataset.qolState = status?.state ?? "checking";
  if (status?.state === "update-available") row.classList.add("available");

  const installed = element("div", "update-installed");
  installed.append(
    element("h2", undefined, "In-game Quality of Life"),
    element("p", undefined, status === null
      ? "Checking…"
      : status.state === "up-to-date"
        ? `Installed: ${status.availableVersion}`
        : status.state === "update-available"
          ? "Installed (older copy)"
          : status.state === "not-installed"
            ? "Not installed"
            : "Requires EEex"),
    element("p", "update-purpose",
      "Adds a Quality of Life tab in Options → EEex Options: Out-of-Combat Movement & Casting Speed, Fast Traps, and Unpaused Inventory. Toggle anytime in-game without reinstalling."),
  );
  if (status?.detail) installed.append(element("p", "update-note", status.detail));
  if (actions.ingameQolError) {
    const alert = element("p", "patch-error", actions.ingameQolError);
    alert.setAttribute("role", "alert");
    installed.append(alert);
  }

  const latest = element("div", "update-latest");
  if (status !== null) {
    latest.append(
      element("span", "update-version-label", `Included: ${status.availableVersion}`),
      element("span", `update-state ${status.state === "update-available" ? "available" : status.state}`, qolStateLabels[status.state]),
    );
  }

  const controls = element("div", "update-qol-actions");
  if (status?.state === "not-installed" && actions.onInstallIngameQol) {
    const add = actionButton("Add Quality of Life", () => actions.onInstallIngameQol!(copy.installId), "quiet compact");
    add.disabled = disabled;
    controls.append(add);
  } else if (status?.state === "update-available" && actions.onInstallIngameQol) {
    const update = actionButton("Update Quality of Life", () => actions.onInstallIngameQol!(copy.installId), "primary compact");
    update.disabled = disabled;
    controls.append(update);
  }
  if ((status?.state === "up-to-date" || status?.state === "update-available") && actions.onRemoveIngameQol) {
    const remove = actionButton("Remove", () => actions.onRemoveIngameQol!(copy.installId), "quiet compact");
    remove.disabled = disabled;
    controls.append(remove);
  }

  row.append(installed, latest);
  if (controls.childElementCount > 0) row.append(controls);
  return row;
}

export function updatesScreen(updates: UpdateSummary, actions: UpdateActions, checking = false, installing = false): HTMLElement {
  const operationBusy = installing || actions.patchBusy === true || actions.installedUpdateBusy === true || actions.modUpgradeBusy === true || actions.hotpatchBusy === true || actions.modUpdateBusy === true || actions.ingameQolBusy === true;
  const page = element("div", "screen-stack updates-screen");
  const heading = element("div", "updates-heading");
  const check = actionButton(checking ? "Checking…" : "Check for updates", actions.checkAgain, "quiet");
  check.disabled = checking || operationBusy;
  heading.append(screenIntro("", "Updates", ""), check);
  page.append(heading);
  const selected = selectedUpdateCopy(updates.managedCopies, actions.installedUpdateInstallId ?? actions.patchInstallId ?? actions.installedUpdatePlan?.installId ?? actions.patches?.installId);
  // Comparing is read-only and may be superseded; mutations and patch operations
  // keep the selector locked until their result has been recorded.
  page.append(installationSelection(updates.managedCopies, selected, actions, installing || actions.patchBusy === true || actions.modUpgradeBusy === true || actions.hotpatchBusy === true || actions.modUpdateBusy === true || actions.ingameQolBusy === true));
  const gameSections = element("div", "update-game-sections");
  const selectedCopies = selected ? [selected] : [];
  if (selected && actions.customized) {
    gameSections.append(element("p", "manual-mod-warning", flavor.text.customizedUpdatesNote));
  }
  if (selected && flavor.features.hotpatches && actions.onCheckHotpatch !== undefined) {
    gameSections.append(hotpatchSection(selected, actions, installing || actions.installedUpdateBusy === true || actions.modUpdateBusy === true));
  }
  // Whole-mod updates wait for every other game operation, including legacy recovery.
  if (selected && actions.onCheckModUpdate !== undefined) {
    for (const offer of flavor.modUpdates) {
      gameSections.append(modUpdateSection(selected, offer, actions, installing || actions.installedUpdateBusy === true || actions.patchBusy === true || actions.modUpgradeBusy === true || actions.hotpatchBusy === true));
    }
  }
  // Whole-mod updates wait for every other game operation, and those wait for them.
  if (selected && !actions.customized && actions.onCheckInstalledUpdate !== undefined) {
    gameSections.append(installedUpdateSection(selectedCopies, actions, installing || actions.patchBusy === true || actions.hotpatchBusy === true || actions.modUpdateBusy === true, true));
  }
  if (selected && !actions.customized && flavor.features.installPatches && actions.onCheckPatches !== undefined) {
    gameSections.append(installPatchesSection(selectedCopies, actions, installing || actions.installedUpdateBusy === true || actions.modUpgradeBusy === true || actions.hotpatchBusy === true || actions.modUpdateBusy === true, true));
  }

  const versions = element("section", "update-versions");
  versions.setAttribute("aria-label", "Installed and available versions");
  const appNotes = element("div", "update-changelog");
  appNotes.append(element("h3", undefined, "What's new"), element("p", undefined, updates.application.releaseNotes ?? "No changelog was included with this update."));
  const appVersion = updates.application.availableVersion;
  versions.append(versionRow(`${flavor.shortName} app`, updates.application.currentVersion, appVersion, updates.application.state, appNotes,
    flavor.features.appUpdates && updates.application.state === "available" && appVersion !== null
      ? actionButton(`Update ${flavor.shortName} app`, () => actions.installApplication(appVersion), "primary compact")
      : undefined,
    updates.application.state === "available" ? "Updates the installer and launcher, not your game files." : undefined));

  const recipeNotes = element("div", "update-changelog");
  recipeNotes.append(element("h3", undefined, "What's new"));
  for (const change of updates.recipe.changes) {
    const item = element("div", "update-change");
    item.append(element("h4", undefined, change.title), element("p", undefined, change.summary));
    if (change.conditionNote !== null) item.append(element("p", "fixture-note", change.conditionNote));
    recipeNotes.append(item);
  }
  if (updates.recipe.changes.length === 0) recipeNotes.append(element("p", undefined, "No changelog was included with this update."));
  const localCollectionAvailable = updates.recipe.state === "up-to-date" && selected?.state === "update-available";
  const recipeVersion = localCollectionAvailable ? updates.recipe.currentVersion : updates.recipe.availableVersion;
  const recipeState = localCollectionAvailable ? "local-available" : updates.recipe.state;
  versions.append(versionRow("Collection", updates.recipe.currentVersion, recipeVersion, recipeState, recipeNotes,
    (updates.recipe.state === "available" || localCollectionAvailable) && recipeVersion !== null
      ? actionButton("Create updated installation", () => actions.buildUpdatedCopy(recipeVersion), "quiet compact")
      : undefined,
    updates.recipe.state === "requires-app"
      ? `For your next playthrough. Included with the ${flavor.shortName} app update; your current game stays unchanged.`
      : updates.recipe.state === "available" && updates.recipe.disposition === "deferred-for-next-playthrough"
        ? "For your next playthrough"
        : localCollectionAvailable ? "Creates a separate game. Your selected installation stays unchanged." : undefined,
    `Included in ${flavor.shortName}`));
  if (flavor.features.radar && updates.radar !== undefined) {
    const radar = updates.radar;
    const notes = element("div", "update-changelog");
    notes.append(element("h3", undefined, "What's new"), element("p", undefined, radar.releaseNotes ?? "No changelog was included with this release."));
    const currentVersion = actions.radarVersion !== undefined ? actions.radarVersion : radar.currentVersion;
    const state = radar.state === "offline" ? "offline" : currentVersion === null ? "not-installed" : currentVersion === radar.availableVersion ? "up-to-date" : radar.state;
    const overlay = versionRow("BG Radar Overlay", currentVersion, radar.availableVersion, state, notes,
      selected && selected.state !== "stale" && actions.installRadar !== undefined && radar.availableVersion !== null && state !== "up-to-date" && state !== "offline"
        ? actionButton(currentVersion === null ? "Install overlay" : "Update overlay", actions.installRadar, "quiet compact")
        : undefined);
    overlay.classList.add("update-overlay");
    if (selected && selected.state !== "stale") gameSections.append(overlay);
    if (actions.installationName !== undefined) {
      notes.append(element("p", "update-note", `Installs into ${actions.installationName}.`));
    }
  }
  if (selected && selected.state !== "stale" && actions.onInstallIngameQol !== undefined) {
    gameSections.append(ingameQolSection(selected, actions, operationBusy));
  }
  if (operationBusy) {
    for (const container of [versions, gameSections.querySelector(".update-overlay"), gameSections.querySelector(".update-qol")]) {
      container?.querySelectorAll<HTMLButtonElement>("button").forEach((button) => { button.disabled = true; });
    }
  }
  if (gameSections.childElementCount > 0) page.append(gameSections);
  page.append(element("h2", "update-global-heading", "Installer and collection"), versions);
  if (updates.recipe.state === "available" && updates.recipe.disposition !== "deferred-for-next-playthrough") {
    page.append(element("p", "update-note", "Collection updates create a new installation. Open the changelog for save compatibility."));
  }
  if (flavor.features.radar && updates.radar !== undefined && actions.installRadar === undefined) {
    page.append(element("p", "update-note", "Select a completed, available game installation to add BG Radar Overlay."));
  }

  const checkStatus = element("p", "update-note");
  checkStatus.setAttribute("role", "status");
  checkStatus.textContent = installing ? "Installing the update…"
    : checking ? "Checking for updates…"
    : updates.networkState === "unconfigured" ? "Online updates aren't enabled in this version yet."
    : updates.networkState === "offline" ? "Could not connect. Try checking again when you're online."
    : updates.checkedAt === null ? "Not checked yet." : `Last checked: ${new Date(updates.checkedAt).toLocaleString()}`;
  page.append(checkStatus);
  if (["offline", "invalid", "replayed"].includes(updates.application.state) || ["offline", "invalid", "replayed"].includes(updates.recipe.state)) {
    const details = element("details", "update-diagnostics");
    details.append(element("summary", undefined, "Check details"));
    for (const result of [updates.application, updates.recipe]) {
      if (["offline", "invalid", "replayed"].includes(result.state)) details.append(element("p", undefined, result.detail));
    }
    page.append(details);
  }
  return page;
}

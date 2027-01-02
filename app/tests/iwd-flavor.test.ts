// @vitest-environment jsdom

import { fireEvent, getByRole, queryByRole, waitFor } from "@testing-library/dom";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { ManagedInstallation, ManualCheckpointStatus, UpdateSummary } from "../src/contracts";
import { FLAVORS } from "../src/flavors";

/**
 * Baldur's Gate words that must never appear on a screen of the IWD build. BG Radar Overlay keeps
 * its own name; the pattern catches only the games and the BG app.
 */
const BG_WORDS = /Baldur|BG1|BG2|CEBG|Dragonspear|EET/;

/** Loads the frontend as `vite --mode iwd` builds it. */
async function iwd() {
  vi.stubEnv("MODE", "iwd");
  vi.resetModules();
  const [app, backend, flavor, state, games, review, loading, removal, manualCheckpoints] = await Promise.all([
    import("../src/app"),
    import("../src/backend"),
    import("../src/flavor"),
    import("../src/state"),
    import("../src/screens/games"),
    import("../src/screens/review"),
    import("../src/screens/loading"),
    import("../src/components/installation-removal"),
    import("../src/components/manual-checkpoints"),
  ]);
  expect(flavor.flavor.id).toBe("iwd");
  return { ...app, ...backend, ...flavor, ...state, ...games, ...review, ...loading, ...removal, ...manualCheckpoints };
}

/** A pause option as the native bridge reports it for the one IWD game, which uses slot bg2. */
const IWD_PAUSE_OPTION = { runId: "eeex-main", component: 0, modId: "eeex", modLabel: "EEex", componentLabel: "Core", phase: "main", target: "bg2", unavailableReason: null } as const;

/** A paused IWD installation as the native bridge reports it, with one manual addition to review. */
function iwdPausedCheckpoint(): ManualCheckpointStatus {
  return {
    checkpointId: "manual-1", target: "bg2", targetPath: "D:\\Games\\Chriz Easy IWD\\game",
    after: IWD_PAUSE_OPTION, next: { ...IWD_PAUSE_OPTION, runId: "scs-main", modId: "stratagems", modLabel: "SCS", componentLabel: "Smarter mages" },
    additions: [{ tp2: "mymod/setup-mymod.tp2", component: 0, language: 0, description: "My mod" }],
    diagnostics: [], reviewToken: "token", customized: false,
  };
}

/** Loads the default (BG) build, regardless of earlier stubs. */
async function bg() {
  vi.stubEnv("MODE", "test");
  vi.resetModules();
  const [app, backend, flavor] = await Promise.all([import("../src/app"), import("../src/backend"), import("../src/flavor")]);
  expect(flavor.flavor.id).toBe("bg");
  return { ...app, ...backend, ...flavor };
}

function rootElement(): HTMLElement {
  const root = document.createElement("div");
  document.body.append(root);
  return root;
}

/** Visible text plus every attribute a player can perceive through assistive technology. */
function perceivable(node: Element): string {
  const parts = [node.textContent ?? ""];
  for (const element of node.querySelectorAll("*")) {
    for (const name of ["aria-label", "title", "placeholder", "alt"]) {
      const value = element.getAttribute(name);
      if (value) parts.push(value);
    }
    if (element instanceof HTMLInputElement) parts.push(element.value);
  }
  return parts.join("\n");
}

function expectNoBgWords(node: Element, screen: string): void {
  const text = perceivable(node);
  const match = BG_WORDS.exec(text);
  expect(match === null ? null : `${screen}: "${match[0]}" in …${text.slice(Math.max(0, match.index - 60), match.index + 60)}…`).toBeNull();
}

function installation(overrides: Partial<ManagedInstallation> = {}): ManagedInstallation {
  return {
    id: "iwd-install", name: "Chriz Easy IWD", path: "D:\\Games\\Chriz Easy IWD", status: "Ready to play",
    receiptPath: "D:\\Games\\Chriz Easy IWD\\install-receipt.json", launchPath: "D:\\Games\\Chriz Easy IWD\\InfinityLoader.exe",
    completedAtMillis: 1, available: true, resumable: false, recipeVersion: "2026.10",
    radarVersion: "1.2.0",
    consistency: {
      state: "matches", detail: "All recorded mods are present.", componentCount: 2, modCount: 2,
      components: [
        { target: "BG2", tp2: "EEex/EEex.tp2", component: 0, title: "EEex", version: "1.3.1", status: "installed" },
        { target: "BG2", tp2: "buffbot/setup-buffbot.tp2", component: 0, title: "Quick buffs", version: "1.0", status: "installed" },
      ],
    },
    ...overrides,
  };
}

/** An update summary that offers every extra; the IWD build shows its own app update and the overlay's. */
function updatesWithBgExtras(): UpdateSummary {
  return {
    checkedAt: null,
    networkState: "unconfigured",
    application: { state: "available", currentVersion: "0.1.0-alpha.1", availableVersion: "0.1.0-alpha.2", detail: "Available." },
    recipe: { state: "unavailable", currentVersion: "bundled", availableVersion: null, disposition: "unknown-applicability", detail: "No channel.", changes: [] },
    managedCopies: [{ installId: "iwd-install", name: "Chriz Easy IWD", path: "D:\\Games\\Chriz Easy IWD", installedRecipeVersion: "2026.10", state: "unknown", detail: "No channel." }],
    radar: { state: "available", currentVersion: "1.2.0", availableVersion: "1.3.0", detail: "Overlay update." },
  };
}

/** Steps the fixture build through every state to completion, recording each screen. */
async function finishFixtureBuild(root: HTMLElement, record: (step: string) => void = () => undefined): Promise<void> {
  await waitFor(() => expect(getByRole(root, "heading", { name: "Installation progress" })).toBeTruthy());
  for (const action of ["I added the archive", "Keep waiting", "Retry failed step", "Finish fixture build"]) {
    record(action);
    fireEvent.click(getByRole(root, "button", { name: action }));
    if (action !== "Finish fixture build") await waitFor(() => expect(queryByRole(root, "button", { name: action })).toBeNull());
  }
  await waitFor(() => expect(getByRole(root, "heading", { level: 1, name: "Ready to play" })).toBeTruthy());
}

afterEach(() => {
  document.body.replaceChildren();
  try { window.localStorage.clear(); } catch { /* optional */ }
  vi.restoreAllMocks();
  vi.unstubAllEnvs();
  vi.resetModules();
});

describe("Chriz Easy IWD build flavor", () => {
  it("switches to one Icewind Dale source in slot bg2", async () => {
    const { flavor, sourceSlots } = await iwd();
    expect(flavor.productName).toBe("Chriz Easy IWD");
    expect(flavor.sources).toEqual([{ slot: "bg2", role: "iwdee", label: "Icewind Dale: Enhanced Edition", name: "Icewind Dale: Enhanced Edition", reviewLabel: "Game source" }]);
    expect(sourceSlots).toEqual(["bg2"]);
    expect(flavor.features).toEqual({ radar: true, installPatches: false, modUpgrades: false, hotpatches: true, manualPauses: true, appUpdates: true, buffBotTip: true, radarTip: true, randomiserConfigurator: false });
    expect(flavor.modUpdates).toEqual([{ modId: "buffbot", title: "BuffBot" }]);
  });

  it("shows exactly one source card and installs with an empty bg1 candidate", async () => {
    const { mountApp, FixtureBackend } = await iwd();
    const backend = new FixtureBackend();
    const discovery = await backend.discoverGames();
    expect(discovery.bg1Candidates).toEqual([]);
    expect(discovery.selectedBg1Id).toBe("");
    const freeze = vi.spyOn(backend, "freezeReview");
    const destination = vi.spyOn(backend, "inspectDestination");
    const choose = vi.spyOn(backend, "chooseGameFolder");
    const root = rootElement();
    await mountApp(root, backend);

    expect(getByRole(root, "heading", { name: "Install Chriz Easy IWD" })).toBeTruthy();
    const cards = root.querySelectorAll<HTMLElement>(".source-card");
    expect(cards).toHaveLength(1);
    expect(cards[0].dataset.source).toBe("bg2");
    expect(cards[0].querySelector(".source-title")?.textContent).toBe("Icewind Dale: Enhanced Edition");
    // A recipe without feature groups, like this one, shows no main choices.
    expect(root.querySelector(".main-choices")).toBeNull();
    expect(destination).toHaveBeenCalled();
    for (const call of destination.mock.calls) expect(call.slice(1)).toEqual(["", "iwd-fresh"]);

    fireEvent.click(getByRole(root, "button", { name: "Change Icewind Dale: Enhanced Edition source" }));
    await waitFor(() => expect(choose).toHaveBeenCalledWith("iwdee"));
    // The browsed fixture folder is not clean; choose the found copy again.
    const select = await waitFor(() => getByRole(root, "combobox", { name: "Icewind Dale: Enhanced Edition source" }));
    expect(root.querySelectorAll(".source-card")).toHaveLength(1);
    fireEvent.change(select, { target: { value: "iwd-fresh" } });
    await waitFor(() => expect((getByRole(root, "button", { name: "Install Chriz Easy IWD" }) as HTMLButtonElement).disabled).toBe(false));

    fireEvent.click(getByRole(root, "button", { name: "Install Chriz Easy IWD" }));
    await waitFor(() => expect(freeze).toHaveBeenCalledTimes(1));
    const [name, , path, bg1, bg2] = freeze.mock.calls[0];
    expect([name, path, bg1, bg2]).toEqual(["Chriz Easy IWD", "C:\\Users\\Player\\Games\\Chriz Easy IWD", "", "iwd-fresh"]);
  });

  it("restores a saved IWD source with the iwdee role and keeps the draft's bg1 empty", async () => {
    const { mountApp, FixtureBackend } = await iwd();
    const { SETUP_DRAFT_STORAGE_KEY, loadSetupDraft } = await import("../src/setup-draft");
    const backend = new FixtureBackend();
    vi.spyOn(backend, "getStatus").mockResolvedValue({ ...(await backend.getStatus()), mode: "native" });
    vi.spyOn(backend, "listManagedInstallations").mockResolvedValue([]);
    const inspect = vi.spyOn(backend, "inspectGamePath");
    window.localStorage.setItem(SETUP_DRAFT_STORAGE_KEY, JSON.stringify({
      version: 1, recipeVersion: "2026.09-fixture", profileId: null, installationName: "Frost run",
      destinationPath: "D:\\Frost run", destinationAutomatic: false, sourcePaths: { bg1: null, bg2: "C:\\Fixture\\IWDEE" },
      selection: { platform: "windows", features: {}, inputs: {} }, createDesktopShortcut: true,
    }));
    const root = rootElement();
    await mountApp(root, backend);
    expect(inspect.mock.calls).toEqual([["iwdee", "C:\\Fixture\\IWDEE"]]);
    const saved = loadSetupDraft(await backend.getStatus().then(status => ({ ...status, mode: "native" as const })));
    expect(saved.draft?.sourcePaths).toEqual({ bg1: null, bg2: "C:\\Fixture\\IWDEE" });
  });

  it("offers Radar, the BuffBot tip and app updates, but no game fixes or mod upgrades", async () => {
    const { mountApp, FixtureBackend } = await iwd();
    const backend = new FixtureBackend({ managedInstallations: [installation()] });
    vi.spyOn(backend, "getUpdates").mockResolvedValue(updatesWithBgExtras());
    const upgrade = vi.spyOn(backend, "inspectModUpgrade");
    const patches = vi.spyOn(backend, "inspectInstallPatches");
    const radar = vi.spyOn(backend, "installRadar");
    const launch = vi.spyOn(backend, "launchInstall");
    const root = rootElement();
    const app = await mountApp(root, backend);

    const startRadar = root.querySelector<HTMLInputElement>("#start-radar");
    expect(startRadar?.disabled).toBe(false);
    fireEvent.click(startRadar!);
    fireEvent.click(getByRole(root, "button", { name: "Play Chriz Easy IWD" }));
    await waitFor(() => expect(launch).toHaveBeenCalledWith("iwd-install", true));
    const tips = [...root.querySelectorAll(".first-play-guide li")].map(tip => tip.textContent);
    expect(tips).toHaveLength(4);
    expect(tips[1]).toBe("In game, press F11 to open BuffBot and choose the buffs you want automated.");
    expect(tips[2]).toContain("BG Radar Overlay 1.2.0 is installed.");
    expect(tips[3]).toContain("Ctrl+F12");

    await app.navigate("updates");
    expect(root.querySelector(".install-patches:not(.installed-update-plan)")).toBeNull();
    expect(queryByRole(root, "button", { name: "Check this installation" })).toBeNull();
    expect(getByRole(root, "button", { name: "Update Chriz Easy IWD app" })).toBeTruthy();
    fireEvent.click(getByRole(root, "button", { name: "Check installed mods" }));
    await waitFor(() => expect((getByRole(root, "button", { name: "Check installed mods" }) as HTMLButtonElement).disabled).toBe(false));
    expect(upgrade).not.toHaveBeenCalled();
    expect(patches).not.toHaveBeenCalled();
    fireEvent.click(getByRole(root, "button", { name: "Update overlay" }));
    await waitFor(() => expect(radar).toHaveBeenCalledWith("iwd-install"));
  });

  it("offers its own app update under Updates and installs it", async () => {
    const { mountApp, FixtureBackend } = await iwd();
    const backend = new FixtureBackend({ managedInstallations: [installation()] });
    vi.spyOn(backend, "getUpdates").mockResolvedValue({
      ...updatesWithBgExtras(),
      checkedAt: "2026-11-04T12:00:00Z",
      networkState: "online",
      application: {
        state: "available", currentVersion: "0.1.7", availableVersion: "0.1.8",
        detail: "A newer Chriz Easy IWD version is available.", releaseNotes: "Chriz Easy IWD 0.1.8: new fights.",
      },
      radar: undefined,
    });
    const install = vi.spyOn(backend, "installAppUpdate");
    const root = rootElement();
    const app = await mountApp(root, backend);
    await app.navigate("updates");
    expect(root.querySelector(".update-tooltip")?.textContent).toBe("New Chriz Easy IWD app update available.");
    expect(root.querySelector(".update-badge")).not.toBeNull();
    const row = [...root.querySelectorAll(".update-row")].find(item => item.querySelector("h2")?.textContent === "Chriz Easy IWD app");
    expect(row?.querySelector(".update-installed")?.textContent).toBe("Chriz Easy IWD appInstalled: 0.1.7Updates the installer and launcher, not your game files.");
    expect(row?.querySelector(".update-state")?.textContent).toBe("Update available");
    fireEvent.click(getByRole(root, "button", { name: "Chriz Easy IWD app 0.1.8 changelog" }));
    expect(row?.querySelector<HTMLElement>(".update-changelog")?.hidden).toBe(false);
    expect(row?.querySelector(".update-changelog")?.textContent).toBe("What's newChriz Easy IWD 0.1.8: new fights.");
    fireEvent.click(getByRole(root, "button", { name: "Update Chriz Easy IWD app" }));
    await waitFor(() => expect(install).toHaveBeenCalledTimes(1));
    expect(install.mock.calls[0][0]).toBe("0.1.8");
    await waitFor(() => expect(root.textContent).toContain("Restart Chriz Easy IWD to finish"));
    expect(root.textContent).toContain("Close and reopen Chriz Easy IWD to use the downloaded version.");
    expectNoBgWords(root, "app update");
  });

  it("offers a hotpatch under Updates, applies it and undoes it", async () => {
    const { mountApp, FixtureBackend } = await iwd();
    const backend = new FixtureBackend({ managedInstallations: [installation()] });
    vi.spyOn(backend, "getUpdates").mockResolvedValue(updatesWithBgExtras());
    const apply = vi.spyOn(backend, "applyHotpatch");
    const restore = vi.spyOn(backend, "restoreHotpatch");
    const root = rootElement();
    const app = await mountApp(root, backend);
    await app.navigate("updates");
    expect(root.querySelector(".hotpatch-section")?.textContent).toContain("Not checked yet");
    fireEvent.click(getByRole(root, "button", { name: "Check for a hotpatch" }));
    await waitFor(() => expect(getByRole(root, "button", { name: "Apply hotpatch" })).toBeTruthy());
    expect(root.querySelector(".hotpatch-changelog")?.textContent).toContain("Belhifet");
    fireEvent.click(getByRole(root, "button", { name: "Apply hotpatch" }));
    await waitFor(() => expect(apply).toHaveBeenCalledWith("iwd-install", "fixture-hotpatch-iwd-install", true, false, expect.any(Function)));
    await waitFor(() => expect(getByRole(root, "button", { name: "Undo Belhifet fight" })).toBeTruthy());
    expect(root.querySelector(".hotpatch-history")?.textContent).toBe("Applied hotpatches: Belhifet fight");
    fireEvent.click(getByRole(root, "button", { name: "Undo Belhifet fight" }));
    await waitFor(() => expect(restore).toHaveBeenCalledWith("iwd-install", true, expect.any(Function)));
    await waitFor(() => expect(getByRole(root, "button", { name: "Apply hotpatch" })).toBeTruthy());
    expectNoBgWords(root, "hotpatch updates");
  });

  it("offers the BuffBot update below the hotpatch, updates and undoes it", async () => {
    const { mountApp, FixtureBackend } = await iwd();
    const backend = new FixtureBackend({ managedInstallations: [installation()] });
    vi.spyOn(backend, "getUpdates").mockResolvedValue(updatesWithBgExtras());
    const inspect = vi.spyOn(backend, "inspectModUpdate");
    const apply = vi.spyOn(backend, "applyModUpdate");
    const restore = vi.spyOn(backend, "restoreModUpdate");
    const root = rootElement();
    const app = await mountApp(root, backend);
    await app.navigate("updates");
    const card = () => root.querySelector<HTMLElement>(".mod-update-section")!;
    expect(root.querySelector(".hotpatch-section")?.nextElementSibling).toBe(card());
    expect(card().textContent).toContain("Not checked yet. Your game stays unchanged until you choose Update.");
    expect(inspect).not.toHaveBeenCalled();
    fireEvent.click(getByRole(root, "button", { name: "Check for a BuffBot update" }));
    await waitFor(() => expect(getByRole(root, "button", { name: "Update BuffBot" })).toBeTruthy());
    expect(inspect).toHaveBeenCalledWith("iwd-install", "buffbot");
    expect(card().textContent).toContain("Installed: 1.12.6");
    fireEvent.click(getByRole(root, "button", { name: "Update BuffBot" }));
    await waitFor(() => expect(apply).toHaveBeenCalledWith("iwd-install", "buffbot", "fixture-mod-update-iwd-install-buffbot", true, false, expect.any(Function)));
    await waitFor(() => expect(getByRole(root, "button", { name: "Undo BuffBot 1.16.0" })).toBeTruthy());
    expect(card().textContent).toContain("Up to date");
    expect(root.textContent).toContain("BuffBot updated");
    fireEvent.click(getByRole(root, "button", { name: "Undo BuffBot 1.16.0" }));
    await waitFor(() => expect(restore).toHaveBeenCalledWith("iwd-install", "buffbot", true, expect.any(Function)));
    await waitFor(() => expect(getByRole(root, "button", { name: "Update BuffBot" })).toBeTruthy());
    expect(root.textContent).toContain("BuffBot update undone");
    expectNoBgWords(root, "BuffBot update");
  });

  it("never runs a hotpatch and a BuffBot update at once", async () => {
    const { mountApp, FixtureBackend } = await iwd();
    const backend = new FixtureBackend({ managedInstallations: [installation()] });
    vi.spyOn(backend, "getUpdates").mockResolvedValue(updatesWithBgExtras());
    let releaseHotpatch: () => void = () => undefined;
    const applyHotpatch = backend.applyHotpatch.bind(backend);
    vi.spyOn(backend, "applyHotpatch").mockImplementation(async (...args) => {
      await new Promise<void>(resolve => { releaseHotpatch = resolve; });
      return applyHotpatch(...args);
    });
    let releaseUpdate: () => void = () => undefined;
    const applyModUpdate = backend.applyModUpdate.bind(backend);
    vi.spyOn(backend, "applyModUpdate").mockImplementation(async (...args) => {
      await new Promise<void>(resolve => { releaseUpdate = resolve; });
      return applyModUpdate(...args);
    });
    const inspectModUpdate = vi.spyOn(backend, "inspectModUpdate");
    const inspectHotpatch = vi.spyOn(backend, "inspectHotpatch");
    const root = rootElement();
    const app = await mountApp(root, backend);
    await app.navigate("updates");
    const button = (name: string) => getByRole(root, "button", { name }) as HTMLButtonElement;

    fireEvent.click(button("Check for a hotpatch"));
    await waitFor(() => expect(button("Apply hotpatch").disabled).toBe(false));
    fireEvent.click(button("Apply hotpatch"));
    await waitFor(() => expect(root.querySelector(".hotpatch-section")?.getAttribute("aria-busy")).toBe("true"));
    expect(button("Check for a BuffBot update").disabled).toBe(true);
    fireEvent.click(button("Check for a BuffBot update"));
    expect(inspectModUpdate).not.toHaveBeenCalled();
    releaseHotpatch();
    await waitFor(() => expect(button("Check for a BuffBot update").disabled).toBe(false));

    fireEvent.click(button("Check for a BuffBot update"));
    await waitFor(() => expect(button("Update BuffBot").disabled).toBe(false));
    inspectHotpatch.mockClear();
    fireEvent.click(button("Update BuffBot"));
    await waitFor(() => expect(root.querySelector(".mod-update-section")?.getAttribute("aria-busy")).toBe("true"));
    expect(root.querySelector(".mod-update-section .patch-progress")?.textContent).toBe("Checking, backing up, updating or restoring… Keep the app open and the game closed.");
    expect(button("Check for a hotpatch").disabled).toBe(true);
    fireEvent.click(button("Check for a hotpatch"));
    expect(inspectHotpatch).not.toHaveBeenCalled();
    releaseUpdate();
    await waitFor(() => expect(button("Check for a hotpatch").disabled).toBe(false));
  });

  it("asks for a new check of the other kind after a hotpatch or BuffBot change", async () => {
    const { mountApp, FixtureBackend } = await iwd();
    const backend = new FixtureBackend({ managedInstallations: [installation()] });
    vi.spyOn(backend, "getUpdates").mockResolvedValue(updatesWithBgExtras());
    const root = rootElement();
    const app = await mountApp(root, backend);
    await app.navigate("updates");
    const hotpatch = () => root.querySelector(".hotpatch-section")!;
    const card = () => root.querySelector(".mod-update-section")!;

    fireEvent.click(getByRole(root, "button", { name: "Check for a hotpatch" }));
    await waitFor(() => expect(getByRole(root, "button", { name: "Apply hotpatch" })).toBeTruthy());
    fireEvent.click(getByRole(root, "button", { name: "Check for a BuffBot update" }));
    await waitFor(() => expect(getByRole(root, "button", { name: "Update BuffBot" })).toBeTruthy());
    fireEvent.click(getByRole(root, "button", { name: "Update BuffBot" }));
    await waitFor(() => expect(getByRole(root, "button", { name: "Undo BuffBot 1.16.0" })).toBeTruthy());
    // The hotpatch result was checked before the update; it is gone, never a stale Undo or Apply.
    expect(hotpatch().textContent).toContain("Not checked yet");
    expect(queryByRole(root, "button", { name: "Apply hotpatch" })).toBeNull();

    fireEvent.click(getByRole(root, "button", { name: "Check for a hotpatch" }));
    await waitFor(() => expect(getByRole(root, "button", { name: "Apply hotpatch" })).toBeTruthy());
    fireEvent.click(getByRole(root, "button", { name: "Apply hotpatch" }));
    await waitFor(() => expect(getByRole(root, "button", { name: "Undo Belhifet fight" })).toBeTruthy());
    expect(card().textContent).toContain("Not checked yet");
    expect(queryByRole(root, "button", { name: "Undo BuffBot 1.16.0" })).toBeNull();
  });

  it("adds BG Radar Overlay after an installation completes", async () => {
    const { mountApp, FixtureBackend } = await iwd();
    const backend = new FixtureBackend();
    const radar = vi.spyOn(backend, "installRadar");
    const root = rootElement();
    await mountApp(root, backend);
    fireEvent.click(getByRole(root, "button", { name: "Install Chriz Easy IWD" }));
    await finishFixtureBuild(root);
    await waitFor(() => expect(radar).toHaveBeenCalledWith("fixture-install"));
    expect(radar).toHaveBeenCalledTimes(1);
  });

  it("reports to its own repository, in its own words", async () => {
    const { mountApp, FixtureBackend } = await iwd();
    const backend = new FixtureBackend({ managedInstallations: [installation()] });
    const issue = vi.spyOn(backend, "openReportIssue");
    const root = rootElement();
    await mountApp(root, backend);
    fireEvent.click(getByRole(root, "button", { name: "Feedback" }));
    const dialog = getByRole(root, "dialog", { name: "Report a problem or send feedback" });
    await waitFor(() => expect(dialog.querySelector("#report-details")?.textContent).toContain("App: Chriz Easy IWD"));
    expect(dialog.textContent).toContain("Opens github.com/Chrizhermann/chriz-easy-iwd in your browser.");
    expect(dialog.textContent).toContain("paste it in ChrizFader's Discord, channel #mod-feedback.");
    expectNoBgWords(dialog, "report dialog");
    fireEvent.click(getByRole(dialog, "button", { name: "Open GitHub issue" }));
    await waitFor(() => expect(issue).toHaveBeenCalledTimes(1));
    expect(issue.mock.calls[0]![1]).toContain("Details from Chriz Easy IWD:");
  });

  it("pauses for manual mods in the one game folder without naming BG1 or BG2", async () => {
    const m = await iwd();
    const backend = new m.FixtureBackend();
    const evaluate = backend.evaluateBuild.bind(backend);
    vi.spyOn(backend, "evaluateBuild").mockImplementation(async (selection) => ({ ...(await evaluate(selection)), manualCheckpointOptions: [IWD_PAUSE_OPTION] }));
    const freeze = vi.spyOn(backend, "freezeReview");
    const root = rootElement();
    const app = await m.mountApp(root, backend);
    await app.navigate("setup");
    const editor = root.querySelector<HTMLDetailsElement>(".manual-breakpoints");
    expect(editor).not.toBeNull();
    editor!.open = true;
    expect(getByRole(root, "searchbox", { name: "Find a selected component" }).getAttribute("placeholder")).toBe("Mod, component or phase");
    const choice = getByRole(root, "combobox", { name: "Pause after" }) as HTMLSelectElement;
    expect([...choice.options].map(option => option.textContent)).toEqual(["EEex: Core (0) · Install the collection"]);
    expect(editor!.textContent).toContain("use the displayed managed game folder, never your original game");
    expectNoBgWords(editor!, "manual pauses");

    fireEvent.click(getByRole(root, "button", { name: "Add pause" }));
    await waitFor(() => expect(root.querySelector(".manual-breakpoint-row")?.textContent).toBe("EEex: Core (0)Install the collectionRemove"));
    await app.navigate("welcome");
    await waitFor(() => expect((getByRole(root, "button", { name: "Install Chriz Easy IWD" }) as HTMLButtonElement).disabled).toBe(false));
    fireEvent.click(getByRole(root, "button", { name: "Install Chriz Easy IWD" }));
    await waitFor(() => expect(freeze).toHaveBeenCalledTimes(1));
    expect(freeze.mock.calls[0][5]).toEqual([{ runId: "eeex-main", component: 0 }]);
  });

  it("names the managed game folder and this app at a manual-mod pause", async () => {
    const m = await iwd();
    const actions = { status: iwdPausedCheckpoint(), busy: false, openFolder: () => undefined, reload: () => undefined, check: () => undefined, continueUnchanged: () => undefined, accept: () => undefined };
    const panel = m.manualCheckpointPanel(actions);
    expect(panel.querySelector("p")?.textContent).toBe("Install your additions in this managed game folder:");
    expect([...panel.querySelectorAll("dd")].map(value => value.textContent)).toEqual(["EEex: Core (0)", "SCS: Smarter mages (0)"]);
    expect(panel.textContent).toContain("You can close Chriz Easy IWD while paused.");
    expect(panel.textContent).toContain("Accepting records these additions. Game hotpatches and whole-mod updates remain available.");
    expectNoBgWords(panel, "manual pause panel");
  });

  it("keeps app updates, hotpatches and BuffBot updates after player additions", async () => {
    const m = await iwd();
    const backend = new m.FixtureBackend({ managedInstallations: [installation({ customized: true })] });
    const root = rootElement();
    const app = await m.mountApp(root, backend);
    expect(root.querySelector(".launcher-card .manual-mod-warning")?.textContent).toContain("Game hotpatches and whole-mod updates remain available.");
    await app.navigate("updates");
    expect(root.querySelector(".update-game-sections .manual-mod-warning")?.textContent).toContain("Game hotpatches and whole-mod updates remain available");
    expect(getByRole(root, "button", { name: "Check for a hotpatch" })).toBeTruthy();
    expect(getByRole(root, "button", { name: "Check for a BuffBot update" })).toBeTruthy();
    expect(queryByRole(root, "button", { name: "Check installed mods" })).toBeNull();
  });

  it("shows no Baldur's Gate words on any screen it can reach", async () => {
    const m = await iwd();
    const screens: Array<[string, Element]> = [];
    const snapshot = (name: string, root: Element): void => { screens.push([name, root.cloneNode(true) as Element]); };

    for (const stage of ["startup", "games", "setup"] as const) snapshot(`loading ${stage}`, m.loadingScreen(stage));
    snapshot("startup failure", m.startupFailureScreen(new Error("boom"), () => undefined));

    // First run: install, customize, build through every fixture state, then the launcher.
    const backend = new m.FixtureBackend();
    const root = rootElement();
    const app = await m.mountApp(root, backend);
    snapshot("install", root);
    await app.navigate("setup");
    snapshot("setup", root);
    await app.navigate("welcome");
    fireEvent.click(getByRole(root, "button", { name: "Install Chriz Easy IWD" }));
    await finishFixtureBuild(root, step => {
      root.querySelectorAll("details").forEach(details => { details.open = true; });
      snapshot(`build before ${step}`, root);
    });
    snapshot("home after install", root);
    document.body.replaceChildren();

    // A returning player: launcher with details, troubleshooting, Updates and removal.
    const returning = new m.FixtureBackend({ managedInstallations: [installation({ cirConfiguratorAvailable: true }), installation({ id: "second", name: "Second run", path: "D:\\Games\\Second run", radarVersion: null })] });
    vi.spyOn(returning, "getUpdates").mockResolvedValue(updatesWithBgExtras());
    const second = rootElement();
    const launcher = await m.mountApp(second, returning);
    expect(queryByRole(second, "button", { name: "Configure Item Randomiser" })).toBeNull();
    second.querySelectorAll("details").forEach(details => { details.open = true; });
    snapshot("home", second);
    fireEvent.click(getByRole(second, "button", { name: "Play Chriz Easy IWD" }));
    await waitFor(() => expect(second.querySelector(".shortcut-feedback")).not.toBeNull());
    snapshot("home after play", second);
    const troubleshooting = second.querySelector<HTMLDetailsElement>("details.troubleshooting")!;
    troubleshooting.open = true;
    troubleshooting.dispatchEvent(new Event("toggle"));
    await waitFor(() => expect(second.querySelector("#game-log")).not.toBeNull());
    snapshot("troubleshooting", second);
    fireEvent.click(getByRole(second, "button", { name: "Delete / remove installation…" }));
    await waitFor(() => expect(second.querySelector(".removal-dialog")).not.toBeNull());
    snapshot("removal dialog", second);
    fireEvent.click(getByRole(second, "button", { name: "Cancel" }));
    await launcher.navigate("updates");
    second.querySelectorAll("details").forEach(details => { details.open = true; });
    snapshot("updates", second);
    fireEvent.click(getByRole(second, "button", { name: "Check installed mods" }));
    await waitFor(() => expect(second.querySelector(".installed-mod-comparison")).not.toBeNull());
    snapshot("updates compared", second);
    snapshot("updates badge", second.querySelector(".update-nav-item")!);

    // Screens built from the same parts outside the main flow.
    const discovery = await returning.discoverGames();
    snapshot("games", m.gamesScreen(discovery, discovery.selectedBg1Id, discovery.selectedBg2Id, () => undefined, () => undefined, () => undefined, () => undefined));
    const evaluation = await returning.evaluateBuild({ platform: "windows", features: {}, inputs: {} });
    const destination = await returning.inspectDestination("D:\\Games\\Chriz Easy IWD", "", discovery.selectedBg2Id);
    snapshot("review", m.reviewScreen(evaluation, destination, discovery.bg2Candidates, () => undefined, () => undefined));
    snapshot("removal unlist", m.installationRemovalDialog({ installId: "x", displayName: "Chriz Easy IWD", managedRoot: "D:\\x", action: "unlist", reason: null, preservedSavePath: null, confirmationToken: "t" }, false, null, () => undefined, () => undefined));
    snapshot("manual pauses", m.manualBreakpointEditor({ options: [IWD_PAUSE_OPTION], selected: [IWD_PAUSE_OPTION], phaseTitles: { main: "Install the collection" }, open: true, onOpen: () => undefined, onChange: () => undefined }));
    snapshot("manual pause", m.manualCheckpointPanel({ status: iwdPausedCheckpoint(), busy: false, openFolder: () => undefined, reload: () => undefined, check: () => undefined, continueUnchanged: () => undefined, accept: () => undefined }));

    expect(screens.length).toBeGreaterThan(15);
    for (const [name, node] of screens) expectNoBgWords(node, name);
  });

  it("names the installation, folder and review rows after Icewind Dale", async () => {
    const m = await iwd();
    expect(m.initialState().installationName).toBe("Chriz Easy IWD");
    expect(m.initialState().selectedBg1Id).toBe("");
    const backend = new m.FixtureBackend();
    await expect(backend.getInstallationDefaults()).resolves.toEqual({ name: "Chriz Easy IWD", path: "C:\\Users\\Player\\Games\\Chriz Easy IWD" });
    const discovery = await backend.discoverGames();
    const evaluation = await backend.evaluateBuild({ platform: "windows", features: {}, inputs: {} });
    const review = m.reviewScreen(evaluation, await backend.inspectDestination("D:\\x", "", "iwd-fresh"), discovery.bg2Candidates, () => undefined, () => undefined);
    expect([...review.querySelectorAll("dt")].map(term => term.textContent)).toEqual(["Game source", "Install location", "Choices"]);
    expect(review.querySelector(".ledger li strong")?.textContent).toBe("Copy your game");
  });

  it("keeps app updates on the Updates screen before the first installation", async () => {
    const m = await iwd();
    const root = rootElement();
    const app = await m.mountApp(root, new m.FixtureBackend());
    await app.navigate("updates");
    const status = root.querySelector(".update-selection-status");
    expect(status?.textContent).toBe("No game installation yet. App updates are still available below.");
  });

  it("uses its own product name for empty names and numbers duplicates", async () => {
    await iwd();
    const { savedInstallationName, installationNameNote } = await import("../src/components/installation-name");
    const copies = [{ installId: "iwd-install", name: "Chriz Easy IWD" }];
    for (const empty of ["", " ", ".", "..", " ... ", "\u0001"]) {
      expect(savedInstallationName(empty, [])).toBe("Chriz Easy IWD");
      expect(savedInstallationName(empty, copies)).toBe("Chriz Easy IWD (2)");
      expect(savedInstallationName(empty, copies, "iwd-install")).toBe("Chriz Easy IWD");
      expect(installationNameNote(empty, [])).toBe("Will be saved as “Chriz Easy IWD”.");
    }
  });
});

describe("startup with a backend for another collection", () => {
  it("fails in the IWD build when the backend serves the Baldur's Gate collection", async () => {
    const { mountApp, FixtureBackend } = await iwd();
    const backend = new FixtureBackend();
    const { collection: _ignored, ...bgStatus } = await backend.getStatus();
    vi.spyOn(backend, "getStatus").mockResolvedValue(bgStatus);
    const discover = vi.spyOn(backend, "discoverGames");
    const root = rootElement();
    await expect(mountApp(root, backend)).rejects.toThrow("Chriz Easy IWD can't use the game collection it was started with.");
    const alert = getByRole(root, "alert");
    expect(alert.textContent).toContain("Chriz Easy IWD couldn't finish getting ready");
    expect(alert.textContent).toContain("Reinstall Chriz Easy IWD");
    expect(discover).not.toHaveBeenCalled();
    expect(queryByRole(root, "button", { name: "Install Chriz Easy IWD" })).toBeNull();
  });

  it("fails in the IWD build when the backend serves another standalone collection", async () => {
    const { mountApp, FixtureBackend } = await iwd();
    const backend = new FixtureBackend();
    const status = await backend.getStatus();
    vi.spyOn(backend, "getStatus").mockResolvedValue({ ...status, collection: { ...status.collection!, flavor: "pst" } });
    const root = rootElement();
    await expect(mountApp(root, backend)).rejects.toThrow("can't use the game collection");
    expect(getByRole(root, "alert").textContent).toContain("backend serves the pst collection");
  });

  it("fails in the IWD build when the collection reports other game sources", async () => {
    const { mountApp, FixtureBackend } = await iwd();
    const backend = new FixtureBackend();
    const status = await backend.getStatus();
    vi.spyOn(backend, "getStatus").mockResolvedValue({ ...status, collection: { ...status.collection!, sources: [{ slot: "bg1", role: "iwdee", label: "Icewind Dale: Enhanced Edition" }] } });
    const root = rootElement();
    await expect(mountApp(root, backend)).rejects.toThrow("can't use the game collection");
  });

  it("fails in the BG build when the backend serves a standalone collection", async () => {
    const { mountApp, FixtureBackend } = await bg();
    const backend = new FixtureBackend();
    vi.spyOn(backend, "getStatus").mockResolvedValue({
      ...(await backend.getStatus()),
      collection: { flavor: "iwd", game: "iwdee", productName: "Chriz Easy IWD", sources: [{ slot: "bg2", role: "iwdee", label: "Icewind Dale: Enhanced Edition" }] },
    });
    const root = rootElement();
    await expect(mountApp(root, backend)).rejects.toThrow("Chriz Easy BG can't use the game collection it was started with.");
    expect(getByRole(root, "alert").textContent).toContain("CEBG couldn't finish getting ready");
  });

  it("reads the collection from the native bootstrap and select_profile payloads", async () => {
    const { NativeBackend } = await iwd();
    const wire = {
      mode: "native", engine_version: "0.1.0", recipe_version: "2026.10", startup_install_id: null,
      collection: { flavor: "iwd", game: "iwdee", product_name: "Chriz Easy IWD", sources: [{ slot: "bg2", role: "iwdee", label: "Icewind Dale: Enhanced Edition" }] },
    };
    const backend = new NativeBackend(async () => wire);
    const expected = { flavor: "iwd", game: "iwdee", productName: "Chriz Easy IWD", sources: [{ slot: "bg2", role: "iwdee", label: "Icewind Dale: Enhanced Edition" }] };
    expect((await backend.getStatus()).collection).toEqual(expected);
    expect((await backend.selectProfile("chris-recommended")).collection).toEqual(expected);
    expect("collection" in await new NativeBackend(async () => ({ ...wire, collection: null })).getStatus()).toBe(false);
  });
});

describe("installation readiness by source slot", () => {
  it("needs only the slots a collection installs from", async () => {
    const { installationReadiness } = await iwd();
    const candidate = { id: "iwd", label: "IWD:EE", path: "C:\\IWD", storefront: "steam" as const, build: "2.7.3.0", freshness: "fresh" as const, eligible: true, findings: [] };
    const base = {
      starting: false, name: "Chriz Easy IWD", bg1: undefined, bg2: candidate,
      destination: { path: "D:\\IWD", safe: true, title: "Ready", detail: "" },
      evaluation: { view: { categories: [], controls: [] }, normalizedSelection: { platform: "windows", features: {}, inputs: {} }, findings: [], plan: { phases: [] }, selectedChoiceCount: 0 },
      evaluationPending: false,
    };
    expect(installationReadiness({ ...base, requiredSlots: ["bg2"] })).toBe(true);
    expect(installationReadiness({ ...base, requiredSlots: ["bg2"], bg2: { ...candidate, eligible: false } })).toBe(false);
    expect(installationReadiness({ ...base, requiredSlots: ["bg2"], bg2: undefined })).toBe(false);
    // Without a slot list both games stay required, as the BG app needs them.
    expect(installationReadiness(base)).toBe(false);
    expect(installationReadiness({ ...base, requiredSlots: [] })).toBe(false);
  });
});

describe("Baldur's Gate flavor", () => {
  it("is the default build and keeps today's words exactly", async () => {
    const { flavor } = await bg();
    expect(flavor.id).toBe("bg");
    for (const value of [flavor, FLAVORS.bg]) expect(value).toEqual({
      id: "bg",
      productName: "Chriz Easy BG",
      shortName: "CEBG",
      gameName: "Baldur's Gate",
      sources: [
        { slot: "bg1", role: "bgee_sod", label: "Baldur's Gate + Siege of Dragonspear", name: "Baldur's Gate", reviewLabel: "BG1 source" },
        { slot: "bg2", role: "bg2ee", label: "Baldur's Gate II", name: "Baldur's Gate II", reviewLabel: "BG2 source" },
      ],
      features: { radar: true, installPatches: true, modUpgrades: true, hotpatches: false, manualPauses: true, appUpdates: true, buffBotTip: true, radarTip: true, randomiserConfigurator: true },
      modUpdates: [
        { modId: "buffbot", title: "BuffBot" },
        {
          modId: "randomiser", title: "Chriz Item Randomiser",
          scope: "Fixes a crash before character creation in New Game with the randomiser. Keep your current shuffle and save. New randomised loot starts unidentified, shops sell identified goods and unknown items use plain pictures. No new run or reinstall is needed. Close the game first. Undo restores the previous scripts.",
        },
        {
          modId: "chriz-bg-modpack", title: "Unidentified item pictures",
          scope: "For games with Hide Unidentified Item Appearance. Use plain pictures by type in your current save, including outside randomised campaigns. No new run or reinstall is needed. Undo restores the previous scripts.",
        },
        {
          modId: "soa-party-xp", title: "SoA party XP",
          scope: "For games with the early party XP boost (695). In Shadows of Amn each extra living party member adds 70% to shared XP below 500,000 XP per character and 35% from there to 1,250,000. Only future awards change. Keep playing your save with no new run or reinstall. Close the game first. Undo restores the previous script.",
        },
        {
          modId: "infinity-chargen", title: "Character creation in Infinity UI++",
          scope: "For Baldur’s Gate with Infinity UI++ and Modpack component 705. Fixes the first portrait selection in Gender & Appearance. Continue your current save. No new run or reinstall is needed. Close the game first. Undo restores the previous script.",
        },
      ],
      report: { issuesLabel: "github.com/Chrizhermann/chriz-easy-bg", chatLabel: "ChrizFader's Discord", chatChannel: "#mod-feedback" },
      text: {
        lookingForGames: "Looking for your Baldur's Gate games…",
        preparingSetupDetail: "Checking your game folders and mod choices. Your original games stay unchanged.",
        gamesIntro: "Choose your original Baldur's Gate games. CEBG will check that they are ready to use.",
        installIntro: "Your games, with Chriz's recommended mods. Ready to install in a separate folder.",
        installSafetyNote: "Your original games stay unchanged. CEBG installs into this separate folder.",
        destinationPending: "The installer will verify that it is separate from both clean source games.",
        sourcesMissingTitle: "Choose both game sources",
        sourcesMissingDetail: "Use Change source for each missing game before CEBG checks this install location.",
        findingGamesAndSetup: "CEBG is finding your games and recommended setup.",
        findingOriginalGames: "CEBG is finding your original games.",
        removalKeepsSources: "Your original game sources and shared downloads stay untouched. Saves stored outside this folder are kept.",
        gameSettingsFailed: "Lefreut's interfaces need this update to offer the trilogy campaigns. Close the game, then use Play again to retry.",
        copyGamesPhase: "Copy your games",
        manualModsWarning: "Add your own mods at the pauses you choose. CEBG records accepted changes, and game updates remain available.",
        manualPauseFolderStep: "At the pause, use the displayed managed BG1 or BG2 folder, never either original game. Back up that folder before making changes: CEBG does not automatically create a full checkpoint backup. Keep the game closed and retain the manual installer’s backups and diagnostics.",
        manualPauseLimitsStep: "Only new WeiDU components are supported. Do not remove, reinstall or reorder managed components or edit WeiDU.log. BG1 changes after EET imports it will not enter the combined campaign.",
        manualAdditionsAcceptNote: "Accepting records these additions. Game hotpatches and whole-mod updates remain available.",
        customizedLauncherNote: "Customized — manual mods added. Game hotpatches and whole-mod updates remain available.",
        customizedUpdatesNote: "Customized — manual mods added. Game hotpatches and whole-mod updates remain available, with their usual backup and recovery checks.",
      },
    });
  });

  it("keeps the BG1 and BG2 labels of its manual-mod pauses", async () => {
    await bg();
    const { manualBreakpointEditor, manualCheckpointPanel } = await import("../src/components/manual-checkpoints");
    const option = { ...IWD_PAUSE_OPTION, target: "bg1" as const, phase: "bg1" };
    const editor = manualBreakpointEditor({ options: [option], selected: [], phaseTitles: { bg1: "Prepare Baldur's Gate" }, open: true, onOpen: () => undefined, onChange: () => undefined });
    expect(editor.querySelector("input")?.placeholder).toBe("Mod, component, phase or BG1 / BG2");
    expect(editor.querySelector("option")?.textContent).toBe("EEex: Core (0) · BG1 · Prepare Baldur's Gate");
    const panel = manualCheckpointPanel({ status: iwdPausedCheckpoint(), busy: false, openFolder: () => undefined, reload: () => undefined, check: () => undefined, continueUnchanged: () => undefined, accept: () => undefined });
    expect(panel.querySelector("p")?.textContent).toBe("Install your additions in this managed BG2 folder:");
    expect([...panel.querySelectorAll("dd")].map(value => value.textContent)).toEqual(["EEex: Core (0)", "SCS: Smarter mages (0) · BG2"]);
    expect(panel.textContent).toContain("You can close CEBG while paused.");
  });

  it("keeps both BG sources and the BG fixture data set", async () => {
    const { FixtureBackend, sourceSlots } = await bg();
    expect(sourceSlots).toEqual(["bg1", "bg2"]);
    const backend = new FixtureBackend();
    expect((await backend.getStatus()).collection).toBeUndefined();
    const discovery = await backend.discoverGames();
    expect(discovery.selectedBg1Id).toBe("bg1-fresh");
    expect(discovery.bg1Candidates.length).toBeGreaterThan(0);
  });
});

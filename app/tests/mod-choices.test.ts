// @vitest-environment jsdom

import axe from "axe-core";
import { fireEvent, getByRole, queryByRole, waitFor, within } from "@testing-library/dom";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";

import { mountApp } from "../src/app";
import { BackendCommandError, FixtureBackend } from "../src/backend";
import type { ManagedInstallation, ModChoicesImportResult } from "../src/contracts";
import { flavor } from "../src/flavor";
import { loadSetupDraft } from "../src/setup-draft";

const OPTIONAL_ID = flavor.id === "iwd" ? "mod:minervanpc" : "companion-conversations";
const OPTIONAL_LABEL = flavor.id === "iwd" ? /Minerva NPC/ : /Companion conversations/;

function makeInstall(id: string, name: string): ManagedInstallation {
  return {
    id,
    name,
    path: `C:\\Games\\${name}`,
    status: "Ready to play",
    receiptPath: `C:\\Games\\${name}\\.chriz\\install-receipt.json`,
    launchPath: `C:\\Games\\${name}\\InfinityLoader.exe`,
    completedAtMillis: 100,
    available: true,
    resumable: false,
    recipeVersion: "0.1.27",
    consistency: {
      state: "matches",
      detail: "All recorded mods are present.",
      componentCount: 1,
      modCount: 1,
      components: [
        { target: "BG2", tp2: "EEex/EEex.tp2", component: 0, title: "EEex", version: "1.3.1", status: "installed" },
      ],
    },
  };
}

describe("mod choices export, import, and copy UX", () => {
  afterEach(() => {
    document.body.replaceChildren();
    window.localStorage.clear();
  });

  it("keeps export/import off the main install screen and off the main home hero", async () => {
    const root = document.createElement("div");
    document.body.append(root);
    await mountApp(root, new FixtureBackend({ managedInstallations: [] }));

    expect(queryByRole(root, "button", { name: /export choices|import choices|copy from/i })).toBeNull();
    expect(root.querySelector(".setup-choices-bar")).toBeNull();

    root.replaceChildren();
    const homeRoot = document.createElement("div");
    document.body.append(homeRoot);
    await mountApp(homeRoot, new FixtureBackend({ managedInstallations: [makeInstall("inst-1", "My Trilogy")] }));

    // Top-level launcher utilities stay clean; export sits inside collapsed Installed mods drawer.
    const utilities = homeRoot.querySelector(".launcher-utilities")!;
    expect(queryByRole(utilities as HTMLElement, "button", { name: /export mod choices/i })).toBeNull();
    const drawer = homeRoot.querySelector<HTMLDetailsElement>("details.installed-mods")!;
    expect(drawer.open).toBe(false);
    drawer.open = true;
    const exportBtn = within(drawer).getByRole("button", { name: "Export mod choices…" });
    fireEvent.click(exportBtn);
    await waitFor(() => {
      const updatedDrawer = homeRoot.querySelector<HTMLDetailsElement>("details.installed-mods")!;
      expect(updatedDrawer.open).toBe(true);
      expect(updatedDrawer.textContent).toContain("Saved mod choices");
      expect(updatedDrawer.textContent).toContain("My Trilogy - Mod Choices.json");
    });
  });

  it("exports, resets, and re-imports choices cleanly inside Customize with zero axe violations", async () => {
    const root = document.createElement("div");
    document.body.append(root);
    const user = userEvent.setup();
    const handle = await mountApp(root, new FixtureBackend({ managedInstallations: [] }));

    await handle.navigate("setup");
    const optional = getByRole(root, "checkbox", { name: OPTIONAL_LABEL }) as HTMLInputElement;
    await user.click(optional);
    await waitFor(() => expect((getByRole(root, "checkbox", { name: OPTIONAL_LABEL }) as HTMLInputElement).checked).toBe(true));

    await user.click(getByRole(root, "button", { name: "Export choices…" }));
    await waitFor(() => expect(root.querySelector(".setup-choices-feedback")?.textContent).toContain("Saved mod choices"));
    expect(root.querySelector(".setup-choices-feedback")?.textContent).toContain("1 customized from default");

    await user.click(getByRole(root, "checkbox", { name: OPTIONAL_LABEL }));
    await waitFor(() => expect((getByRole(root, "checkbox", { name: OPTIONAL_LABEL }) as HTMLInputElement).checked).toBe(false));

    await user.click(getByRole(root, "button", { name: "Import choices…" }));
    await waitFor(() => expect((getByRole(root, "checkbox", { name: OPTIONAL_LABEL }) as HTMLInputElement).checked).toBe(true));
    expect(root.querySelector(".setup-choices-feedback")?.textContent).toContain("Loaded choices from");

    const audit = await axe.run(root, { rules: { "color-contrast": { enabled: false } } });
    expect(audit.violations).toEqual([]);
  });

  it("offers 1-click Copy from installed game and persists imported choices into SetupDraft", async () => {
    class CopyBackend extends FixtureBackend {
      override async getStatus() {
        return { ...(await super.getStatus()), mode: "native" as const };
      }
      override async loadInstallationChoices(installId: string): Promise<ModChoicesImportResult> {
        const base = await this.evaluateBuild({
          platform: "windows",
          features: { [OPTIONAL_ID]: true },
          inputs: {},
        });
        return {
          evaluation: base,
          manualBreakpoints: [],
          sourceLabel: installId === "inst-1" ? "Old Run" : "Second Run",
          sourceRecipeVersion: "0.1.25",
          customizedCount: 1,
          notes: ["Skipped old-mod: no longer part of this collection version."],
        };
      }
    }

    const root = document.createElement("div");
    document.body.append(root);
    const user = userEvent.setup();
    const handle = await mountApp(root, new CopyBackend({ managedInstallations: [makeInstall("inst-1", "Old Run")] }));
    await handle.navigate("welcome");
    await handle.navigate("setup");

    const copyBtn = getByRole(root, "button", { name: "Copy from “Old Run”" });
    await user.click(copyBtn);
    await waitFor(() => expect((getByRole(root, "checkbox", { name: OPTIONAL_LABEL }) as HTMLInputElement).checked).toBe(true));
    expect(root.textContent).toContain("Loaded choices from “Old Run”");
    expect(root.textContent).toContain("1 note for Collection");
    expect(root.textContent).toContain("Skipped old-mod");
    const saved = loadSetupDraft({ mode: "native", engineVersion: "0.1.0", recipeVersion: "2026.09-fixture", startupInstallId: null });
    expect(saved.draft?.selection.features[OPTIONAL_ID]).toBe(true);
  });

  it("shows a dropdown when 2+ installations exist and reports import errors clearly", async () => {
    class MultiBackend extends FixtureBackend {
      readonly copied: string[] = [];
      override async loadInstallationChoices(installId: string): Promise<ModChoicesImportResult> {
        this.copied.push(installId);
        return super.loadInstallationChoices(installId);
      }
      override async importModChoices(): Promise<ModChoicesImportResult | null> {
        throw new BackendCommandError({
          code: "mod_choices_wrong_flavor",
          message: "This choices file belongs to a different game collection and cannot be loaded here.",
          recovery_action: "Choose a choices file exported from this app.",
          technical_detail: "flavor mismatch",
        });
      }
    }

    const backend = new MultiBackend({
      managedInstallations: [makeInstall("a", "Run Alpha"), makeInstall("b", "Run Beta")],
    });
    const root = document.createElement("div");
    document.body.append(root);
    const user = userEvent.setup();
    const handle = await mountApp(root, backend);
    await handle.navigate("welcome");
    await handle.navigate("setup");

    const select = getByRole(root, "combobox", { name: "Installed game to copy choices from" });
    await user.selectOptions(select, "b");
    await user.click(getByRole(root, "button", { name: "Copy from installed game" }));
    await waitFor(() => expect(backend.copied).toEqual(["b"]));

    await user.click(getByRole(root, "button", { name: "Import choices…" }));
    await waitFor(() => expect(getByRole(root, "alert").textContent).toContain("different game collection"));
  });

  it("keeps IWD mode completely free of Baldur's Gate wording in saved mod choices", async () => {
    vi.stubEnv("MODE", "iwd");
    vi.resetModules();
    const [{ mountApp: mountIwd }, { FixtureBackend: IwdFixture }] = await Promise.all([
      import("../src/app"),
      import("../src/backend"),
    ]);
    const root = document.createElement("div");
    document.body.append(root);
    const handle = await mountIwd(root, new IwdFixture({ managedInstallations: [] }));
    await handle.navigate("setup");
    const barText = root.querySelector(".setup-choices-bar")?.textContent ?? "";
    expect(barText).toContain("Saved mod choices");
    expect(barText).not.toMatch(/Baldur|BG1|BG2|CEBG|Dragonspear|EET/);
    vi.unstubAllEnvs();
    vi.resetModules();
  });
});

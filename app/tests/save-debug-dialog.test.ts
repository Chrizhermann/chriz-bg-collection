// @vitest-environment jsdom

import { getByLabelText, getByRole, queryByRole, waitFor } from "@testing-library/dom";
import userEvent from "@testing-library/user-event";
import axe from "axe-core";
import { afterEach, describe, expect, it } from "vitest";

import { mountApp } from "../src/app";
import { FixtureBackend } from "../src/backend";
import type { SaveSelection, SaveSlot } from "../src/contracts";

class SaveDebugBackend extends FixtureBackend {
  saves: readonly SaveSlot[] = [
    {
      mode: "save",
      modeLabel: "Single Player",
      folderName: "000000001-Quick-Save-3",
      displayName: "Quick-Save-3",
      area: "AR0700",
      modifiedAtMillis: 1_788_451_200_000,
      createdAtSecs: 1_788_451_200,
      sizeBytes: 1_234_567,
    },
    {
      mode: "mpsave",
      modeLabel: "Multiplayer",
      folderName: "000000010-Coop-Chapter2",
      displayName: "Coop-Chapter2",
      area: "AR0400",
      modifiedAtMillis: 1_788_400_000_000,
      createdAtSecs: 1_788_400_000,
      sizeBytes: 2_345_678,
    },
  ];
  exportedCalls: { readonly installId: string; readonly selection: SaveSelection }[] = [];
  shown = 0;

  override listInstallationSaves(): Promise<readonly SaveSlot[]> {
    return Promise.resolve(this.saves);
  }

  override exportSaveDebug(installId: string, selection: SaveSelection) {
    this.exportedCalls.push({ installId, selection });
    return Promise.resolve({ path: "D:\\Exports\\save-debug.zip" });
  }

  override showDiagnosticsExport(): Promise<void> {
    this.shown += 1;
    return Promise.resolve();
  }
}

describe("Save & debug ZIP launcher dialog and report integration", () => {
  afterEach(() => document.body.replaceChildren());

  it("opens from My installs, chooses specific save, exports, and passes axe checks", async () => {
    const root = document.createElement("div");
    document.body.append(root);
    const backend = new SaveDebugBackend({
      managedInstallations: [{
        id: "ready-1",
        name: "My EET Run",
        path: "D:\\Games\\My EET Run",
        status: "Ready to play",
        receiptPath: "D:\\Games\\My EET Run\\.chriz\\install-receipt.json",
        launchPath: "D:\\Games\\My EET Run\\game\\InfinityLoader.exe",
        profilePath: "C:\\Users\\Player\\Documents\\My EET Run",
        completedAtMillis: 1,
        available: true,
        resumable: false,
      }],
    });
    const user = userEvent.setup();
    await mountApp(root, backend);

    const trigger = getByRole(root, "button", { name: "Export save & debug ZIP…" });
    await user.click(trigger);

    const dialog = await waitFor(() => getByRole(root, "dialog", { name: "Export save & debug ZIP" }));
    const axeResult = await axe.run(root, { rules: { "color-contrast": { enabled: false } } });
    expect(axeResult.violations).toEqual([]);

    await user.click(getByRole(dialog, "radio", { name: "Choose a specific save" }));
    const select = getByLabelText(dialog, "Saved game") as HTMLSelectElement;
    expect(select.disabled).toBe(false);
    await user.selectOptions(select, "1");
    await user.click(getByRole(dialog, "button", { name: "Save debug ZIP…" }));

    await waitFor(() => expect(queryByRole(root, "dialog")).toBeNull());
    expect(backend.exportedCalls).toEqual([{
      installId: "ready-1",
      selection: {
        kind: "specific",
        mode: "mpsave",
        folderName: "000000010-Coop-Chapter2",
        expectedCreatedSecs: 1_788_400_000,
      },
    }]);
    expect(root.textContent).toContain("Save & debug ZIP exported to D:\\Exports\\save-debug.zip");

    await user.click(getByRole(root, "button", { name: "Show in folder" }));
    expect(backend.shown).toBe(1);
  });

  it("defaults to diagnostics-only when no saves exist and supports exporting from Report dialog", async () => {
    const root = document.createElement("div");
    document.body.append(root);
    const backend = new SaveDebugBackend({
      managedInstallations: [{
        id: "ready-1",
        name: "Fresh IWD",
        path: "D:\\Games\\Fresh IWD",
        status: "Ready to play",
        receiptPath: "D:\\Games\\Fresh IWD\\.chriz\\install-receipt.json",
        launchPath: "D:\\Games\\Fresh IWD\\game\\InfinityLoader.exe",
        completedAtMillis: 1,
        available: true,
        resumable: false,
      }],
    });
    backend.saves = [];
    const user = userEvent.setup();
    await mountApp(root, backend);

    await user.click(getByRole(root, "button", { name: "Export save & debug ZIP…" }));
    const dialog = await waitFor(() => getByRole(root, "dialog", { name: "Export save & debug ZIP" }));
    const noneRadio = getByRole(dialog, "radio", { name: /Diagnostics & game log only/ }) as HTMLInputElement;
    expect(noneRadio.checked).toBe(true);
    await user.keyboard("{Escape}");
    await waitFor(() => expect(queryByRole(root, "dialog")).toBeNull());

    await user.click(getByRole(root, "button", { name: "Feedback" }));
    const reportDialog = await waitFor(() => getByRole(root, "dialog", { name: /Report/ }));
    await user.click(getByRole(reportDialog, "button", { name: "Save game + debug ZIP…" }));
    await waitFor(() => expect(reportDialog.textContent).toContain("Saved to D:\\Exports\\save-debug.zip"));
    expect(backend.exportedCalls.at(-1)).toEqual({
      installId: "ready-1",
      selection: { kind: "latest" },
    });
  });
});

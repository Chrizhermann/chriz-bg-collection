// @vitest-environment jsdom

import { fireEvent, getByRole, queryByRole, waitFor } from "@testing-library/dom";
import { afterEach, describe, expect, it, vi } from "vitest";
import { mountApp } from "../src/app";
import { FixtureBackend, NativeBackend, type InvokeCommand } from "../src/backend";
import type { ManagedCopyUpdate, ManagedInstallation, UpdateSummary } from "../src/contracts";
import { updatesScreen, type UpdateActions } from "../src/screens/updates";

const copy: ManagedCopyUpdate = {
  installId: "install-1",
  name: "My game",
  path: "D:\\Games\\MyGame",
  installedRecipeVersion: "0.1.21",
  state: "up-to-date",
  detail: "",
};

function summary(): UpdateSummary {
  return {
    checkedAt: null,
    networkState: "online",
    managedCopies: [copy],
    application: { state: "up-to-date", currentVersion: "0.1.21", availableVersion: null, detail: "" },
    recipe: { state: "up-to-date", currentVersion: "0.1.21", availableVersion: null, disposition: "up-to-date", detail: "", changes: [] },
  };
}

function actions(overrides: Partial<UpdateActions> = {}): UpdateActions {
  return {
    checkAgain: vi.fn(),
    installApplication: vi.fn(),
    buildUpdatedCopy: vi.fn(),
    onInstallIngameQol: vi.fn(),
    onRemoveIngameQol: vi.fn(),
    ...overrides,
  };
}

afterEach(() => {
  document.body.replaceChildren();
  window.localStorage.clear();
});

describe("in-game Quality of Life Updates card", () => {
  it("invokes the native bridge commands with installId", async () => {
    const invoke = vi.fn<InvokeCommand>(async () => ({
      installId: "install-1",
      state: "up-to-date",
      availableVersion: "1.0.0",
      installed: true,
      detail: null,
    }));
    const backend = new NativeBackend(invoke);
    await backend.ingameQolStatus("install-1");
    await backend.installIngameQol("install-1");
    await backend.removeIngameQol("install-1");
    expect(invoke.mock.calls).toEqual([
      ["ingame_qol_status", { installId: "install-1" }],
      ["install_ingame_qol", { installId: "install-1" }],
      ["remove_ingame_qol", { installId: "install-1" }],
    ]);
  });

  it("renders Add, Update, Remove, and Requires EEex states accurately", () => {
    const notInstalled = updatesScreen(summary(), actions({
      ingameQol: { installId: "install-1", state: "not-installed", availableVersion: "1.0.0", installed: false, detail: null },
    }));
    expect(getByRole(notInstalled, "button", { name: "Add Quality of Life" })).toBeTruthy();
    expect(queryByRole(notInstalled, "button", { name: "Remove" })).toBeNull();

    const updateAvailable = updatesScreen(summary(), actions({
      ingameQol: { installId: "install-1", state: "update-available", availableVersion: "1.0.0", installed: true, detail: "Older copy." },
    }));
    expect(getByRole(updateAvailable, "button", { name: "Update Quality of Life" })).toBeTruthy();
    expect(getByRole(updateAvailable, "button", { name: "Remove" })).toBeTruthy();

    const upToDate = updatesScreen(summary(), actions({
      ingameQol: { installId: "install-1", state: "up-to-date", availableVersion: "1.0.0", installed: true, detail: null },
    }));
    expect(queryByRole(upToDate, "button", { name: "Add Quality of Life" })).toBeNull();
    expect(getByRole(upToDate, "button", { name: "Remove" })).toBeTruthy();

    const unavailable = updatesScreen(summary(), actions({
      ingameQol: { installId: "install-1", state: "unavailable", availableVersion: "1.0.0", installed: false, detail: "Requires EEex." },
    }));
    expect(queryByRole(unavailable, "button", { name: "Add Quality of Life" })).toBeNull();
    expect(queryByRole(unavailable, "button", { name: "Remove" })).toBeNull();
  });

  it("adds and removes Quality of Life end-to-end in the Updates screen", async () => {
    const install: ManagedInstallation = {
      id: "install-1",
      name: "My game",
      path: "D:\\Games\\MyGame",
      recipeVersion: "0.1.21",
      available: true,
      resumable: false,
      status: "Ready to play",
      receiptPath: null,
      launchPath: "D:\\Games\\MyGame\\InfinityLoader.exe",
      completedAtMillis: 1,
      radarVersion: null,
    };
    const backend = new FixtureBackend({ managedInstallations: [install] });
    vi.spyOn(backend, "getUpdates").mockResolvedValue(summary());
    const root = document.createElement("div");
    document.body.append(root);
    const app = await mountApp(root, backend);
    await app.navigate("updates");

    await waitFor(() => expect(getByRole(root, "button", { name: "Add Quality of Life" })).toBeTruthy());
    fireEvent.click(getByRole(root, "button", { name: "Add Quality of Life" }));
    await waitFor(() => expect(getByRole(root, "button", { name: "Remove" })).toBeTruthy());
    expect(getByRole(root, "region", { name: "In-game Quality of Life ready" })).toBeTruthy();

    fireEvent.click(getByRole(root, "button", { name: "Remove" }));
    await waitFor(() => expect(getByRole(root, "button", { name: "Add Quality of Life" })).toBeTruthy());
    expect(getByRole(root, "region", { name: "In-game Quality of Life removed" })).toBeTruthy();
  });
});

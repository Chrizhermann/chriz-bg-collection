import type { SaveSelection, SaveSlot } from "../contracts";
import { actionButton, element } from "./app-shell";

export interface SaveDebugDialogOptions {
  readonly installationName: string;
  readonly saves: readonly SaveSlot[];
  readonly busy?: boolean;
  readonly error?: string | null;
  readonly onExport: (selection: SaveSelection) => void | Promise<void>;
  readonly onClose: () => void;
}

export interface SaveDebugDialog {
  readonly overlay: HTMLElement;
  setBusy(busy: boolean, error?: string | null): void;
  focus(): void;
}

function formatSlotSummary(slot: SaveSlot): string {
  const parts = [slot.displayName, slot.modeLabel];
  if (slot.area) parts.push(slot.area);
  if (slot.modifiedAtMillis > 0) {
    parts.push(new Date(slot.modifiedAtMillis).toLocaleString());
  }
  return parts.join(" · ");
}

export function createSaveDebugDialog(options: SaveDebugDialogOptions): SaveDebugDialog {
  const { saves } = options;
  const overlay = element("div", "dialog-overlay save-debug-overlay");
  const dialog = element("section", "decision-dialog save-debug-dialog");
  dialog.setAttribute("role", "dialog");
  dialog.setAttribute("aria-modal", "true");
  dialog.setAttribute("aria-labelledby", "save-debug-title");
  dialog.setAttribute("aria-describedby", "save-debug-intro");

  const title = element("h2", undefined, "Export save & debug ZIP");
  title.id = "save-debug-title";
  const intro = element(
    "p",
    undefined,
    `Package a save from ${options.installationName} together with its installed mod list, game logs, and recent crash report into one redacted ZIP.`,
  );
  intro.id = "save-debug-intro";
  dialog.append(title, intro);

  const fieldset = element("fieldset", "save-debug-choices");
  fieldset.append(element("legend", undefined, "Which save should be included?"));

  const hasSaves = saves.length > 0;
  let mode: SaveSelection["kind"] = hasSaves ? "latest" : "none";

  const makeChoice = (value: SaveSelection["kind"], labelText: string, detailText?: string, disabled = false): HTMLInputElement => {
    const row = element("div", "save-debug-choice");
    const label = element("label", "save-debug-radio-label");
    const input = element("input");
    input.type = "radio";
    input.name = "save-debug-mode";
    input.id = `save-debug-mode-${value}`;
    input.value = value;
    input.checked = mode === value;
    input.disabled = disabled;
    label.append(input, element("span", undefined, labelText));
    row.append(label);
    if (detailText) {
      const detail = element("p", "muted save-debug-detail", detailText);
      row.append(detail);
    }
    fieldset.append(row);
    return input;
  };

  const latestDetail = hasSaves
    ? formatSlotSummary(saves[0])
    : "No saved games were found in this installation's profile yet.";
  const latestInput = makeChoice("latest", "Latest save", latestDetail, !hasSaves);
  const specificInput = makeChoice("specific", "Choose a specific save", undefined, !hasSaves);

  const selectWrap = element("div", "save-debug-select-wrap");
  const selectLabel = element("label", "save-debug-select-label", "Saved game");
  selectLabel.htmlFor = "save-debug-select";
  const select = element("select", "save-debug-select");
  select.id = "save-debug-select";
  select.disabled = true;
  for (const [index, slot] of saves.entries()) {
    const option = element("option", undefined, formatSlotSummary(slot));
    option.value = String(index);
    select.append(option);
  }
  selectWrap.append(selectLabel, select);
  fieldset.append(selectWrap);

  const noneInput = makeChoice(
    "none",
    "Diagnostics & game log only (no save)",
    "Includes WeiDU.log, InfinityLoader logs, Baldur.lua, and the latest mini crash dump.",
  );

  dialog.append(fieldset);

  const inGameTip = element(
    "p",
    "muted save-debug-ingame-tip",
    "Tip: While playing, press Ctrl+F12 (or open EEex Options -> Bug Report) to capture the live party state and export a Debug ZIP without leaving the game.",
  );
  dialog.append(inGameTip);

  const status = element("p", "save-debug-error");
  status.id = "save-debug-status";
  status.setAttribute("role", "alert");
  status.hidden = true;
  dialog.append(status);

  const currentSelection = (): SaveSelection => {
    if (mode === "latest") return { kind: "latest" };
    if (mode === "specific" && hasSaves) {
      const slot = saves[Number(select.value)] ?? saves[0];
      return {
        kind: "specific",
        mode: slot.mode,
        folderName: slot.folderName,
        expectedCreatedSecs: slot.createdAtSecs,
      };
    }
    return { kind: "none" };
  };

  const syncControls = (busy: boolean, error?: string | null): void => {
    dialog.setAttribute("aria-busy", String(busy));
    latestInput.disabled = busy || !hasSaves;
    specificInput.disabled = busy || !hasSaves;
    noneInput.disabled = busy;
    select.disabled = busy || !hasSaves || mode !== "specific";
    exportButton.disabled = busy;
    exportButton.textContent = busy ? "Exporting…" : "Save debug ZIP…";
    cancelButton.disabled = busy;
    if (error) {
      status.hidden = false;
      status.textContent = error;
    } else {
      status.hidden = true;
      status.textContent = "";
    }
  };

  for (const [value, input] of [
    ["latest", latestInput],
    ["specific", specificInput],
    ["none", noneInput],
  ] as const) {
    input.addEventListener("change", () => {
      if (input.checked) {
        mode = value;
        syncControls(false, null);
      }
    });
  }

  const exportButton = actionButton("Save debug ZIP…", () => void options.onExport(currentSelection()));
  exportButton.id = "save-debug-confirm";
  const cancelButton = actionButton("Cancel", () => options.onClose(), "quiet");
  cancelButton.id = "save-debug-cancel";

  const footer = element("div", "inline-actions report-footer");
  footer.append(exportButton, cancelButton);
  dialog.append(footer);

  dialog.addEventListener("keydown", (event) => {
    if (event.key === "Escape") {
      event.preventDefault();
      if (!cancelButton.disabled) options.onClose();
      return;
    }
    if (event.key !== "Tab") return;
    const focusable = Array.from(dialog.querySelectorAll<HTMLInputElement | HTMLSelectElement | HTMLButtonElement>("input, select, button:not(:disabled)"))
      .filter((el) => !el.disabled && !el.hidden);
    const first = focusable[0];
    const last = focusable[focusable.length - 1];
    if (!first || !last) return;
    if (event.shiftKey && document.activeElement === first) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && document.activeElement === last) {
      event.preventDefault();
      first.focus();
    }
  });

  overlay.append(dialog);
  syncControls(options.busy ?? false, options.error ?? null);

  return {
    overlay,
    setBusy: (busy, error) => syncControls(busy, error),
    focus: () => (hasSaves ? latestInput : noneInput).focus({ preventScroll: true }),
  };
}

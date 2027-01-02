import type { SelectionEvaluation } from "../contracts";
import { qolDefaults, qolView } from "../qol";
import { actionButton, element, screenActions, screenIntro } from "../components/app-shell";
import { persistDisclosure } from "../components/disclosure";
import { gameInterfaceSelector } from "../components/game-interface";
import { manualBreakpointEditor, invalidBreakpoints, type ManualBreakpointEditorModel } from "../components/manual-checkpoints";
import { featureInputs, type InputChange } from "../components/feature-inputs";
import { featureGroupCard } from "../components/feature-group-card";
import { bulkCategoryChanges, bundleChanges, bundleSelected, commonBundles, exclusiveChoiceChanges, exclusiveChoiceGroups, featureGroupsByMember, featureGroupVariantsByChoiceGroup, type ExclusiveChoiceGroup } from "../customization";

export interface SetupViewState {
  search: string;
  category: string;
  allMods?: boolean;
  advancedOpen?: boolean;
  commonOpen?: boolean;
  categoryOpen?: Record<string, boolean>;
  bundleMemory?: Record<string, Readonly<Record<string, boolean>>>;
  adjustedChoices?: readonly string[];
  manualModsOpen?: boolean;
}

export interface SavedChoicesFeedback {
  readonly tone: "ok" | "warning";
  readonly title: string;
  readonly detail: string;
  readonly path?: string;
  readonly notes?: readonly string[];
  readonly notesHeading?: string;
  readonly technicalDetail?: string;
}

export interface SetupSavedChoicesActions {
  readonly installations: readonly { readonly id: string; readonly name: string }[];
  readonly selectedInstallId: string;
  readonly onSelectInstall?: (id: string) => void;
  readonly onCopyFromInstall?: (id: string) => void | Promise<void>;
  readonly onImport?: () => void | Promise<void>;
  readonly onExport?: () => void | Promise<void>;
  readonly busy?: boolean;
  readonly feedback?: SavedChoicesFeedback | null;
}

export interface SetupBatchActions {
  toggleQolView?: () => void;
  change(changes: Record<string, boolean>, focusId: string): void | Promise<void>;
  reset(): void | Promise<void>;
  input?: InputChange;
  manualBreakpoints?: Omit<ManualBreakpointEditorModel, "open" | "onOpen" | "phaseTitles">;
  savedChoices?: SetupSavedChoicesActions;
}

const decisionLabels = { mandatory: "Always included", default: "Recommended", optional: "Optional", excluded: "Not included" } as const;

const categoryLabels: Readonly<Record<string, string>> = {
  core: "Essential setup", "bg1-content": "Baldur’s Gate: content", "bg1-fixes": "Baldur’s Gate: fixes",
  "bg1-npcs": "Baldur’s Gate: companions", npcs: "Companions", kits: "Classes and kits",
  engine: "Engine and utilities", banters: "Companion conversations", convenience: "Quality of life",
  difficulty: "Difficulty and challenges", endgame: "Endgame", collection: "Collection",
};

function displayCategory(category: string): string {
  return categoryLabels[category] ?? category.replaceAll("-", " ").replace(/^./, (letter) => letter.toLocaleUpperCase());
}

function choiceGroupControlId(group: ExclusiveChoiceGroup): string {
  return `choice-group-${group.id.replace(/[^a-zA-Z0-9_-]/g, "-")}`;
}

function choiceOptionLabel(group: ExclusiveChoiceGroup, title: string): string {
  const prefix = `${group.label}: `;
  return title.startsWith(prefix) ? title.slice(prefix.length) : title;
}

export function setupScreen(
  evaluation: SelectionEvaluation,
  onToggle: (id: string, selected: boolean) => void | Promise<void>,
  back: () => void,
  next: () => void,
  viewState: SetupViewState = { search: "", category: "" },
  batch?: SetupBatchActions,
): HTMLElement {
  const page = element("div", "screen-stack setup-screen");
  const qol = !!batch?.toggleQolView;
  const focused = qol && !viewState.allMods;
  const view = focused ? qolView(evaluation.view) : evaluation.view;
  const header = element("div", "setup-toolbar");
  const top = element("div", "setup-heading");
  const done = actionButton("Done", next);
  const invalidInputs = new Set<string>();
  const invalidPauses = batch?.manualBreakpoints ? invalidBreakpoints(batch.manualBreakpoints.selected, batch.manualBreakpoints.options).length > 0 : false;
  done.disabled = invalidPauses;
  const inputValidity = (id: string, valid: boolean): void => {
    if (valid) invalidInputs.delete(id); else invalidInputs.add(id);
    done.disabled = invalidInputs.size > 0 || invalidPauses;
  };
  top.append(screenIntro("", "Customize your installation", qol
    ? "Start with quality of life. Choose which tools to keep or add other mods."
    : "Chriz’s setup is ready to install. Change just the things you want."), screenActions(back, done));
  header.append(top);
  if (invalidPauses) {
    const notice = element("p", "unavailable-reason", "A manual-mod pause needs correction. Open Advanced: Add your own mods below, then remove the pause or restore its component.");
    notice.id = "manual-pause-correction";
    notice.setAttribute("role", "alert");
    done.setAttribute("aria-describedby", notice.id);
    header.append(notice);
  }
  page.append(header);
  if (batch?.savedChoices) {
    const saved = batch.savedChoices;
    const bar = element("section", "setup-choices-bar card");
    bar.setAttribute("aria-label", "Saved mod choices");
    const mainRow = element("div", "setup-choices-main");
    const copy = element("div", "setup-choices-copy");
    copy.append(
      element("h2", undefined, "Saved mod choices"),
      element("p", "muted", "Save your customized setup to a file, or load choices for a new installation."),
    );
    const actions = element("div", "setup-choices-actions");
    const busy = saved.busy === true;
    if (saved.onCopyFromInstall && saved.installations.length === 1) {
      const only = saved.installations[0]!;
      const copyButton = actionButton(`Copy from “${only.name}”`, () => saved.onCopyFromInstall!(only.id), "quiet");
      copyButton.id = "copy-installed-choices";
      copyButton.disabled = busy;
      actions.append(copyButton);
    } else if (saved.onCopyFromInstall && saved.installations.length > 1) {
      const select = element("select", "setup-choices-select");
      select.id = "copy-installed-select";
      select.setAttribute("aria-label", "Installed game to copy choices from");
      const activeId = saved.installations.some(item => item.id === saved.selectedInstallId)
        ? saved.selectedInstallId
        : saved.installations[0]!.id;
      for (const install of saved.installations) {
        const option = element("option", undefined, install.name);
        option.value = install.id;
        option.selected = install.id === activeId;
        select.append(option);
      }
      select.disabled = busy;
      select.addEventListener("change", () => saved.onSelectInstall?.(select.value));
      const copyButton = actionButton("Copy from installed game", () => saved.onCopyFromInstall!(select.value), "quiet");
      copyButton.id = "copy-installed-choices";
      copyButton.disabled = busy;
      actions.append(select, copyButton);
    }
    if (saved.onImport) {
      const importButton = actionButton("Import choices…", saved.onImport, "quiet");
      importButton.id = "import-mod-choices";
      importButton.disabled = busy;
      actions.append(importButton);
    }
    if (saved.onExport) {
      const exportButton = actionButton("Export choices…", saved.onExport, "quiet");
      exportButton.id = "export-mod-choices";
      exportButton.disabled = busy;
      actions.append(exportButton);
    }
    mainRow.append(copy, actions);
    bar.append(mainRow);
    if (saved.feedback) {
      const feedback = element("div", `setup-choices-feedback ${saved.feedback.tone}`);
      feedback.setAttribute("role", saved.feedback.tone === "warning" ? "alert" : "status");
      feedback.append(element("strong", undefined, saved.feedback.title));
      feedback.append(element("p", undefined, saved.feedback.detail));
      if (saved.feedback.path !== undefined) {
        feedback.append(element("p", "path", saved.feedback.path));
      }
      if (saved.feedback.notes && saved.feedback.notes.length > 0) {
        const notes = element("details", "setup-choices-notes");
        notes.append(element("summary", undefined, saved.feedback.notesHeading ?? `${saved.feedback.notes.length} compatibility ${saved.feedback.notes.length === 1 ? "note" : "notes"}`));
        const list = element("ul");
        for (const note of saved.feedback.notes) list.append(element("li", undefined, note));
        notes.append(list);
        feedback.append(notes);
      }
      if (saved.feedback.technicalDetail) {
        const details = element("details", "error-details");
        details.append(element("summary", undefined, "Technical details"), element("pre", undefined, saved.feedback.technicalDetail));
        feedback.append(details);
      }
      bar.append(feedback);
    }
    page.append(bar);
  }
  if (batch?.toggleQolView) {
    const panel = element("section", "setup-choices-bar card");
    const copy = element("div", "setup-choices-copy");
    copy.append(
      element("h2", undefined, focused ? "Quality of life and your picks" : "All mods"),
      element("p", "muted", "Container QoL includes Store All, identification and item use in bags. Switch it off in EEex Options if you prefer. Extra bags, larger stacks and faster trap checks are optional."),
      element("p", "muted", "In game, press F11 for BuffBot. Open EEex Options > Quality of Life to adjust walking and casting outside combat, trap checks and inventory pausing."),
    );
    const buttons = element("div", "setup-choices-actions");
    const toggle = actionButton(focused ? "Show all mods" : "Show QoL and my picks", batch.toggleQolView, "quiet");
    toggle.id = "qol-view";
    buttons.append(toggle, actionButton("Reset to QoL choices", () => void batch.reset(), "quiet"));
    panel.append(copy, buttons);
    page.append(panel);
  }
  if (batch && !focused) for (const group of evaluation.featureGroups ?? []) page.append(featureGroupCard(evaluation, group, batch.change));
  const groupByMember = featureGroupsByMember(evaluation);
  const variantByChoiceGroup = featureGroupVariantsByChoiceGroup(evaluation);
  const variantByOption = new Map([...variantByChoiceGroup.values()].map(entry => [entry.variant.option, entry] as const));
  const exclusiveGroups = batch ? exclusiveChoiceGroups(evaluation) : [];
  const interfaceGroup = focused ? undefined : exclusiveGroups.find(group => group.id === "game-interface");
  const bundles = batch && !focused ? commonBundles(evaluation) : [];
  if (batch && (bundles.length > 0 || interfaceGroup)) {
    const common = element("details", "common-choices choice-group");
    common.open = viewState.commonOpen ?? true;
    const title = element("summary", "category-heading", "Common changes");
    persistDisclosure(common, title, (open) => { viewState.commonOpen = open; });
    common.setAttribute("aria-label", "Common changes");
    const choices = element("div", "common-choice-grid");
    for (const bundle of bundles) {
      const row = element("label", "common-choice");
      const checkbox = element("input");
      checkbox.type = "checkbox";
      checkbox.id = `bundle-${bundle.id}`;
      checkbox.checked = bundleSelected(evaluation, bundle);
      checkbox.setAttribute("aria-label", bundle.title);
      checkbox.setAttribute("aria-describedby", `${checkbox.id}-description`);
      const copy = element("span");
      copy.append(element("strong", undefined, bundle.title));
      const description = element("span", "common-choice-description", bundle.description);
      description.id = `${checkbox.id}-description`;
      copy.append(description);
      row.append(checkbox, copy);
      checkbox.addEventListener("change", () => {
        const turningAway = bundle.id === "original-companions" ? checkbox.checked : !checkbox.checked;
        viewState.bundleMemory ??= {};
        if (turningAway) viewState.bundleMemory[bundle.id] = Object.fromEntries(bundle.ids.map(id => [id, evaluation.normalizedSelection.features[id] ?? false]));
        void batch.change(bundleChanges(evaluation, bundle, checkbox.checked, viewState.bundleMemory[bundle.id]), checkbox.id);
      });
      choices.append(row);
    }
    const body = element("div", "category-body");
    body.append(choices);
    if (interfaceGroup) body.append(gameInterfaceSelector(evaluation, interfaceGroup, batch.change));
    if (!qol) {
      const reset = actionButton("Reset to Chriz’s setup", () => { viewState.bundleMemory = {}; void batch.reset(); }, "quiet");
      reset.classList.add("button-quiet");
      body.append(reset);
    }
    common.append(title, body);
    page.append(common);
  }
  if (viewState.adjustedChoices?.length) {
    const effects = element("details", "setup-effects");
    effects.append(element("summary", undefined, `Also adjusted: ${viewState.adjustedChoices.length} related choices`));
    const list = element("ul");
    viewState.adjustedChoices.forEach(text => list.append(element("li", undefined, text)));
    effects.append(list);
    page.append(effects);
  }
  const advanced = element("details", "setup-advanced");
  advanced.open = viewState.advancedOpen ?? bundles.length === 0;
  const advancedHeading = element("summary", undefined, focused ? "Choices by category" : "Advanced options by category");
  persistDisclosure(advanced, advancedHeading, (open) => { viewState.advancedOpen = open; });
  advanced.append(advancedHeading);
  const filters = element("div", "setup-filters");
  const searchLabel = element("label", undefined, "Find a mod or option");
  const search = element("input");
  search.type = "search";
  search.id = "setup-search";
  search.placeholder = "Search choices…";
  search.value = viewState.search;
  searchLabel.htmlFor = search.id;
  searchLabel.append(search);
  const categoryLabel = element("label", undefined, "Category");
  const categorySelect = element("select");
  categorySelect.id = "setup-category";
  categoryLabel.htmlFor = categorySelect.id;
  const allCategories = element("option", undefined, "All categories");
  allCategories.value = "";
  categorySelect.append(allCategories);
  view.categories.forEach((category) => {
    const option = element("option", undefined, displayCategory(category));
    option.value = category;
    categorySelect.append(option);
  });
  categorySelect.value = viewState.category;
  categoryLabel.append(categorySelect);
  const summary = element("p", "choice-summary", `${evaluation.selectedChoiceCount} choices included`);
  summary.setAttribute("role", "status");
  filters.append(searchLabel, categoryLabel, summary);
  advanced.append(filters);
  if (batch && !focused) {
    advanced.append(element("p", "category-hint bulk-actions-note",
      "Both buttons in each category affect the whole category, including choices hidden by your search. Include keeps your existing alternatives but can add challenge or experimental choices; it is not a recommendation. Required fixes stay included."));
  }
  const browser = element("div", "setup-browser");
  const chapterButtons = new Map<string, HTMLButtonElement>();
  const groups = element("div", "setup-groups");
  const filterable: { group: HTMLDetailsElement; category: string; rows: { element: HTMLElement; text: string }[] }[] = [];
  const exclusiveByControl = new Map(exclusiveGroups.flatMap(group => group.controls.map(control => [control.id, group] as const)));
  const chapterEntries: { category: string; label: string; countText: string }[] = [];
  view.categories.forEach((category) => {
    const section = element("details", "choice-group");
    section.dataset.category = category;
    section.open = viewState.categoryOpen?.[category] ?? true;
    const heading = element("summary", "category-heading");
    heading.append(element("span", "category-title", displayCategory(category)));
    const count = element("span", "category-count");
    const categoryControls = view.controls.filter((control) => control.category === category && !interfaceGroup?.controls.includes(control));
    if (categoryControls.length === 0) return;
    const includedCount = categoryControls.filter((control) => control.selected).length;
    count.textContent = `${includedCount} / ${categoryControls.length} included`;
    chapterEntries.push({ category, label: displayCategory(category), countText: `${includedCount}/${categoryControls.length}` });
    heading.append(count);
    persistDisclosure(section, heading, (open) => {
      // Search temporarily opens matches; it must not erase the player's layout.
      if (viewState.search.trim()) return;
      viewState.categoryOpen ??= {};
      viewState.categoryOpen[category] = open;
    });
    section.append(heading);
    const fieldset = element("div", "category-body");
    section.append(fieldset);
    if (batch && !focused) {
      const buttons = element("div", "category-actions");
      for (const [selected, label] of [[true, "Include available choices"], [false, "Exclude optional choices"]] as const) {
        const id = `category-${category}-${selected ? "include" : "exclude"}`;
        const changes = bulkCategoryChanges(evaluation, category, selected);
        const button = actionButton(label, () => { void batch.change(changes, id); }, "quiet");
        button.id = id;
        button.disabled = Object.keys(changes).length === 0;
        buttons.append(button);
      }
      fieldset.append(buttons);
    }
    const rows: { element: HTMLElement; text: string }[] = [];
    const renderedExclusiveGroups = new Set<string>();
    categoryControls.forEach((control) => {
      const exclusive = exclusiveByControl.get(control.id);
      if (exclusive) {
        if (renderedExclusiveGroups.has(exclusive.id)) return;
        renderedExclusiveGroups.add(exclusive.id);
        const row = element("div", "exclusive-choice-row");
        const selectId = choiceGroupControlId(exclusive);
        const label = element("label", "exclusive-choice-label",
          focused && exclusive.id === "choice:chriz-bg-modpack:unpaused-inventory-mode" ? "Unpaused inventory" : exclusive.label);
        label.htmlFor = selectId;
        // A feature group variant marks the choice it switches and the option it picks.
        const groupVariant = variantByChoiceGroup.get(exclusive.id);
        const select = element("select", "exclusive-choice-select");
        select.id = selectId;
        const selectedControl = exclusive.controls.find(option => option.selected);
        if (exclusive.allowNone) {
          const none = element("option", undefined, "Leave these options out");
          none.value = "";
          select.append(none);
        } else if (!selectedControl) {
          const placeholder = element("option", undefined, "Choose an option");
          placeholder.value = "";
          placeholder.disabled = true;
          select.append(placeholder);
        }
        for (const optionControl of exclusive.controls) {
          const available = optionControl.selected || optionControl.choiceAvailable === true;
          const recommended = qol ? qolDefaults.has(optionControl.id) : optionControl.decision === "default";
          const optionLabel = `${choiceOptionLabel(exclusive, optionControl.title)}${recommended ? " (Recommended)" : ""}${groupVariant?.variant.option === optionControl.id ? ` (${groupVariant.group.title})` : ""}`;
          const option = element("option", undefined, `${optionLabel}${available ? "" : " (Unavailable)"}`);
          option.value = optionControl.id;
          option.disabled = !available;
          select.append(option);
        }
        select.value = selectedControl?.id ?? "";
        const noneDetail = "No option from this group. Other selected mods may still affect this part of the game.";
        const detail = element("p", "exclusive-choice-description", selectedControl?.description ?? noneDetail);
        const sources = [...new Set(exclusive.controls.map(option => option.sourceLabel).filter((source): source is string => Boolean(source)))];
        const source = element("p", "exclusive-choice-source", `${sources.length === 1 ? "Source" : "Sources"}: ${sources.join(", ")}`);
        source.hidden = sources.length === 0;
        const unavailable = exclusive.controls.filter(option => !option.selected && option.choiceAvailable !== true && option.unavailableReason);
        const reasons = element("ul", "exclusive-choice-reasons");
        for (const option of unavailable) reasons.append(element("li", undefined, `${option.title}: ${option.unavailableReason}`));
        reasons.hidden = unavailable.length === 0;
        select.setAttribute("aria-describedby", `${selectId}-description${unavailable.length ? ` ${selectId}-reasons` : ""}`);
        detail.id = `${selectId}-description`;
        reasons.id = `${selectId}-reasons`;
        select.addEventListener("change", () => {
          const selected = exclusive.controls.find(option => option.id === select.value);
          detail.textContent = selected?.description ?? noneDetail;
          if (select.value === "" && !exclusive.allowNone) return;
          void batch!.change(exclusiveChoiceChanges(exclusive, select.value), select.id);
        });
        // The label and a feature group's mark share one line, as on other controls.
        const heading = element("div", "exclusive-choice-heading");
        heading.append(label);
        if (groupVariant) heading.append(element("span", "badge feature-group-badge", groupVariant.group.title));
        row.append(heading, select, detail, source, reasons);
        if (selectedControl?.inputs.length) row.append(featureInputs(selectedControl, batch?.input, inputValidity));
        fieldset.append(row);
        rows.push({
          element: row,
          text: [label.textContent, ...exclusive.controls.flatMap(option => [option.title, option.description, option.sourceLabel ?? ""]), groupVariant?.group.title ?? ""].join(" ").toLocaleLowerCase(),
        });
        return;
      }
      const isMandatoryLocked = control.decision === "mandatory" && !control.interactive;
      const row = element("div", `control-row ${control.interactive ? "" : "is-unavailable"}${isMandatoryLocked ? " is-locked" : ""}`.trim().replace(/\s+/g, " "));
      const input = element("input", isMandatoryLocked ? "control-locked" : undefined);
      input.type = "checkbox";
      input.id = `feature-${control.id}`;
      input.checked = control.selected;
      const descriptionId = `${control.id}-description`;
      const hasDistinctDescription = control.description.trim().toLocaleLowerCase() !== control.title.trim().toLocaleLowerCase();
      const describedBy = [hasDistinctDescription ? descriptionId : "", control.unavailableReason ? `${control.id}-reason` : ""].filter(Boolean).join(" ");
      if (describedBy) input.setAttribute("aria-describedby", describedBy);
      if (!control.interactive) input.setAttribute("aria-disabled", "true");
      input.addEventListener("click", (event) => {
        if (!control.interactive) {
          event.preventDefault();
          input.checked = control.selected;
          return;
        }
        void onToggle(control.id, input.checked);
      });
      const copy = element("div");
      const label = element("label", undefined, control.title);
      label.htmlFor = input.id;
      const conditional = control.parent || control.requires?.length || control.requiresAny?.length;
      const decision = qol && (control.decision === "default" || control.decision === "optional")
        ? qolDefaults.has(control.id) ? "default" : "optional" : control.decision;
      const badge = element("span", `badge ${decision}`, decision === "mandatory" && conditional ? "Required when applicable" : decisionLabels[decision]);
      const description = element("p", undefined, control.description);
      description.id = descriptionId;
      copy.append(label, badge);
      const featureGroup = groupByMember.get(control.id) ?? variantByOption.get(control.id)?.group;
      if (featureGroup) copy.append(element("span", "badge feature-group-badge", featureGroup.title));
      if (control.readiness !== "ready") copy.append(element("span", `badge ${control.readiness}`, control.readiness === "blocked" ? "Unavailable" : "Experimental"));
      if (hasDistinctDescription) copy.append(description);
      if (control.inputs.length) copy.append(featureInputs(control, batch?.input, inputValidity));
      if (control.unavailableReason) {
        const reason = element("p", "unavailable-reason", control.unavailableReason);
        reason.id = `${control.id}-reason`;
        reason.tabIndex = 0;
        copy.append(reason);
      }
      row.append(input, copy);
      fieldset.append(row);
      if (control.sourceLabel || control.groupLabel) {
        copy.append(element("p", "control-source", [control.groupLabel ? `Group: ${control.groupLabel}` : "", control.sourceLabel ? `Source: ${control.sourceLabel}` : ""].filter(Boolean).join(". ")));
      }
      rows.push({ element: row, text: `${control.title} ${control.description} ${control.sourceLabel ?? ""} ${control.groupLabel ?? ""} ${featureGroup?.title ?? ""}`.toLocaleLowerCase() });
    });
    groups.append(section);
    filterable.push({ group: section, category, rows });
  });
  const empty = element("p", "setup-empty", "No matching choices. Try another search or category.");
  if (chapterEntries.length > 1) {
    browser.classList.add("has-chapters");
    const nav = element("nav", "setup-chapter-nav");
    nav.setAttribute("aria-label", "Category index");
    const list = element("ul", "chapter-list");
    const addChapter = (value: string, labelText: string, countText?: string): void => {
      const item = element("li");
      const btn = element("button", "chapter-button");
      btn.type = "button";
      btn.append(element("span", "chapter-title", labelText));
      if (countText !== undefined) btn.append(element("span", "chapter-count", countText));
      btn.addEventListener("click", () => {
        categorySelect.value = value;
        filter();
      });
      chapterButtons.set(value, btn);
      item.append(btn);
      list.append(item);
    };
    addChapter("", "All categories");
    for (const entry of chapterEntries) addChapter(entry.category, entry.label, entry.countText);
    nav.append(list);
    browser.append(nav);
  }
  const groupsPane = element("div", "setup-groups-pane");
  groupsPane.append(groups, empty);
  browser.append(groupsPane);
  const filter = (): void => {
    viewState.search = search.value;
    viewState.category = categorySelect.value;
    for (const [value, btn] of chapterButtons) {
      const active = value === viewState.category;
      btn.classList.toggle("is-active", active);
      if (active) btn.setAttribute("aria-current", "true");
      else btn.removeAttribute("aria-current");
    }
    const query = viewState.search.trim().toLocaleLowerCase();
    let visible = 0;
    for (const group of filterable) {
      let groupVisible = 0;
      for (const row of group.rows) {
        row.element.hidden = (viewState.category !== "" && viewState.category !== group.category) || !row.text.includes(query);
        if (!row.element.hidden) groupVisible += 1;
      }
      group.group.hidden = groupVisible === 0;
      group.group.open = query ? groupVisible > 0 : (viewState.categoryOpen?.[group.category] ?? true);
      visible += groupVisible;
    }
    empty.hidden = visible > 0;
    summary.textContent = `${evaluation.selectedChoiceCount} choices included${query || viewState.category ? ` · ${visible} matching rows` : ""}`;
  };
  search.addEventListener("input", filter);
  categorySelect.addEventListener("change", filter);
  filter();
  advanced.append(browser);
  page.append(advanced);
  if (batch?.manualBreakpoints) page.append(manualBreakpointEditor({ ...batch.manualBreakpoints,
    open: viewState.manualModsOpen, onOpen: open => { viewState.manualModsOpen = open; },
    phaseTitles: Object.fromEntries(evaluation.plan.phases.map(phase => [phase.id, phase.title])),
  }));
  if (evaluation.findings.length > 0) {
    const notices = element("details", "recipe-notices setup-notices");
    const heading = element("summary", undefined, `${evaluation.findings.length} setup ${evaluation.findings.length === 1 ? "note" : "notes"}`);
    const list = element("ul");
    evaluation.findings.forEach((finding) => list.append(element("li", undefined, finding.message)));
    notices.append(heading, list);
    page.append(notices);
  }
  return page;
}

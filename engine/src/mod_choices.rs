//! Portable, cross-version resilient export and import of customized mod choices.
//!
//! Files carry semantic feature selections, typed inputs, optional manual-mod pause anchors,
//! and a snapshot of the recipe defaults at export time so future collection versions can keep
//! every explicit user choice while smoothly adopting new defaults for untouched options.
//! No local filesystem paths, usernames, or machine identifiers are ever written.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

use crate::error::EngineError;
use crate::games::GameRole;
use crate::manifest::{Decision, InputSpec, InputValue};
use crate::manual_checkpoint::{self, ManualBreakpoint};
use crate::receipt::InstallReceipt;
use crate::recipe_view::{evaluate, NormalizedSelection, SelectionEvaluation};
use crate::resolve::Selection;
use crate::Manifest;

/// Format tag identifying portable mod-choices JSON files.
pub const MOD_CHOICES_FORMAT: &str = "chriz-mod-choices";
/// Current schema version for [`ModChoicesFile`].
pub const MOD_CHOICES_SCHEMA_VERSION: u32 = 1;
/// Upper bound on imported choices JSON size (2 MiB).
pub const MAX_MOD_CHOICES_BYTES: usize = 2 * 1024 * 1024;

/// High-level summary shown in exported JSON files and import previews.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModChoicesSummary {
    /// Count of effectively selected controls.
    pub selected_choice_count: usize,
    /// Number of differences compared to recipe defaults (including manual-mod pauses).
    pub customized_count: usize,
    /// Human-readable summary of each difference from recipe defaults.
    pub customized_changes: Vec<String>,
}

/// Snapshot of recipe defaults at export time so untouched options adopt newer defaults.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModChoicesDefaults {
    /// Default desired state per non-excluded semantic feature id.
    pub features: BTreeMap<String, bool>,
    /// Default typed input values per semantic feature id and input id.
    pub inputs: BTreeMap<String, BTreeMap<String, InputValue>>,
}

/// Portable JSON document containing a player's customized mod choices.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModChoicesFile {
    /// Fixed format identifier (`"chriz-mod-choices"`).
    pub format: String,
    /// Schema version (`1`).
    pub schema_version: u32,
    /// Product flavor (`"bg"` or `"iwd"`).
    pub flavor: String,
    /// Player-facing product name at export time.
    pub product_name: String,
    /// Collection recipe version at export time.
    pub recipe_version: String,
    /// UTC ISO-8601 export timestamp.
    pub exported_at: String,
    /// Optional sanitized display label (never a filesystem path).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_name: Option<String>,
    /// Human-readable overview of selected and customized choices.
    pub summary: ModChoicesSummary,
    /// Normalized semantic selection.
    pub selection: NormalizedSelection,
    /// Default feature/input values from the recipe used when exporting.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defaults_at_export: Option<ModChoicesDefaults>,
    /// Valid manual-mod pause anchors in plan order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub manual_breakpoints: Vec<ManualBreakpoint>,
}

/// Result of importing a mod-choices file (or `install-receipt.json`) against a target recipe.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportedModChoices {
    /// Evaluated selection against the target recipe.
    pub evaluation: SelectionEvaluation,
    /// Validated manual-mod pause anchors in target plan order.
    pub manual_breakpoints: Vec<ManualBreakpoint>,
    /// Display name of the imported source (export label or filename fallback).
    pub source_label: String,
    /// Recipe version recorded in the imported file.
    pub source_recipe_version: String,
    /// Effectively selected control count.
    pub selected_choice_count: usize,
    /// Count of differences versus target recipe defaults (including kept pauses).
    pub customized_count: usize,
    /// Actionable notes about skipped, converted, or reset items across versions.
    pub notes: Vec<String>,
}

/// Errors produced when building, serializing, or importing a mod-choices file.
#[derive(Debug, Error)]
pub enum ModChoicesError {
    /// The file belongs to a different product flavor.
    #[error("This choices file belongs to a different game collection and cannot be loaded here.")]
    WrongFlavor,
    /// The file is malformed, unsupported, or not a mod-choices JSON document.
    #[error("{0}")]
    InvalidFormat(String),
    /// The file exceeds [`MAX_MOD_CHOICES_BYTES`].
    #[error("This choices file is too large to load. Choose a mod choices JSON file exported from Customize.")]
    TooLarge,
    /// Evaluating the recipe failed.
    #[error(transparent)]
    Engine(#[from] EngineError),
}

struct ParsedImport {
    source_name: Option<String>,
    source_recipe_version: String,
    selection: NormalizedSelection,
    defaults_at_export: Option<ModChoicesDefaults>,
    manual_breakpoints: Vec<ManualBreakpoint>,
}

/// Removes path separators, drive prefixes, and control characters from a display label.
pub fn sanitize_source_name(raw: &str) -> Option<String> {
    let stripped = raw
        .chars()
        .map(|ch| {
            if matches!(ch, '\\' | '/' | ':') || ch.is_control() {
                ' '
            } else {
                ch
            }
        })
        .collect::<String>();
    let normalized = stripped.split_whitespace().collect::<Vec<_>>().join(" ");
    if normalized.is_empty() {
        None
    } else {
        Some(normalized.chars().take(120).collect())
    }
}

/// Builds a privacy-safe [`ModChoicesFile`] for `selection` against `manifest`.
#[allow(clippy::too_many_arguments)]
pub fn build_mod_choices_file(
    manifest: &Manifest,
    flavor: &str,
    product_name: &str,
    recipe_version: &str,
    exported_at: &str,
    source_name: Option<&str>,
    selection: &NormalizedSelection,
    manual_breakpoints: &[ManualBreakpoint],
) -> Result<ModChoicesFile, ModChoicesError> {
    let default_eval = evaluate(manifest, &Selection::defaults(&selection.platform))?;
    let sanitized_selection = sanitize_selection_for_export(manifest, selection);
    let user_eval = evaluate(manifest, &sanitized_selection)?;
    let (valid_breakpoints, _) = filter_manual_breakpoints(&user_eval, manual_breakpoints);
    let customized_changes = diff_against_defaults(&default_eval, &user_eval, &valid_breakpoints);
    let selected_choice_count = user_eval
        .view
        .controls
        .iter()
        .filter(|control| control.selected)
        .count();

    Ok(ModChoicesFile {
        format: MOD_CHOICES_FORMAT.to_owned(),
        schema_version: MOD_CHOICES_SCHEMA_VERSION,
        flavor: flavor.to_owned(),
        product_name: product_name.to_owned(),
        recipe_version: recipe_version.to_owned(),
        exported_at: exported_at.to_owned(),
        source_name: source_name.and_then(sanitize_source_name),
        summary: ModChoicesSummary {
            selected_choice_count,
            customized_count: customized_changes.len(),
            customized_changes,
        },
        selection: user_eval.normalized_selection,
        defaults_at_export: Some(ModChoicesDefaults {
            features: default_eval.normalized_selection.features,
            inputs: default_eval.normalized_selection.inputs,
        }),
        manual_breakpoints: valid_breakpoints,
    })
}

/// Serializes a [`ModChoicesFile`] as pretty-printed UTF-8 JSON with a trailing newline.
pub fn serialize_mod_choices_file(file: &ModChoicesFile) -> Result<String, ModChoicesError> {
    let mut json = serde_json::to_string_pretty(file)
        .map_err(|error| ModChoicesError::InvalidFormat(error.to_string()))?;
    json.push('\n');
    Ok(json)
}

/// Parses and maps either a [`ModChoicesFile`] or an installation's `install-receipt.json`
/// onto `target_manifest` (`target_recipe_version`), protecting explicit choices across versions.
pub fn import_mod_choices_json(
    bytes: &[u8],
    fallback_label: &str,
    target_flavor: &str,
    target_manifest: &Manifest,
    target_recipe_version: &str,
) -> Result<ImportedModChoices, ModChoicesError> {
    if bytes.len() > MAX_MOD_CHOICES_BYTES {
        return Err(ModChoicesError::TooLarge);
    }
    let text = std::str::from_utf8(bytes).map_err(|_| {
        ModChoicesError::InvalidFormat(
            "This file is not valid UTF-8 JSON. Choose a mod choices JSON file exported from Customize."
                .to_owned(),
        )
    })?;
    let trimmed = text.strip_prefix('\u{feff}').unwrap_or(text);
    let value: Value = serde_json::from_str(trimmed).map_err(|_| {
        ModChoicesError::InvalidFormat(
            "Choose a mod choices JSON file exported from Customize (or an installation's install-receipt.json)."
                .to_owned(),
        )
    })?;

    let parsed = parse_import_value(value, target_flavor)?;
    resolve_imported_selection(
        parsed,
        fallback_label,
        target_manifest,
        target_recipe_version,
    )
}

fn parse_import_value(value: Value, target_flavor: &str) -> Result<ParsedImport, ModChoicesError> {
    let Some(object) = value.as_object() else {
        return Err(ModChoicesError::InvalidFormat(
            "Choose a mod choices JSON file exported from Customize (or an installation's install-receipt.json)."
                .to_owned(),
        ));
    };

    if object.get("format").and_then(Value::as_str) == Some(MOD_CHOICES_FORMAT) {
        let file: ModChoicesFile = serde_json::from_value(value).map_err(|error| {
            ModChoicesError::InvalidFormat(format!("This choices file could not be read: {error}"))
        })?;
        if file.schema_version != MOD_CHOICES_SCHEMA_VERSION {
            return Err(ModChoicesError::InvalidFormat(format!(
                "This choices file uses unsupported version {}. Export your choices again from the current app.",
                file.schema_version
            )));
        }
        if file.flavor != target_flavor {
            return Err(ModChoicesError::WrongFlavor);
        }
        return Ok(ParsedImport {
            source_name: file.source_name,
            source_recipe_version: file.recipe_version,
            selection: file.selection,
            defaults_at_export: file.defaults_at_export,
            manual_breakpoints: file.manual_breakpoints,
        });
    }

    if object.contains_key("normalized_selection") && object.contains_key("versions") {
        let receipt: InstallReceipt = serde_json::from_value(value).map_err(|error| {
            ModChoicesError::InvalidFormat(format!(
                "This installation receipt could not be read: {error}"
            ))
        })?;
        let inferred_flavor = if receipt
            .source_games
            .iter()
            .any(|source| source.role == GameRole::Iwdee)
        {
            "iwd"
        } else {
            "bg"
        };
        if inferred_flavor != target_flavor {
            return Err(ModChoicesError::WrongFlavor);
        }
        return Ok(ParsedImport {
            source_name: Some("install-receipt.json".to_owned()),
            source_recipe_version: receipt.versions.recipe,
            selection: receipt.normalized_selection,
            defaults_at_export: None,
            manual_breakpoints: Vec::new(),
        });
    }

    Err(ModChoicesError::InvalidFormat(
        "Choose a mod choices JSON file exported from Customize (or an installation's install-receipt.json)."
            .to_owned(),
    ))
}

fn resolve_imported_selection(
    parsed: ParsedImport,
    fallback_label: &str,
    target_manifest: &Manifest,
    target_recipe_version: &str,
) -> Result<ImportedModChoices, ModChoicesError> {
    if parsed.selection.platform != "windows" {
        return Err(ModChoicesError::InvalidFormat(format!(
            "This choices file targets unsupported platform {:?}.",
            parsed.selection.platform
        )));
    }

    let target_default = evaluate(target_manifest, &Selection::defaults("windows"))?;
    let target_features = target_manifest
        .collection
        .features
        .iter()
        .filter(|feature| feature.decision != Decision::Excluded)
        .map(|feature| (feature.id.as_str(), feature))
        .collect::<BTreeMap<_, _>>();

    let mut selection = Selection::defaults("windows");
    let same_recipe = parsed.source_recipe_version == target_recipe_version;
    let mut explicitly_enabled = BTreeSet::new();
    let mut notes = Vec::new();

    for (feature_id, desired) in &parsed.selection.features {
        let was_customized = match &parsed.defaults_at_export {
            Some(defaults) => defaults.features.get(feature_id) != Some(desired),
            None => true,
        };
        let Some(target_feature) = target_features.get(feature_id.as_str()) else {
            if was_customized {
                notes.push(format!(
                    "Skipped {feature_id}: no longer part of this collection version."
                ));
            }
            continue;
        };
        if target_feature.decision == Decision::Mandatory {
            if !*desired && was_customized {
                notes.push(format!("{} is now always included.", target_feature.title));
            }
            continue;
        }
        if same_recipe || parsed.defaults_at_export.is_none() || was_customized {
            selection.set_feature(feature_id, *desired);
            if *desired && was_customized {
                explicitly_enabled.insert(feature_id.clone());
            }
        }
    }

    // In `recipe_view::effective_features`, two conflicting features that are both desired
    // cancel each other out. Ensure explicit user selections beat shifted recipe defaults.
    for enabled_id in &explicitly_enabled {
        let Some(feature) = target_features.get(enabled_id.as_str()) else {
            continue;
        };
        for conflict in &feature.conflicts {
            let peer_id = &conflict.feature_id;
            if explicitly_enabled.contains(peer_id) {
                continue;
            }
            if let Some(peer) = target_features.get(peer_id.as_str()) {
                if peer.decision != Decision::Mandatory {
                    selection.set_feature(peer_id, false);
                }
            }
        }
        for (peer_id, peer) in &target_features {
            if *peer_id == enabled_id.as_str()
                || explicitly_enabled.contains(*peer_id)
                || peer.decision == Decision::Mandatory
            {
                continue;
            }
            if peer
                .conflicts
                .iter()
                .any(|conflict| conflict.feature_id == *enabled_id)
            {
                selection.set_feature(peer_id, false);
            }
        }
    }

    for (feature_id, input_map) in &parsed.selection.inputs {
        let Some(target_feature) = target_features.get(feature_id.as_str()) else {
            continue;
        };
        for (input_id, value) in input_map {
            let input_customized = match &parsed.defaults_at_export {
                Some(defaults) => {
                    defaults
                        .inputs
                        .get(feature_id)
                        .and_then(|map| map.get(input_id))
                        != Some(value)
                }
                None => true,
            };
            if !same_recipe && !input_customized {
                continue;
            }
            let Some(spec) = target_feature
                .inputs
                .iter()
                .find(|spec| spec.id() == input_id)
            else {
                if input_customized {
                    notes.push(format!(
                        "Skipped removed setting {input_id} on {}.",
                        target_feature.title
                    ));
                }
                continue;
            };
            if input_value_valid(spec, value) {
                selection.set_input(feature_id, input_id, value.clone());
            } else {
                notes.push(format!(
                    "Reset setting {input_id} on {} to its current default because the previous option is no longer available.",
                    target_feature.title
                ));
            }
        }
    }

    let evaluation = evaluate(target_manifest, &selection)?;
    let (manual_breakpoints, dropped_breakpoints) =
        filter_manual_breakpoints(&evaluation, &parsed.manual_breakpoints);
    for bp in dropped_breakpoints {
        notes.push(format!(
            "Removed manual-mod pause after {} component {}: that component is not in the current plan.",
            bp.run_id, bp.component
        ));
    }

    let customized_changes =
        diff_against_defaults(&target_default, &evaluation, &manual_breakpoints);
    let selected_choice_count = evaluation
        .view
        .controls
        .iter()
        .filter(|control| control.selected)
        .count();
    let source_label = parsed
        .source_name
        .as_deref()
        .and_then(sanitize_source_name)
        .or_else(|| sanitize_source_name(fallback_label))
        .unwrap_or_else(|| "Saved choices".to_owned());

    Ok(ImportedModChoices {
        evaluation,
        manual_breakpoints,
        source_label,
        source_recipe_version: parsed.source_recipe_version,
        selected_choice_count,
        customized_count: customized_changes.len(),
        notes,
    })
}

fn sanitize_selection_for_export(
    manifest: &Manifest,
    selection: &NormalizedSelection,
) -> Selection {
    let valid_features = manifest
        .collection
        .features
        .iter()
        .filter(|feature| feature.decision != Decision::Excluded)
        .map(|feature| (feature.id.as_str(), feature))
        .collect::<BTreeMap<_, _>>();
    let mut result = Selection::defaults(&selection.platform);
    for (feature_id, desired) in &selection.features {
        if let Some(feature) = valid_features.get(feature_id.as_str()) {
            if feature.decision != Decision::Mandatory {
                result.set_feature(feature_id, *desired);
            }
        }
    }
    for (feature_id, input_map) in &selection.inputs {
        if let Some(feature) = valid_features.get(feature_id.as_str()) {
            for (input_id, value) in input_map {
                if let Some(spec) = feature.inputs.iter().find(|spec| spec.id() == input_id) {
                    if input_value_valid(spec, value) {
                        result.set_input(feature_id, input_id, value.clone());
                    }
                }
            }
        }
    }
    result
}

fn input_value_valid(spec: &InputSpec, value: &InputValue) -> bool {
    match (spec, value) {
        (InputSpec::Boolean { .. }, InputValue::Boolean(_)) => true,
        (InputSpec::Integer { min, max, .. }, InputValue::Integer(number)) => {
            (*min..=*max).contains(number)
        }
        (InputSpec::Choice { options, .. }, InputValue::Choice(choice)) => {
            options.iter().any(|option| option.id == *choice)
        }
        _ => false,
    }
}

fn format_input_value(value: &InputValue) -> String {
    match value {
        InputValue::Boolean(true) => "Yes".to_owned(),
        InputValue::Boolean(false) => "No".to_owned(),
        InputValue::Integer(number) => number.to_string(),
        InputValue::Choice(choice) => choice.clone(),
    }
}

fn filter_manual_breakpoints(
    evaluation: &SelectionEvaluation,
    requested: &[ManualBreakpoint],
) -> (Vec<ManualBreakpoint>, Vec<ManualBreakpoint>) {
    if requested.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let options = manual_checkpoint::options(&evaluation.plan);
    let mut kept_keys = BTreeSet::new();
    let mut dropped = Vec::new();
    let mut seen = BTreeSet::new();
    for bp in requested {
        let key = (bp.run_id.as_str(), bp.component);
        if !seen.insert((bp.run_id.clone(), bp.component)) {
            continue;
        }
        let available = options.iter().any(|option| {
            option.run_id == key.0
                && option.component == key.1
                && option.unavailable_reason.is_none()
        });
        if available {
            kept_keys.insert((bp.run_id.clone(), bp.component));
        } else {
            dropped.push(bp.clone());
        }
    }
    let kept = options
        .into_iter()
        .filter(|option| {
            option.unavailable_reason.is_none()
                && kept_keys.contains(&(option.run_id.clone(), option.component))
        })
        .map(|option| ManualBreakpoint {
            run_id: option.run_id,
            component: option.component,
        })
        .collect();
    (kept, dropped)
}

fn diff_against_defaults(
    default_eval: &SelectionEvaluation,
    user_eval: &SelectionEvaluation,
    manual_breakpoints: &[ManualBreakpoint],
) -> Vec<String> {
    let default_controls = default_eval
        .view
        .controls
        .iter()
        .map(|control| (control.id.as_str(), control))
        .collect::<BTreeMap<_, _>>();
    let mut changes = Vec::new();

    for control in &user_eval.view.controls {
        let Some(default_control) = default_controls.get(control.id.as_str()) else {
            continue;
        };
        if control.selected != default_control.selected {
            changes.push(format!(
                "{}: {}",
                if control.selected {
                    "Included"
                } else {
                    "Left out"
                },
                control.title
            ));
        }
        for input in &control.inputs {
            let default_value = default_control
                .inputs
                .iter()
                .find(|candidate| candidate.spec.id() == input.spec.id())
                .map(|candidate| &candidate.value);
            if default_value != Some(&input.value) {
                changes.push(format!(
                    "Setting: {} ({}) -> {}",
                    control.title,
                    input.spec.id(),
                    format_input_value(&input.value)
                ));
            }
        }
    }

    for bp in manual_breakpoints {
        changes.push(format!(
            "Manual-mod pause: {} component {}",
            bp.run_id, bp.component
        ));
    }

    changes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::{Conflict, Feature, InputOption, InputSpec, Readiness};
    use std::path::Path;

    fn workspace_root() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .canonicalize()
            .expect("workspace root")
    }

    fn load_manifest(relative: &str) -> Manifest {
        Manifest::load(&workspace_root().join(relative)).expect("load manifest")
    }

    #[test]
    fn roundtrip_preserves_bg_choices_inputs_and_breakpoints_without_paths() {
        let manifest = load_manifest("recipes/curated-full-current");
        let default_eval = evaluate(&manifest, &Selection::defaults("windows")).expect("defaults");
        let mut selection = default_eval.normalized_selection.clone();

        // Toggle an optional control on, a default control off, and modify an input if present.
        let mut toggled_on = None;
        let mut toggled_off = None;
        let mut changed_input = None;
        for control in &default_eval.view.controls {
            if control.decision == Decision::Optional
                && !control.selected
                && control.interactive
                && control.readiness == Readiness::Ready
                && toggled_on.is_none()
            {
                selection.features.insert(control.id.clone(), true);
                toggled_on = Some(control.id.clone());
            } else if control.decision == Decision::Default
                && control.selected
                && control.interactive
                && control.parent.is_none()
                && control.choice_group.is_none()
                && toggled_off.is_none()
            {
                selection.features.insert(control.id.clone(), false);
                toggled_off = Some(control.id.clone());
            }
            if changed_input.is_none() && control.selected {
                for input in &control.inputs {
                    match &input.spec {
                        InputSpec::Integer {
                            id,
                            min,
                            max,
                            default,
                        } if min < max => {
                            let next = if *default == *min { *min + 1 } else { *min };
                            selection
                                .inputs
                                .entry(control.id.clone())
                                .or_default()
                                .insert(id.clone(), InputValue::Integer(next));
                            changed_input =
                                Some((control.id.clone(), id.clone(), InputValue::Integer(next)));
                            break;
                        }
                        InputSpec::Choice {
                            id,
                            default,
                            options,
                        } if options.len() > 1 => {
                            let next = options
                                .iter()
                                .find(|opt| opt.id != *default)
                                .unwrap()
                                .id
                                .clone();
                            selection
                                .inputs
                                .entry(control.id.clone())
                                .or_default()
                                .insert(id.clone(), InputValue::Choice(next.clone()));
                            changed_input =
                                Some((control.id.clone(), id.clone(), InputValue::Choice(next)));
                            break;
                        }
                        InputSpec::Boolean { id, default } => {
                            selection
                                .inputs
                                .entry(control.id.clone())
                                .or_default()
                                .insert(id.clone(), InputValue::Boolean(!*default));
                            changed_input = Some((
                                control.id.clone(),
                                id.clone(),
                                InputValue::Boolean(!*default),
                            ));
                            break;
                        }
                        _ => {}
                    }
                }
            }
        }

        let bp = manual_checkpoint::options(&default_eval.plan)
            .into_iter()
            .find(|opt| opt.unavailable_reason.is_none())
            .map(|opt| ManualBreakpoint {
                run_id: opt.run_id,
                component: opt.component,
            })
            .expect("available breakpoint");

        let exported = build_mod_choices_file(
            &manifest,
            "bg",
            "Chriz Easy BG",
            "0.1.27",
            "2026-12-29T00:00:00Z",
            Some(r"C:\Users\Alice\Games\My BG Run"),
            &selection,
            std::slice::from_ref(&bp),
        )
        .expect("export");
        assert!(!exported.source_name.as_deref().unwrap_or("").contains('\\'));
        assert!(!exported.source_name.as_deref().unwrap_or("").contains(':'));
        assert!(exported.summary.customized_count >= 2);

        let json = serialize_mod_choices_file(&exported).expect("serialize");
        let imported =
            import_mod_choices_json(json.as_bytes(), "fallback.json", "bg", &manifest, "0.1.27")
                .expect("import");

        assert!(
            imported.notes.is_empty(),
            "unexpected notes: {:?}",
            imported.notes
        );
        if let Some(id) = toggled_on {
            assert_eq!(
                imported.evaluation.normalized_selection.features.get(&id),
                Some(&true)
            );
        }
        if let Some(id) = toggled_off {
            assert_eq!(
                imported.evaluation.normalized_selection.features.get(&id),
                Some(&false)
            );
        }
        if let Some((fid, iid, expected)) = changed_input {
            assert_eq!(
                imported
                    .evaluation
                    .normalized_selection
                    .inputs
                    .get(&fid)
                    .and_then(|map| map.get(&iid)),
                Some(&expected)
            );
        }
        assert_eq!(imported.manual_breakpoints, vec![bp]);
    }

    #[test]
    fn roundtrip_iwd_and_wrong_flavor_rejection_has_no_bg_words() {
        let manifest = load_manifest("recipes/iwd-current");
        let default_eval =
            evaluate(&manifest, &Selection::defaults("windows")).expect("iwd defaults");
        let exported = build_mod_choices_file(
            &manifest,
            "iwd",
            "Chriz Easy IWD",
            "0.1.51",
            "2026-12-29T00:00:00Z",
            Some("My IWD Run"),
            &default_eval.normalized_selection,
            &[],
        )
        .expect("export iwd");
        let json = serialize_mod_choices_file(&exported).expect("serialize");
        let imported =
            import_mod_choices_json(json.as_bytes(), "iwd.json", "iwd", &manifest, "0.1.51")
                .expect("import iwd");
        assert_eq!(imported.customized_count, 0);
        assert!(imported.notes.is_empty());

        let err = import_mod_choices_json(json.as_bytes(), "iwd.json", "bg", &manifest, "0.1.51")
            .expect_err("bg must reject iwd");
        assert!(matches!(err, ModChoicesError::WrongFlavor));
        let message = err.to_string();
        for forbidden in ["Baldur", "BG1", "BG2", "CEBG", "Dragonspear", "EET"] {
            assert!(
                !message.contains(forbidden),
                "error leaked {forbidden}: {message}"
            );
        }
    }

    #[test]
    fn cross_version_adopts_new_defaults_keeps_explicit_choices_and_resolves_conflicts() {
        let mut old_manifest = load_manifest("engine/tests/fixtures/manifest");
        // Add synthetic features modeling every cross-version case.
        let make_feature = |id: &str,
                            title: &str,
                            decision: Decision,
                            conflicts: Vec<&str>,
                            inputs: Vec<InputSpec>| Feature {
            id: id.to_owned(),
            title: title.to_owned(),
            description: "Synthetic test feature".to_owned(),
            category: "rules".to_owned(),
            source_label: None,
            group_label: None,
            choice_group: None,
            decision,
            readiness: Readiness::Ready,
            unavailable_reason: None,
            parent: None,
            components: Vec::new(),
            core_components: None,
            requires: Vec::new(),
            requires_any: Vec::new(),
            conflicts: conflicts
                .into_iter()
                .map(|peer| Conflict {
                    feature_id: peer.to_owned(),
                    reason: "Mutually exclusive".to_owned(),
                })
                .collect(),
            inputs,
        };

        old_manifest.collection.features.extend([
            make_feature(
                "removed-custom",
                "Removed Custom",
                Decision::Optional,
                vec![],
                vec![],
            ),
            make_feature(
                "shifted-untouched",
                "Shifted Untouched",
                Decision::Optional,
                vec![],
                vec![],
            ),
            make_feature(
                "user-pick",
                "User Pick",
                Decision::Optional,
                vec!["peer-default"],
                vec![],
            ),
            make_feature(
                "peer-default",
                "Peer Default",
                Decision::Optional,
                vec!["user-pick"],
                vec![],
            ),
            make_feature(
                "input-feature",
                "Input Feature",
                Decision::Default,
                vec![],
                vec![InputSpec::Choice {
                    id: "style".to_owned(),
                    default: "a".to_owned(),
                    options: vec![
                        InputOption {
                            id: "a".to_owned(),
                            title: "A".to_owned(),
                            answer: "1".to_owned(),
                        },
                        InputOption {
                            id: "b".to_owned(),
                            title: "B".to_owned(),
                            answer: "2".to_owned(),
                        },
                    ],
                }],
            ),
        ]);

        let default_old = evaluate(&old_manifest, &Selection::defaults("windows")).unwrap();
        let mut selection = default_old.normalized_selection.clone();
        selection.features.insert("removed-custom".to_owned(), true);
        selection.features.insert("user-pick".to_owned(), true);
        selection
            .inputs
            .entry("input-feature".to_owned())
            .or_default()
            .insert("style".to_owned(), InputValue::Choice("b".to_owned()));

        let exported = build_mod_choices_file(
            &old_manifest,
            "bg",
            "Chriz Easy BG",
            "1.0.0",
            "2026-12-29T00:00:00Z",
            None,
            &selection,
            &[],
        )
        .unwrap();
        let json = serialize_mod_choices_file(&exported).unwrap();

        let mut new_manifest = load_manifest("engine/tests/fixtures/manifest");
        new_manifest.collection.features.extend([
            make_feature(
                "shifted-untouched",
                "Shifted Untouched",
                Decision::Default,
                vec![],
                vec![],
            ),
            make_feature(
                "new-default",
                "New Default",
                Decision::Default,
                vec![],
                vec![],
            ),
            make_feature(
                "new-optional",
                "New Optional",
                Decision::Optional,
                vec![],
                vec![],
            ),
            make_feature(
                "user-pick",
                "User Pick",
                Decision::Optional,
                vec!["peer-default"],
                vec![],
            ),
            // Peer shifted to Default while user explicitly enabled user-pick.
            make_feature(
                "peer-default",
                "Peer Default",
                Decision::Default,
                vec!["user-pick"],
                vec![],
            ),
            make_feature(
                "input-feature",
                "Input Feature",
                Decision::Default,
                vec![],
                vec![InputSpec::Choice {
                    id: "style".to_owned(),
                    default: "a".to_owned(),
                    options: vec![InputOption {
                        id: "a".to_owned(),
                        title: "A".to_owned(),
                        answer: "1".to_owned(),
                    }],
                }],
            ),
        ]);

        let imported =
            import_mod_choices_json(json.as_bytes(), "old.json", "bg", &new_manifest, "1.1.0")
                .unwrap();

        // Untouched feature adopts new default; brand new default is ON; new optional stays OFF.
        assert!(
            imported
                .evaluation
                .view
                .control("shifted-untouched")
                .unwrap()
                .selected
        );
        assert!(
            imported
                .evaluation
                .view
                .control("new-default")
                .unwrap()
                .selected
        );
        assert!(
            !imported
                .evaluation
                .view
                .control("new-optional")
                .unwrap()
                .selected
        );
        // Explicit choice beats newly defaulted conflicting peer (no mutual cancellation!).
        assert!(
            imported
                .evaluation
                .view
                .control("user-pick")
                .unwrap()
                .selected
        );
        assert!(
            !imported
                .evaluation
                .view
                .control("peer-default")
                .unwrap()
                .selected
        );
        // Removed custom feature and removed choice option both produce clear notes.
        assert!(imported.notes.iter().any(|n| n.contains("removed-custom")));
        assert!(imported
            .notes
            .iter()
            .any(|n| n.contains("style") && n.contains("Input Feature")));
        assert_eq!(
            imported.evaluation.normalized_selection.inputs["input-feature"]["style"],
            InputValue::Choice("a".to_owned())
        );
    }

    #[test]
    fn rejects_invalid_or_oversized_json() {
        let manifest = load_manifest("engine/tests/fixtures/manifest");
        assert!(matches!(
            import_mod_choices_json(b"not json", "x.json", "bg", &manifest, "1.0.0"),
            Err(ModChoicesError::InvalidFormat(_))
        ));
        assert!(matches!(
            import_mod_choices_json(br#"{"hello":"world"}"#, "x.json", "bg", &manifest, "1.0.0"),
            Err(ModChoicesError::InvalidFormat(_))
        ));
        let oversized = vec![b' '; MAX_MOD_CHOICES_BYTES + 1];
        assert!(matches!(
            import_mod_choices_json(&oversized, "x.json", "bg", &manifest, "1.0.0"),
            Err(ModChoicesError::TooLarge)
        ));
    }

    #[test]
    fn imports_install_receipt_and_checks_flavor() {
        let manifest = load_manifest("recipes/curated-full-current");
        let default_eval = evaluate(&manifest, &Selection::defaults("windows")).unwrap();
        let receipt_json = serde_json::json!({
            "schema_version": 2,
            "install_id": "inst-1",
            "attempt_id": "att-1",
            "evidence_attempt_id": "att-1",
            "managed_root": "C:\\Games\\Test",
            "staged_bg1": "C:\\Games\\Test\\bg1",
            "staged_bg2": "C:\\Games\\Test\\game",
            "started_at_millis": 1,
            "completed_at_millis": 2,
            "outcome": { "status": "succeeded" },
            "versions": { "application": "0.1.29", "engine": "0.1.0", "manifest_schema": 2, "recipe": "0.1.26" },
            "source_games": [
                { "role": "bgee_sod", "storefront": "steam", "version": "2.7.3.0", "fingerprint": "abc" },
                { "role": "bg2ee", "storefront": "steam", "version": "2.7.3.0", "fingerprint": "def" }
            ],
            "recipe_payload_sha256": "00",
            "recipe_envelope_sha256": "00",
            "selection_sha256": "00",
            "normalized_selection": default_eval.normalized_selection,
            "plan_sha256": "00",
            "plan": { "runs": [] },
            "artifacts": [],
            "weidu_tools": [],
            "runs": [],
            "final_state": null
        });
        let bytes = serde_json::to_vec(&receipt_json).unwrap();
        let imported =
            import_mod_choices_json(&bytes, "install-receipt.json", "bg", &manifest, "0.1.27")
                .unwrap();
        assert_eq!(imported.source_recipe_version, "0.1.26");

        let iwd_manifest = load_manifest("recipes/iwd-current");
        assert!(matches!(
            import_mod_choices_json(
                &bytes,
                "install-receipt.json",
                "iwd",
                &iwd_manifest,
                "0.1.51"
            ),
            Err(ModChoicesError::WrongFlavor)
        ));
    }
}

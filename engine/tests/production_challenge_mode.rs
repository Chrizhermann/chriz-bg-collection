//! Challenge Mode in both production profiles: the bundled public-alpha `manifest/` and the
//! curated `recipes/curated-full-current/`. Static recipe evaluation only; no game install.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use bg_engine::recipe_view::{
    evaluate, evaluate_preset, feature_group_changes, FeatureGroupState, FeatureGroupTarget,
    SelectionEvaluation,
};
use bg_engine::resolve::Selection;
use bg_engine::Manifest;

const GROUP: &str = "challenge-mode";
const MEMBERS: [&str; 11] = [
    "feature:chriz-bg-rebalance:component-301",
    "feature:chriz-bg-modpack:component-235",
    "feature:chriz-bg-rebalance:component-110",
    "feature:chriz-sod-remix:component-257",
    CAMPAIGN_XP_CAPS,
    CHAPTER_XP_CAPS,
    EET_WORLD_PROGRESSION,
    "feature:chriz-bg-modpack:component-696",
    "feature:chriz-bg-rebalance:component-370",
    "feature:chriz-bg-rebalance:component-372",
    "feature:chriz-bg-modpack:component-710",
];
/// Since BG 0.1.29 (0.1.26), all 11 Challenge Mode members are installed ON by default and stay
/// dormant-safe / live-toggleable under EEex (`CBRCHM`) so Gold, Silver, and Custom runs switch
/// cleanly at New Game without reinstalling.
const EET_WORLD_PROGRESSION: &str = "feature:chriz-bg-modpack:component-680";
const CAMPAIGN_XP_CAPS: &str = "feature:chriz-bg-modpack:component-650";
const SOA_XP_CAP: &str = "feature:chriz-bg-modpack:component-651";
const CHAPTER_XP_CAPS: &str = "feature:chriz-bg-modpack:component-652";
const CAMPAIGN_XP_RUN: &str = "chriz-bg-modpack-campaign-xp-bg2";
/// Normal defaults that are explicitly not Challenge Mode members.
const NORMAL_DEFAULTS: [&str; 4] = [
    "feature:chriz-bg-rebalance:component-302", // Flail of the Ages balance
    "feature:chriz-bg-rebalance:component-130", // Elemental arrows: BG2 damage
    "feature:chriz-bg-rebalance:component-310", // Party physical resistance, 90% cap
    "feature:chriz-bg-rebalance:component-111", // Dragon wing buffet spacing
];
const DRAGON_MELEE: &str = "feature:chriz-bg-rebalance:component-110";
const STRICT_POTIONS: &str = "feature:chriz-bg-rebalance:component-330";
const GENIUS_STACKS: &str = "feature:chriz-bg-rebalance:component-331";

fn profiles() -> Vec<(&'static str, Manifest)> {
    ["../manifest", "../recipes/curated-full-current"]
        .into_iter()
        .map(|dir| {
            let manifest =
                Manifest::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(dir)).unwrap();
            (dir, manifest)
        })
        .collect()
}

fn recommended_selection(manifest: &Manifest) -> Selection {
    Selection {
        platform: "windows".to_owned(),
        choices: manifest.presets["chris-recommended"].selections.clone(),
    }
}

fn apply(selection: &Selection, changes: &BTreeMap<String, bool>) -> Selection {
    let mut selection = selection.clone();
    for (feature, selected) in changes {
        selection.set_feature(feature, *selected);
    }
    selection
}

fn installed_components(evaluation: &SelectionEvaluation) -> BTreeSet<(String, u32)> {
    evaluation
        .plan
        .runs
        .iter()
        .flat_map(|run| {
            run.components
                .iter()
                .map(|component| (run.run_id.clone(), *component))
        })
        .collect()
}

fn member_components(manifest: &Manifest, members: &[&str]) -> BTreeSet<(String, u32)> {
    manifest
        .collection
        .features
        .iter()
        .filter(|feature| members.contains(&feature.id.as_str()))
        .flat_map(|feature| {
            feature
                .components
                .iter()
                .map(|component| (component.run_id.clone(), component.component))
        })
        .collect()
}

fn selected(evaluation: &SelectionEvaluation) -> BTreeMap<String, bool> {
    evaluation
        .view
        .controls
        .iter()
        .map(|control| (control.id.clone(), control.selected))
        .collect()
}

#[test]
fn both_profiles_define_challenge_mode_with_the_same_eleven_default_members() {
    for (dir, manifest) in profiles() {
        let groups = &manifest.collection.feature_groups;
        let group = groups
            .iter()
            .find(|group| group.id == GROUP)
            .unwrap_or_else(|| panic!("missing {GROUP} in {dir}"));
        assert_eq!(group.title, "Challenge Mode", "{dir}");
        assert_eq!(group.members, MEMBERS, "{dir}");
        assert!(group.variants.is_empty(), "{dir}");
        for preset in manifest.presets.values() {
            assert!(
                !preset.selections.contains_key(GROUP),
                "{dir} {}",
                preset.id
            );
            if preset.id == "chris-recommended" {
                for member in MEMBERS {
                    assert_eq!(
                        preset.selections.get(member).map(String::as_str),
                        Some("on"),
                        "{dir} {} {member}",
                        preset.id
                    );
                }
            }
        }
    }
}

#[test]
fn chris_recommended_keeps_challenge_mode_on_with_every_member_available() {
    for (dir, manifest) in profiles() {
        let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        let state = evaluation.group(GROUP).unwrap();
        assert_eq!(state.state, FeatureGroupState::On, "{dir}");
        assert!(state.unavailable_members.is_empty(), "{dir}");
        assert_eq!(state.disabled_reason, None, "{dir}");
        assert!(state.variants.is_empty(), "{dir}");
        assert!(
            evaluation.view.control(GENIUS_STACKS).unwrap().selected,
            "{dir}"
        );
        for option in [STRICT_POTIONS, GENIUS_STACKS] {
            let control = evaluation.view.control(option).unwrap();
            assert_eq!(
                control.group_label.as_deref(),
                Some("Potion uniqueness"),
                "{dir} {option}"
            );
            assert_eq!(control.choice_available, Some(true), "{dir} {option}");
        }
        for feature in NORMAL_DEFAULTS {
            assert!(
                evaluation.view.control(feature).unwrap().selected,
                "{dir} {feature}"
            );
        }
    }
}

#[test]
fn turning_challenge_mode_off_clears_its_members_and_on_restores_recommended() {
    for (dir, manifest) in profiles() {
        let base = recommended_selection(&manifest);
        let recommended = evaluate(&manifest, &base).unwrap();
        assert_eq!(
            recommended.group(GROUP).unwrap().state,
            FeatureGroupState::On,
            "{dir}"
        );

        let off_changes =
            feature_group_changes(&manifest, &base, GROUP, FeatureGroupTarget::Off).unwrap();
        let expected_off = MEMBERS
            .iter()
            .map(|id| ((*id).to_owned(), false))
            .collect::<BTreeMap<_, _>>();
        assert_eq!(off_changes, expected_off, "{dir}");
        let off_selection = apply(&base, &off_changes);
        let off = evaluate(&manifest, &off_selection).unwrap();
        assert_eq!(
            off.group(GROUP).unwrap().state,
            FeatureGroupState::Off,
            "{dir}"
        );

        let before = selected(&recommended);
        let after = selected(&off);
        for (id, was_selected) in &before {
            if MEMBERS.contains(&id.as_str()) {
                assert!(*was_selected && !after[id], "{dir} {id}");
            } else {
                assert_eq!(after[id], *was_selected, "{dir} {id} changed");
            }
        }
        let added = installed_components(&off)
            .difference(&installed_components(&recommended))
            .cloned()
            .collect::<BTreeSet<_>>();
        let removed = installed_components(&recommended)
            .difference(&installed_components(&off))
            .cloned()
            .collect::<BTreeSet<_>>();
        assert!(added.is_empty(), "{dir}: {added:?}");
        assert_eq!(removed, member_components(&manifest, &MEMBERS), "{dir}");
        assert!(off.view.control(GENIUS_STACKS).unwrap().selected, "{dir}");

        let off_runs = off
            .plan
            .runs
            .iter()
            .map(|run| run.run_id.as_str())
            .collect::<Vec<_>>();
        assert_eq!(
            recommended
                .plan
                .runs
                .iter()
                .map(|run| run.run_id.as_str())
                .filter(|run_id| off_runs.contains(run_id))
                .collect::<Vec<_>>(),
            off_runs,
            "{dir}"
        );
        let member_comps = member_components(&manifest, &MEMBERS);
        for run in recommended
            .plan
            .runs
            .iter()
            .filter(|run| !off_runs.contains(&run.run_id.as_str()))
        {
            assert!(
                run.components
                    .iter()
                    .all(|component| member_comps.contains(&(run.run_id.clone(), *component))),
                "{dir}: removed run {} contains non-member components",
                run.run_id
            );
        }
        assert_eq!(off.findings, recommended.findings, "{dir}");
        for feature in NORMAL_DEFAULTS {
            assert!(
                off.view.control(feature).unwrap().selected,
                "{dir} {feature}"
            );
        }

        let on_changes =
            feature_group_changes(&manifest, &off_selection, GROUP, FeatureGroupTarget::On)
                .unwrap();
        let on = evaluate(&manifest, &apply(&off_selection, &on_changes)).unwrap();
        assert_eq!(
            on.group(GROUP).unwrap().state,
            FeatureGroupState::On,
            "{dir}"
        );
        assert_eq!(
            on.normalized_selection, recommended.normalized_selection,
            "{dir}"
        );
        assert_eq!(on.plan, recommended.plan, "{dir}");
        assert!(on.view.control(GENIUS_STACKS).unwrap().selected, "{dir}");
    }
}

#[test]
fn a_hand_changed_member_makes_the_group_mixed_without_touching_the_others() {
    for (dir, manifest) in profiles() {
        let base = recommended_selection(&manifest);
        let mut selection = base.clone();
        selection.set_feature(MEMBERS[3], false);
        let evaluation = evaluate(&manifest, &selection).unwrap();
        let state = evaluation.group(GROUP).unwrap();
        assert_eq!(state.state, FeatureGroupState::Mixed, "{dir}");
        let expected_selected: Vec<&str> = MEMBERS
            .iter()
            .copied()
            .filter(|member| *member != MEMBERS[3])
            .collect();
        assert_eq!(state.selected_members, expected_selected, "{dir}");
        assert!(
            !evaluation.view.control(MEMBERS[3]).unwrap().selected,
            "{dir}"
        );
        for member in &expected_selected {
            assert!(
                evaluation.view.control(member).unwrap().selected,
                "{dir} {member}"
            );
        }
    }
}

#[test]
fn without_scs_dragon_melee_is_unavailable_and_never_forced_on() {
    for (dir, manifest) in profiles() {
        let recommended = recommended_selection(&manifest);
        let off_changes =
            feature_group_changes(&manifest, &recommended, GROUP, FeatureGroupTarget::Off).unwrap();
        let mut base = apply(&recommended, &off_changes);
        base.set_feature("mod:stratagems", false);
        let evaluation = evaluate(&manifest, &base).unwrap();
        let state = evaluation.group(GROUP).unwrap();
        assert_eq!(state.available_members.len(), MEMBERS.len() - 1, "{dir}");
        assert_eq!(
            state
                .unavailable_members
                .iter()
                .map(|member| (member.feature_id.as_str(), member.reason.as_str()))
                .collect::<Vec<_>>(),
            [(DRAGON_MELEE, "Requires Curated SCS core.")],
            "{dir}"
        );

        let changes =
            feature_group_changes(&manifest, &base, GROUP, FeatureGroupTarget::On).unwrap();
        let mut on_sel = apply(&base, &changes);
        let on = evaluate(&manifest, &on_sel).unwrap();
        let state = on.group(GROUP).unwrap();
        assert_eq!(state.state, FeatureGroupState::On, "{dir}");
        assert_eq!(state.selected_members.len(), MEMBERS.len() - 1, "{dir}");
        assert!(!on.view.control(DRAGON_MELEE).unwrap().selected, "{dir}");
        assert!(
            !installed_components(&on).contains(&("chriz-bg-rebalance-bg2".to_owned(), 110)),
            "{dir}"
        );

        // Re-enabling SCS leaves the group ON and restores DRAGON_MELEE because it is default.
        on_sel.set_feature("mod:stratagems", true);
        let restored = evaluate(&manifest, &on_sel).unwrap();
        assert_eq!(
            restored.group(GROUP).unwrap().state,
            FeatureGroupState::On,
            "{dir}"
        );
        assert!(
            restored.view.control(DRAGON_MELEE).unwrap().selected,
            "{dir}"
        );
    }
}

#[test]
fn one_switch_controls_campaign_xp_caps_with_chapter_caps() {
    for (dir, manifest) in profiles() {
        let base = recommended_selection(&manifest);
        let recommended = evaluate(&manifest, &base).unwrap();
        assert_eq!(
            recommended.plan.components_for(CAMPAIGN_XP_RUN),
            Some(&[650, 652][..]),
            "{dir}"
        );

        let off_changes =
            feature_group_changes(&manifest, &base, GROUP, FeatureGroupTarget::Off).unwrap();
        let off_selection = apply(&base, &off_changes);
        let off = evaluate(&manifest, &off_selection).unwrap();
        assert_eq!(off.plan.components_for(CAMPAIGN_XP_RUN), None, "{dir}");
        assert_eq!(
            off.view
                .control(CHAPTER_XP_CAPS)
                .unwrap()
                .unavailable_reason
                .as_deref(),
            Some("Requires Campaign XP caps with banked XP (experimental)."),
            "{dir}"
        );
        let state = off.group(GROUP).unwrap();
        assert!(
            state
                .available_members
                .contains(&CHAPTER_XP_CAPS.to_owned()),
            "{dir}"
        );
        assert!(
            !state.available_members.contains(&SOA_XP_CAP.to_owned()),
            "{dir}"
        );

        let on_changes =
            feature_group_changes(&manifest, &off_selection, GROUP, FeatureGroupTarget::On)
                .unwrap();
        assert_eq!(on_changes.get(CAMPAIGN_XP_CAPS), Some(&true), "{dir}");
        assert_eq!(on_changes.get(CHAPTER_XP_CAPS), Some(&true), "{dir}");
        assert!(!on_changes.contains_key(SOA_XP_CAP), "{dir}");
        let on = evaluate(&manifest, &apply(&off_selection, &on_changes)).unwrap();
        assert_eq!(
            on.group(GROUP).unwrap().state,
            FeatureGroupState::On,
            "{dir}"
        );
        assert_eq!(
            on.plan.components_for(CAMPAIGN_XP_RUN),
            Some(&[650, 652][..]),
            "{dir}"
        );
    }
}

#[test]
fn a_ticked_shadows_of_amn_cap_stays_and_keeps_chapter_caps_out() {
    for (dir, manifest) in profiles() {
        let mut base = recommended_selection(&manifest);
        base.set_feature(MEMBERS[0], false);
        base.set_feature(CHAPTER_XP_CAPS, false);
        base.set_feature(SOA_XP_CAP, true);
        let before = evaluate(&manifest, &base).unwrap();
        let state = before.group(GROUP).unwrap();
        assert_eq!(state.state, FeatureGroupState::Mixed, "{dir}");
        let conflict = "Choose either chapter-by-chapter XP caps or the Shadows of Amn cap.";
        let unavailable = state
            .unavailable_members
            .iter()
            .map(|member| (member.feature_id.as_str(), member.reason.as_str()))
            .collect::<Vec<_>>();
        assert_eq!(unavailable, [(CHAPTER_XP_CAPS, conflict)], "{dir}");

        let changes =
            feature_group_changes(&manifest, &base, GROUP, FeatureGroupTarget::On).unwrap();
        assert_eq!(changes.get(MEMBERS[0]), Some(&true), "{dir}");
        assert!(!changes.contains_key(CHAPTER_XP_CAPS), "{dir}");
        assert!(!changes.contains_key(SOA_XP_CAP), "{dir}");
        let on = evaluate(&manifest, &apply(&base, &changes)).unwrap();
        let state = on.group(GROUP).unwrap();
        assert_eq!(state.state, FeatureGroupState::On, "{dir}");
        assert_eq!(state.unavailable_members.len(), 1, "{dir}");
        assert_eq!(state.unavailable_members[0].reason, conflict, "{dir}");
        assert!(on.view.control(SOA_XP_CAP).unwrap().selected, "{dir}");
        assert_eq!(
            on.plan.components_for(CAMPAIGN_XP_RUN),
            Some(&[650, 651][..]),
            "{dir}"
        );
    }
}

#[test]
fn a_ticked_shadows_of_amn_cap_alone_takes_effect_when_the_group_turns_on_campaign_caps() {
    for (dir, manifest) in profiles() {
        let recommended = recommended_selection(&manifest);
        let off_changes =
            feature_group_changes(&manifest, &recommended, GROUP, FeatureGroupTarget::Off).unwrap();
        let mut base = apply(&recommended, &off_changes);
        base.set_feature(SOA_XP_CAP, true);
        let before = evaluate(&manifest, &base).unwrap();
        let state = before.group(GROUP).unwrap();
        assert_eq!(state.state, FeatureGroupState::Off, "{dir}");
        assert_eq!(state.unavailable_members.len(), 1, "{dir}");
        assert_eq!(
            state.unavailable_members[0].reason,
            "Choose either chapter-by-chapter XP caps or the Shadows of Amn cap.",
            "{dir}"
        );
        let changes =
            feature_group_changes(&manifest, &base, GROUP, FeatureGroupTarget::On).unwrap();
        let on = evaluate(&manifest, &apply(&base, &changes)).unwrap();
        assert_eq!(
            on.group(GROUP).unwrap().state,
            FeatureGroupState::On,
            "{dir}"
        );
        assert_eq!(
            on.plan.components_for(CAMPAIGN_XP_RUN),
            Some(&[650, 651][..]),
            "{dir}"
        );
    }
}

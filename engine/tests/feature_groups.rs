//! Feature groups (Challenge Mode): schema stability, validation, derived state, and the
//! group-to-member change expansion, including choice-group variants.

use std::collections::BTreeMap;
use std::path::PathBuf;

use bg_engine::digest::{plan_digest, selection_digest, sha256_bytes};
use bg_engine::manifest::{
    Collection, Component, ComponentRef, Conflict, Decision, Feature, FeatureGroup,
    FeatureGroupVariant, InvocationMode, Phase, Readiness, Run,
};
use bg_engine::recipe_view::{
    evaluate, evaluate_preset, feature_group_changes, FeatureGroupState, FeatureGroupTarget,
    SelectionEvaluation,
};
use bg_engine::resolve::Selection;
use bg_engine::validate::{
    validate, Finding, Severity, RULE_FEATURE_GROUP_CONTENT, RULE_FEATURE_GROUP_IDS,
    RULE_FEATURE_GROUP_MEMBERS, RULE_FEATURE_GROUP_MEMBER_CONFLICTS,
    RULE_FEATURE_GROUP_MEMBER_DECISIONS, RULE_FEATURE_GROUP_VARIANTS,
};
use bg_engine::Manifest;

const RUN: &str = "grouprun";

fn engine_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn fixture() -> Manifest {
    Manifest::load(&engine_dir().join("tests/fixtures/manifest")).unwrap()
}

fn feature(id: &str, decision: Decision, component: u32) -> Feature {
    Feature {
        id: id.to_owned(),
        title: format!("Title {id}"),
        description: format!("Description for {id}"),
        category: "difficulty".to_owned(),
        source_label: None,
        group_label: None,
        choice_group: None,
        decision,
        readiness: Readiness::Ready,
        unavailable_reason: None,
        parent: None,
        components: vec![ComponentRef {
            run_id: RUN.to_owned(),
            component,
        }],
        requires: Vec::new(),
        requires_any: Vec::new(),
        conflicts: Vec::new(),
        inputs: Vec::new(),
        core_components: None,
    }
}

fn group(id: &str, members: &[&str]) -> FeatureGroup {
    FeatureGroup {
        id: id.to_owned(),
        title: "Challenge Mode".to_owned(),
        description: "Stricter rules for a harder game.".to_owned(),
        members: members.iter().map(|member| (*member).to_owned()).collect(),
        variants: Vec::new(),
    }
}

/// Fixture plus one run whose components are owned by:
/// - `a`, `b`, `c`: optional members of `challenge-mode` (`c` requires the optional `gate`);
/// - `gate` (optional), `normal` (default), `always` (mandatory), `excluded`, and two
///   choice-group alternatives.
fn grouped_manifest() -> Manifest {
    let mut manifest = fixture();
    let components = [1, 2, 3, 4, 5, 6, 7, 8, 9];
    let mut installer = manifest.mods["eefixpack"].clone();
    installer.id = RUN.to_owned();
    installer.name = RUN.to_owned();
    installer.tp2 = format!("{RUN}/{RUN}.tp2");
    installer.invocation_mode = InvocationMode::ExplicitTp2;
    installer.components = components
        .iter()
        .map(|id| Component {
            id: *id,
            name: format!("Component {id}"),
            stdin: None,
            prompts: Vec::new(),
            config_files: Vec::new(),
        })
        .collect();
    manifest.mods.insert(RUN.to_owned(), installer);
    let artifact = manifest.artifacts.get_mut("eefixpack").unwrap();
    artifact.archive.publish_roots.push(RUN.to_owned());
    artifact.archive.tp2_paths.push(format!("{RUN}/{RUN}.tp2"));
    manifest.collection.runs.push(Run {
        run_id: RUN.to_owned(),
        mod_id: RUN.to_owned(),
        phase: Phase::Bg2Preparation,
        components: components.to_vec(),
        args: Vec::new(),
        postconditions: Vec::new(),
    });

    let mut c = feature("c", Decision::Optional, 3);
    c.requires = vec!["gate".to_owned()];
    let mut first_choice = feature("choice-one", Decision::Optional, 8);
    let mut second_choice = feature("choice-two", Decision::Optional, 9);
    for (choice, other) in [
        (&mut first_choice, "choice-two"),
        (&mut second_choice, "choice-one"),
    ] {
        choice.choice_group = Some("pick".to_owned());
        choice.group_label = Some("Pick one".to_owned());
        choice.conflicts = vec![Conflict {
            feature_id: other.to_owned(),
            reason: "Choose one.".to_owned(),
        }];
    }
    manifest.collection.features.extend([
        feature("a", Decision::Optional, 1),
        feature("b", Decision::Optional, 2),
        c,
        feature("gate", Decision::Optional, 4),
        feature("normal", Decision::Default, 5),
        feature("always", Decision::Mandatory, 6),
        feature("excluded", Decision::Excluded, 7),
        first_choice,
        second_choice,
    ]);
    manifest.collection.feature_groups = vec![group("challenge-mode", &["a", "b", "c"])];
    manifest
}

fn selection(choices: &[(&str, &str)]) -> Selection {
    Selection {
        platform: "windows".to_owned(),
        choices: choices
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect(),
    }
}

fn with_changes(base: &Selection, changes: &BTreeMap<String, bool>) -> Selection {
    let mut selection = base.clone();
    for (feature, selected) in changes {
        selection.set_feature(feature, *selected);
    }
    selection
}

fn group_errors(findings: &[Finding]) -> Vec<(&'static str, String)> {
    findings
        .iter()
        .filter(|finding| {
            finding.severity == Severity::Error && finding.rule.starts_with("feature-group")
        })
        .map(|finding| (finding.rule, finding.message.clone()))
        .collect()
}

fn assert_group_error(manifest: &Manifest, rule: &str, fragment: &str) {
    let findings = validate(manifest);
    let errors = group_errors(&findings);
    assert!(
        errors
            .iter()
            .any(|(found, message)| *found == rule && message.contains(fragment)),
        "expected {rule} containing {fragment:?}, got {errors:?}"
    );
}

fn controls_selected(evaluation: &SelectionEvaluation) -> BTreeMap<String, bool> {
    evaluation
        .view
        .controls
        .iter()
        .map(|control| (control.id.clone(), control.selected))
        .collect()
}

// --- Schema and identity stability -------------------------------------------------------

/// Digests of recipes without groups, captured from the engine before feature groups existed
/// (commit 536e216). Equal values prove that the new optional field changes neither the frozen
/// collection serialization nor any selection or plan identity of existing recipes and receipts.
const FIXTURE_COLLECTION_JSON_SHA256: &str =
    "44599ccd32f8c391c5a60deb808a602efa359c83757298786163c1f56450e481";
const FIXTURE_COLLECTION_TOML_SHA256: &str =
    "725c8b18315ae492c4550c1d0e3c1be5c0194afe728c6b7c10508aa4c7b28ceb";
const FIXTURE_SELECTION_SHA256: &str =
    "871c4de396ee3a57f5c7a2b11634c0ecbbfff4f10a5f35347a03a0d435c25479";
const FIXTURE_PLAN_SHA256: &str =
    "6f23bb10da82b8a196d50cdfbe0a86f583cc4df842d62052e624fb9b14bd5c90";

#[test]
fn recipe_without_groups_serializes_and_digests_exactly_as_before() {
    let manifest = fixture();
    assert!(manifest.collection.feature_groups.is_empty());
    let json = serde_json::to_vec(&manifest.collection).unwrap();
    let toml_text = toml::to_string(&manifest.collection).unwrap();
    assert!(!String::from_utf8_lossy(&json).contains("feature_groups"));
    assert!(!toml_text.contains("feature_groups"));
    assert_eq!(sha256_bytes(&json), FIXTURE_COLLECTION_JSON_SHA256);
    assert_eq!(
        sha256_bytes(toml_text.as_bytes()),
        FIXTURE_COLLECTION_TOML_SHA256
    );

    let evaluation = evaluate_preset(&manifest, "recommended", "windows").unwrap();
    assert!(evaluation.groups.is_empty());
    assert!(evaluation.view.groups.is_empty());
    let evaluation_json = serde_json::to_string(&evaluation).unwrap();
    assert!(!evaluation_json.contains("\"groups\""), "{evaluation_json}");
    assert_eq!(
        selection_digest(&evaluation.normalized_selection).unwrap(),
        FIXTURE_SELECTION_SHA256
    );
    assert_eq!(plan_digest(&evaluation.plan).unwrap(), FIXTURE_PLAN_SHA256);
}

/// Digests of a recipe with a group but no variants, and of one evaluation of it, captured from
/// the engine before variants existed (commit be09eb9). Equal values prove that the new optional
/// field changes neither the frozen serialization of existing groups nor what the app receives.
const GROUPED_COLLECTION_JSON_SHA256: &str =
    "c911b70941cecf0e0e922305f4f5cf01eee102cf709ea62038fdf9489bc9296d";
const GROUPED_COLLECTION_TOML_SHA256: &str =
    "177098c538e06cd151d1a7830475294f9c7a05b7a6369b3f87035834dab445e2";
const GROUPED_EVALUATION_JSON_SHA256: &str =
    "556ff6dc4d8361a8433ebf97f35d1a8e4c4642bb775d80f3c2da0821057e9992";

#[test]
fn a_group_without_variants_serializes_and_evaluates_exactly_as_before_variants() {
    let manifest = grouped_manifest();
    assert!(manifest.collection.feature_groups[0].variants.is_empty());
    let json = serde_json::to_vec(&manifest.collection).unwrap();
    let toml_text = toml::to_string(&manifest.collection).unwrap();
    assert_eq!(sha256_bytes(&json), GROUPED_COLLECTION_JSON_SHA256);
    assert_eq!(
        sha256_bytes(toml_text.as_bytes()),
        GROUPED_COLLECTION_TOML_SHA256
    );
    let evaluation = evaluate(&manifest, &selection(&[("a", "on"), ("gate", "on")])).unwrap();
    assert_eq!(evaluation.groups[0].state, FeatureGroupState::Mixed);
    assert_eq!(
        sha256_bytes(&serde_json::to_vec(&evaluation).unwrap()),
        GROUPED_EVALUATION_JSON_SHA256
    );
}

fn recommended_digests(manifest: &Manifest, evaluation: &SelectionEvaluation) -> [String; 3] {
    // The frozen collection predates the group and the component dependency metadata.
    let mut collection = manifest.collection.clone();
    assert_eq!(collection.feature_groups.len(), 1);
    collection.feature_groups.clear();
    collection.component_needs.clear();
    for feature in &mut collection.features {
        feature.core_components = None;
    }
    [
        sha256_bytes(&serde_json::to_vec(&collection).unwrap()),
        selection_digest(&evaluation.normalized_selection).unwrap(),
        plan_digest(&evaluation.plan).unwrap(),
    ]
}

#[test]
fn production_recommended_identity_is_unchanged_by_the_challenge_mode_group() {
    // (recipe, collection JSON without the group, Recommended selection, plan)
    // Re-pinned on October 13 when EET's desktop shortcut (EET 100) became an
    // unchecked option, and for the October 13 intake (Modpack alpha.11 / SoD
    // Remix v0.6.13 rows); the group still changes nothing but the group table.
    // The plans changed again only for the published October 13 artifact pins
    // (Modpack alpha.11, SoD 0.6.13, Rebalance 0.8.2, Bardic balance.7): with the
    // previous pins restored, both plans reproduce their earlier digests.
    // Re-pinned for the October 14 intake: Modpack alpha.12 (230-234), Rebalance
    // v0.8.3 (330-332), SCS 3010/3021 and, in the curated recipe, the Tweaks
    // Anthology 7649ced snapshot (3220/3500/3510/2760, Challenge Mode's 2760).
    // The public-alpha collection was re-pinned once more when its potion choice got the
    // curated recipe's "Potion uniqueness" label (display only; without it, the old value).
    // The curated plan was re-pinned for Bardic Wonders v2.9c-balance.8: only the four
    // Bardic runs' artifact id changes; with balance.7 restored, the plan is the old digest.
    // Re-pinned on October 17 when Unfinished Business became optional and unselected.
    // In both recipes the new Recommended plan equals the previous plan minus the
    // ub-bg2 run (its 18 former defaults); no other run changes.
    // Re-pinned on October 18 for EEex v1.3.1: in both recipes the Recommended plan differs
    // only in the eeex-bg2 run's artifact id (with v1.2.0 restored, the previous digests
    // return) and the collection only in the EEex feature description.
    // Re-pinned on October 20 for Modpack alpha.13: with alpha.12 restored and EET join XP
    // 239 removed from the mod, the late-companion run, the features and the preset, all six
    // previous digests return in both recipes.
    // Re-pinned on October 22 for the 18 default player voicepacks (their runs, features
    // and preset entries); without them all six October 20 digests return:
    // manifest 01da4486…, cc79fa3c…, b7d2694f…; curated 0dd26563…, 55c33c0b…, 4e62e7d9….
    // Re-pinned on October 23 for SoD Remix v0.6.15 (artifact pin, the Imoen choice
    // 292/293/294 in the SoD run and features, and 292 in the preset); the October 22
    // digests were manifest b0d24b97…, 4085f958…, ea9dcc56…; curated 219dc492…, 0dbd118d…,
    // ee04b38a….
    // Re-pinned on October 23 for BuffBot v1.10.1: in both recipes only the Recommended plan
    // changes, in the buffbot-bg2 run's artifact id. With v1.10.0 restored, the previous plan
    // digests return (manifest 69a7e052…, curated 34f2dae7…). Remote Console v0.2.1 is not
    // in the Recommended plan and changes no digest here.
    // Re-pinned on October 23 for the optional quest mods (six runs, their features and
    // preset entries) and BG1 Unfinished Business becoming optional and unselected. In both
    // recipes the new Recommended plan equals the previous plan minus the bg1ub-bg1 run (its
    // 16 former defaults): with BG1UB's decisions and preset entries restored, the previous
    // plan digests return although the quest mods stay; with the quest mods removed as well,
    // all six previous digests return (manifest bfc610ef…, 204329ad…, a9b52fae…; curated
    // b6360c99…, 16a7e517…, acc45f71…).
    // Re-pinned on October 25 when Christopher moved three of those mods into existing
    // categories (Icewind Dale Voice Pack to audio, PPE to visuals, Thalantyr Item Upgrade to
    // items): only the collection digests change, in those features' category and, in the
    // curated recipe, the generated group label; the previous collection digests were manifest
    // da00f885…, curated 122fb040….
    // Re-pinned on October 26 for the alpha.22 pin batch: Rebalance v0.8.5 with default Chris
    // Revisions 340, Spell Revisions v4.21-chriz.7 with its SR/RR package, BuffBot v1.11.0 and
    // Artisan's Kitpack chriz.3, plus EEex Attack Info 9, offered unchecked. With 340 and 9
    // removed (features, run components and the preset entry), the collection and selection
    // digests return in both recipes, and the plans differ from the previous ones only in the
    // ten updated runs' artifact ids (manifest 2c107ce8…, curated 76003acc…); with the previous
    // pins restored as well, all six previous digests return (manifest d98f3592…, 87b3d5fc…,
    // f1ae4719…; curated 7175787c…, 18657bda…, b8c01c67…).
    // Re-pinned on October 26 for Modpack alpha.14 in the same batch, with alpha.13's default
    // 135 and 460 and optional 652 (Christopher, 2026-10-25). With those three removed
    // (features, run components, preset entries and 651's conflict edge), the collection and
    // selection digests return in both recipes, and the plans differ only in the six selected
    // Modpack runs' artifact ids (manifest 27ade74c…, curated 44268f93…); with alpha.13
    // restored as well, all six previous digests return (manifest b1f25835…, c9354b83…,
    // e9ca1fbd…; curated c9107bcb…, d63e6c3b…, 8f5ae74a…).
    // Re-pinned on October 27 when Tweaks 2292 (druids level on the cleric XP table) became
    // optional and unselected (Christopher, 2026-10-27). Only the curated recipe changes: the
    // feature's decision, its preset entry and 2292 in the cdtweaks-bg2 run of the plan. With
    // 2292 restored as a default, the previous curated digests return (bfa199cc…, 90d4ffb4…,
    // 9e88b9c5…).
    // Re-pinned on October 27 for Artisan's Kitpack chriz.4 (all three installers): only the
    // plans change, in the selected Kitpack runs' artifact id. With chriz.3 restored, the
    // previous plan digests return (manifest acea4e17…, curated 2a08b21b…).
    // Re-pinned on October 28 for BG Rebalance v0.8.6 with the default Time Stop and Haste
    // effect clocks 360 after 340 (Christopher, 2026-10-27): its feature, run component and
    // preset entry change all six digests. With 360 switched off, the Recommended plans differ
    // from the chriz.4 ones only in the Rebalance run's artifact id; with v0.8.5 restored and
    // 360 removed, the six chriz.4 digests return (manifest ea31c07f…, d27b9fa5…, 3f1671d8…;
    // curated 54993bc2…, 3c42bcea…, 5ed8b9b7…).
    // Re-pinned on October 29 for BG Rebalance v0.8.7, which renames 360 to True Time Stop –
    // fair Haste & Slow: the collections change in 360's title and the plans in the Rebalance
    // run's artifact id; the selections are unchanged. With the old title restored the previous
    // collection digests return (manifest 820fab4c…, curated 9a8d8095…), and with v0.8.6
    // restored the previous plan digests (manifest f4ab1fd8…, curated c18baa9d…).
    // Re-pinned on October 29 for Artisan's Kitpack tweak 1010000 (weapon-usability sweep,
    // Christopher, 2026-10-26) as a default at the end of the late tweak run: its feature,
    // run component and preset entry change all six digests. Without them the six previous
    // digests return (manifest b16c7f80…, b1f467ef…, 4fd9d65f…; curated a9ce4259…,
    // c2684cfe…, 2614b16c…).
    // Re-pinned on October 29 for SoD Remix v0.6.16: in both recipes only the Recommended
    // plan changes, in the chriz-sod-remix-bg2 run's artifact id; its components and the
    // selection stay. With v0.6.15 restored, the previous plan digests return (manifest
    // 29a3cb46…, curated e59b795b…).
    // Re-pinned on October 29 for Sirene NPC for BG:EE as a default (Christopher, 2026-10-29):
    // its run after Kitpack main with sirene-bg2 moved there from after Yeslick, its six
    // features and its three preset entries change all six digests. With the run, the
    // features and the preset entries removed and sirene-bg2 back after Yeslick, the six
    // previous digests return (manifest f0fd7718…, 1cb14fad…, 7c78ecb2…; curated b633893e…,
    // cb328676…, 87f1ab67…).
    // Re-pinned on October 29 for BG Rebalance v0.8.8 with Druid weapons 410 and Alaghor of
    // Clangeddin weapons 411 as defaults (Christopher, 2026-10-29): their features, run
    // components and preset entries change all six digests, and the plans also the Rebalance
    // run's artifact id. With both removed and v0.8.7 restored, the six previous digests
    // return (manifest 2b77e6d2…, 90703460…, 616da1fb…; curated d4413a74…, e9994330…,
    // b9e1d118…).
    // Re-pinned on October 29 for Artisan's Kitpack chriz.5 with the katana fix for later mods
    // 7205 as a default (Christopher, 2026-10-29): its feature, run component and preset entry
    // change all six digests, and the plans also the selected Kitpack runs' artifact id. With
    // 7205 removed and chriz.4 restored, the six previous digests return (manifest ece76967…,
    // f6ad7fd6…, 55b18383…; curated 455b2e6b…, fa83cc45…, 5e6ff963…).
    // Re-pinned on October 29 for BuffBot v1.12.1, which goes into the alpha.22 release
    // candidate (Christopher, 2026-10-29): in both recipes only the Recommended plan changes,
    // in the buffbot-bg2 run's artifact id. With v1.11.0 restored, the previous plan digests
    // return (manifest 59f7b6fc…, curated 5dd76d84…).
    // Re-pinned on November 1 for BuffBot v1.12.6, which goes into alpha.22 and into Chriz
    // Easy IWD (Christopher, 2026-11-01): again only the Recommended plan changes, in the
    // buffbot-bg2 run's artifact id. With v1.12.1 restored, the previous plan digests return
    // (manifest 8b323328…, curated d0b7318d…).
    // Re-pinned on November 1 for issue 77 (Christopher's decision of 2026-11-01): the
    // manifest's artisanskitpack-main-bg2 and randomiser-bg2 runs follow their TP2s'
    // declaration order, as the curated recipe already did. Only the manifest's collection
    // and plan digests change, in those two runs' component order; its selection and all
    // curated digests stay. With the old order restored, the previous manifest digests
    // return (collection f338fc11…, plan 9e1d3c91…).
    // Re-pinned on November 2 for Artisan's Kitpack chriz.6 (white werewolf crash fix) and
    // BG Rebalance v0.8.9 (Pierce Magic and Spellstrike texts), which go into 0.1.0
    // (Christopher, 2026-11-02): in both recipes only the Recommended plan changes, in the
    // selected Kitpack runs' and the Rebalance run's artifact ids; components, order and
    // the selection stay. With chriz.5 and v0.8.8 restored, the previous plan digests return
    // (manifest 75caa696…, curated 1de1d6c6…).
    // Re-pinned on November 3 when BG1 NPC Project left the defaults (Christopher,
    // 2026-11-03): mod:bg1npc is optional and off in both recipes, so its feature changes
    // the collection digests, its preset entry the selection digests, and the plans lose
    // the bg1npc-bg1 run and the Kivan quest guard Modpack 130. With the mod back to default
    // and on, all six previous digests return (manifest b0fd4879…, 2447350d…, 94416a3d…;
    // curated bb95f458…, 7cf6a3b5…, 3cf7e8f4…).
    // Re-pinned on November 4 for BG Rebalance v0.8.10 (Flail of the Ages 302 without Spell
    // Revisions), which goes into 0.1.2 (Christopher, 2026-11-04): in both recipes only the
    // Recommended plan changes, in the Rebalance run's artifact id; components, order and the
    // selection stay. With v0.8.9 restored, the previous plan digests return (manifest
    // 9a20fbbf…, curated ee3d8e3b…).
    // Re-pinned on November 4 when Tweaks 3000 (maximum HP on level-up) and 3010 (Maximum HP
    // Creatures) became optional and unselected, for 0.1.2 (Christopher, 2026-11-04). Only the
    // curated recipe changes: the two features' decisions, their preset entries and both
    // components in the cdtweaks-bg2 run of the plan. With both restored as defaults, the
    // previous curated digests return (28812dc1…, 7a1ba97d…, 3cd844e7…).
    // Re-pinned on November 8 for BuffBot v1.16.1, SoD Remix v0.6.17, BG Rebalance v0.8.11,
    // Modpack alpha.16 and the 18 Voicepacks v1.2.0 release. In both recipes only the
    // Recommended plan changes, in those runs' artifact ids; components, order and the
    // selection stay. With their prior pins restored, the November 8 preceding plan digests
    // return (manifest 666e2cbf…, curated da37cc38…).
    // Re-pinned on November 16 for Chriz Overhead Text v0.1.0 (Christopher, 2026-11-16):
    // feature:chriz-overhead-text:component-0 is on by default in both recipes, adding its
    // feature to the collection digests, its preset entry to the selection digests, and
    // chriz-overhead-text-bg2 [0] before eeexremote-bg2 in both plans. Without that intake,
    // the November 8 digests return (manifest c90f8f1b…, 25301534…, 8dd9cf31…; curated
    // 4dcb1fd4…, 999046f1…, d5f6d9b9…).
    // Re-pinned on November 16 for BuffBot v1.16.2 (complete Italian translation): in both
    // recipes only the Recommended plan changes, in the BuffBot run's artifact id; components,
    // order and the selection stay. With v1.16.1 restored, the preceding November 16 plan
    // digests return (manifest ca0104b6…, curated dbad60a8…).
    // Re-pinned on November 18 for the save/rest fixes in Artisan chriz.7 (both BG
    // recipes) and Bardic Wonders balance.9 (curated only). Restoring just those
    // artifact IDs reproduces the previously frozen plan digests.
    // Rebalance v0.8.12 then added Round Clock to both Recommended selections.
    // Removing 361 and restoring v0.8.11 must reproduce all six PR #151 digests.
    // Re-pinned on November 22 for Modpack alpha.17 (component 680 added after 670 as
    // a default in chriz-bg-modpack-bg2). Removing 680 and restoring alpha.16 must reproduce
    // all six November 18 Round Clock digests before reverting Round Clock.
    // Re-pinned on November 22 for Chriz Multiplayer Fix v0.1.0 (Christopher, 2026-11-22):
    // its components 0 and 1 are on by default in both recipes, adding two features to the
    // collection digests, their preset entries to the selection digests, and
    // chriz-multiplayer-fix-bg2 [0, 1] after chriz-overhead-text-bg2 in both plans. Without
    // its run, features, preset entries, mod and artifact, the alpha.17 digests return.
    // Re-pinned on November 22 for Christopher's decision that Modpack 680 is on only with
    // Challenge Mode: it is optional, a group member, off in Recommended and has a player
    // title and description. The group is not part of these digests; the collection and selection
    // digests change, and the plans lose chriz-bg-modpack-bg2's 680. Undoing the decision
    // reproduces the digests of the PR #161 merge (manifest 23437d33…, curated e682d3e4…).
    // Pinned on November 23 to Modpack v0.2.0-alpha.18 (PR #24/#25): adds default component 470
    // (RAW specialist spell-scroll learning fix, requiring EEex) after 460; undoing 470 and
    // restoring the alpha.17 artifact reproduces PR #163's digests (`challenge_680_digests`).
    // Pinned on November 27 to Modpack v0.2.0-alpha.19 (PR #26): adds default BG1 early-party XP
    // boost 695 (requiring EEex and EET) after 680; undoing 695 and restoring alpha.18 reproduces
    // PR #164's digests (`alpha18_digests`).
    // Pinned on November 27 to Modpack v0.2.0-alpha.21 (PR #29, superseding alpha.20 PR #28):
    // adds optional Challenge Mode Quick Loot suppression 696 (requiring EEex) plus defaults
    // BG2 spells in SoD 697 and non-party creature resilience 698 (requiring EEex); undoing
    // 696/697/698 and restoring alpha.19 reproduces `alpha19_digests`.
    // Pinned on November 27 to Modpack v0.2.0-alpha.22 (PR #30): adds optional mutually exclusive
    // EEex unpaused inventory choices 699 (always) and 700 (combat only) after 698; undoing
    // 699/700 and restoring alpha.21 reproduces `alpha21_digests`.
    // Pinned on November 29 to Modpack v0.2.0-alpha.23 (Rasaad guard 136 and default Fast Traps
    // 690), Rebalance v0.8.13 (Ducal Palace Coronation 102), and Artisan's Kitpack chriz.8
    // (C0BER#I1 Enrage marker fix); undoing these reproduces `alpha22_digests`.
    // Pinned on November 29 to Modpack v0.2.0-alpha.24 (PR #32): adds default EEex Merchant
    // Vigilance, Store Stealing & Fence Economy 701; undoing 701 and restoring alpha.23
    // reproduces `alpha23_digests`.
    // Pinned on November 30 to BG Rebalance v0.8.14 (PR #30): adds default Fire Shield,
    // Salamander & Elemental Transformation insect-swarm immunity 303; undoing 303 and restoring
    // v0.8.13 reproduces `alpha24_digests`.
    // Pinned on December 2 to Modpack v0.2.0-alpha.26 (PR #34): fixes BG-only component 640
    // (Dragonspear UI++ EET 2.7 bridge) with unchanged component lists and selections; restoring
    // alpha.24 without 702 reproduces `rebalance_0814_digests`.
    // Pinned on December 2 to Modpack v0.2.0-alpha.27 (PR #35): adds default Leveled Spell Audio
    // & Rest Buff-Expiry Coalescing 703 after BuffBot; undoing 703 and restoring alpha.26
    // reproduces `alpha26_digests`.
    // Pinned on December 2 to Modpack v0.2.0-alpha.28 (PR #36): adds default EEex Combat &
    // Targeting Quality of Life 704 after 703; undoing 704 and restoring alpha.27 reproduces
    // `alpha27_digests`.
    // Pinned on December 6 to Modpack v0.2.0-alpha.29 (PR #37): fixes Candlekeep Prologue
    // (.CHR) reconciliation & save healing for 650/652 with unchanged component lists and selections;
    // restoring alpha.28 reproduces `rebalance_0815_digests`.
    const ROUND_CLOCK: &str = "feature:chriz-bg-rebalance:component-361";
    const DUCAL_PALACE: &str = "feature:chriz-bg-rebalance:component-102";
    const FIRESHIELD_INSECTS: &str = "feature:chriz-bg-rebalance:component-303";
    const RASAAD_GUARD: &str = "feature:chriz-bg-modpack:component-136";
    const FAST_TRAPS: &str = "feature:chriz-bg-modpack:component-690";
    const SCROLL_LEARN_FIX: &str = "feature:chriz-bg-modpack:component-470";
    const BG1_EARLY_PARTY_XP: &str = "feature:chriz-bg-modpack:component-695";
    const NO_COMBAT_QUICKLOOT: &str = "feature:chriz-bg-modpack:component-696";
    const BG2_SPELLS_IN_SOD: &str = "feature:chriz-bg-modpack:component-697";
    const NON_PARTY_CREATURE_RESILIENCE: &str = "feature:chriz-bg-modpack:component-698";
    const UNPAUSED_INVENTORY_ALWAYS: &str = "feature:chriz-bg-modpack:component-699";
    const UNPAUSED_INVENTORY_COMBAT: &str = "feature:chriz-bg-modpack:component-700";
    const STORE_VIGILANCE: &str = "feature:chriz-bg-modpack:component-701";
    const GROUPED_PROFICIENCIES: &str = "feature:chriz-bg-modpack:component-702";
    const SPELL_AUDIO_LEVELING: &str = "feature:chriz-bg-modpack:component-703";
    const COMBAT_TARGETING_QOL: &str = "feature:chriz-bg-modpack:component-704";
    const OBJECT_POOL: &str = "feature:chriz-object-pool:component-0";
    const SUMMON_FORMATIONS: &str = "feature:chriz-summon-formations:component-0";
    const REBALANCE_0815_FEATURES: [&str; 8] = [
        "feature:chriz-bg-rebalance:component-221",
        "feature:chriz-bg-rebalance:component-225",
        "feature:chriz-bg-rebalance:component-226",
        "feature:chriz-bg-rebalance:component-227",
        "feature:chriz-bg-rebalance:component-228",
        "feature:chriz-bg-rebalance:component-229",
        "feature:chriz-bg-rebalance:component-370",
        "feature:chriz-bg-rebalance:component-371",
    ];
    const REBALANCE_0815_DEFAULTS: [&str; 7] = [
        "feature:chriz-bg-rebalance:component-221",
        "feature:chriz-bg-rebalance:component-225",
        "feature:chriz-bg-rebalance:component-226",
        "feature:chriz-bg-rebalance:component-227",
        "feature:chriz-bg-rebalance:component-228",
        "feature:chriz-bg-rebalance:component-229",
        "feature:chriz-bg-rebalance:component-371",
    ];
    const REBALANCE_0815_CHALLENGE: &str = "feature:chriz-bg-rebalance:component-370";
    const EET_WORLD_PROGRESSION: &str = "feature:chriz-bg-modpack:component-680";
    const EET_WORLD_PROGRESSION_DEFAULT_TITLE: &str =
        "Story-consistent EET campaign boundaries and SoD backtracking";
    const EET_WORLD_PROGRESSION_DEFAULT_DESCRIPTION: &str = "Closes cross-campaign backtracking \
        exploits between BG1, Siege of Dragonspear, Shadows of Amn and Throne of Bhaal (including \
        returning from Watcher's Keep to Amn once ToB begins and post-SoD travel reopening) while \
        keeping BG1, SoD, SoA and ToB new-game starts intact. Keeps the SoD Ch.8-10 road open \
        until the Dragonspear assault and fixes abandoned camp companion stranding, player \
        storage chest forwarding, Baeloth's pit cleanup, camp sentries, siege audio and duplicate \
        Jegg.";
    const MULTIPLAYER_FIX: [&str; 2] = [
        "feature:chriz-multiplayer-fix:component-0",
        "feature:chriz-multiplayer-fix:component-1",
    ];
    // Pinned on December 9 to Modpack v0.2.0-alpha.30 (component 705), BG Rebalance v0.8.16,
    // and BuffBot v1.16.4; undoing those reproduces `alpha29_digests`.
    // Pinned on December 9 to SoD Remix v0.6.18 (keeping every component, order and selection);
    // restoring v0.6.17 reproduces `dec9_fps_ui_digests`.
    // Pinned on December 10 to Modpack v0.2.0-alpha.31 (keeping every component, order and selection);
    // restoring alpha.30 reproduces `alpha30_digests`.
    // Pinned on December 10 to BuffBot v1.17.0 (keeping every component, order and selection);
    // restoring v1.16.4 reproduces `alpha31_digests`.
    // Pinned on December 10 to Modpack v0.2.0-alpha.32 (adding default component 706 Default UI
    // Search Bars, conflicting with custom UIs); undoing that reproduces `buffbot_1170_digests`.
    // Pinned on December 11 to BuffBot v1.17.1 (keeping every component, order and selection);
    // restoring v1.17.0 reproduces `alpha32_digests`.
    // Pinned on December 12 to BG Rebalance v0.8.17 (adding default non-EEex component 304 AoE
    // & Scorcher on-hit rider fix after 303 and reworking 371 AROW06); undoing that reproduces
    // `buffbot_1171_digests`.
    // Pinned on December 15 to BG Rebalance v0.8.18 (adding optional Challenge Mode EEex member
    // 372 combat exit locks & dungeon pursuit after 371); undoing that reproduces
    // `rebalance_0817_digests`.
    // Pinned on December 15 to BuffBot v1.18.0 (keeping every component, order and selection);
    // restoring v1.17.1 reproduces `rebalance_0818_digests`.
    // Re-pinned on December 16 when Tweaks Anthology 3340-3347 (out-of-combat movement/casting
    // speed) were retired from `curated-full-current` in favor of live in-game EEex QoL options
    // (`0.1.18`); restoring 3340-3347 reproduces `buffbot_1180_digests` while leaving the
    // Recommended plan unchanged.
    // Pinned on December 19 to Chriz BG Modpack v0.2.0-alpha.34 (adding default Safana: Bard -
    // Abettor of Mask 226 in curated Chriz Easy BG, BD_JOINXP resets in 189/199, and SoA area-script
    // discovery in 239; blocked in fallback manifest); undoing 226 and restoring alpha.32 reproduces
    // `qol_0118_digests`.
    // Pinned on December 20 to Chriz BG Modpack v0.2.0-alpha.36 (upgrading 701 Store & Fence to
    // immersive 6-tier word readout, Show Exact Steal Numbers toggle (+Alert), and non-thief
    // auto-hide; keeping 708 and uncurated 710 excluded); restoring alpha.34 reproduces
    // `alpha34_709_digests`.
    // Enabled on December 20: optional Challenge Mode component 710 (once-per-spell scribing XP);
    // removing 710 reproduces `alpha36_digests`.
    // Pinned on December 21: Chriz Summon Formations v0.1.0 (component 0 default with EEex);
    // removing Chriz Summon Formations reproduces `modpack710_digests`.
    // Pinned on December 23: BG Rebalance v0.8.19 (Wand Rebalance 225 fixes, unchanged components);
    // restoring v0.8.18 reproduces `summon_formations_digests`.
    // Pinned on December 28: BG Rebalance v0.8.20, Chriz BG Modpack v0.2.0-alpha.37, and
    // Artisan's Kitpack chriz.9 (unchanged components and defaults); restoring v0.8.19, alpha.36,
    // and chriz.8 reproduces `rebalance_0819_digests`.
    // Pinned on December 28: SoD Remix v0.6.19 (direct BD0103 start, post-War-Council Korlasz,
    // native pre-SoD Skip modal; unchanged components and defaults); restoring v0.6.18 reproduces
    // `dec28_live_options_digests`.
    for (
        dir,
        current_digests,
        dec28_live_options_digests,
        rebalance_0819_digests,
        summon_formations_digests,
        modpack710_digests,
        alpha36_digests,
        alpha34_709_digests,
        qol_0118_digests,
        buffbot_1180_digests,
        rebalance_0818_digests,
        rebalance_0817_digests,
        buffbot_1171_digests,
        alpha32_digests,
        buffbot_1170_digests,
        alpha31_digests,
        alpha30_digests,
        dec9_fps_ui_digests,
        alpha29_digests,
        rebalance_0815_digests,
        object_pool_digests,
        alpha28_digests,
        alpha27_digests,
        alpha26_digests,
        rebalance_0814_digests,
        alpha24_digests,
        alpha23_digests,
        alpha22_digests,
        alpha21_digests,
        alpha19_digests,
        alpha18_digests,
        challenge_680_digests,
        default_680_digests,
        alpha17_digests,
        combined_digests,
        save_rest_digests,
        previous_plan_sha,
    ) in [
        (
            "../manifest",
            [
                "cdb5140f57f9d2ea5fd1d552379c4fbcee587058e2a10ecb93cbc6134afd4fa8",
                "a2ade51a7d01e6cfbbce649c11179a1110b17104efc41150fd7419cf3612fa14",
                "f5599cfe33f2ffe0aca3a64de1e8b6302d3355bc27ccc8b8915b42852cb45b38",
            ],
            [
                "cdb5140f57f9d2ea5fd1d552379c4fbcee587058e2a10ecb93cbc6134afd4fa8",
                "a2ade51a7d01e6cfbbce649c11179a1110b17104efc41150fd7419cf3612fa14",
                "8d5ecd5dcbdc0d59c1834fd8f26ca45d8411791f94fb4a989a76bc8c614e38f8",
            ],
            [
                "cdb5140f57f9d2ea5fd1d552379c4fbcee587058e2a10ecb93cbc6134afd4fa8",
                "a2ade51a7d01e6cfbbce649c11179a1110b17104efc41150fd7419cf3612fa14",
                "cfcc575b873ecea7db28d2e0978fa5e481df9dfc30c3860163d60e61fbc24908",
            ],
            [
                "cdb5140f57f9d2ea5fd1d552379c4fbcee587058e2a10ecb93cbc6134afd4fa8",
                "a2ade51a7d01e6cfbbce649c11179a1110b17104efc41150fd7419cf3612fa14",
                "14ac7c732930cb26e763b65539c4d26a0564706b9c03a2ed3b42cbea9f71ac09",
            ],
            [
                "c6c76cb72c81ca962163870479c0306c1a55f5f8850adf7d953f5819f31f1f34",
                "deab0bdf8bfe47b0e22f1c46a76e5b5344ac6fac2d06cff83412848d98cfc3b2",
                "e6802de388cc48f78922f99962f8c4de05b3ea1c9047cf4260334384b4f50fa4",
            ],
            [
                "de734f38e9f11484223103fd76b8db65572bbb4ed638233532456c96686e3238",
                "d5862c68d23862cb29b74b936e741733a76bb9d8c4c64370764edebb02feddc2",
                "e6802de388cc48f78922f99962f8c4de05b3ea1c9047cf4260334384b4f50fa4",
            ],
            [
                "de734f38e9f11484223103fd76b8db65572bbb4ed638233532456c96686e3238",
                "d5862c68d23862cb29b74b936e741733a76bb9d8c4c64370764edebb02feddc2",
                "5e3425badf934a929cd13b6cda99e6c9385ff51b8950056e2f97f701bb4ab5ff",
            ],
            [
                "fbec2435a4ea171a64a3e47e4140d82ced85b83a39191ad54203c227a6a0c615",
                "9a9381ddc571f2e9aefcc287a5fed6a4199d25ec13d23a15e7d35154b878c2d0",
                "9cfaa9e27ba5e3a94d11cbd447514a801c2253b5f7208d48400c7c776457fe6f",
            ],
            [
                "fbec2435a4ea171a64a3e47e4140d82ced85b83a39191ad54203c227a6a0c615",
                "9a9381ddc571f2e9aefcc287a5fed6a4199d25ec13d23a15e7d35154b878c2d0",
                "9cfaa9e27ba5e3a94d11cbd447514a801c2253b5f7208d48400c7c776457fe6f",
            ],
            [
                "fbec2435a4ea171a64a3e47e4140d82ced85b83a39191ad54203c227a6a0c615",
                "9a9381ddc571f2e9aefcc287a5fed6a4199d25ec13d23a15e7d35154b878c2d0",
                "5be4f064a8c9bb0c503ef9168dab36786c7e97d1918b285a5b69edbcb8fb59cd",
            ],
            [
                "7843317588813789238ca9b0963a7ee412a72b788b58723c3067d0a816575f0c",
                "874c9a792950db919151ff5e50d21f3fdbb5ec2a568255a6b9b9f6a726f585de",
                "714b8b57d2196d19bbb7c8907aa5cad7e9cb374a9c4a446e9ab39d1f71e0e183",
            ],
            [
                "234db392004c3ad68f4050c274e30583006b21eed8a7a176d86076ab9bf6093e",
                "f2b7440dde2a5906b86e59e1d264464a07ed443806207b656e5f54b17e694545",
                "8e2f65d6d1b879545ebc8a841caac9ff65822ff6992684f4ac5027f7912af529",
            ],
            [
                "234db392004c3ad68f4050c274e30583006b21eed8a7a176d86076ab9bf6093e",
                "f2b7440dde2a5906b86e59e1d264464a07ed443806207b656e5f54b17e694545",
                "748832e473b0972818ed8a7f694d63bf69f34bc871ba19d00cdb4fb6f43c26dd",
            ],
            [
                "77045bd0c6179880efe822ed7803d7e7455b7e6e3fe825e2815870d74ef43f3a",
                "61ea990186ceafb29ada893a85712d03bffd31b0ce1ea64530c3698ed9ed1e9f",
                "3f3f96998075c8ec71fe36ab6be63cb2a0108e3fd751ecda6354c3d94598a0ce",
            ],
            [
                "77045bd0c6179880efe822ed7803d7e7455b7e6e3fe825e2815870d74ef43f3a",
                "61ea990186ceafb29ada893a85712d03bffd31b0ce1ea64530c3698ed9ed1e9f",
                "85a99460b2fb4a51db32122556df659a51d6923b615a8e131723cbbf0cfc50d0",
            ],
            [
                "77045bd0c6179880efe822ed7803d7e7455b7e6e3fe825e2815870d74ef43f3a",
                "61ea990186ceafb29ada893a85712d03bffd31b0ce1ea64530c3698ed9ed1e9f",
                "bec9b8dfcf4b205133f18d087b86ef00a94471a5fb18480b38ed379a60b13c62",
            ],
            [
                "77045bd0c6179880efe822ed7803d7e7455b7e6e3fe825e2815870d74ef43f3a",
                "61ea990186ceafb29ada893a85712d03bffd31b0ce1ea64530c3698ed9ed1e9f",
                "6bd78e3d202cdbd30804bb6e892e92ef579787aae6112e4777bbe1344a9f4156",
            ],
            [
                "87df7c1db256fd01bae75248b9ba719fc4bb802e587c2cc1239e47795ab67fbb",
                "66c725e7dea38ba33e650dd7c7cc93a9e2e2ee7183554a5a3823b5deb8283f4c",
                "881c40a80ebd1b65b47a77f1e25cc7a92caa1d0937cb083e4b1ee8ceab19692f",
            ],
            [
                "87df7c1db256fd01bae75248b9ba719fc4bb802e587c2cc1239e47795ab67fbb",
                "66c725e7dea38ba33e650dd7c7cc93a9e2e2ee7183554a5a3823b5deb8283f4c",
                "a400ac7221f03da8640cb52b36b8a38ea393d890418727ba3bf7873d8d12fb91",
            ],
            [
                "3839dd5e1787f4a956db95f93dca8e61f466dc9dbf586d59f3f5b615bed917e9",
                "74ae162b2e7934e81fe58be448f951d5d78f5607f8bf5ad552dd20a3e4a1887b",
                "2ca2dc75a04261f57d4f67ebf14f02b47f8d000c8390149c5811b7412df421cc",
            ],
            [
                "bc9e5d5ca6b6cde73d93b89bae4743c418935b81a21937992a7baad3046c2632",
                "7c70bd8c034c3e469aa752ec7f66325498646f36fe27066cf2418871407cedb4",
                "a41a71216a0ca69e117b23ea7ccbc77e56145f4a738ec3b635ce4608a84448e9",
            ],
            [
                "268efff7b3e99aa385e5a5bda1c0966f0780e0e1a7e12b526a696b2ed5cdfb83",
                "9e6e9769fa56fd8f9ed21a18c332879f4319a58f2a8ac3f97363f2cd231f890a",
                "a6ec651f5ddea6b66d052aa9be46073cf73e8cd79d7c729a0d235a1035de82bf",
            ],
            [
                "c46b49f88a799330274a729d034f98219eb0b878e1c1603bf6b0763d3c3fcf1b",
                "15e215a508fe7a44306ee71ca02a3b6f8e4b01c7acc672ebb0e14b49a326a4e7",
                "e6625a4e311743dafd77d75cc0375b6ae75f7ac9710f5969477723d08d774567",
            ],
            [
                "32dfa212bed80d24347476d023ffe5d713a08591214aa50c5cd50e454ddc70c1",
                "d47880fcf0c2258547a037118625738d56e25e005b6c03c38fe22423aa1207fe",
                "fa50fe1a496d7ba093b1027e32d91f7aeb6355dcea27fd818318a041b0ad2a6f",
            ],
            [
                "af3624981bf1899b2825d9762fa42617ed55400f512737b2bf8cc331dda350ac",
                "d701525e5253495ebc66edadbbe1ff070d0a499542a1a1ca01f2d23c3a7e6702",
                "bb77346f4faabab479ecb72b0d9c0e7d5340357bec63b56620845345a2a7d04b",
            ],
            [
                "350329f094b2a84877a9dea4051460efb1ba3fba8bf9ad68b0d45b5960a43dde",
                "8762a83b931608ea5fa258bc0ea68ec0ab2e7db01abe66a9d25c5cf1116d7391",
                "c6f353511b2e74f3e00034374122eb073ca40c830ab38ee74e482ab1ffe1dae9",
            ],
            [
                "677fe9ee251a9d832566642872e5453db742848dcbc689028bc91a74708d4fb5",
                "e324404e2713946dda41c7b06dc0d66ffe61b0628c04270e559d6cc3fd234796",
                "26772f6b9cec06f0f8045ee10d4f87d004cd0a3961d6315591e0a33435ac7f2a",
            ],
            [
                "5e324aabd6bc28042f03cd5dab0402a7886f455941803e12be90c28f5e5a0780",
                "6d3aacb32f3e90cb2c975fc1b7ce35b5dbe392b4e57b0d12f15711ef145bb3f3",
                "43eb15329529e1174fafb4e3560ce4a345c25c68b9049836d6fc2acf42f95191",
            ],
            [
                "3964ac1c075bab2ca1a26ea55fadf9731ccbf4b7eda288a78df50b0dfb10a202",
                "881475e4cd9e2ac28248c2506ba5601e567e0c57d736edc70da1e4ee294f1ad2",
                "4ab7ad90ab467a6e80d212bd893009252d59a29e019e2308ad971c86930eee76",
            ],
            [
                "80881462bdf7ee08758adadef2d4605977b3cfd6b261c6b9f7325e9f49e584eb",
                "e0f0d3c1562194c3dd3194f059d2c21dfea44d69d1696a7e14c3ab9ba27c188a",
                "95764a05a21987ec9e0698da176339f4df76f14571390c38bb027e19719ef9db",
            ],
            [
                "71d08c0bbd6f74843319914bb07b31ded5fcd5b3476e59e182e26b40b82c2e61",
                "6114ffd05035f4f683cfead67e2b59db4b27b2035630664bb422701c6324639a",
                "ce64b750dbf1f418cd1b317a98add694e0781fe5c1b6f62608eb584f49b6f140",
            ],
            [
                "23437d33a7bb60528a677629dd7475c4fbf8b1e9afa464d2d65ead62d54346ef",
                "d67a959c418cef23b60fbc3302207fb5c538758e605c8d7b1a3a04f67edc4729",
                "d708db23e832fadd29b17b0a787bea90582376df632c388c64e75c4b426add5c",
            ],
            [
                "e365e33ed0508e8fcac5a9f6316df82240e8553d403c3b5db9fe03f20ddb9ac7",
                "2bf1a5290d4b18ee42938068fb7a36f2c5865213720929deffeca75b36af9b31",
                "c7f615a0ca7e06f8f7acd55410732535069bec28c16a85de2afb678b82c51b95",
            ],
            [
                "5d980b9b5ce440a69c0cc8bd55a61cd6a54699a60f21824a5791caf91896c7f6",
                "a467fe44b7e2773ee29595ce69cc7023de0bb0b8dbd307b45efa0ff906819f29",
                "bfcaa87e74c0f7941dc78ae5783655025a53cdf20684adec55b8558a9a3e8b88",
            ],
            [
                "228825ab02bfd91190dc6ce3ae909fd28863a8936d11526ad21dc588390f5479",
                "637bff40a2fde3a6af3938b2e25eed38bed3357739566a9ea4cca5f507637151",
                "21679388a966523c853019bcfd652a22f598ce4002c98cb8e317ad19a4739941",
            ],
            "794f3ecfb9b8d399741e8f68c424e133351cc76010dcaa82466c19306e9ea606",
        ),
        (
            "../recipes/curated-full-current",
            [
                "9a4f6167329c83b789eb449553a600f32d0117047ba564bdfbb0fc79d30aff0d",
                "347c73b1dc8dc8ca14be37bd907fb8abbe8d9ddc5af567ff3080d062e2f408c9",
                "bf26150e7ac75b9c78f8134fec9551f948328e7aebfd4cd08ec88ec89ebc0864",
            ],
            [
                "9a4f6167329c83b789eb449553a600f32d0117047ba564bdfbb0fc79d30aff0d",
                "347c73b1dc8dc8ca14be37bd907fb8abbe8d9ddc5af567ff3080d062e2f408c9",
                "586d6564fee1859472ca5a7a2fbdda5e8544c1c9dbb97623947f124ae9d0c7a0",
            ],
            [
                "9a4f6167329c83b789eb449553a600f32d0117047ba564bdfbb0fc79d30aff0d",
                "347c73b1dc8dc8ca14be37bd907fb8abbe8d9ddc5af567ff3080d062e2f408c9",
                "27b6d5f3b65be413020c5b78ea826a33a0180320f1ffc83ea5baf322043bd1f6",
            ],
            [
                "9a4f6167329c83b789eb449553a600f32d0117047ba564bdfbb0fc79d30aff0d",
                "347c73b1dc8dc8ca14be37bd907fb8abbe8d9ddc5af567ff3080d062e2f408c9",
                "1e5d2ecbb9cb2784a4e0d48e40891eba83423c901aa825525efd303aa4927ea9",
            ],
            [
                "75bfe6aedb439fd7021c8edb464ae7905dcc756a06469103906bf026bb20ce22",
                "cbc20693a04ce128be458d13ef12fa01d9003c253f36820d66fcca9a03fe82d2",
                "14bb44e526715fabcb8e6a29936c4296885e8832090a4d72c9f24d9396b1797b",
            ],
            [
                "31a840beed984e699ffd67a0719af94e9442320ed3d01870d592b9c74ff422bf",
                "aea792db63d123345d745063df02173a98decf71b321c2e1a4eeac7dbcc4864f",
                "14bb44e526715fabcb8e6a29936c4296885e8832090a4d72c9f24d9396b1797b",
            ],
            [
                "31a840beed984e699ffd67a0719af94e9442320ed3d01870d592b9c74ff422bf",
                "aea792db63d123345d745063df02173a98decf71b321c2e1a4eeac7dbcc4864f",
                "959d7ef5a137db98dfbbe6523b2b8a7760c6930f6e930831488e67fbe532aeef",
            ],
            [
                "aa8e9ba0b4f9ff2793200fbf282fe706c9f7087e4d5e932deb9c12ff4fe23eb1",
                "479282152b7510f8b53ae90a9b4e26fa34065e4730891e21673dd3153950e781",
                "c076246d55bb59bf4d90c7f67bee62c2697843fe9c0bb275451723cb09351cfe",
            ],
            [
                "76e18a226b5da323f9125c482c6bd8f92f5cf751ac1ade2b4db0a210efa05d55",
                "e9f27e7f39f46aad024997bb452f748daa0536a6e10dcfc212adad2f6de3fddf",
                "c076246d55bb59bf4d90c7f67bee62c2697843fe9c0bb275451723cb09351cfe",
            ],
            [
                "76e18a226b5da323f9125c482c6bd8f92f5cf751ac1ade2b4db0a210efa05d55",
                "e9f27e7f39f46aad024997bb452f748daa0536a6e10dcfc212adad2f6de3fddf",
                "9443f747be7397fd58734d94b7a4e730f389835e291e9a98aaafe5aa6303bf7e",
            ],
            [
                "c28bd8b5b63fab4d17331fe74939019d9598da89450fcef0b7462fcc58c87236",
                "fba2a22279ccaaf3304244798c6fd518b2a1aa09e643a393cfa16c779d533c05",
                "337c035e0a51829f173fc14ca5443858ee63f0d008a57247e931a1a38ba59101",
            ],
            [
                "f90168fed9fb6783527199338396adec0cc72ae40ad53412730c36c3ee5c66b9",
                "8087fc5137ad4fafdd98658e9b2613c3fac0b6f23e7f8d4010944f1694ea50a1",
                "1f11d7935c043fe35f62fb6fc47981e67fb22dac4d4df709e4d38fee6b1260a4",
            ],
            [
                "f90168fed9fb6783527199338396adec0cc72ae40ad53412730c36c3ee5c66b9",
                "8087fc5137ad4fafdd98658e9b2613c3fac0b6f23e7f8d4010944f1694ea50a1",
                "624c4904183300a8e7211c90873e82603fd5e9d72306b6fe47a74cc3f6c232f4",
            ],
            [
                "9b5387b72d2ac2f1383fd786654b1051ec0ef09a632fb76007a79ed37b159da5",
                "7f7c648166d619136fae37ff9061ae7f47b92de3162c282f36e32e2c1e1a07a5",
                "f9ba3018a0d2601e31ee8567e10cecec8e14f55fff1f71bd1772f6092408d4b2",
            ],
            [
                "9b5387b72d2ac2f1383fd786654b1051ec0ef09a632fb76007a79ed37b159da5",
                "7f7c648166d619136fae37ff9061ae7f47b92de3162c282f36e32e2c1e1a07a5",
                "0024b4b5ed0372e29227047a58a1c0a6f93e3155ed20b79b3f5b469cc3588aa8",
            ],
            [
                "9b5387b72d2ac2f1383fd786654b1051ec0ef09a632fb76007a79ed37b159da5",
                "7f7c648166d619136fae37ff9061ae7f47b92de3162c282f36e32e2c1e1a07a5",
                "3e53cf1659cef0f28bf44505ef52d7a295a49f0189f98884ab94bbff5ee9de3c",
            ],
            [
                "9b5387b72d2ac2f1383fd786654b1051ec0ef09a632fb76007a79ed37b159da5",
                "7f7c648166d619136fae37ff9061ae7f47b92de3162c282f36e32e2c1e1a07a5",
                "4f9f49960e58facb46460a396ce9a1f9fc075f660e0387f2ea131bcfa7f28165",
            ],
            [
                "24a13c80d6fb910b8d4e723a92bef2bd2e32f8215cbdf601347b8ee6a10c04fd",
                "b1fab1e09c311a8a3d265735fc964acbef5bdd4353998f5b6f3c5580cd5ac671",
                "d63d4e5a76f093b868ea71f59e91f7e31763b7880c193332166bf29e448b1260",
            ],
            [
                "24a13c80d6fb910b8d4e723a92bef2bd2e32f8215cbdf601347b8ee6a10c04fd",
                "b1fab1e09c311a8a3d265735fc964acbef5bdd4353998f5b6f3c5580cd5ac671",
                "a92e49f503aa8da7d5cb337a8683780255dd408c763711d8644e7417c57f82d2",
            ],
            [
                "2f3097c09b8408702e848e4de0ff6e45de3f8d4f14497f358223b8c989870374",
                "0f2c8a1ca829c6632daeb21603408efcf7a835766773690855f6706d3d7cc9fa",
                "bbb935e7dbcb6c1d7677106faf9cbc5dca5bb7ff5fd89e2a0a2331880f669907",
            ],
            [
                "1a3b2469baf03ae43d1eba910ba070e8116eb8b19ef5a0f24bd5f41d0a6c01b9",
                "f729539b6d2ce6c486b8e9c81819ed35723980a40d2bc9925d225d8c0632f51e",
                "0e6e8f78e8aa2852e9ee891fcab46a4d9ed054516fd13367effa23da75b736c5",
            ],
            [
                "96c4b66774a8e5a6d6842b7d4b24898e3aff066c04c5745abd71fbe21314549c",
                "63496ad508130f7c365f5d87b9278bb97fedf3b35319a55a55c9ec237376fb01",
                "3a2832e183ccc6f4e8a021b27321662aa42e9c635758ac78b51fdc70dee6876e",
            ],
            [
                "57fb858009b07a534774e443063c34cc79dcef4d0ec0a0486ebc37e45c396e03",
                "5229b94dda6b74692bd677ee8d2f81fdeaf7a8a65769bd8195f2909000e8c682",
                "d7f5f8e1c281eaf81c76ed01c12523189f8ae26f9457fab5a0a791736050a7cb",
            ],
            [
                "759a2e019837c27d157bdb81a20da63e00eb8ac796016e5f25e8dba3ccab94da",
                "708278c53bcb845a200cc9230b5be2d10d911fde5b3c6ac264c0a72088e7e94a",
                "c7bdf55b03b9004e883c451dd4d6c70b528919984aa8722e064f7549a42b2f57",
            ],
            [
                "83be9bab87a2ece5cbdb78d41bde39314ea18f345c355c1866bcd7cf3dd4f596",
                "0e275cf34806588ac14c69721613a6b5a6f8399a84c4b0cede084bd865d11fb1",
                "287ed3ba5819c94224666ab611270be2f7f9cf0d0fbdeaa775f29755f64d002a",
            ],
            [
                "e0d84c6c15611580f72dfb8181d7dce40c45b6d61630e09a83966f8cd2d9c782",
                "75b06149cd20b7f583e996d70a8dad993c5f0c3183d6cabbd920254d669b16d1",
                "8a519e367644307cdc63d25b3ff8df7ff4a61a6e6dabc5f0bcecc89cc0552524",
            ],
            [
                "b39393fcdae891da953fd290dd64b7f6d8af58bf66161b955d1dfddc8110cbb0",
                "ce6e93185ac5bf34136aa9f06506eaaa021d26c56c447925ba58e483c25af149",
                "b3654b01359715b5e33efa85d1a36e5d83322b502bc65e7655e758efb41b89b9",
            ],
            [
                "2b4e78d121a65d8793a32e838263547664d9a335da12a1ca116496491d0f2b0d",
                "bb446834b8d67e17aa207c3c1d3ce3941fe77f024d5d8050d426d8b198147256",
                "a6d07630768b1f5591d177ae429ba69a3285e418a8a1a8221a4ca6e490c670e8",
            ],
            [
                "3dddff853ced98bc99588291e35e708bb5f81c2d45d25bc49e0cc857e5689dd4",
                "fef2de60f7ae3d3b9e3e060a1de2dc717d210de32c6dee529e861ff3b83102b1",
                "a6770737746fba01ebf950e2581450094a449a1357604a97038361cbd42e9aab",
            ],
            [
                "22ad1ba80c8dbd413f9f8432267d5fb22c5989631ba894a5aff30fab6ec10f60",
                "bf21a58279bd24249560b828142a4941a087c701e3f7f8dbaa53bf2fa2dba569",
                "e0568f4eacfe9210616df3b2fca7a6023c483a015cc81b2388df5afa4b5671ab",
            ],
            [
                "7df5adb11a5c19240275cfa17615c311200914e800e16ee49aa4752986cfb9f1",
                "58b7e3f1cacf98619e6edbdd56b83bbf183dccba8070c454e82e335067ccf948",
                "6c6a6b75d59fa86ae8c0e195d8155ad7758fe947d6a62dd7db57590a8eda3871",
            ],
            [
                "e682d3e4a81c00798bd231d2ed53d75db4ffde625975c456e3d42d71e98e5b5d",
                "dd00a7fd4946b5a781bd4a71541808e48ca41e781aa52fd60142dc1a129f9e83",
                "6d6628bd564fe9e1f42ad77ebe1ef6609cc191ea9a652a66fa3c06c0e2f0ed2b",
            ],
            [
                "6393e51ddc023070c11eecf062e0271904e193fa9d78f4041d0eb758ff531d55",
                "5c0a62bad494e7f643d0e94790aeb1c156cf42cb8a73372fb655d84889627d57",
                "96b35d4be83ef5ce3fab21e3ba787a6cca6b0b35cb1562bd66ffdc45432aa282",
            ],
            [
                "0fa3abae7fbe94cd5bba2bc84d0074212891f4cd0ce88379989d34e8a66339a5",
                "227d2834ad89600e48e767c6bfc4ece1a9d59293eabdc1829bb6dc1491cafa36",
                "d1164d2569cb60d83513e8fea8fda0a1a3e88af506a269788e7a2453e6d2b256",
            ],
            [
                "fab413456c438136699bd56485b8f834e12f3b3c6a1ba340966c3668495ff8a4",
                "071398d8982d27c0316a63cf7edebecc97a87a2feb4388c44adae46099c04171",
                "5728d3574cb2656fecd6bdd073948e0ab83642bc312a0b47baab138bf0ebc3a0",
            ],
            "0c3da570ec67625115f0b28f97e7bb313d10efabc3c408373a6607997287a8ad",
        ),
    ] {
        let mut manifest = Manifest::load(&engine_dir().join(dir)).unwrap();
        let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        assert_eq!(
            recommended_digests(&manifest, &evaluation),
            current_digests,
            "{dir}"
        );

        // Undoing SoD Remix v0.6.19 -> v0.6.18 must reproduce `dec28_live_options_digests`.
        {
            let sod_remix = manifest.mods.get_mut("chriz-sod-remix").unwrap();
            assert_eq!(sod_remix.artifact_id, "chriz-sod-remix-0.6.19");
            sod_remix.artifact_id = "chriz-sod-remix-0.6.18".to_owned();
            let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
            assert_eq!(
                recommended_digests(&manifest, &evaluation),
                dec28_live_options_digests,
                "{dir} without SoD Remix v0.6.19"
            );
        }

        // Undoing December 28 pins (BG Rebalance v0.8.20 -> v0.8.19, Modpack alpha.37 -> alpha.36,
        // Artisan's Kitpack chriz.9 -> chriz.8) must reproduce `rebalance_0819_digests`.
        {
            let rebalance = manifest.mods.get_mut("chriz-bg-rebalance").unwrap();
            assert_eq!(rebalance.artifact_id, "chriz-bg-rebalance-0.8.20");
            rebalance.artifact_id = "chriz-bg-rebalance-0.8.19".to_owned();
            let modpack = manifest.mods.get_mut("chriz-bg-modpack").unwrap();
            assert_eq!(modpack.artifact_id, "chriz-bg-modpack-0.2.0-alpha.37");
            modpack.artifact_id = "chriz-bg-modpack-0.2.0-alpha.36".to_owned();
            for artisan_mod in [
                "artisanskitpack",
                "artisanskitpack-npc",
                "artisanskitpack-tweak",
            ] {
                let entry = manifest.mods.get_mut(artisan_mod).unwrap();
                assert_eq!(
                    entry.artifact_id,
                    "artisans-kitpack-4.81a-dev.85928f9-chriz.9"
                );
                entry.artifact_id = "artisans-kitpack-4.81a-dev.85928f9-chriz.8".to_owned();
            }
            let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
            assert_eq!(
                recommended_digests(&manifest, &evaluation),
                rebalance_0819_digests,
                "{dir} without December 28 live options & Kitpack chriz.9 bundle"
            );
        }

        // Undoing BG Rebalance v0.8.19 -> v0.8.18 must reproduce `summon_formations_digests`.
        {
            let rebalance = manifest.mods.get_mut("chriz-bg-rebalance").unwrap();
            assert_eq!(rebalance.artifact_id, "chriz-bg-rebalance-0.8.19");
            rebalance.artifact_id = "chriz-bg-rebalance-0.8.18".to_owned();
            let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
            assert_eq!(
                recommended_digests(&manifest, &evaluation),
                summon_formations_digests,
                "{dir} without BG Rebalance v0.8.19"
            );
        }

        // Undoing Chriz Summon Formations v0.1.0 must reproduce `modpack710_digests`.
        {
            assert!(manifest.mods.remove("chriz-summon-formations").is_some());
            manifest
                .collection
                .runs
                .retain(|run| run.run_id != "chriz-summon-formations-bg2");
            manifest
                .collection
                .features
                .retain(|feature| feature.id != SUMMON_FORMATIONS);
            let recommended = manifest.presets.get_mut("chris-recommended").unwrap();
            assert!(recommended.selections.remove(SUMMON_FORMATIONS).is_some());
            let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
            assert_eq!(
                recommended_digests(&manifest, &evaluation),
                modpack710_digests,
                "{dir} without Chriz Summon Formations"
            );
        }

        // Undoing Modpack component 710 (once-per-spell scribing XP) must reproduce `alpha36_digests`.
        {
            let modpack = manifest.mods.get_mut("chriz-bg-modpack").unwrap();
            modpack.components.retain(|component| component.id != 710);
            let scrolls_run = manifest
                .collection
                .runs
                .iter_mut()
                .find(|run| run.run_id == "chriz-bg-modpack-scrolls-bg2")
                .unwrap();
            scrolls_run.components.retain(|id| *id != 710);
            manifest
                .collection
                .features
                .retain(|feature| feature.id != "feature:chriz-bg-modpack:component-710");
            for group in &mut manifest.collection.feature_groups {
                if group.id == "challenge-mode" {
                    group
                        .members
                        .retain(|member| member != "feature:chriz-bg-modpack:component-710");
                }
            }
            let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
            assert_eq!(
                recommended_digests(&manifest, &evaluation),
                alpha36_digests,
                "{dir} without Modpack 710"
            );
        }

        // Undoing Modpack v0.2.0-alpha.36 -> v0.2.0-alpha.34 must reproduce `alpha34_709_digests`.
        {
            let modpack = manifest.mods.get_mut("chriz-bg-modpack").unwrap();
            assert_eq!(modpack.artifact_id, "chriz-bg-modpack-0.2.0-alpha.36");
            modpack.artifact_id = "chriz-bg-modpack-0.2.0-alpha.34".to_owned();
            let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
            assert_eq!(
                recommended_digests(&manifest, &evaluation),
                alpha34_709_digests,
                "{dir} without Modpack alpha.36"
            );
        }

        // Undoing Modpack v0.2.0-alpha.34 -> v0.2.0-alpha.32 (removing Safana Abettor 226
        // and restoring prior descriptions) must reproduce `qol_0118_digests`.
        {
            let modpack = manifest.mods.get_mut("chriz-bg-modpack").unwrap();
            assert_eq!(modpack.artifact_id, "chriz-bg-modpack-0.2.0-alpha.34");
            modpack.artifact_id = "chriz-bg-modpack-0.2.0-alpha.32".to_owned();
            modpack.components.retain(|component| component.id != 226);
            let pre_run = manifest
                .collection
                .runs
                .iter_mut()
                .find(|run| run.run_id == "chriz-bg-modpack-pre-continuity-bg2")
                .unwrap();
            pre_run.components.retain(|id| *id != 226);
            manifest
                .collection
                .features
                .retain(|feature| feature.id != "feature:chriz-bg-modpack:component-226");
            manifest.collection.component_needs.retain(|need| {
                !(need.component.run_id == "chriz-bg-modpack-pre-continuity-bg2"
                    && need.component.component == 226)
            });
            let scrolls_run = manifest
                .collection
                .runs
                .iter_mut()
                .find(|run| run.run_id == "chriz-bg-modpack-scrolls-bg2")
                .unwrap();
            scrolls_run.components.retain(|id| *id != 709);
            manifest
                .collection
                .features
                .retain(|feature| feature.id != "feature:chriz-bg-modpack:component-709");
            let modpack_mut = manifest.mods.get_mut("chriz-bg-modpack").unwrap();
            modpack_mut.components.retain(|c| c.id != 709);
            let recommended = manifest.presets.get_mut("chris-recommended").unwrap();
            recommended
                .selections
                .remove("feature:chriz-bg-modpack:component-226");
            recommended
                .selections
                .remove("feature:chriz-bg-modpack:component-709");
            if let Some(f) = manifest
                .collection
                .features
                .iter_mut()
                .find(|f| f.id == "mod:safana")
            {
                if dir == "../recipes/curated-full-current" {
                    f.description = "Bring Safana into Shadows of Amn with her existing character progression and a one-time arrival inventory cleanup. Her planned Bard/Abettor conversion is not included.".to_owned();
                }
            }
            if let Some(f) = manifest
                .collection
                .features
                .iter_mut()
                .find(|f| f.id == "feature:chriz-bg-modpack:component-189")
            {
                f.description = "Clear Safana's inherited SoD inventory at her first SoA arrival, while preserving equipment acquired later. Does not change her class or kit.".to_owned();
            }
            if let Some(f) = manifest
                .collection
                .features
                .iter_mut()
                .find(|f| f.id == "feature:chriz-bg-modpack:component-199")
            {
                f.description = "Carry the supported companions' developed character builds into BG2 while retaining their BG2 presentation. Works with vanilla classes too; it does not force a kit during transitions. New installations only.".to_owned();
            }
            let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
            assert_eq!(
                recommended_digests(&manifest, &evaluation),
                qol_0118_digests,
                "{dir} without Modpack alpha.34"
            );
        }

        // Restoring retired Tweaks Anthology 3340-3347 (replaced by live in-game EEex QoL options
        // in 0.1.18) in `curated-full-current` must reproduce `buffbot_1180_digests`.
        if dir == "../recipes/curated-full-current" {
            let retired: [(u32, &str); 8] = [
                (3340, "Movement speed by 50 percent"),
                (3341, "Movement speed by 100 percent"),
                (3342, "Movement speed by 150 percent"),
                (3343, "Movement speed by 50 percent and casting speed"),
                (3344, "Movement speed by 100 percent and casting speed"),
                (3345, "Movement speed by 150 percent and casting speed"),
                (3346, "Casting speed only"),
                (3347, "Customize (via cdtweaks.txt)"),
            ];
            let cdtweaks_run = manifest
                .collection
                .runs
                .iter_mut()
                .find(|run| run.run_id == "cdtweaks-bg2")
                .unwrap();
            let pos = cdtweaks_run
                .components
                .iter()
                .position(|id| *id == 3350)
                .unwrap();
            for (offset, (id, _)) in retired.iter().enumerate() {
                cdtweaks_run.components.insert(pos + offset, *id);
            }
            let cdtweaks_mod = manifest.mods.get_mut("cdtweaks").unwrap();
            let mod_pos = cdtweaks_mod
                .components
                .iter()
                .position(|component| component.id == 3350)
                .unwrap();
            for (offset, (id, title)) in retired.iter().enumerate() {
                cdtweaks_mod.components.insert(
                    mod_pos + offset,
                    Component {
                        id: *id,
                        name: (*title).to_owned(),
                        stdin: None,
                        prompts: Vec::new(),
                        config_files: Vec::new(),
                    },
                );
            }
            let group_label =
                "Increase Party Movement Speed and/or Casting Speed Outside of Combat [argent77]";
            let choice_group = "choice:cdtweaks:increase-party-movement-speed-and-or-casting-speed-outside-of-combat-argent77";
            let conflict_reason = format!("Choose at most one option for {group_label}.");
            let feat_pos = manifest
                .collection
                .features
                .iter()
                .position(|feature| feature.id == "feature:cdtweaks:component-3350")
                .unwrap();
            for (offset, (id, title)) in retired.iter().enumerate() {
                let conflicts = retired
                    .iter()
                    .filter(|(other_id, _)| other_id != id)
                    .map(|(other_id, _)| Conflict {
                        feature_id: format!("feature:cdtweaks:component-{other_id}"),
                        reason: conflict_reason.clone(),
                    })
                    .collect();
                manifest.collection.features.insert(
                    feat_pos + offset,
                    Feature {
                        id: format!("feature:cdtweaks:component-{id}"),
                        title: (*title).to_owned(),
                        description: (*title).to_owned(),
                        category: "convenience".to_owned(),
                        source_label: Some("The Tweaks Anthology".to_owned()),
                        group_label: Some(group_label.to_owned()),
                        choice_group: Some(choice_group.to_owned()),
                        decision: Decision::Optional,
                        readiness: Readiness::Ready,
                        unavailable_reason: None,
                        parent: None,
                        components: vec![ComponentRef {
                            run_id: "cdtweaks-bg2".to_owned(),
                            component: *id,
                        }],
                        requires: Vec::new(),
                        requires_any: Vec::new(),
                        conflicts,
                        inputs: Vec::new(),
                        core_components: None,
                    },
                );
            }
        }
        let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        assert_eq!(
            recommended_digests(&manifest, &evaluation),
            buffbot_1180_digests,
            "{dir} with retired Tweaks Anthology 3340-3347 restored"
        );

        // Undoing BuffBot v1.18.0 -> v1.17.1 must reproduce `rebalance_0818_digests`.
        let buffbot = manifest.mods.get_mut("buffbot").unwrap();
        assert_eq!(buffbot.artifact_id, "buffbot-1.18.0");
        buffbot.artifact_id = "buffbot-1.17.1".to_owned();
        let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        assert_eq!(
            recommended_digests(&manifest, &evaluation),
            rebalance_0818_digests,
            "{dir} without BuffBot v1.18.0"
        );

        // Undoing BG Rebalance v0.8.18 -> v0.8.17 (removing optional Challenge Mode EEex member 372)
        // must reproduce `rebalance_0817_digests`.
        let rebalance = manifest.mods.get_mut("chriz-bg-rebalance").unwrap();
        assert_eq!(rebalance.artifact_id, "chriz-bg-rebalance-0.8.18");
        rebalance.artifact_id = "chriz-bg-rebalance-0.8.17".to_owned();
        let components_before = rebalance.components.len();
        rebalance.components.retain(|component| component.id != 372);
        assert_eq!(rebalance.components.len() + 1, components_before);
        let rebalance_run = manifest
            .collection
            .runs
            .iter_mut()
            .find(|run| run.run_id == "chriz-bg-rebalance-bg2")
            .unwrap();
        let run_components_before = rebalance_run.components.len();
        rebalance_run.components.retain(|id| *id != 372);
        assert_eq!(rebalance_run.components.len() + 1, run_components_before);
        let features_before = manifest.collection.features.len();
        manifest
            .collection
            .features
            .retain(|feature| feature.id != "feature:chriz-bg-rebalance:component-372");
        assert_eq!(manifest.collection.features.len() + 1, features_before);
        for group in &mut manifest.collection.feature_groups {
            if group.id == "challenge-mode" {
                group
                    .members
                    .retain(|member| member != "feature:chriz-bg-rebalance:component-372");
            }
        }
        let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        assert_eq!(
            recommended_digests(&manifest, &evaluation),
            rebalance_0817_digests,
            "{dir} without BG Rebalance v0.8.18"
        );

        // Undoing BG Rebalance v0.8.17 -> v0.8.16 (removing component 304 and restoring 371
        // title/description) must reproduce `buffbot_1171_digests`.
        let rebalance = manifest.mods.get_mut("chriz-bg-rebalance").unwrap();
        assert_eq!(rebalance.artifact_id, "chriz-bg-rebalance-0.8.17");
        rebalance.artifact_id = "chriz-bg-rebalance-0.8.16".to_owned();
        let components_before = rebalance.components.len();
        rebalance.components.retain(|component| component.id != 304);
        assert_eq!(rebalance.components.len() + 1, components_before);
        if let Some(comp_371) = rebalance.components.iter_mut().find(|c| c.id == 371) {
            comp_371.name = "Challenge Mode arrow scarcity: remove Arrows of Detonation and make Arrows of Dispelling scarce, earned, and limited in shops".to_owned();
        }
        let rebalance_run = manifest
            .collection
            .runs
            .iter_mut()
            .find(|run| run.run_id == "chriz-bg-rebalance-bg2")
            .unwrap();
        let run_components_before = rebalance_run.components.len();
        rebalance_run.components.retain(|id| *id != 304);
        assert_eq!(rebalance_run.components.len() + 1, run_components_before);
        let features_before = manifest.collection.features.len();
        manifest
            .collection
            .features
            .retain(|feature| feature.id != "feature:chriz-bg-rebalance:component-304");
        assert_eq!(manifest.collection.features.len() + 1, features_before);
        if let Some(feat_371) = manifest
            .collection
            .features
            .iter_mut()
            .find(|feature| feature.id == "feature:chriz-bg-rebalance:component-371")
        {
            feat_371.title = "Challenge Mode arrow scarcity".to_owned();
            feat_371.description = "Removes Arrows of Detonation from shops, converts dungeon chest stacks and RNDMAGIC jackpots, marks enemy archer copies undroppable/unstealable, removes Arrows of Dispelling from general shops, and caps curated merchant stocks, archer drops, and dungeon containers.".to_owned();
        }
        let recommended = manifest.presets.get_mut("chris-recommended").unwrap();
        assert!(recommended
            .selections
            .remove("feature:chriz-bg-rebalance:component-304")
            .is_some());
        let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        assert_eq!(
            recommended_digests(&manifest, &evaluation),
            buffbot_1171_digests,
            "{dir} without BG Rebalance v0.8.17"
        );

        // Undoing BuffBot v1.17.1 -> v1.17.0 must reproduce `alpha32_digests`.
        let buffbot = manifest.mods.get_mut("buffbot").unwrap();
        assert_eq!(buffbot.artifact_id, "buffbot-1.17.1");
        buffbot.artifact_id = "buffbot-1.17.0".to_owned();
        let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        assert_eq!(
            recommended_digests(&manifest, &evaluation),
            alpha32_digests,
            "{dir} without BuffBot v1.17.1"
        );

        // Undoing Modpack alpha.32 -> alpha.31 (removing 706 Default UI Search Bars)
        // must reproduce `buffbot_1170_digests`.
        let modpack = manifest.mods.get_mut("chriz-bg-modpack").unwrap();
        assert_eq!(modpack.artifact_id, "chriz-bg-modpack-0.2.0-alpha.32");
        modpack.artifact_id = "chriz-bg-modpack-0.2.0-alpha.31".to_owned();
        let components_before = modpack.components.len();
        modpack.components.retain(|component| component.id != 706);
        assert_eq!(modpack.components.len() + 1, components_before);
        let modpack_scrolls_run = manifest
            .collection
            .runs
            .iter_mut()
            .find(|run| run.run_id == "chriz-bg-modpack-scrolls-bg2")
            .unwrap();
        let run_components_before = modpack_scrolls_run.components.len();
        modpack_scrolls_run.components.retain(|id| *id != 706);
        assert_eq!(
            modpack_scrolls_run.components.len() + 1,
            run_components_before
        );
        let features_before = manifest.collection.features.len();
        manifest
            .collection
            .features
            .retain(|feature| feature.id != "feature:chriz-bg-modpack:component-706");
        assert_eq!(manifest.collection.features.len() + 1, features_before);
        let recommended = manifest.presets.get_mut("chris-recommended").unwrap();
        assert!(recommended
            .selections
            .remove("feature:chriz-bg-modpack:component-706")
            .is_some());
        let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        assert_eq!(
            recommended_digests(&manifest, &evaluation),
            buffbot_1170_digests,
            "{dir} without Modpack alpha.32"
        );

        // Undoing BuffBot v1.17.0 -> v1.16.4 must reproduce `alpha31_digests`.
        let buffbot = manifest.mods.get_mut("buffbot").unwrap();
        assert_eq!(buffbot.artifact_id, "buffbot-1.17.0");
        buffbot.artifact_id = "buffbot-1.16.4".to_owned();
        let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        assert_eq!(
            recommended_digests(&manifest, &evaluation),
            alpha31_digests,
            "{dir} without BuffBot v1.17.0"
        );

        // Undoing Modpack alpha.31 -> alpha.30 must reproduce `alpha30_digests`.
        let modpack = manifest.mods.get_mut("chriz-bg-modpack").unwrap();
        assert_eq!(modpack.artifact_id, "chriz-bg-modpack-0.2.0-alpha.31");
        modpack.artifact_id = "chriz-bg-modpack-0.2.0-alpha.30".to_owned();
        let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        assert_eq!(
            recommended_digests(&manifest, &evaluation),
            alpha30_digests,
            "{dir} without Modpack alpha.31"
        );

        // Undoing SoD Remix v0.6.18 -> v0.6.17 must reproduce `dec9_fps_ui_digests`.
        let sod_remix = manifest.mods.get_mut("chriz-sod-remix").unwrap();
        assert_eq!(sod_remix.artifact_id, "chriz-sod-remix-0.6.18");
        sod_remix.artifact_id = "chriz-sod-remix-0.6.17".to_owned();
        let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        assert_eq!(
            recommended_digests(&manifest, &evaluation),
            dec9_fps_ui_digests,
            "{dir} without SoD Remix v0.6.18"
        );

        // Undoing December 9 FPS audit + Infinity UI++ throttle (Modpack alpha.30 -> alpha.29
        // without 705, BG Rebalance v0.8.16 -> v0.8.15, BuffBot v1.16.4 -> v1.16.2) must
        // reproduce `alpha29_digests`.
        let buffbot = manifest.mods.get_mut("buffbot").unwrap();
        assert_eq!(buffbot.artifact_id, "buffbot-1.16.4");
        buffbot.artifact_id = "buffbot-1.16.2".to_owned();
        let rebalance = manifest.mods.get_mut("chriz-bg-rebalance").unwrap();
        assert_eq!(rebalance.artifact_id, "chriz-bg-rebalance-0.8.16");
        rebalance.artifact_id = "chriz-bg-rebalance-0.8.15".to_owned();
        let modpack = manifest.mods.get_mut("chriz-bg-modpack").unwrap();
        assert_eq!(modpack.artifact_id, "chriz-bg-modpack-0.2.0-alpha.30");
        modpack.artifact_id = "chriz-bg-modpack-0.2.0-alpha.29".to_owned();
        let components_before = modpack.components.len();
        modpack.components.retain(|component| component.id != 705);
        assert_eq!(modpack.components.len() + 1, components_before);
        let modpack_scrolls_run = manifest
            .collection
            .runs
            .iter_mut()
            .find(|run| run.run_id == "chriz-bg-modpack-scrolls-bg2")
            .unwrap();
        let run_components_before = modpack_scrolls_run.components.len();
        modpack_scrolls_run.components.retain(|id| *id != 705);
        assert_eq!(
            modpack_scrolls_run.components.len() + 1,
            run_components_before
        );
        let features_before = manifest.collection.features.len();
        manifest
            .collection
            .features
            .retain(|feature| feature.id != "feature:chriz-bg-modpack:component-705");
        assert_eq!(manifest.collection.features.len() + 1, features_before);
        let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        assert_eq!(
            recommended_digests(&manifest, &evaluation),
            alpha29_digests,
            "{dir} without Dec 9 pins"
        );

        // Undoing Modpack alpha.29 -> alpha.28 (Candlekeep Prologue .CHR fix) must reproduce
        // `rebalance_0815_digests`.
        let modpack = manifest.mods.get_mut("chriz-bg-modpack").unwrap();
        assert_eq!(modpack.artifact_id, "chriz-bg-modpack-0.2.0-alpha.29");
        modpack.artifact_id = "chriz-bg-modpack-0.2.0-alpha.28".to_owned();
        let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        assert_eq!(
            recommended_digests(&manifest, &evaluation),
            rebalance_0815_digests,
            "{dir} without Modpack alpha.29"
        );

        // Undoing BG Rebalance v0.8.15 -> v0.8.14 (removing Wave 1 components 221, 225-229, 370, 371)
        // must reproduce `object_pool_digests`.
        let rebalance = manifest.mods.get_mut("chriz-bg-rebalance").unwrap();
        assert_eq!(rebalance.artifact_id, "chriz-bg-rebalance-0.8.15");
        rebalance.artifact_id = "chriz-bg-rebalance-0.8.14".to_owned();
        let components_before = rebalance.components.len();
        rebalance
            .components
            .retain(|component| !matches!(component.id, 221 | 225..=229 | 370..=371));
        assert_eq!(rebalance.components.len() + 8, components_before);
        let rebalance_run = manifest
            .collection
            .runs
            .iter_mut()
            .find(|run| run.run_id == "chriz-bg-rebalance-bg2")
            .unwrap();
        let run_components_before = rebalance_run.components.len();
        rebalance_run
            .components
            .retain(|id| !matches!(id, 221 | 225..=229 | 370..=371));
        assert_eq!(rebalance_run.components.len() + 8, run_components_before);
        let challenge_mode = manifest
            .collection
            .feature_groups
            .iter_mut()
            .find(|group| group.id == "challenge-mode")
            .unwrap();
        let members_before = challenge_mode.members.len();
        challenge_mode
            .members
            .retain(|member| member != REBALANCE_0815_CHALLENGE);
        assert_eq!(challenge_mode.members.len() + 1, members_before);
        let features_before = manifest.collection.features.len();
        manifest
            .collection
            .features
            .retain(|feature| !REBALANCE_0815_FEATURES.contains(&feature.id.as_str()));
        assert_eq!(manifest.collection.features.len() + 8, features_before);
        let recommended = manifest.presets.get_mut("chris-recommended").unwrap();
        for feature_id in REBALANCE_0815_DEFAULTS {
            assert!(recommended.selections.remove(feature_id).is_some());
        }
        let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        assert_eq!(
            recommended_digests(&manifest, &evaluation),
            object_pool_digests,
            "{dir} without BG Rebalance v0.8.15"
        );

        // Undoing Chriz Object Pool v0.1.0 must reproduce `alpha28_digests`.
        assert!(manifest.mods.remove("chriz-object-pool").is_some());
        manifest
            .collection
            .runs
            .retain(|run| run.run_id != "chriz-object-pool-bg2");
        manifest
            .collection
            .features
            .retain(|feature| feature.id != OBJECT_POOL);
        let recommended = manifest.presets.get_mut("chris-recommended").unwrap();
        assert!(recommended.selections.remove(OBJECT_POOL).is_some());
        let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        assert_eq!(
            recommended_digests(&manifest, &evaluation),
            alpha28_digests,
            "{dir} without Chriz Object Pool"
        );

        // Undoing Modpack alpha.28 -> alpha.27 (removing Combat & Targeting Quality of Life 704)
        // must reproduce `alpha27_digests`.
        let modpack = manifest.mods.get_mut("chriz-bg-modpack").unwrap();
        assert_eq!(modpack.artifact_id, "chriz-bg-modpack-0.2.0-alpha.28");
        modpack.artifact_id = "chriz-bg-modpack-0.2.0-alpha.27".to_owned();
        let components_before = modpack.components.len();
        modpack.components.retain(|component| component.id != 704);
        assert_eq!(modpack.components.len() + 1, components_before);
        let modpack_scrolls_run = manifest
            .collection
            .runs
            .iter_mut()
            .find(|run| run.run_id == "chriz-bg-modpack-scrolls-bg2")
            .unwrap();
        let run_components_before = modpack_scrolls_run.components.len();
        modpack_scrolls_run.components.retain(|id| *id != 704);
        assert_eq!(
            modpack_scrolls_run.components.len() + 1,
            run_components_before
        );
        let features_before = manifest.collection.features.len();
        manifest
            .collection
            .features
            .retain(|feature| feature.id != COMBAT_TARGETING_QOL);
        assert_eq!(manifest.collection.features.len() + 1, features_before);
        let recommended = manifest.presets.get_mut("chris-recommended").unwrap();
        assert!(recommended
            .selections
            .remove(COMBAT_TARGETING_QOL)
            .is_some());
        let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        assert_eq!(
            recommended_digests(&manifest, &evaluation),
            alpha27_digests,
            "{dir} without Modpack alpha.28"
        );

        // Undoing Modpack alpha.27 -> alpha.26 (removing Leveled Spell Audio & Rest Buff-Expiry
        // Coalescing 703) must reproduce `alpha26_digests`.
        let modpack = manifest.mods.get_mut("chriz-bg-modpack").unwrap();
        assert_eq!(modpack.artifact_id, "chriz-bg-modpack-0.2.0-alpha.27");
        modpack.artifact_id = "chriz-bg-modpack-0.2.0-alpha.26".to_owned();
        let components_before = modpack.components.len();
        modpack.components.retain(|component| component.id != 703);
        assert_eq!(modpack.components.len() + 1, components_before);
        let modpack_scrolls_run = manifest
            .collection
            .runs
            .iter_mut()
            .find(|run| run.run_id == "chriz-bg-modpack-scrolls-bg2")
            .unwrap();
        let run_components_before = modpack_scrolls_run.components.len();
        modpack_scrolls_run.components.retain(|id| *id != 703);
        assert_eq!(
            modpack_scrolls_run.components.len() + 1,
            run_components_before
        );
        let features_before = manifest.collection.features.len();
        manifest
            .collection
            .features
            .retain(|feature| feature.id != SPELL_AUDIO_LEVELING);
        assert_eq!(manifest.collection.features.len() + 1, features_before);
        let recommended = manifest.presets.get_mut("chris-recommended").unwrap();
        assert!(recommended
            .selections
            .remove(SPELL_AUDIO_LEVELING)
            .is_some());
        let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        assert_eq!(
            recommended_digests(&manifest, &evaluation),
            alpha26_digests,
            "{dir} without Modpack alpha.27"
        );

        // Undoing Modpack alpha.26 -> alpha.24 (removing Classic Grouped Weapon Proficiencies 702)
        // must reproduce `rebalance_0814_digests`.
        let modpack = manifest.mods.get_mut("chriz-bg-modpack").unwrap();
        assert_eq!(modpack.artifact_id, "chriz-bg-modpack-0.2.0-alpha.26");
        modpack.artifact_id = "chriz-bg-modpack-0.2.0-alpha.24".to_owned();
        let components_before = modpack.components.len();
        modpack.components.retain(|component| component.id != 702);
        assert_eq!(modpack.components.len() + 1, components_before);
        let modpack_scrolls_run = manifest
            .collection
            .runs
            .iter_mut()
            .find(|run| run.run_id == "chriz-bg-modpack-scrolls-bg2")
            .unwrap();
        let run_components_before = modpack_scrolls_run.components.len();
        modpack_scrolls_run.components.retain(|id| *id != 702);
        assert_eq!(
            modpack_scrolls_run.components.len() + 1,
            run_components_before
        );
        let features_before = manifest.collection.features.len();
        manifest
            .collection
            .features
            .retain(|feature| feature.id != GROUPED_PROFICIENCIES);
        assert_eq!(manifest.collection.features.len() + 1, features_before);
        let recommended = manifest.presets.get_mut("chris-recommended").unwrap();
        assert!(recommended
            .selections
            .remove(GROUPED_PROFICIENCIES)
            .is_some());
        let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        assert_eq!(
            recommended_digests(&manifest, &evaluation),
            rebalance_0814_digests,
            "{dir} without Modpack alpha.25"
        );

        // Undoing BG Rebalance v0.8.14 -> v0.8.13 (removing 303) must reproduce `alpha24_digests`.
        let rebalance = manifest.mods.get_mut("chriz-bg-rebalance").unwrap();
        assert_eq!(rebalance.artifact_id, "chriz-bg-rebalance-0.8.14");
        rebalance.artifact_id = "chriz-bg-rebalance-0.8.13".to_owned();
        let rebalance_before = rebalance.components.len();
        rebalance.components.retain(|component| component.id != 303);
        assert_eq!(rebalance.components.len() + 1, rebalance_before);
        let rebalance_run = manifest
            .collection
            .runs
            .iter_mut()
            .find(|run| run.run_id == "chriz-bg-rebalance-bg2")
            .unwrap();
        let rebalance_run_before = rebalance_run.components.len();
        rebalance_run.components.retain(|id| *id != 303);
        assert_eq!(rebalance_run.components.len() + 1, rebalance_run_before);
        let features_before = manifest.collection.features.len();
        manifest
            .collection
            .features
            .retain(|feature| feature.id != FIRESHIELD_INSECTS);
        assert_eq!(manifest.collection.features.len() + 1, features_before);
        let recommended = manifest.presets.get_mut("chris-recommended").unwrap();
        assert!(recommended.selections.remove(FIRESHIELD_INSECTS).is_some());
        let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        assert_eq!(
            recommended_digests(&manifest, &evaluation),
            alpha24_digests,
            "{dir} without Rebalance v0.8.14"
        );

        // Undoing Modpack alpha.24 -> alpha.23 (removing Store Vigilance 701) must reproduce
        // `alpha23_digests`.
        let modpack = manifest.mods.get_mut("chriz-bg-modpack").unwrap();
        assert_eq!(modpack.artifact_id, "chriz-bg-modpack-0.2.0-alpha.24");
        modpack.artifact_id = "chriz-bg-modpack-0.2.0-alpha.23".to_owned();
        let components_before = modpack.components.len();
        modpack.components.retain(|component| component.id != 701);
        assert_eq!(modpack.components.len() + 1, components_before);
        let modpack_run = manifest
            .collection
            .runs
            .iter_mut()
            .find(|run| run.run_id == "chriz-bg-modpack-bg2")
            .unwrap();
        let run_components_before = modpack_run.components.len();
        modpack_run.components.retain(|id| *id != 701);
        assert_eq!(modpack_run.components.len() + 1, run_components_before);
        let features_before = manifest.collection.features.len();
        manifest
            .collection
            .features
            .retain(|feature| feature.id != STORE_VIGILANCE);
        assert_eq!(manifest.collection.features.len() + 1, features_before);
        let recommended = manifest.presets.get_mut("chris-recommended").unwrap();
        assert!(recommended.selections.remove(STORE_VIGILANCE).is_some());
        let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        assert_eq!(
            recommended_digests(&manifest, &evaluation),
            alpha23_digests,
            "{dir} without Modpack alpha.24"
        );

        // Undoing the November 29 sync batch (Modpack alpha.23 -> alpha.22 removing 136/690,
        // Rebalance v0.8.13 -> v0.8.12 removing 102, Artisan chriz.8 -> chriz.7) must
        // reproduce `alpha22_digests`.
        let modpack = manifest.mods.get_mut("chriz-bg-modpack").unwrap();
        assert_eq!(modpack.artifact_id, "chriz-bg-modpack-0.2.0-alpha.23");
        modpack.artifact_id = "chriz-bg-modpack-0.2.0-alpha.22".to_owned();
        let components_before = modpack.components.len();
        modpack
            .components
            .retain(|component| !matches!(component.id, 136 | 690));
        assert_eq!(modpack.components.len() + 2, components_before);
        let modpack_run = manifest
            .collection
            .runs
            .iter_mut()
            .find(|run| run.run_id == "chriz-bg-modpack-bg2")
            .unwrap();
        let run_components_before = modpack_run.components.len();
        modpack_run.components.retain(|id| !matches!(id, 136 | 690));
        assert_eq!(modpack_run.components.len() + 2, run_components_before);
        let rebalance = manifest.mods.get_mut("chriz-bg-rebalance").unwrap();
        assert_eq!(rebalance.artifact_id, "chriz-bg-rebalance-0.8.13");
        rebalance.artifact_id = "chriz-bg-rebalance-0.8.12".to_owned();
        let rebalance_before = rebalance.components.len();
        rebalance.components.retain(|component| component.id != 102);
        assert_eq!(rebalance.components.len() + 1, rebalance_before);
        let rebalance_run = manifest
            .collection
            .runs
            .iter_mut()
            .find(|run| run.run_id == "chriz-bg-rebalance-bg2")
            .unwrap();
        let rebalance_run_before = rebalance_run.components.len();
        rebalance_run.components.retain(|id| *id != 102);
        assert_eq!(rebalance_run.components.len() + 1, rebalance_run_before);
        let needs_before = manifest.collection.component_needs.len();
        manifest.collection.component_needs.retain(|entry| {
            !(entry.component.run_id == "chriz-bg-rebalance-bg2"
                && entry.component.component == 102)
        });
        assert_eq!(manifest.collection.component_needs.len() + 1, needs_before);
        for artisan_mod in [
            "artisanskitpack",
            "artisanskitpack-npc",
            "artisanskitpack-tweak",
        ] {
            let entry = manifest.mods.get_mut(artisan_mod).unwrap();
            assert_eq!(
                entry.artifact_id,
                "artisans-kitpack-4.81a-dev.85928f9-chriz.8"
            );
            entry.artifact_id = "artisans-kitpack-4.81a-dev.85928f9-chriz.7".to_owned();
        }
        let features_before = manifest.collection.features.len();
        manifest.collection.features.retain(|feature| {
            feature.id != RASAAD_GUARD && feature.id != FAST_TRAPS && feature.id != DUCAL_PALACE
        });
        assert_eq!(manifest.collection.features.len() + 3, features_before);
        let recommended = manifest.presets.get_mut("chris-recommended").unwrap();
        assert!(recommended.selections.remove(RASAAD_GUARD).is_some());
        assert!(recommended.selections.remove(FAST_TRAPS).is_some());
        assert!(recommended.selections.remove(DUCAL_PALACE).is_some());
        let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        assert_eq!(
            recommended_digests(&manifest, &evaluation),
            alpha22_digests,
            "{dir}"
        );

        // Undoing Modpack alpha.22 (removing 699/700 and restoring alpha.21) must reproduce
        // `alpha21_digests`.
        let modpack = manifest.mods.get_mut("chriz-bg-modpack").unwrap();
        assert_eq!(modpack.artifact_id, "chriz-bg-modpack-0.2.0-alpha.22");
        modpack.artifact_id = "chriz-bg-modpack-0.2.0-alpha.21".to_owned();
        let components_before = modpack.components.len();
        modpack
            .components
            .retain(|component| !matches!(component.id, 699..=700));
        assert_eq!(modpack.components.len() + 2, components_before);
        let modpack_run = manifest
            .collection
            .runs
            .iter_mut()
            .find(|run| run.run_id == "chriz-bg-modpack-bg2")
            .unwrap();
        let run_components_before = modpack_run.components.len();
        modpack_run.components.retain(|id| !matches!(id, 699..=700));
        assert_eq!(modpack_run.components.len() + 2, run_components_before);
        let features_before = manifest.collection.features.len();
        manifest.collection.features.retain(|feature| {
            feature.id != UNPAUSED_INVENTORY_ALWAYS && feature.id != UNPAUSED_INVENTORY_COMBAT
        });
        assert_eq!(manifest.collection.features.len() + 2, features_before);
        let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        assert_eq!(
            recommended_digests(&manifest, &evaluation),
            alpha21_digests,
            "{dir}"
        );

        // Undoing Modpack alpha.21 (removing 696/697/698 and restoring alpha.19) must reproduce
        // `alpha19_digests`.
        let modpack = manifest.mods.get_mut("chriz-bg-modpack").unwrap();
        assert_eq!(modpack.artifact_id, "chriz-bg-modpack-0.2.0-alpha.21");
        modpack.artifact_id = "chriz-bg-modpack-0.2.0-alpha.19".to_owned();
        let components_before = modpack.components.len();
        modpack
            .components
            .retain(|component| !matches!(component.id, 696..=698));
        assert_eq!(modpack.components.len() + 3, components_before);
        let modpack_run = manifest
            .collection
            .runs
            .iter_mut()
            .find(|run| run.run_id == "chriz-bg-modpack-bg2")
            .unwrap();
        let run_components_before = modpack_run.components.len();
        modpack_run.components.retain(|id| !matches!(id, 696..=698));
        assert_eq!(modpack_run.components.len() + 3, run_components_before);
        let challenge_mode = manifest
            .collection
            .feature_groups
            .iter_mut()
            .find(|group| group.id == "challenge-mode")
            .unwrap();
        let members_before = challenge_mode.members.len();
        challenge_mode
            .members
            .retain(|member| member != NO_COMBAT_QUICKLOOT);
        assert_eq!(challenge_mode.members.len() + 1, members_before);
        let features_before = manifest.collection.features.len();
        manifest.collection.features.retain(|feature| {
            feature.id != NO_COMBAT_QUICKLOOT
                && feature.id != BG2_SPELLS_IN_SOD
                && feature.id != NON_PARTY_CREATURE_RESILIENCE
        });
        assert_eq!(manifest.collection.features.len() + 3, features_before);
        let recommended = manifest.presets.get_mut("chris-recommended").unwrap();
        assert!(recommended.selections.remove(BG2_SPELLS_IN_SOD).is_some());
        assert!(recommended
            .selections
            .remove(NON_PARTY_CREATURE_RESILIENCE)
            .is_some());
        let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        assert_eq!(
            recommended_digests(&manifest, &evaluation),
            alpha19_digests,
            "{dir}"
        );

        // Undoing Modpack alpha.19 (removing 695 and restoring alpha.18) must reproduce
        // PR #164's digests (`alpha18_digests`).
        let modpack = manifest.mods.get_mut("chriz-bg-modpack").unwrap();
        assert_eq!(modpack.artifact_id, "chriz-bg-modpack-0.2.0-alpha.19");
        modpack.artifact_id = "chriz-bg-modpack-0.2.0-alpha.18".to_owned();
        let components_before = modpack.components.len();
        modpack.components.retain(|component| component.id != 695);
        assert_eq!(modpack.components.len() + 1, components_before);
        let modpack_run = manifest
            .collection
            .runs
            .iter_mut()
            .find(|run| run.run_id == "chriz-bg-modpack-bg2")
            .unwrap();
        let run_components_before = modpack_run.components.len();
        modpack_run.components.retain(|&id| id != 695);
        assert_eq!(modpack_run.components.len() + 1, run_components_before);
        let features_before = manifest.collection.features.len();
        manifest
            .collection
            .features
            .retain(|feature| feature.id != BG1_EARLY_PARTY_XP);
        assert_eq!(manifest.collection.features.len() + 1, features_before);
        assert!(manifest
            .presets
            .get_mut("chris-recommended")
            .unwrap()
            .selections
            .remove(BG1_EARLY_PARTY_XP)
            .is_some());
        let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        assert_eq!(
            recommended_digests(&manifest, &evaluation),
            alpha18_digests,
            "{dir}"
        );

        // Undoing Modpack alpha.18 (removing 470 and restoring alpha.17) must reproduce
        // PR #163's digests (`challenge_680_digests`).
        let modpack = manifest.mods.get_mut("chriz-bg-modpack").unwrap();
        assert_eq!(modpack.artifact_id, "chriz-bg-modpack-0.2.0-alpha.18");
        modpack.artifact_id = "chriz-bg-modpack-0.2.0-alpha.17".to_owned();
        let components_before = modpack.components.len();
        modpack.components.retain(|component| component.id != 470);
        assert_eq!(modpack.components.len() + 1, components_before);
        let modpack_run = manifest
            .collection
            .runs
            .iter_mut()
            .find(|run| run.run_id == "chriz-bg-modpack-bg2")
            .unwrap();
        let run_components_before = modpack_run.components.len();
        modpack_run.components.retain(|&id| id != 470);
        assert_eq!(modpack_run.components.len() + 1, run_components_before);
        let features_before = manifest.collection.features.len();
        manifest
            .collection
            .features
            .retain(|feature| feature.id != SCROLL_LEARN_FIX);
        assert_eq!(manifest.collection.features.len() + 1, features_before);
        assert!(manifest
            .presets
            .get_mut("chris-recommended")
            .unwrap()
            .selections
            .remove(SCROLL_LEARN_FIX)
            .is_some());
        let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        assert_eq!(
            recommended_digests(&manifest, &evaluation),
            challenge_680_digests,
            "{dir}"
        );

        // Christopher, 2026-11-22: Modpack 680 is on only with Challenge Mode. Undoing that
        // decision (default again, PR #161's title and description, on in Recommended) must reproduce
        // the digests of the merge of PR #161 into this branch.
        let world_progression = manifest
            .collection
            .features
            .iter_mut()
            .find(|feature| feature.id == EET_WORLD_PROGRESSION)
            .unwrap();
        assert_eq!(world_progression.decision, Decision::Optional);
        world_progression.decision = Decision::Default;
        world_progression.title = EET_WORLD_PROGRESSION_DEFAULT_TITLE.to_owned();
        world_progression.description = EET_WORLD_PROGRESSION_DEFAULT_DESCRIPTION.to_owned();
        // Group members must be optional; the group is not part of these digests.
        let members = &mut manifest.collection.feature_groups[0].members;
        let count = members.len();
        members.retain(|id| id != EET_WORLD_PROGRESSION);
        assert_eq!(members.len() + 1, count);
        assert!(manifest
            .presets
            .get_mut("chris-recommended")
            .unwrap()
            .selections
            .insert(EET_WORLD_PROGRESSION.to_owned(), "on".to_owned())
            .is_none());
        let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        assert_eq!(
            recommended_digests(&manifest, &evaluation),
            default_680_digests,
            "{dir}"
        );

        assert!(manifest.mods.remove("chriz-multiplayer-fix").is_some());
        assert!(manifest
            .artifacts
            .remove("chriz-multiplayer-fix-0.1.0")
            .is_some());
        let runs = manifest.collection.runs.len();
        manifest
            .collection
            .runs
            .retain(|run| run.run_id != "chriz-multiplayer-fix-bg2");
        assert_eq!(manifest.collection.runs.len() + 1, runs);
        let features = manifest.collection.features.len();
        manifest
            .collection
            .features
            .retain(|feature| !MULTIPLAYER_FIX.contains(&feature.id.as_str()));
        assert_eq!(manifest.collection.features.len() + 2, features);
        let selections = &mut manifest
            .presets
            .get_mut("chris-recommended")
            .unwrap()
            .selections;
        for feature in MULTIPLAYER_FIX {
            assert!(selections.remove(feature).is_some());
        }
        let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        assert_eq!(
            recommended_digests(&manifest, &evaluation),
            alpha17_digests,
            "{dir}"
        );

        let modpack = manifest.mods.get_mut("chriz-bg-modpack").unwrap();
        assert_eq!(modpack.artifact_id, "chriz-bg-modpack-0.2.0-alpha.17");
        modpack.artifact_id = "chriz-bg-modpack-0.2.0-alpha.16".to_owned();
        modpack.components.retain(|component| component.id != 680);
        let modpack_run = manifest
            .collection
            .runs
            .iter_mut()
            .find(|run| run.run_id == "chriz-bg-modpack-bg2")
            .unwrap();
        assert_eq!(modpack_run.components.pop(), Some(680));
        manifest
            .collection
            .features
            .retain(|feature| feature.id != EET_WORLD_PROGRESSION);
        assert!(manifest
            .presets
            .get_mut("chris-recommended")
            .unwrap()
            .selections
            .remove(EET_WORLD_PROGRESSION)
            .is_some());

        let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        assert_eq!(
            recommended_digests(&manifest, &evaluation),
            combined_digests,
            "{dir}"
        );

        let rebalance = manifest.mods.get_mut("chriz-bg-rebalance").unwrap();
        assert_eq!(rebalance.artifact_id, "chriz-bg-rebalance-0.8.12");
        rebalance.artifact_id = "chriz-bg-rebalance-0.8.11".to_owned();
        rebalance.components.retain(|component| component.id != 361);
        let run = manifest
            .collection
            .runs
            .iter_mut()
            .find(|run| run.run_id == "chriz-bg-rebalance-bg2")
            .unwrap();
        assert_eq!(run.components.pop(), Some(361));
        manifest
            .collection
            .features
            .retain(|feature| feature.id != ROUND_CLOCK);
        manifest
            .presets
            .get_mut("chris-recommended")
            .unwrap()
            .selections
            .remove(ROUND_CLOCK);

        let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        assert_eq!(
            recommended_digests(&manifest, &evaluation),
            save_rest_digests,
            "{dir}"
        );
        let mut previous_plan = evaluation.plan;
        for run in &mut previous_plan.runs {
            let (current, previous) = match run.mod_id.as_str() {
                "artisanskitpack" | "artisanskitpack-npc" | "artisanskitpack-tweak" => (
                    "artisans-kitpack-4.81a-dev.85928f9-chriz.7",
                    "artisans-kitpack-4.81a-dev.85928f9-chriz.6",
                ),
                "bardicwonders" => (
                    "bardicwonders-v2.9c-balance.9",
                    "bardicwonders-v2.9c-balance.8",
                ),
                _ => continue,
            };
            assert_eq!(run.artifact_id, current, "{dir}: {}", run.run_id);
            run.artifact_id = previous.to_owned();
        }
        assert_eq!(
            plan_digest(&previous_plan).unwrap(),
            previous_plan_sha,
            "{dir}"
        );
    }
}

#[test]
fn groups_parse_round_trip_and_reject_unknown_fields() {
    let text = r#"
schema = 2
game_build = "2.7.3.0"
runs = []

[[feature_groups]]
id = "challenge-mode"
title = "Challenge Mode"
description = "Harder."
members = ["a", "b"]
"#;
    let collection: Collection = toml::from_str(text).unwrap();
    assert_eq!(
        collection.feature_groups,
        vec![group_with(
            "challenge-mode",
            "Challenge Mode",
            "Harder.",
            &["a", "b"]
        )]
    );
    let round_trip: Collection = toml::from_str(&toml::to_string(&collection).unwrap()).unwrap();
    assert_eq!(round_trip, collection);
    let json: Collection =
        serde_json::from_slice(&serde_json::to_vec(&collection).unwrap()).unwrap();
    assert_eq!(json, collection);

    let without: Collection =
        toml::from_str("schema = 2\ngame_build = \"2.7.3.0\"\nruns = []\n").unwrap();
    assert!(without.feature_groups.is_empty());

    let unknown = text.replace(
        "members = [\"a\", \"b\"]",
        "members = [\"a\"]\ndefault = true",
    );
    assert!(toml::from_str::<Collection>(&unknown).is_err());
}

fn group_with(id: &str, title: &str, description: &str, members: &[&str]) -> FeatureGroup {
    FeatureGroup {
        id: id.to_owned(),
        title: title.to_owned(),
        description: description.to_owned(),
        members: members.iter().map(|member| (*member).to_owned()).collect(),
        variants: Vec::new(),
    }
}

#[test]
fn group_state_never_enters_the_normalized_selection_or_plan() {
    let grouped = grouped_manifest();
    let mut ungrouped = grouped.clone();
    ungrouped.collection.feature_groups.clear();
    for choices in [
        vec![],
        vec![("a", "on")],
        vec![("a", "on"), ("b", "on"), ("gate", "on"), ("c", "on")],
    ] {
        let with_group = evaluate(&grouped, &selection(&choices)).unwrap();
        let without_group = evaluate(&ungrouped, &selection(&choices)).unwrap();
        assert_eq!(
            with_group.normalized_selection,
            without_group.normalized_selection
        );
        assert_eq!(
            selection_digest(&with_group.normalized_selection).unwrap(),
            selection_digest(&without_group.normalized_selection).unwrap()
        );
        assert_eq!(with_group.plan, without_group.plan);
        assert_eq!(with_group.view.controls, without_group.view.controls);
        assert!(!with_group
            .normalized_selection
            .features
            .contains_key("challenge-mode"));
    }
}

// --- Validation ----------------------------------------------------------------------------

#[test]
fn a_valid_group_has_no_findings() {
    let manifest = grouped_manifest();
    assert_eq!(group_errors(&validate(&manifest)), Vec::new());
    bg_engine::validate::check(&manifest).unwrap();
}

#[test]
fn group_ids_must_be_unique_kebab_case() {
    for bad in [
        "",
        "Challenge-Mode",
        "challenge_mode",
        "challenge--mode",
        "-challenge",
        "challenge mode",
        "feature:x",
    ] {
        let mut manifest = grouped_manifest();
        manifest.collection.feature_groups[0].id = bad.to_owned();
        assert_group_error(&manifest, RULE_FEATURE_GROUP_IDS, "kebab-case");
    }
    for good in ["challenge-mode", "mode2", "a-1-b"] {
        let mut manifest = grouped_manifest();
        manifest.collection.feature_groups[0].id = good.to_owned();
        assert_eq!(group_errors(&validate(&manifest)), Vec::new(), "{good}");
    }
    let mut manifest = grouped_manifest();
    manifest
        .collection
        .feature_groups
        .push(group("challenge-mode", &["gate"]));
    assert_group_error(&manifest, RULE_FEATURE_GROUP_IDS, "more than once");
}

#[test]
fn groups_need_title_description_and_members() {
    let mut manifest = grouped_manifest();
    manifest.collection.feature_groups[0].title = " ".to_owned();
    assert_group_error(&manifest, RULE_FEATURE_GROUP_CONTENT, "nonempty title");

    let mut manifest = grouped_manifest();
    manifest.collection.feature_groups[0].description = String::new();
    assert_group_error(
        &manifest,
        RULE_FEATURE_GROUP_CONTENT,
        "nonempty description",
    );

    let mut manifest = grouped_manifest();
    manifest.collection.feature_groups[0].members.clear();
    assert_group_error(&manifest, RULE_FEATURE_GROUP_CONTENT, "at least one member");
}

#[test]
fn members_must_be_unique_existing_and_in_one_group() {
    let mut manifest = grouped_manifest();
    manifest.collection.feature_groups[0]
        .members
        .push("a".to_owned());
    assert_group_error(&manifest, RULE_FEATURE_GROUP_MEMBERS, "more than once");

    let mut manifest = grouped_manifest();
    manifest.collection.feature_groups[0]
        .members
        .push("missing".to_owned());
    assert_group_error(
        &manifest,
        RULE_FEATURE_GROUP_MEMBERS,
        "unknown feature \"missing\"",
    );

    let mut manifest = grouped_manifest();
    manifest
        .collection
        .feature_groups
        .push(group("other-group", &["b"]));
    assert_group_error(&manifest, RULE_FEATURE_GROUP_MEMBERS, "belongs to both");
}

#[test]
fn members_must_be_optional_and_outside_choice_groups() {
    for (member, decision) in [
        ("normal", "default"),
        ("always", "mandatory"),
        ("excluded", "excluded"),
    ] {
        let mut manifest = grouped_manifest();
        manifest.collection.feature_groups[0]
            .members
            .push(member.to_owned());
        assert_group_error(
            &manifest,
            RULE_FEATURE_GROUP_MEMBER_DECISIONS,
            &format!("must be an optional feature, not {decision}"),
        );
    }
    let mut manifest = grouped_manifest();
    manifest.collection.feature_groups[0]
        .members
        .push("choice-one".to_owned());
    assert_group_error(
        &manifest,
        RULE_FEATURE_GROUP_MEMBER_DECISIONS,
        "choice group",
    );
}

fn add_conflict(manifest: &mut Manifest, owner: &str, other: &str) {
    manifest
        .collection
        .features
        .iter_mut()
        .find(|feature| feature.id == owner)
        .unwrap()
        .conflicts
        .push(Conflict {
            feature_id: other.to_owned(),
            reason: format!("Incompatible with {other}."),
        });
}

#[test]
fn members_must_not_conflict_with_each_other() {
    let expected =
        "feature group \"challenge-mode\" members \"a\" and \"b\" conflict with each other";
    for directions in [
        &[("a", "b")][..],
        &[("b", "a")][..],
        &[("a", "b"), ("b", "a")][..],
    ] {
        let mut manifest = grouped_manifest();
        for (owner, other) in directions {
            add_conflict(&mut manifest, owner, other);
        }
        let conflicts = group_errors(&validate(&manifest))
            .into_iter()
            .filter(|(rule, _)| *rule == RULE_FEATURE_GROUP_MEMBER_CONFLICTS)
            .collect::<Vec<_>>();
        assert_eq!(conflicts.len(), 1, "{directions:?}: {conflicts:?}");
        assert!(conflicts[0].1.contains(expected), "{conflicts:?}");
        assert!(bg_engine::validate::check(&manifest).is_err());
    }

    // A conflict with a feature outside the group stays an ordinary per-feature rule.
    let mut manifest = grouped_manifest();
    add_conflict(&mut manifest, "a", "gate");
    add_conflict(&mut manifest, "gate", "b");
    assert_eq!(group_errors(&validate(&manifest)), Vec::new());
}

#[test]
fn presets_and_selections_cannot_name_a_group() {
    let mut manifest = grouped_manifest();
    manifest
        .presets
        .get_mut("recommended")
        .unwrap()
        .selections
        .insert("challenge-mode".to_owned(), "on".to_owned());
    let error = evaluate_preset(&manifest, "recommended", "windows").unwrap_err();
    assert!(
        error
            .to_string()
            .contains("unknown semantic selection \"challenge-mode\""),
        "{error}"
    );
}

// --- Derived state ---------------------------------------------------------------------------

#[test]
fn state_is_off_on_or_mixed_over_available_members() {
    let manifest = grouped_manifest();
    let off = evaluate(&manifest, &selection(&[])).unwrap();
    let state = off.group("challenge-mode").unwrap();
    assert_eq!(state.state, FeatureGroupState::Off);
    assert!(state.selected_members.is_empty());
    assert_eq!(state.available_members, ["a", "b"]);
    assert_eq!(state.unavailable_members.len(), 1);
    assert_eq!(state.unavailable_members[0].feature_id, "c");
    // The member reason is the ordinary feature reason, not a group-specific one.
    assert_eq!(
        Some(state.unavailable_members[0].reason.as_str()),
        off.view.control("c").unwrap().unavailable_reason.as_deref()
    );
    assert_eq!(state.unavailable_members[0].reason, "Requires Title gate.");
    assert_eq!(state.disabled_reason, None);
    assert_eq!(off.view.groups.len(), 1);
    assert_eq!(off.view.groups[0].members, ["a", "b", "c"]);

    let mixed = evaluate(&manifest, &selection(&[("a", "on")])).unwrap();
    let state = mixed.group("challenge-mode").unwrap();
    assert_eq!(state.state, FeatureGroupState::Mixed);
    assert_eq!(state.selected_members, ["a"]);

    // On means every *available* member; the unavailable `c` does not hold the group in mixed.
    let on = evaluate(&manifest, &selection(&[("a", "on"), ("b", "on")])).unwrap();
    assert_eq!(
        on.group("challenge-mode").unwrap().state,
        FeatureGroupState::On
    );

    // Once its requirement is met, `c` becomes available and the group is mixed again.
    let gated = evaluate(
        &manifest,
        &selection(&[("a", "on"), ("b", "on"), ("gate", "on")]),
    )
    .unwrap();
    let state = gated.group("challenge-mode").unwrap();
    assert_eq!(state.available_members, ["a", "b", "c"]);
    assert_eq!(state.state, FeatureGroupState::Mixed);
    let all = evaluate(
        &manifest,
        &selection(&[("a", "on"), ("b", "on"), ("gate", "on"), ("c", "on")]),
    )
    .unwrap();
    assert_eq!(
        all.group("challenge-mode").unwrap().state,
        FeatureGroupState::On
    );
    assert_eq!(
        all.group("challenge-mode").unwrap().selected_members,
        ["a", "b", "c"]
    );

    // A requested-but-unavailable member is not counted as selected.
    let requested = evaluate(&manifest, &selection(&[("c", "on")])).unwrap();
    let state = requested.group("challenge-mode").unwrap();
    assert_eq!(state.state, FeatureGroupState::Off);
    assert!(state.selected_members.is_empty());
}

#[test]
fn group_with_no_available_member_is_disabled_with_a_reason() {
    let mut manifest = grouped_manifest();
    manifest.collection.feature_groups = vec![group("challenge-mode", &["c"])];
    let evaluation = evaluate(&manifest, &selection(&[])).unwrap();
    let state = evaluation.group("challenge-mode").unwrap();
    assert_eq!(state.state, FeatureGroupState::Off);
    assert!(state.available_members.is_empty());
    assert_eq!(
        state.disabled_reason.as_deref(),
        Some("No Challenge Mode change is available with the current choices.")
    );
    let error = feature_group_changes(
        &manifest,
        &selection(&[]),
        "challenge-mode",
        FeatureGroupTarget::On,
    )
    .unwrap_err();
    assert!(error.to_string().contains("cannot be turned on"), "{error}");
    // Turning a disabled group off is still a valid, explicit request.
    assert_eq!(
        feature_group_changes(
            &manifest,
            &selection(&[]),
            "challenge-mode",
            FeatureGroupTarget::Off
        )
        .unwrap(),
        BTreeMap::from([("c".to_owned(), false)])
    );
}

// --- Change expansion ------------------------------------------------------------------------

#[test]
fn on_selects_only_available_members_and_off_deselects_every_member() {
    let manifest = grouped_manifest();
    let base = selection(&[("a", "on")]);
    let on =
        feature_group_changes(&manifest, &base, "challenge-mode", FeatureGroupTarget::On).unwrap();
    assert_eq!(
        on,
        BTreeMap::from([("a".to_owned(), true), ("b".to_owned(), true)])
    );
    let off =
        feature_group_changes(&manifest, &base, "challenge-mode", FeatureGroupTarget::Off).unwrap();
    assert_eq!(
        off,
        BTreeMap::from([
            ("a".to_owned(), false),
            ("b".to_owned(), false),
            ("c".to_owned(), false)
        ])
    );

    let before = evaluate(&manifest, &base).unwrap();
    let after_on = evaluate(&manifest, &with_changes(&base, &on)).unwrap();
    assert_eq!(
        after_on.group("challenge-mode").unwrap().state,
        FeatureGroupState::On
    );
    let after_off = evaluate(&manifest, &with_changes(&base, &off)).unwrap();
    assert_eq!(
        after_off.group("challenge-mode").unwrap().state,
        FeatureGroupState::Off
    );
    let members = ["a", "b", "c"];
    for after in [&after_on, &after_off] {
        for (id, selected) in controls_selected(&before) {
            if !members.contains(&id.as_str()) {
                assert_eq!(controls_selected(after)[&id], selected, "{id} changed");
            }
        }
    }
    // `c` stays unavailable and unselected; it is never forced on.
    assert!(!after_on.view.control("c").unwrap().selected);
    assert!(!after_on.normalized_selection.features["c"]);
}

#[test]
fn an_individual_member_change_never_changes_another_member() {
    let manifest = grouped_manifest();
    let base = selection(&[("gate", "on")]);
    let on =
        feature_group_changes(&manifest, &base, "challenge-mode", FeatureGroupTarget::On).unwrap();
    let all_on = with_changes(&base, &on);
    let mut one_off = all_on.clone();
    one_off.set_feature("b", false);
    let evaluation = evaluate(&manifest, &one_off).unwrap();
    let state = evaluation.group("challenge-mode").unwrap();
    assert_eq!(state.state, FeatureGroupState::Mixed);
    assert_eq!(state.selected_members, ["a", "c"]);
    // Clicking a mixed group selects every available member again.
    let again = feature_group_changes(
        &manifest,
        &one_off,
        "challenge-mode",
        FeatureGroupTarget::On,
    )
    .unwrap();
    assert_eq!(again.values().filter(|selected| **selected).count(), 3);
}

fn requires(manifest: &mut Manifest, owner: &str, required: &[&str]) {
    feature_mut(manifest, owner).requires = required
        .iter()
        .map(|required| (*required).to_owned())
        .collect();
}

fn planned(evaluation: &SelectionEvaluation, component: u32) -> bool {
    evaluation
        .plan
        .components_for(RUN)
        .is_some_and(|components| components.contains(&component))
}

/// Switches the group on from `base` in one step and returns the evaluation afterwards.
fn switch_on(
    manifest: &Manifest,
    base: &Selection,
) -> (BTreeMap<String, bool>, SelectionEvaluation) {
    let changes =
        feature_group_changes(manifest, base, "challenge-mode", FeatureGroupTarget::On).unwrap();
    let evaluation = evaluate(manifest, &with_changes(base, &changes)).unwrap();
    (changes, evaluation)
}

#[test]
fn a_member_that_requires_another_member_comes_on_with_the_group_in_any_order() {
    for members in [["a", "b"], ["b", "a"]] {
        let mut manifest = grouped_manifest();
        requires(&mut manifest, "b", &["a"]);
        manifest.collection.feature_groups = vec![group("challenge-mode", &members)];
        let base = selection(&[]);

        let off = evaluate(&manifest, &base).unwrap();
        let state = off.group("challenge-mode").unwrap();
        assert_eq!(state.state, FeatureGroupState::Off, "{members:?}");
        assert_eq!(state.available_members, members, "{members:?}");
        assert!(state.unavailable_members.is_empty(), "{members:?}");
        assert_eq!(state.disabled_reason, None, "{members:?}");
        // The member's own control is unchanged: alone, `b` still needs `a`.
        let control = off.view.control("b").unwrap();
        assert_eq!(
            control.unavailable_reason.as_deref(),
            Some("Requires Title a."),
            "{members:?}"
        );
        assert!(!control.interactive, "{members:?}");

        let (changes, on) = switch_on(&manifest, &base);
        assert_eq!(
            changes,
            BTreeMap::from([("a".to_owned(), true), ("b".to_owned(), true)]),
            "{members:?}"
        );
        let state = on.group("challenge-mode").unwrap();
        assert_eq!(state.state, FeatureGroupState::On, "{members:?}");
        assert_eq!(state.selected_members, members, "{members:?}");
        assert!(planned(&on, 1) && planned(&on, 2), "{members:?}");

        // Switching off deselects both and restores the starting plan.
        let off_changes = feature_group_changes(
            &manifest,
            &with_changes(&base, &changes),
            "challenge-mode",
            FeatureGroupTarget::Off,
        )
        .unwrap();
        let back = evaluate(
            &manifest,
            &with_changes(&with_changes(&base, &changes), &off_changes),
        )
        .unwrap();
        assert_eq!(back.plan, off.plan, "{members:?}");
        assert_eq!(
            back.group("challenge-mode").unwrap().state,
            FeatureGroupState::Off,
            "{members:?}"
        );
    }
}

#[test]
fn a_chain_of_member_requirements_comes_on_with_one_switch() {
    // c needs b, b needs a; `c` no longer needs the outside `gate`.
    for members in [["a", "b", "c"], ["c", "b", "a"], ["b", "c", "a"]] {
        let mut manifest = grouped_manifest();
        requires(&mut manifest, "b", &["a"]);
        requires(&mut manifest, "c", &["b"]);
        manifest.collection.feature_groups = vec![group("challenge-mode", &members)];
        let base = selection(&[]);
        let state = evaluate(&manifest, &base)
            .unwrap()
            .group("challenge-mode")
            .unwrap()
            .clone();
        assert_eq!(state.available_members, members, "{members:?}");
        let (changes, on) = switch_on(&manifest, &base);
        assert_eq!(changes.len(), 3, "{members:?}");
        assert!(changes.values().all(|selected| *selected), "{members:?}");
        let state = on.group("challenge-mode").unwrap();
        assert_eq!(state.state, FeatureGroupState::On, "{members:?}");
        assert_eq!(state.selected_members, members, "{members:?}");
        assert!(
            planned(&on, 1) && planned(&on, 2) && planned(&on, 3),
            "{members:?}"
        );
    }
}

#[test]
fn a_requirement_outside_the_group_still_keeps_a_member_unavailable() {
    // b needs the member a; c needs the outside `gate`, which is off.
    let mut manifest = grouped_manifest();
    requires(&mut manifest, "b", &["a"]);
    let base = selection(&[]);
    let evaluation = evaluate(&manifest, &base).unwrap();
    let state = evaluation.group("challenge-mode").unwrap();
    assert_eq!(state.available_members, ["a", "b"]);
    assert_eq!(state.unavailable_members.len(), 1);
    assert_eq!(state.unavailable_members[0].feature_id, "c");
    assert_eq!(state.unavailable_members[0].reason, "Requires Title gate.");
    let (changes, on) = switch_on(&manifest, &base);
    assert!(!changes.contains_key("c"));
    let state = on.group("challenge-mode").unwrap();
    assert_eq!(state.state, FeatureGroupState::On);
    assert_eq!(state.selected_members, ["a", "b"]);
    assert!(!planned(&on, 3));
    assert!(!on.normalized_selection.features["gate"]);
}

#[test]
fn a_member_needing_an_unavailable_member_stays_unavailable_too() {
    // a conflicts with the player's own `gate`; b needs a. Existing choices win.
    let mut manifest = grouped_manifest();
    requires(&mut manifest, "b", &["a"]);
    add_conflict(&mut manifest, "a", "gate");
    manifest.collection.feature_groups = vec![group("challenge-mode", &["a", "b"])];
    let base = selection(&[("gate", "on")]);
    let evaluation = evaluate(&manifest, &base).unwrap();
    let state = evaluation.group("challenge-mode").unwrap();
    assert!(state.available_members.is_empty());
    let reasons = state
        .unavailable_members
        .iter()
        .map(|member| (member.feature_id.as_str(), member.reason.as_str()))
        .collect::<Vec<_>>();
    assert_eq!(
        reasons,
        [("a", "Incompatible with gate."), ("b", "Requires Title a.")]
    );
    assert_eq!(
        state.disabled_reason.as_deref(),
        Some("No Challenge Mode change is available with the current choices.")
    );
    assert!(
        feature_group_changes(&manifest, &base, "challenge-mode", FeatureGroupTarget::On).is_err()
    );
}

#[test]
fn a_member_reason_is_the_one_left_after_the_other_members_come_on() {
    // b needs a and conflicts with the outside `gate`, which needs a too. The player asked for
    // `gate`; once the group turns a on, `gate` takes effect and b reports the conflict.
    let mut manifest = grouped_manifest();
    requires(&mut manifest, "b", &["a"]);
    requires(&mut manifest, "gate", &["a"]);
    add_conflict(&mut manifest, "b", "gate");
    manifest.collection.feature_groups = vec![group("challenge-mode", &["a", "b"])];
    let base = selection(&[("gate", "on")]);
    let evaluation = evaluate(&manifest, &base).unwrap();
    assert_eq!(
        evaluation
            .view
            .control("b")
            .unwrap()
            .unavailable_reason
            .as_deref(),
        Some("Requires Title a.")
    );
    let state = evaluation.group("challenge-mode").unwrap();
    assert_eq!(state.available_members, ["a"]);
    assert_eq!(state.unavailable_members[0].feature_id, "b");
    assert_eq!(
        state.unavailable_members[0].reason,
        "Incompatible with gate."
    );
    let (changes, on) = switch_on(&manifest, &base);
    assert_eq!(changes, BTreeMap::from([("a".to_owned(), true)]));
    let state = on.group("challenge-mode").unwrap();
    assert_eq!(state.state, FeatureGroupState::On);
    assert!(planned(&on, 4) && !planned(&on, 2));
}

#[test]
fn only_the_prerequisite_ticked_by_hand_leaves_the_group_mixed() {
    let mut manifest = grouped_manifest();
    requires(&mut manifest, "b", &["a"]);
    manifest.collection.feature_groups = vec![group("challenge-mode", &["a", "b"])];
    let base = selection(&[("a", "on")]);
    let evaluation = evaluate(&manifest, &base).unwrap();
    let state = evaluation.group("challenge-mode").unwrap();
    assert_eq!(state.state, FeatureGroupState::Mixed);
    assert_eq!(state.selected_members, ["a"]);
    assert_eq!(state.available_members, ["a", "b"]);
    let (_, on) = switch_on(&manifest, &base);
    assert_eq!(
        on.group("challenge-mode").unwrap().state,
        FeatureGroupState::On
    );
}

#[test]
fn unknown_group_lists_the_valid_ids() {
    let manifest = grouped_manifest();
    let error = feature_group_changes(
        &manifest,
        &selection(&[]),
        "hard-mode",
        FeatureGroupTarget::On,
    )
    .unwrap_err()
    .to_string();
    assert!(
        error.contains("unknown feature group \"hard-mode\""),
        "{error}"
    );
    assert!(error.contains("valid groups: challenge-mode"), "{error}");

    let error = feature_group_changes(
        &fixture(),
        &selection(&[]),
        "hard-mode",
        FeatureGroupTarget::Off,
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains("defines no feature groups"), "{error}");
}

// --- Choice-group variants ---------------------------------------------------------------------

const MILD: &str = "potions-mild";
const STRICT: &str = "potions-strict";
const WILD: &str = "potions-wild";

fn variant(choice_group: &str, option: &str) -> FeatureGroupVariant {
    FeatureGroupVariant {
        choice_group: choice_group.to_owned(),
        option: option.to_owned(),
        label: None,
    }
}

/// `grouped_manifest` plus a `potions` choice whose options conflict pairwise: `potions-mild`
/// is the recipe default, `potions-strict` and `potions-wild` are optional, and `potions-wild`
/// requires `gate`. Challenge Mode picks `potions-strict`.
fn variant_manifest() -> Manifest {
    let mut manifest = grouped_manifest();
    let installer = manifest.mods.get_mut(RUN).unwrap();
    for id in [10, 11, 12] {
        installer.components.push(Component {
            id,
            name: format!("Component {id}"),
            stdin: None,
            prompts: Vec::new(),
            config_files: Vec::new(),
        });
    }
    manifest
        .collection
        .runs
        .iter_mut()
        .find(|run| run.run_id == RUN)
        .unwrap()
        .components
        .extend([10, 11, 12]);
    let options = [
        (MILD, Decision::Default, 10),
        (STRICT, Decision::Optional, 11),
        (WILD, Decision::Optional, 12),
    ];
    for (id, decision, component) in options {
        let mut option = feature(id, decision, component);
        option.choice_group = Some("potions".to_owned());
        option.group_label = Some("Potions".to_owned());
        option.conflicts = options
            .iter()
            .filter(|(other, _, _)| *other != id)
            .map(|(other, _, _)| Conflict {
                feature_id: (*other).to_owned(),
                reason: "Choose one potion rule.".to_owned(),
            })
            .collect();
        if id == WILD {
            option.requires = vec!["gate".to_owned()];
        }
        manifest.collection.features.push(option);
    }
    manifest.collection.feature_groups[0].variants = vec![variant("potions", STRICT)];
    manifest
}

fn set_variant(manifest: &mut Manifest, variants: Vec<FeatureGroupVariant>) {
    manifest.collection.feature_groups[0].variants = variants;
}

fn feature_mut<'a>(manifest: &'a mut Manifest, id: &str) -> &'a mut Feature {
    manifest
        .collection
        .features
        .iter_mut()
        .find(|feature| feature.id == id)
        .unwrap()
}

#[test]
fn variants_parse_round_trip_and_reject_unknown_fields() {
    let text = r#"
schema = 2
game_build = "2.7.3.0"
runs = []

[[feature_groups]]
id = "challenge-mode"
title = "Challenge Mode"
description = "Harder."
members = ["a"]
variants = [
  { choice_group = "potions", option = "potions-strict", label = "Potions: strict" },
  { choice_group = "pace", option = "pace-fast" },
]
"#;
    let collection: Collection = toml::from_str(text).unwrap();
    let group = &collection.feature_groups[0];
    assert_eq!(
        group.variants,
        vec![
            FeatureGroupVariant {
                label: Some("Potions: strict".to_owned()),
                ..variant("potions", "potions-strict")
            },
            variant("pace", "pace-fast"),
        ]
    );
    let round_trip: Collection = toml::from_str(&toml::to_string(&collection).unwrap()).unwrap();
    assert_eq!(round_trip, collection);
    let json: Collection =
        serde_json::from_slice(&serde_json::to_vec(&collection).unwrap()).unwrap();
    assert_eq!(json, collection);

    // A group without variants serializes exactly as before variants existed.
    let mut plain = collection.clone();
    plain.feature_groups[0].variants.clear();
    assert!(!toml::to_string(&plain).unwrap().contains("variants"));
    assert!(!serde_json::to_string(&plain).unwrap().contains("variants"));
    // An unlabeled variant serializes without a label.
    assert!(
        !serde_json::to_string(&collection.feature_groups[0].variants[1])
            .unwrap()
            .contains("label")
    );

    let unknown = text.replace(
        r#"{ choice_group = "pace", option = "pace-fast" }"#,
        r#"{ choice_group = "pace", option = "pace-fast", default = "pace-slow" }"#,
    );
    assert!(toml::from_str::<Collection>(&unknown).is_err());
}

#[test]
fn a_valid_variant_has_no_findings_even_without_members() {
    let manifest = variant_manifest();
    assert_eq!(group_errors(&validate(&manifest)), Vec::new());
    bg_engine::validate::check(&manifest).unwrap();

    let mut only_variants = variant_manifest();
    only_variants.collection.feature_groups[0].members.clear();
    assert_eq!(group_errors(&validate(&only_variants)), Vec::new());

    let mut empty = variant_manifest();
    empty.collection.feature_groups[0].members.clear();
    set_variant(&mut empty, Vec::new());
    assert_group_error(
        &empty,
        RULE_FEATURE_GROUP_CONTENT,
        "at least one member or variant",
    );
}

/// A variant validation case: label, recipe change, expected rule and message fragment.
type VariantCase = (
    &'static str,
    Box<dyn Fn(&mut Manifest)>,
    &'static str,
    &'static str,
);

#[test]
fn variants_must_pick_a_non_default_option_of_an_existing_switchable_choice() {
    let cases: Vec<VariantCase> = vec![
        (
            "unknown choice group",
            Box::new(|m| set_variant(m, vec![variant("missing", STRICT)])),
            RULE_FEATURE_GROUP_VARIANTS,
            "unknown choice group \"missing\"",
        ),
        (
            "one-option choice group",
            Box::new(|m| {
                feature_mut(m, MILD).choice_group = None;
                feature_mut(m, WILD).choice_group = None;
            }),
            RULE_FEATURE_GROUP_VARIANTS,
            "which has only one option",
        ),
        (
            "unknown option",
            Box::new(|m| set_variant(m, vec![variant("potions", "missing")])),
            RULE_FEATURE_GROUP_VARIANTS,
            "unknown feature \"missing\"",
        ),
        (
            "option of another choice group",
            Box::new(|m| set_variant(m, vec![variant("potions", "choice-one")])),
            RULE_FEATURE_GROUP_VARIANTS,
            "is not an option of choice group \"potions\"",
        ),
        (
            "recipe default",
            Box::new(|m| set_variant(m, vec![variant("potions", MILD)])),
            RULE_FEATURE_GROUP_VARIANTS,
            "is the recipe default of choice group \"potions\"",
        ),
        (
            "mandatory alternative",
            Box::new(|m| feature_mut(m, WILD).decision = Decision::Mandatory),
            RULE_FEATURE_GROUP_VARIANTS,
            "option \"potions-wild\" is mandatory",
        ),
        (
            "mandatory option",
            Box::new(|m| feature_mut(m, STRICT).decision = Decision::Mandatory),
            RULE_FEATURE_GROUP_VARIANTS,
            "must be an optional feature, not mandatory",
        ),
        (
            "same choice group twice in one group",
            Box::new(|m| {
                set_variant(
                    m,
                    vec![variant("potions", STRICT), variant("potions", WILD)],
                );
            }),
            RULE_FEATURE_GROUP_VARIANTS,
            "more than once",
        ),
        (
            "same choice group in two groups",
            Box::new(|m| {
                let mut other = group("hard-mode", &["gate"]);
                other.variants = vec![variant("potions", WILD)];
                m.collection.feature_groups.push(other);
            }),
            RULE_FEATURE_GROUP_VARIANTS,
            "has variants in both feature groups \"challenge-mode\" and \"hard-mode\"",
        ),
        (
            "empty label",
            Box::new(|m| {
                set_variant(
                    m,
                    vec![FeatureGroupVariant {
                        label: Some(" ".to_owned()),
                        ..variant("potions", STRICT)
                    }],
                );
            }),
            RULE_FEATURE_GROUP_CONTENT,
            "has an empty label",
        ),
        (
            "option conflicting with a member",
            Box::new(|m| add_conflict(m, STRICT, "a")),
            RULE_FEATURE_GROUP_MEMBER_CONFLICTS,
            "member \"a\" and variant option \"potions-strict\" conflict with each other",
        ),
    ];
    for (label, mutate, rule, fragment) in cases {
        let mut manifest = variant_manifest();
        mutate(&mut manifest);
        let errors = group_errors(&validate(&manifest));
        assert!(
            errors
                .iter()
                .any(|(found, message)| *found == rule && message.contains(fragment)),
            "{label}: expected {rule} containing {fragment:?}, got {errors:?}"
        );
        assert!(bg_engine::validate::check(&manifest).is_err(), "{label}");
    }
}

#[test]
fn a_variant_counts_like_a_member_in_the_derived_state() {
    let manifest = variant_manifest();
    let base = selection(&[]);
    let off = evaluate(&manifest, &base).unwrap();
    let state = off.group("challenge-mode").unwrap();
    assert_eq!(state.state, FeatureGroupState::Off);
    assert_eq!(state.variants.len(), 1);
    assert_eq!(state.variants[0].choice_group, "potions");
    assert_eq!(state.variants[0].option, STRICT);
    assert!(!state.variants[0].selected);
    assert!(state.variants[0].available);
    assert_eq!(state.variants[0].unavailable_reason, None);
    assert!(off.view.control(MILD).unwrap().selected);

    // The view carries everything a client needs to switch and to explain the variant.
    let view = &off.view.groups[0].variants[0];
    assert_eq!(view.label, format!("Title {STRICT}"));
    assert_eq!(view.options, [MILD, STRICT, WILD]);
    assert_eq!(view.recipe_default, [MILD]);

    // Members on but the variant not picked is mixed; so is the variant alone.
    let members_only = evaluate(&manifest, &selection(&[("a", "on"), ("b", "on")])).unwrap();
    assert_eq!(
        members_only.group("challenge-mode").unwrap().state,
        FeatureGroupState::Mixed
    );
    let variant_only = evaluate(&manifest, &selection(&[(MILD, "off"), (STRICT, "on")])).unwrap();
    let state = variant_only.group("challenge-mode").unwrap();
    assert_eq!(state.state, FeatureGroupState::Mixed);
    assert!(state.variants[0].selected);

    let on = evaluate(
        &manifest,
        &selection(&[("a", "on"), ("b", "on"), (MILD, "off"), (STRICT, "on")]),
    )
    .unwrap();
    assert_eq!(
        on.group("challenge-mode").unwrap().state,
        FeatureGroupState::On
    );

    // A labelled variant shows its label.
    let mut labelled = variant_manifest();
    set_variant(
        &mut labelled,
        vec![FeatureGroupVariant {
            label: Some("Potions: strict".to_owned()),
            ..variant("potions", STRICT)
        }],
    );
    let evaluation = evaluate(&labelled, &base).unwrap();
    assert_eq!(
        evaluation.view.groups[0].variants[0].label,
        "Potions: strict"
    );
}

#[test]
fn on_picks_the_variant_option_and_off_restores_the_recipe_default() {
    let manifest = variant_manifest();
    let base = selection(&[]);
    let on =
        feature_group_changes(&manifest, &base, "challenge-mode", FeatureGroupTarget::On).unwrap();
    assert_eq!(
        on,
        BTreeMap::from([
            ("a".to_owned(), true),
            ("b".to_owned(), true),
            (MILD.to_owned(), false),
            (STRICT.to_owned(), true),
            (WILD.to_owned(), false),
        ])
    );
    let on_selection = with_changes(&base, &on);
    let after_on = evaluate(&manifest, &on_selection).unwrap();
    let state = after_on.group("challenge-mode").unwrap();
    assert_eq!(state.state, FeatureGroupState::On);
    assert!(state.variants[0].selected);
    assert!(after_on.view.control(STRICT).unwrap().selected);
    assert!(!after_on.view.control(MILD).unwrap().selected);

    let off = feature_group_changes(
        &manifest,
        &on_selection,
        "challenge-mode",
        FeatureGroupTarget::Off,
    )
    .unwrap();
    assert_eq!(
        off,
        BTreeMap::from([
            ("a".to_owned(), false),
            ("b".to_owned(), false),
            ("c".to_owned(), false),
            (MILD.to_owned(), true),
            (STRICT.to_owned(), false),
            (WILD.to_owned(), false),
        ])
    );
    let after_off = evaluate(&manifest, &with_changes(&on_selection, &off)).unwrap();
    let before = evaluate(&manifest, &base).unwrap();
    assert_eq!(
        after_off.group("challenge-mode").unwrap().state,
        FeatureGroupState::Off
    );
    assert_eq!(after_off.normalized_selection, before.normalized_selection);
    assert_eq!(after_off.plan, before.plan);

    // No feature outside the members and the variant's choice group changes either way.
    let touched = ["a", "b", "c", MILD, STRICT, WILD];
    for after in [&after_on, &after_off] {
        for (id, selected) in controls_selected(&before) {
            if !touched.contains(&id.as_str()) {
                assert_eq!(controls_selected(after)[&id], selected, "{id} changed");
            }
        }
    }

    // Off restores the recipe default even after another option was picked by hand.
    let wild = selection(&[("gate", "on"), (MILD, "off"), (WILD, "on")]);
    let restored = evaluate(
        &manifest,
        &with_changes(
            &wild,
            &feature_group_changes(&manifest, &wild, "challenge-mode", FeatureGroupTarget::Off)
                .unwrap(),
        ),
    )
    .unwrap();
    assert!(restored.view.control(MILD).unwrap().selected);
    assert!(!restored.view.control(WILD).unwrap().selected);

    // A choice without a recipe default is restored to no option at all.
    let mut no_default = variant_manifest();
    feature_mut(&mut no_default, MILD).decision = Decision::Optional;
    let off = feature_group_changes(
        &no_default,
        &base,
        "challenge-mode",
        FeatureGroupTarget::Off,
    )
    .unwrap();
    for option in [MILD, STRICT, WILD] {
        assert!(!off[option], "{option}");
    }
}

#[test]
fn a_hand_change_after_on_makes_the_group_mixed() {
    let manifest = variant_manifest();
    let base = selection(&[]);
    let on =
        feature_group_changes(&manifest, &base, "challenge-mode", FeatureGroupTarget::On).unwrap();
    let mut changed = with_changes(&base, &on);
    // Picking the recommended option again by hand, exactly as the choice control does.
    changed.set_feature(MILD, true);
    changed.set_feature(STRICT, false);
    let evaluation = evaluate(&manifest, &changed).unwrap();
    let state = evaluation.group("challenge-mode").unwrap();
    assert_eq!(state.state, FeatureGroupState::Mixed);
    assert!(!state.variants[0].selected);
    assert_eq!(state.selected_members, ["a", "b"]);
    // Clicking the mixed group picks the variant again.
    let again = feature_group_changes(
        &manifest,
        &changed,
        "challenge-mode",
        FeatureGroupTarget::On,
    )
    .unwrap();
    assert!(again[STRICT]);
    assert!(!again[MILD]);
}

#[test]
fn an_unavailable_variant_is_explained_and_never_forced() {
    let mut manifest = variant_manifest();
    set_variant(&mut manifest, vec![variant("potions", WILD)]);
    let base = selection(&[]);
    let evaluation = evaluate(&manifest, &base).unwrap();
    let state = evaluation.group("challenge-mode").unwrap();
    assert!(!state.variants[0].available);
    assert!(!state.variants[0].selected);
    assert_eq!(
        state.variants[0].unavailable_reason.as_deref(),
        Some("Requires Title gate.")
    );
    let on =
        feature_group_changes(&manifest, &base, "challenge-mode", FeatureGroupTarget::On).unwrap();
    for option in [MILD, STRICT, WILD] {
        assert!(!on.contains_key(option), "{option} was switched");
    }
    let after = evaluate(&manifest, &with_changes(&base, &on)).unwrap();
    // The unavailable variant does not hold the group in mixed, like an unavailable member.
    assert_eq!(
        after.group("challenge-mode").unwrap().state,
        FeatureGroupState::On
    );
    assert!(after.view.control(MILD).unwrap().selected);

    // Its prerequisite makes it available, and the group then picks it.
    let gated = selection(&[("gate", "on")]);
    let on =
        feature_group_changes(&manifest, &gated, "challenge-mode", FeatureGroupTarget::On).unwrap();
    assert!(on[WILD]);
    assert!(!on[MILD]);

    // With nothing else available the group is disabled, and only switching it off is allowed.
    manifest.collection.feature_groups[0].members = vec!["c".to_owned()];
    let state = evaluate(&manifest, &base).unwrap();
    assert_eq!(
        state
            .group("challenge-mode")
            .unwrap()
            .disabled_reason
            .as_deref(),
        Some("No Challenge Mode change is available with the current choices.")
    );
    let error = feature_group_changes(&manifest, &base, "challenge-mode", FeatureGroupTarget::On)
        .unwrap_err();
    assert!(error.to_string().contains("cannot be turned on"), "{error}");
    assert!(
        feature_group_changes(&manifest, &base, "challenge-mode", FeatureGroupTarget::Off).is_ok()
    );
}

#[test]
fn a_saved_selection_from_before_variants_keeps_its_choices_and_shows_mixed() {
    // What switching the group on stored before the variant existed: the members, and the
    // recommended potion rule untouched.
    let with_variant = variant_manifest();
    let mut without_variant = with_variant.clone();
    set_variant(&mut without_variant, Vec::new());
    let saved_before = evaluate(&without_variant, &selection(&[("a", "on"), ("b", "on")]))
        .unwrap()
        .normalized_selection;
    assert_eq!(
        evaluate(&without_variant, &saved_before.to_selection())
            .unwrap()
            .group("challenge-mode")
            .unwrap()
            .state,
        FeatureGroupState::On
    );

    let reloaded = evaluate(&with_variant, &saved_before.to_selection()).unwrap();
    // Nothing is changed silently: the stored choices and the plan stay exactly as saved.
    assert_eq!(reloaded.normalized_selection, saved_before);
    assert_eq!(
        selection_digest(&reloaded.normalized_selection).unwrap(),
        selection_digest(&saved_before).unwrap()
    );
    assert_eq!(
        reloaded.plan,
        evaluate(&without_variant, &saved_before.to_selection())
            .unwrap()
            .plan
    );
    assert!(reloaded.view.control(MILD).unwrap().selected);
    let state = reloaded.group("challenge-mode").unwrap();
    assert_eq!(state.state, FeatureGroupState::Mixed);
    assert!(!state.variants[0].selected);

    // A selection saved with the variant picked reloads as on, unchanged.
    let on = feature_group_changes(
        &with_variant,
        &saved_before.to_selection(),
        "challenge-mode",
        FeatureGroupTarget::On,
    )
    .unwrap();
    let saved_after = evaluate(
        &with_variant,
        &with_changes(&saved_before.to_selection(), &on),
    )
    .unwrap()
    .normalized_selection;
    let reloaded = evaluate(&with_variant, &saved_after.to_selection()).unwrap();
    assert_eq!(reloaded.normalized_selection, saved_after);
    assert_eq!(
        reloaded.group("challenge-mode").unwrap().state,
        FeatureGroupState::On
    );
}

#[test]
fn variants_never_enter_the_normalized_selection_or_plan() {
    let with_variant = variant_manifest();
    let mut without_variant = with_variant.clone();
    set_variant(&mut without_variant, Vec::new());
    for choices in [
        vec![],
        vec![(MILD, "off"), (STRICT, "on")],
        vec![("a", "on"), ("gate", "on"), (MILD, "off"), (WILD, "on")],
    ] {
        let first = evaluate(&with_variant, &selection(&choices)).unwrap();
        let second = evaluate(&without_variant, &selection(&choices)).unwrap();
        assert_eq!(first.normalized_selection, second.normalized_selection);
        assert_eq!(first.plan, second.plan);
        assert_eq!(first.view.controls, second.view.controls);
    }
}

use std::path::PathBuf;

use bg_engine::manifest::{
    AcquisitionPolicy, ArchiveRootRule, Decision, Phase, Readiness, SourceKind,
};
use bg_engine::recipe_view::{evaluate, evaluate_preset};
use bg_engine::resolve::Selection;
use bg_engine::Manifest;

// October 14: fine ammunition 3010 (optional) and fine weapons that never break
// 3021 (default) join in SCS TP2 order; 3021 and its alternative 3022 form a choice.
const SCS_AUTHORED: &[u32] = &[
    2000, 2500, 2510, 3010, 3015, 3021, 3040, 3041, 3505, 3540, 3541, 4000, 4020, 4050, 4051, 4052,
    4093, 4115, 4130, 4135, 4140, 4145, 4150, 4160, 4161, 4162, 4163, 4164, 4170, 4171, 4172, 4173,
    4174, 4210, 4215, 4216, 4217, 4218, 4230, 4240, 4250, 5000, 5900, 6000, 6010, 6030, 6040, 6100,
    6200, 6300, 6310, 6320, 6500, 6510, 6520, 6540, 6550, 6560, 6570, 6580, 6590, 6800, 6810, 6820,
    6830, 6840, 6850, 7000, 7010, 7020, 7030, 7040, 7050, 7060, 7070, 7080, 7090, 7100, 7110, 7130,
    7140, 7150, 7200, 7210, 7220, 7230, 7250, 7900, 8000, 8010, 8020, 8040, 8050, 8060, 8070, 8080,
    8085, 8090, 8100, 8110, 8120, 8130, 8140, 8150, 8160, 8170, 8180, 8190,
];

const SCS_RECOMMENDED: &[u32] = &[
    2000, 2500, 2510, 3021, 3041, 3505, 3540, 4000, 4115, 4215, 4218, 4250, 5900, 6000, 6010, 6030,
    6040, 6100, 6200, 6300, 6310, 6320, 6500, 6510, 6520, 6540, 6550, 6560, 6570, 6580, 6590, 6800,
    6810, 6820, 6830, 6840, 6850, 7000, 7010, 7020, 7030, 7040, 7050, 7060, 7070, 7080, 7090, 7100,
    7110, 7130, 7140, 7150, 7200, 7210, 7220, 7230, 7250, 7900, 8010, 8020, 8040, 8050, 8060, 8070,
    8080, 8085, 8100, 8110, 8120, 8130, 8140, 8150, 8160, 8170, 8180, 8190,
];

// Chriz Item Randomiser v1.1.2 replaces Wisp v8.1.1 with zero prompts and post-eet-end execution.
const RANDOMISER_AUTHORED: &[u32] = &[0, 9000, 10200, 10210, 10300];
const RANDOMISER_RECOMMENDED: &[u32] = &[0, 9000, 10200, 10210];

fn recipe_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../manifest")
}

fn recipe() -> Manifest {
    Manifest::load(&recipe_root()).expect("production recipe should load")
}

#[test]
fn freezes_the_reviewed_scs_randomiser_and_buffbot_artifacts() {
    let manifest = recipe();
    assert_eq!(manifest.mods["buffbot"].artifact_id, "buffbot-1.19.0");
    let expected = [
        (
            "stratagems-35.21",
            "35.21",
            "https://github.com/Gibberlings3/SwordCoastStratagems/releases/download/v35.21/lin-stratagems-35.21.zip",
            "v35.21",
            "lin-stratagems-35.21.zip",
            58_517_195,
            "dd6b0dbe3b9f65cf70e5f57601ff667c791e968a62136254292e7521a6be99cb",
            "stratagems",
            "stratagems/setup-stratagems.tp2",
        ),
        (
            "randomiser-8.1.1",
            "8.1.1",
            "https://github.com/Chrizhermann/chriz-item-randomiser/releases/download/v8.1.1/randomiser-v8.1.1.zip",
            "v8.1.1",
            "randomiser-v8.1.1.zip",
            3_447_259,
            "b5d95e801269ff6e675b6c2c829f897f0769986c8577384f095accc420e7c16b",
            "randomiser",
            "randomiser/randomiser.tp2",
        ),
        (
            "buffbot-1.19.0",
            "1.19.0",
            "https://github.com/Chrizhermann/bg-eeex-buffbot/releases/download/v1.19.0/buffbot-v1.19.0.zip",
            "v1.19.0",
            "buffbot-v1.19.0.zip",
            6_177_354,
            "058d86ac3cf58bc8cf0105e7a758fbba259ce607ccf7370673608610e5c096f0",
            "buffbot",
            "buffbot/setup-buffbot.tp2",
        ),
    ];

    for (id, version, url, reference, filename, length, sha256, root, tp2) in expected {
        let artifact = manifest
            .artifacts
            .get(id)
            .unwrap_or_else(|| panic!("missing artifact {id}"));
        assert_eq!(artifact.version, version);
        assert_eq!(artifact.acquisition, AcquisitionPolicy::FetchOnly);
        assert_eq!(artifact.source.kind, SourceKind::GithubRelease);
        assert_eq!(artifact.source.url, url);
        assert_eq!(artifact.source.reference, reference);
        assert_eq!(artifact.source.expected_filename.as_deref(), Some(filename));
        assert_eq!(artifact.source.expected_length, Some(length));
        assert_eq!(artifact.source.sha256, sha256);
        assert_eq!(artifact.archive.root_rule, ArchiveRootRule::Direct);
        assert_eq!(artifact.archive.publish_roots, [root]);
        assert_eq!(artifact.archive.tp2_paths, [tp2]);
    }
}

#[test]
fn authors_the_tail_in_dependency_order_with_only_the_scroll_policy_after_buffbot() {
    let manifest = recipe();
    let run_ids = manifest
        .collection
        .runs
        .iter()
        .map(|run| run.run_id.as_str())
        .collect::<Vec<_>>();
    let scs = run_ids
        .iter()
        .position(|id| *id == "stratagems-bg2")
        .unwrap();
    let randomiser = run_ids
        .iter()
        .position(|id| *id == "randomiser-bg2")
        .unwrap();
    let eet_end = run_ids.iter().position(|id| *id == "eet-end-bg2").unwrap();
    let buffbot = run_ids.iter().position(|id| *id == "buffbot-bg2").unwrap();
    assert!(scs < eet_end && eet_end < randomiser && randomiser < buffbot);
    // October 13: Modpack scroll policy 430 hashes the final scrolls and spells,
    // so its own run is the only one after BuffBot.
    assert_eq!(buffbot + 1, run_ids.len() - 1);
    assert_eq!(run_ids[buffbot + 1], "chriz-bg-modpack-scrolls-bg2");

    let runs = &manifest.collection.runs;
    assert_eq!(runs[scs].phase, Phase::Main);
    assert_eq!(runs[scs].components, SCS_AUTHORED);
    assert_eq!(runs[randomiser].phase, Phase::PostEetEnd);
    assert_eq!(runs[randomiser].components, RANDOMISER_AUTHORED);
    assert_eq!(runs[eet_end].phase, Phase::EetFinalization);
    assert_eq!(runs[buffbot].phase, Phase::PostEetEnd);
    assert_eq!(runs[buffbot].components, [1, 0]);
}

#[test]
fn recommended_preset_resolves_exact_curated_defaults_and_blocks_the_duplicate_fix() {
    let manifest = recipe();
    let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
    assert_eq!(
        evaluation.plan.components_for("stratagems-bg2"),
        Some(SCS_RECOMMENDED)
    );
    assert_eq!(
        evaluation.plan.components_for("randomiser-bg2"),
        Some(RANDOMISER_RECOMMENDED)
    );
    assert_eq!(
        evaluation.plan.components_for("buffbot-bg2"),
        Some(&[1, 0][..])
    );

    let duplicate = evaluation
        .view
        .control("feature:randomiser:component-10300")
        .expect("Randomiser duplicate-fix control");
    assert_eq!(duplicate.decision, Decision::Default);
    assert_eq!(duplicate.readiness, Readiness::Ready);
    assert!(!duplicate.selected);
    assert!(!duplicate.interactive);
    assert_eq!(
        duplicate.unavailable_reason.as_deref(),
        Some("Already provided by SCS component 8040 (Improved random spawns).")
    );
}

#[test]
fn cir_components_have_no_prompts_and_scs_spell_revision_conflict_is_authored() {
    let manifest = recipe();
    assert!(manifest.mods["randomiser"]
        .components
        .iter()
        .all(|component| component.prompts.is_empty()));
    assert!(!manifest
        .collection
        .features
        .iter()
        .any(|feature| feature.id == "feature:randomiser:component-510"));

    let scs_hla = manifest
        .collection
        .features
        .iter()
        .find(|feature| feature.id == "feature:stratagems:component-4240")
        .expect("SCS HLA feature");
    assert!(scs_hla
        .conflicts
        .iter()
        .any(|conflict| conflict.feature_id == "mod:spell-rev"
            && conflict.reason == "Unavailable with Spell Revisions."));
}

#[test]
fn tail_toggles_and_cir_group_resolve_semantically() {
    let manifest = recipe();
    let mut selection = Selection::defaults("windows");
    selection.set_feature("feature:stratagems:component-3041", false);
    selection.set_feature("feature:stratagems:component-3040", true);
    selection.set_feature("feature:stratagems:component-3540", false);
    selection.set_feature("feature:stratagems:component-3541", true);
    let evaluation = evaluate(&manifest, &selection).unwrap();
    let scs = evaluation.plan.components_for("stratagems-bg2").unwrap();
    assert!(scs.contains(&3040));
    assert!(!scs.contains(&3041));
    assert!(scs.contains(&3541));
    assert!(!scs.contains(&3540));
    let randomiser = evaluation
        .plan
        .runs
        .iter()
        .find(|run| run.run_id == "randomiser-bg2")
        .unwrap();
    assert_eq!(randomiser.components, RANDOMISER_RECOMMENDED);
    assert!(randomiser.prompt_scripts.is_empty());

    // Turning off CIR via mod:randomiser removes randomiser-bg2 completely.
    selection.set_feature("mod:randomiser", false);
    let without_cir = evaluate(&manifest, &selection).unwrap();
    assert!(without_cir.plan.components_for("randomiser-bg2").is_none());
}

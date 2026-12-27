use std::path::PathBuf;

use bg_engine::manifest::{
    AcquisitionPolicy, ArchiveRootRule, Decision, Phase, Readiness, SourceKind,
};
use bg_engine::recipe_view::{evaluate, evaluate_preset};
use bg_engine::resolve::Selection;
use bg_engine::Manifest;

// Tag v0.2.1 (October 23): the START_SP fix and the EEex v1.2/v1.3 guidance.
const COMMIT: &str = "3d98990766abe9ed1024c79ff43d609101f37836";

fn recipe_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../manifest")
}

fn recipe() -> Manifest {
    Manifest::load(&recipe_root()).expect("production recipe should load")
}

#[test]
fn freezes_the_reviewed_eeex_remote_console_commit() {
    let manifest = recipe();
    assert_eq!(manifest.mods["eeexremote"].artifact_id, "eeexremote-0.2.1");
    let artifact = &manifest.artifacts["eeexremote-0.2.1"];
    assert_eq!(artifact.version, "0.2.1");
    assert_eq!(artifact.acquisition, AcquisitionPolicy::FetchOnly);
    assert_eq!(artifact.source.kind, SourceKind::GithubCommitZip);
    assert_eq!(artifact.source.reference, COMMIT);
    assert_eq!(
        artifact.source.url,
        format!("https://codeload.github.com/Chrizhermann/eeex-remote-console/zip/{COMMIT}")
    );
    assert_eq!(artifact.source.expected_length, Some(34_419));
    assert_eq!(
        artifact.source.sha256,
        "f417cb993fff8fac5f72a7e2c597baa78dd68f7bc51b5951777b5ffd60e70359"
    );
    assert_eq!(artifact.archive.root_rule, ArchiveRootRule::SingleWrapper);
    assert_eq!(
        artifact.archive.publish_roots,
        ["eeexremote", "setup-eeexremote.tp2"]
    );
    assert_eq!(artifact.archive.tp2_paths, ["setup-eeexremote.tp2"]);
}

#[test]
fn offers_remote_console_as_an_experimental_advanced_tool_before_buffbot() {
    let manifest = recipe();
    let runs = &manifest.collection.runs;
    let position = |id: &str| {
        runs.iter()
            .position(|run| run.run_id == id)
            .unwrap_or_else(|| panic!("missing run {id}"))
    };
    assert!(position("eet-end-bg2") < position("eeexremote-bg2"));
    assert!(position("hiddengameplayoptions-bg2") < position("eeexremote-bg2"));
    assert_eq!(
        position("eeexremote-bg2") + 1,
        position("chriz-bg-modpack-bg2")
    );
    assert_eq!(position("chriz-bg-modpack-bg2") + 1, position("safana-bg2"));
    assert_eq!(
        position("safana-bg2") + 1,
        position("chriz-bg-modpack-late-companions-bg2")
    );
    // October 13: the optional campaign XP caps run directly after the late companions.
    assert_eq!(
        position("chriz-bg-modpack-late-companions-bg2") + 1,
        position("chriz-bg-modpack-campaign-xp-bg2")
    );
    assert_eq!(
        position("chriz-bg-modpack-campaign-xp-bg2") + 1,
        position("spell-rev-npc-spellbooks-bg2")
    );
    assert_eq!(
        position("spell-rev-npc-spellbooks-bg2") + 1,
        position("spell-rev-lightning-bg2")
    );
    assert_eq!(
        position("spell-rev-lightning-bg2") + 1,
        position("chriz-bg-modpack-baeloth-bg2")
    );
    // October 22: the 18 sound-only player voicepacks run between Baeloth and BuffBot.
    assert_eq!(
        position("chriz-bg-modpack-baeloth-bg2") + 1,
        position("voicepack-neera-bg2")
    );
    assert_eq!(
        position("voicepack-neera-bg2") + 17,
        position("voicepack-garithos-bg2")
    );
    assert_eq!(
        position("voicepack-garithos-bg2") + 1,
        position("randomiser-bg2")
    );
    assert_eq!(position("randomiser-bg2") + 1, position("buffbot-bg2"));

    let run = &runs[position("eeexremote-bg2")];
    assert_eq!(run.phase, Phase::PostEetEnd);
    assert_eq!(run.components, [0]);

    let installer = &manifest.mods["eeexremote"];
    assert_eq!(installer.language, 0);
    assert_eq!(installer.tp2, "setup-eeexremote.tp2");
    assert_eq!(installer.components.len(), 1);
    assert!(installer.components[0].prompts.is_empty());

    let feature = manifest
        .collection
        .features
        .iter()
        .find(|feature| feature.id == "feature:eeexremote:component-0")
        .expect("EEex Remote Console feature");
    assert_eq!(feature.decision, Decision::Optional);
    assert_eq!(feature.readiness, Readiness::Experimental);
    assert_eq!(feature.requires, ["feature:eeex:mandatory-components"]);
    assert!(feature.description.contains("arbitrary Lua"));

    let recommended = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
    assert_eq!(recommended.plan.components_for("eeexremote-bg2"), None);

    let mut selected = Selection::defaults("windows");
    selected.set_feature("feature:eeexremote:component-0", true);
    assert_eq!(
        evaluate(&manifest, &selected)
            .unwrap()
            .plan
            .components_for("eeexremote-bg2"),
        Some(&[0][..])
    );
}

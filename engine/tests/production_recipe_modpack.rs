use std::path::PathBuf;

use bg_engine::manifest::{
    AcquisitionPolicy, ArchiveRootRule, Decision, Phase, Readiness, SourceKind,
};
use bg_engine::recipe_view::{evaluate, evaluate_preset};
use bg_engine::resolve::Selection;
use bg_engine::Manifest;

const MODPACK_COMPONENTS: &[u32] = &[
    110, 130, 135, 136, 140, 170, 188, 189, 190, 192, 193, 194, 195, 196, 197, 198, 199, 220, 221,
    222, 223, 224, 225, 226, 230, 231, 232, 233, 234, 400, 410, 430, 440, 450, 460, 470, 610, 611,
    620, 630, 640, 235, 236, 237, 238, 239, 660, 670, 680, 690, 695, 696, 697, 698, 699, 700, 701,
    702, 703, 704, 705, 706, 709, 710, 650, 651, 652,
];

/// The September 16 intake split the single post-EET modpack run into the
/// companion preparation before continuity, the continuity run before EET_end,
/// the unchanged post-EET slot and the late companions after Safana.
/// The October 14 intake (Modpack alpha.12) adds companion stats 230-234 after
/// the class/kit conversions, in TP2 order.
const PRE_CONTINUITY_COMPONENTS: &[u32] = &[
    110, 140, 170, 188, 190, 192, 193, 194, 195, 196, 197, 198, 220, 221, 222, 223, 224, 225, 226,
    230, 231, 232, 233, 234,
];

const CONTINUITY_COMPONENTS: &[u32] = &[199];

/// The October 13 intake (Modpack alpha.11 candidate) moves scroll policy 430 into
/// its own final run and adds Degrodel 660 after 630 in TP2 order. The October 26
/// alpha.14 pin adds alpha.13's Dorn ambush fix 135 after 130 and its party AI
/// Defensive Stance fix 460 after 450, in TP2 order. Alpha.15 adds Marek's Boomerang
/// Dagger 670 after 660; alpha.16 keeps that declaration order. Alpha.17 adds EET world
/// progression and SoD backtracking 680 after 670. Alpha.18 adds the RAW specialist
/// spell-scroll learning fix 470 after 460 (omitting 690). Alpha.19 adds BG1 early-party
/// XP boost 695 after 680. Alpha.20 adds Watcher's Keep instant teleporters 697 and clear
/// lingering room effects 698. Alpha.21 adds Challenge Mode combat Quick Loot disable 696 before 697.
// Alpha.22 adds optional mutually exclusive EEex unpaused inventory choices 699 and 700.
// Alpha.23 adds Rasaad BG1 quest-area guard 136 after 135 and enables Fast Traps 690 after 680.
// Alpha.24 adds default Merchant Vigilance, Store Stealing & Fence Economy 701 after 700.
const POST_EET_END_COMPONENTS: &[u32] = &[
    130, 135, 136, 400, 410, 440, 450, 460, 470, 610, 611, 630, 660, 670, 680, 690, 695, 696, 697,
    698, 699, 700, 701,
];

const RECOMMENDED_PRE_CONTINUITY_COMPONENTS: &[u32] = &[
    110, 140, 170, 188, 190, 192, 193, 194, 195, 196, 197, 198, 220, 221, 230, 231, 232, 233, 234,
];

// November 3: BG1 NPC Project left the defaults (Christopher, 2026-11-03), so the Kivan
// quest guard 130 installs only when it is ticked. Marek's Boomerang Dagger 670
// (alpha.15) is a default for 0.1.1; alpha.16 keeps it.
// November 22: EET world progression and SoD backtracking 680 (alpha.17) is on only with
// Challenge Mode (Christopher, 2026-11-22), so Recommended leaves it out.
// November 23: RAW spell-scroll learning fix 470 (alpha.18) is a default with EEex.
// November 27: BG1 early-party XP boost 695 (alpha.19) is a default with EEex + EET.
// November 27: Watcher's Keep instant teleporters 697 and lingering room-effects cleanup 698
// (alpha.20) are defaults (698 requires EEex); Challenge Mode combat Quick Loot disable 696
// (alpha.21) is optional in Challenge Mode so Recommended leaves it off.
// November 29: alpha.23 adds Rasaad BG1 quest-area guard 136 (default) and enables Fast
// Traps 690 (default with EEex); alpha.24 adds Store Vigilance & Fence 701 (default with EEex).
const RECOMMENDED_COMPONENTS: &[u32] = &[
    135, 136, 410, 440, 450, 460, 470, 611, 660, 670, 680, 690, 695, 696, 697, 698, 701,
];

fn recipe_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../manifest")
}

fn recipe() -> Manifest {
    Manifest::load(&recipe_root()).expect("production recipe should load")
}

#[test]
fn freezes_the_public_modpack_alpha_without_publishing_its_bundled_weidu() {
    let manifest = recipe();
    let artifact_id = &manifest.mods["chriz-bg-modpack"].artifact_id;
    // November 29: alpha.24 adds Store Vigilance & Fence 701; alpha.23 and earlier stay as history.
    // December 1: alpha.25 adds default pure-WeiDU Classic Grouped Weapon Proficiencies 702.
    // December 2: alpha.26 fixes BG-only component 640 (Dragonspear UI++ EET 2.7 bridge); alpha.25 stays as history.
    // December 2: alpha.27 adds default Leveled Spell Audio & Rest Buff-Expiry Coalescing 703; alpha.26 stays as history.
    // December 2: alpha.28 adds default Combat & Targeting Quality of Life 704 (EEex); alpha.27 stays as history.
    // December 6: alpha.29 fixes Candlekeep Prologue (.CHR) reconciliation & legacy save healing for 650/652; alpha.28 stays as history.
    // December 9: alpha.30 adds mandatory EEex + Infinity UI++ component 705, fixes CZSTL_Tab crash in 701, and eliminates idle 696/698/610/611 overhead; alpha.29 stays as history.
    // December 10: alpha.31 upgrades 701 to engraved STORE_CHOOSER HUD + wide native GUIERR6 CZSTL_CAUGHT dialog; alpha.30 stays as history.
    // December 10: alpha.32 adds default EEex component 706 Default UI: Purist Inventory, Container/Bag & Shop Search; alpha.31 stays as history.
    // December 28: alpha.37 adds live CBRCHM Challenge Mode companion sync across 650/652, 696, 701, and 710; alpha.36 stays as history.
    // December 29: alpha.39 fixes Banked XP Character Record display on Information & Class tabs; alpha.38 stays as history.
    // December 31: alpha.40 fixes Campaign XP Banking Dual Class preview abort (`m_proficiencies:get(i)`); alpha.39 stays as history.
    // January 2: alpha.41 fixes Level Up after dual-classing with Campaign XP Banking.
    // Alpha.42 uses the base picture for each unidentified item type.
    // January 2: alpha.43 extends component 695 to Shadows of Amn.
    // Alpha.44 fixes the first portrait selection for Infinity UI++ (705).
    assert_eq!(artifact_id, "chriz-bg-modpack-0.2.0-alpha.44");
    assert!(manifest
        .artifacts
        .contains_key("chriz-bg-modpack-0.2.0-alpha.43"));
    assert!(manifest
        .artifacts
        .contains_key("chriz-bg-modpack-0.2.0-alpha.42"));
    assert!(manifest
        .artifacts
        .contains_key("chriz-bg-modpack-0.2.0-alpha.41"));
    assert!(manifest
        .artifacts
        .contains_key("chriz-bg-modpack-0.2.0-alpha.40"));
    assert!(manifest
        .artifacts
        .contains_key("chriz-bg-modpack-0.2.0-alpha.39"));
    assert!(manifest
        .artifacts
        .contains_key("chriz-bg-modpack-0.2.0-alpha.37"));
    assert!(manifest
        .artifacts
        .contains_key("chriz-bg-modpack-0.2.0-alpha.36"));
    assert!(manifest
        .artifacts
        .contains_key("chriz-bg-modpack-0.2.0-alpha.31"));
    assert!(manifest
        .artifacts
        .contains_key("chriz-bg-modpack-0.2.0-alpha.30"));
    assert!(manifest
        .artifacts
        .contains_key("chriz-bg-modpack-0.2.0-alpha.29"));
    let artifact = &manifest.artifacts[artifact_id];
    assert!(manifest
        .artifacts
        .contains_key("chriz-bg-modpack-0.2.0-alpha.28"));
    assert!(manifest
        .artifacts
        .contains_key("chriz-bg-modpack-0.2.0-alpha.26"));
    assert!(manifest
        .artifacts
        .contains_key("chriz-bg-modpack-0.2.0-alpha.25"));
    assert!(manifest
        .artifacts
        .contains_key("chriz-bg-modpack-0.2.0-alpha.24"));
    assert!(manifest
        .artifacts
        .contains_key("chriz-bg-modpack-0.2.0-alpha.23"));
    assert!(manifest
        .artifacts
        .contains_key("chriz-bg-modpack-0.2.0-alpha.22"));
    assert!(manifest
        .artifacts
        .contains_key("chriz-bg-modpack-0.2.0-alpha.21"));
    assert!(manifest
        .artifacts
        .contains_key("chriz-bg-modpack-0.2.0-alpha.20"));
    assert!(manifest
        .artifacts
        .contains_key("chriz-bg-modpack-0.2.0-alpha.19"));
    assert!(manifest
        .artifacts
        .contains_key("chriz-bg-modpack-0.2.0-alpha.18"));
    assert!(manifest
        .artifacts
        .contains_key("chriz-bg-modpack-0.2.0-alpha.17"));
    assert!(manifest
        .artifacts
        .contains_key("chriz-bg-modpack-0.2.0-alpha.16"));
    assert!(manifest
        .artifacts
        .contains_key("chriz-bg-modpack-0.2.0-alpha.14"));
    assert!(!manifest
        .artifacts
        .contains_key("chriz-bg-modpack-0.2.0-alpha.5"));
    assert_eq!(artifact.version, "0.2.0-alpha.44");
    assert_eq!(artifact.acquisition, AcquisitionPolicy::FetchOnly);
    assert_eq!(artifact.source.kind, SourceKind::GithubRelease);
    assert_eq!(artifact.source.reference, "v0.2.0-alpha.44");
    assert_eq!(
        artifact.source.url,
        "https://github.com/Chrizhermann/chriz-bg-modpack/releases/download/v0.2.0-alpha.44/chriz-bg-modpack-v0.2.0-alpha.44.zip"
    );
    assert_eq!(
        artifact.source.expected_filename.as_deref(),
        Some("chriz-bg-modpack-v0.2.0-alpha.44.zip")
    );
    assert_eq!(artifact.source.expected_length, Some(10_360_828));
    assert_eq!(
        artifact.source.sha256,
        "65c2d4636a826eeacfa238e49630b8a9a519a41092ee661385a789f0a2c7a5a4"
    );
    assert_eq!(artifact.archive.root_rule, ArchiveRootRule::Direct);
    assert_eq!(
        artifact.archive.publish_roots,
        ["chriz-bg-modpack", "setup-chriz-bg-modpack.tp2"]
    );
    assert_eq!(artifact.archive.tp2_paths, ["setup-chriz-bg-modpack.tp2"]);
    assert!(artifact
        .archive
        .publish_roots
        .iter()
        .all(|root| !root.ends_with(".exe")));
}

#[test]
fn authors_all_approved_components_between_remote_console_and_buffbot() {
    let manifest = recipe();
    let runs = &manifest.collection.runs;
    let position = |id: &str| {
        runs.iter()
            .position(|run| run.run_id == id)
            .unwrap_or_else(|| panic!("missing run {id}"))
    };
    let remote = position("eeexremote-bg2");
    let modpack = position("chriz-bg-modpack-bg2");
    let safana = position("safana-bg2");
    let late_companions = position("chriz-bg-modpack-late-companions-bg2");
    let campaign_xp = position("chriz-bg-modpack-campaign-xp-bg2");
    let spellbooks = position("spell-rev-npc-spellbooks-bg2");
    let lightning = position("spell-rev-lightning-bg2");
    let baeloth = position("chriz-bg-modpack-baeloth-bg2");
    let edwin = position("chriz-bg-modpack-edwin-bg2");
    let buffbot = position("buffbot-bg2");
    let scrolls = position("chriz-bg-modpack-scrolls-bg2");
    assert_eq!(remote + 1, modpack);
    assert_eq!(modpack + 1, safana);
    assert_eq!(safana + 1, late_companions);
    assert_eq!(late_companions + 1, campaign_xp);
    assert_eq!(campaign_xp + 1, spellbooks);
    assert_eq!(spellbooks + 1, lightning);
    assert_eq!(lightning + 1, baeloth);
    // October 22: the 18 sound-only player voicepacks run between Baeloth and BuffBot.
    assert_eq!(baeloth + 1, position("voicepack-neera-bg2"));
    assert_eq!(baeloth + 18, position("voicepack-garithos-bg2"));
    assert_eq!(
        position("voicepack-garithos-bg2") + 1,
        position("randomiser-bg2")
    );
    assert_eq!(position("randomiser-bg2") + 1, buffbot);
    // 430 hashes the final scrolls and spells at install time, so it runs last.
    assert_eq!(buffbot + 1, scrolls);
    assert_eq!(position("artisanskitpack-npc-bg2") + 1, edwin);
    assert!(edwin < spellbooks);
    assert_eq!(scrolls, runs.len() - 1);

    let run = &runs[modpack];
    assert_eq!(run.phase, Phase::PostEetEnd);
    assert_eq!(run.components, POST_EET_END_COMPONENTS);

    let pre_continuity = &runs[position("chriz-bg-modpack-pre-continuity-bg2")];
    assert_eq!(pre_continuity.phase, Phase::Main);
    assert_eq!(pre_continuity.components, PRE_CONTINUITY_COMPONENTS);
    let continuity = &runs[position("chriz-bg-modpack-continuity-bg2")];
    assert_eq!(continuity.phase, Phase::Main);
    assert_eq!(continuity.components, CONTINUITY_COMPONENTS);
    let late = &runs[late_companions];
    assert_eq!(late.phase, Phase::PostEetEnd);
    // October 20: Modpack alpha.13's EET join XP 239 follows 238 in TP2 order and precedes 650.
    assert_eq!(late.components, [189, 237, 238, 239, 620]);
    assert_eq!(runs[campaign_xp].phase, Phase::PostEetEnd);
    // October 26: alpha.13's chapter caps 652 follow 651, the alternative they exclude.
    assert_eq!(runs[campaign_xp].components, [650, 651, 652]);
    assert_eq!(runs[scrolls].phase, Phase::PostEetEnd);
    assert_eq!(
        runs[scrolls].components,
        [430, 702, 703, 704, 705, 706, 709, 710]
    );
    assert_eq!(runs[edwin].phase, Phase::Main);
    assert_eq!(runs[edwin].components, [236]);
    assert_eq!(runs[baeloth].phase, Phase::PostEetEnd);
    assert_eq!(runs[baeloth].components, [235]);

    let installer = &manifest.mods["chriz-bg-modpack"];
    assert_eq!(installer.artifact_id, "chriz-bg-modpack-0.2.0-alpha.44");
    assert_eq!(installer.tp2, "setup-chriz-bg-modpack.tp2");
    assert_eq!(installer.language, 0);
    assert_eq!(installer.weidu_artifact_id, "weidu-249-amd64");
    assert_eq!(
        installer
            .components
            .iter()
            .map(|component| component.id)
            .collect::<Vec<_>>(),
        MODPACK_COMPONENTS
    );
    assert!(installer
        .components
        .iter()
        .all(|component| component.prompts.is_empty()));
}

#[test]
fn recommended_preset_selects_ready_defaults_and_keeps_missing_prerequisites_visible() {
    let manifest = recipe();
    let evaluation = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
    assert_eq!(
        evaluation
            .plan
            .components_for("chriz-bg-modpack-pre-continuity-bg2"),
        Some(RECOMMENDED_PRE_CONTINUITY_COMPONENTS)
    );
    assert_eq!(
        evaluation.plan.components_for("chriz-bg-modpack-bg2"),
        Some(RECOMMENDED_COMPONENTS)
    );

    let parent = evaluation
        .view
        .control("mod:chriz-bg-modpack")
        .expect("modpack parent");
    assert_eq!(parent.decision, Decision::Default);
    assert_eq!(parent.readiness, Readiness::Ready);
    assert!(parent.selected);

    // Evandra's recruitment XP 238 needs her core, which only the generated full
    // recipe supplies; this narrower fallback keeps it optional and blocked.
    for component in [400, 238] {
        let id = format!("feature:chriz-bg-modpack:component-{component}");
        let control = evaluation
            .view
            .control(&id)
            .unwrap_or_else(|| panic!("missing control {id}"));
        assert_eq!(control.readiness, Readiness::Blocked, "{id}");
        assert!(!control.selected, "{id}");
        assert!(!control.interactive, "{id}");
        assert!(control.unavailable_reason.is_some(), "{id}");
    }

    // October 13: reader-level scrolls 430 (EEex, no longer TA 2170), Fade's
    // recruitment XP 237 and Degrodel 660 are deselectable defaults.
    // October 14: companion stats 230-234 (Modpack alpha.12) are defaults too.
    // October 20: so is EET join XP 239 (Modpack alpha.13).
    // October 26: and alpha.13's Dorn ambush fix 135 and party AI fix 460 (alpha.14 pin).
    // November 3: Marek's Boomerang Dagger 670 (alpha.15 pin), retained by alpha.16.
    // November 23: RAW specialist spell-scroll learning fix 470 (alpha.18 pin).
    for component in [
        110, 135, 136, 190, 192, 193, 194, 195, 196, 197, 198, 220, 221, 230, 231, 232, 233, 234,
        235, 236, 237, 239, 430, 460, 470, 611, 660, 670, 680, 690, 696, 701, 702, 703, 704, 706,
        709, 710,
    ] {
        let id = format!("feature:chriz-bg-modpack:component-{component}");
        let control = evaluation
            .view
            .control(&id)
            .unwrap_or_else(|| panic!("missing control {id}"));
        assert_eq!(control.decision, Decision::Default, "{id}");
        assert_eq!(control.readiness, Readiness::Ready, "{id}");
        assert!(control.selected, "{id}");
    }

    for component in [140, 170, 410, 440, 450] {
        let id = format!("feature:chriz-bg-modpack:component-{component}");
        let control = evaluation
            .view
            .control(&id)
            .unwrap_or_else(|| panic!("missing control {id}"));
        assert_eq!(control.decision, Decision::Mandatory, "{id}");
        assert_eq!(control.readiness, Readiness::Ready, "{id}");
        assert!(control.selected, "{id}");
    }

    // The Kivan quest guard stays mandatory but follows BG1 NPC Project's banters and
    // quests: shown as unavailable while the mod is unticked, installed once it is ticked.
    let guard_id = "feature:chriz-bg-modpack:component-130";
    let guard = evaluation.view.control(guard_id).unwrap();
    assert_eq!(guard.decision, Decision::Mandatory);
    assert_eq!(guard.readiness, Readiness::Ready);
    assert!(!guard.selected);
    assert!(!guard.interactive);
    assert_eq!(
        guard.unavailable_reason.as_deref(),
        Some("Requires Banters, Quests, and Interjections.")
    );
    assert!(!evaluation
        .findings
        .iter()
        .any(|finding| finding.feature_id == guard_id));
    let mut ticked = evaluation.normalized_selection.to_selection();
    ticked.set_feature("mod:bg1npc", true);
    let ticked = bg_engine::recipe_view::evaluate(&manifest, &ticked).unwrap();
    assert!(ticked.view.control(guard_id).unwrap().selected);
    assert!(ticked
        .plan
        .components_for("chriz-bg-modpack-bg2")
        .unwrap()
        .contains(&130));

    for component in [222, 223, 610, 699, 700] {
        let id = format!("feature:chriz-bg-modpack:component-{component}");
        let control = evaluation
            .view
            .control(&id)
            .unwrap_or_else(|| panic!("missing control {id}"));
        assert_eq!(control.decision, Decision::Optional, "{id}");
        assert_eq!(control.readiness, Readiness::Ready, "{id}");
        assert!(!control.selected, "{id}");
    }

    for (choice_id, expected_id) in [
        ("feature:chriz-bg-modpack:component-699", 699u32),
        ("feature:chriz-bg-modpack:component-700", 700u32),
    ] {
        let mut picked = evaluation.normalized_selection.to_selection();
        picked.set_feature(choice_id, true);
        let picked_eval = bg_engine::recipe_view::evaluate(&manifest, &picked).unwrap();
        assert!(picked_eval
            .plan
            .components_for("chriz-bg-modpack-bg2")
            .unwrap()
            .contains(&expected_id));
    }
    let mut both_inv = evaluation.normalized_selection.to_selection();
    both_inv.set_feature("feature:chriz-bg-modpack:component-699", true);
    both_inv.set_feature("feature:chriz-bg-modpack:component-700", true);
    let conflict_inv = bg_engine::recipe_view::evaluate(&manifest, &both_inv).unwrap();
    let inv_run = conflict_inv
        .plan
        .components_for("chriz-bg-modpack-bg2")
        .unwrap();
    assert!(!inv_run.contains(&699));
    assert!(!inv_run.contains(&700));

    // Campaign XP caps 650/652 are default-ON experimental Challenge Mode members; 651 stays optional.
    for component in [650, 652] {
        let id = format!("feature:chriz-bg-modpack:component-{component}");
        let control = evaluation
            .view
            .control(&id)
            .unwrap_or_else(|| panic!("missing control {id}"));
        assert_eq!(control.decision, Decision::Default, "{id}");
        assert_eq!(control.readiness, Readiness::Experimental, "{id}");
        assert!(control.selected, "{id}");
    }
    let soa_cap = evaluation
        .view
        .control("feature:chriz-bg-modpack:component-651")
        .expect("651 control");
    assert_eq!(soa_cap.decision, Decision::Optional);
    assert_eq!(soa_cap.readiness, Readiness::Experimental);
    assert!(!soa_cap.selected);

    // Since BG 0.1.29 (0.1.26), EET world progression 680 is a default-ON Challenge Mode member.
    let world_progression = "feature:chriz-bg-modpack:component-680";
    let control = evaluation.view.control(world_progression).unwrap();
    assert_eq!(control.decision, Decision::Default);
    assert_eq!(control.readiness, Readiness::Ready);
    assert!(control.selected);
    let challenge_mode = manifest
        .collection
        .feature_groups
        .iter()
        .find(|group| group.id == "challenge-mode")
        .unwrap();
    assert!(challenge_mode
        .members
        .iter()
        .any(|member| member == world_progression));
    assert_eq!(
        evaluation
            .plan
            .components_for("chriz-bg-modpack-scrolls-bg2"),
        Some(&[430, 702, 703, 704, 706, 709, 710][..])
    );
    assert_eq!(
        evaluation
            .plan
            .components_for("chriz-bg-modpack-campaign-xp-bg2"),
        Some(&[650, 652][..])
    );

    let utility_xp = manifest
        .collection
        .features
        .iter()
        .find(|feature| feature.id == "feature:chriz-bg-modpack:component-610")
        .expect("utility XP feature");
    assert_eq!(
        utility_xp.requires,
        ["feature:eeex:mandatory-components", "mod:eet-end"]
    );
    let scroll_learn_fix = manifest
        .collection
        .features
        .iter()
        .find(|feature| feature.id == "feature:chriz-bg-modpack:component-470")
        .expect("RAW scroll learning feature");
    assert_eq!(
        scroll_learn_fix.requires,
        ["feature:eeex:mandatory-components"]
    );
    let fast_traps = manifest
        .collection
        .features
        .iter()
        .find(|feature| feature.id == "feature:chriz-bg-modpack:component-690")
        .expect("Fast Traps feature");
    assert_eq!(fast_traps.requires, ["feature:eeex:mandatory-components"]);
    assert!(manifest.mods["chriz-bg-modpack"]
        .components
        .iter()
        .any(|component| component.id == 690));
    let fast_traps_control = evaluation
        .view
        .control("feature:chriz-bg-modpack:component-690")
        .expect("Fast Traps control");
    assert_eq!(fast_traps_control.decision, Decision::Default);
    assert!(fast_traps_control.selected);

    let rasaad_guard = manifest
        .collection
        .features
        .iter()
        .find(|feature| feature.id == "feature:chriz-bg-modpack:component-136")
        .expect("Rasaad/Gamaz guard feature");
    assert_eq!(rasaad_guard.requires, ["feature:eet:mandatory-components"]);
    let rasaad_guard_control = evaluation
        .view
        .control("feature:chriz-bg-modpack:component-136")
        .expect("Rasaad/Gamaz guard control");
    assert_eq!(rasaad_guard_control.decision, Decision::Default);
    assert!(rasaad_guard_control.selected);

    // The base manifest includes the approved SoD skip (910) added after alpha.10,
    // Red Wizard 5102 (c907b38), the Acton Balthis 25 opt-out (9c66cee) and the
    // September 16 intake (cb07eca), and September 26 Emotion exclusivity (301).
    // October 7 adds seven Rebalance defaults (130/200/210/211/220/310/320)
    // and Edwin 236. Optional Baeloth 235, Hardiness 201/202 remain unselected.
    // Next-release Emotion 301 opt-in policy removes one default from each plan.
    // October 13 default bard ceilings add Rebalance 420/421 (and Bardic 3010
    // in the curated plan only). EET's desktop shortcut (100) leaves both plans.
    // The October 13 intake adds Modpack 237/430/660 and SoD 177/198/285 here
    // (Evandra's 238 only in the curated plan).
    // The October 14 intake adds Modpack 230-234, Rebalance 331/332 and SCS 3021
    // (and Tweaks 3220/3500/3510 in the curated plan only).
    // October 17 makes Unfinished Business optional and unselected, which removes
    // its 18 former defaults from both plans.
    // The October 20 intake adds Modpack EET join XP 239 to both plans.
    // The October 22 intake adds the 18 default player voicepacks to both plans.
    // The October 23 intake (SoD Remix v0.6.15) adds default Imoen choice 292 to both.
    // The October 23 quest-mod intake makes BG1 Unfinished Business optional and
    // unselected, which removes its 16 former defaults from both plans.
    // The October 26 intake adds default Rebalance Chris Revisions 340 to both plans;
    // EEex Attack Info 9 is offered unchecked. Its Modpack alpha.14 pin adds default
    // 135 and 460 to both plans; chapter caps 652 are offered unchecked.
    // The October 28 intake (Rebalance v0.8.6) adds default Time Stop and Haste effect
    // clocks 360 to both plans.
    // The October 29 intake adds the Kitpack's weapon-usability sweep 1010000 to the late
    // tweak run in both plans, and Sirene NPC for BG:EE 0, 3 and 6 to both plans.
    // Its Rebalance v0.8.8 pin adds default Druid weapons 410 and Alaghor of Clangeddin
    // weapons 411 to both plans, and its Kitpack chriz.5 pin the default katana fix 7205.
    // November 3: BG1 NPC Project is optional and unselected (Christopher, 2026-11-03),
    // which removes its 8 defaults and the Kivan quest guard 130 from both plans.
    // Its Modpack alpha.15 pin adds default Marek's Boomerang Dagger 670, retained by alpha.16.
    // November 16: Chriz Overhead Text adds default component 0 to both plans.
    // November 18 adds Round Clock 361 to both plans, bringing the base to 373 and curated to 468.
    // November 29 adds Rebalance Ducal Palace Coronation 102 and Modpack 136/690, bringing base
    // to 379 (with Modpack 697/698 already counted above -> +3 = 382? Wait, test asserts plan count):
    // November 30 adds BG Rebalance Fire Shield insect-swarm immunity 303 (+1 -> 384).
    // December 1 adds Modpack Classic Grouped Weapon Proficiencies 702 (+1 -> 385).
    // December 2 adds Modpack Leveled Spell Audio & Rest Buff-Expiry Coalescing 703 (+1 -> 386).
    // December 2 adds Modpack Combat & Targeting Quality of Life 704 (+1 -> 387).
    // December 4 adds Chriz Object Pool 0 (+1 -> 388).
    // December 4 adds BG Rebalance v0.8.15 Wave 1 defaults 221, 225-229, 371 (+7 -> 395).
    // December 10 adds Modpack alpha.32 default 706 Default UI Search Bars (+1 -> 396).
    // December 12 adds BG Rebalance v0.8.17 default 304 AoE/Scorcher on-hit rider fix (+1 -> 397).
    // December 19 adds Modpack alpha.34 default 226 Safana: Bard - Abettor of Mask (blocked in fallback manifest) and default 709 Container QoL (+1 -> 398).
    // December 21 adds Chriz Summon Formations v0.1.0 default Smart Summon Formations 0 (+1 -> 399).
    assert_eq!(
        evaluation
            .plan
            .runs
            .iter()
            .map(|run| run.components.len())
            .sum::<usize>(),
        // December 29: Unified Run Modes enables all 11 Challenge Mode members by default (+11 -> 405).
        405
    );
    let combat_qol = manifest
        .collection
        .features
        .iter()
        .find(|feature| feature.id == "feature:chriz-bg-modpack:component-704")
        .expect("combat QoL feature");
    assert_eq!(combat_qol.requires, ["feature:eeex:mandatory-components"]);
}

#[test]
fn chapter_caps_652_and_the_soa_cap_651_are_alternatives_on_top_of_650() {
    // Alpha.13's TP2 refuses 651 with 652 installed and 652 with 651 installed; both
    // need 650. Both recipes encode that as a conflict in each direction.
    let run = "chriz-bg-modpack-campaign-xp-bg2";
    for directory in ["manifest", "recipes/curated-full-current"] {
        let manifest = Manifest::load(&recipe_root().join("..").join(directory)).unwrap();
        let baseline = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        assert_eq!(
            baseline.plan.components_for(run),
            Some(&[650, 652][..]),
            "{directory}"
        );
        for component in [651, 652] {
            let id = format!("feature:chriz-bg-modpack:component-{component}");
            let other = format!(
                "feature:chriz-bg-modpack:component-{}",
                651 + 652 - component
            );
            let feature = manifest
                .collection
                .features
                .iter()
                .find(|feature| feature.id == id)
                .unwrap_or_else(|| panic!("{directory}: missing {id}"));
            assert_eq!(feature.requires, ["feature:chriz-bg-modpack:component-650"]);
            assert_eq!(
                feature
                    .conflicts
                    .iter()
                    .map(|conflict| conflict.feature_id.as_str())
                    .collect::<Vec<_>>(),
                [other.as_str()],
                "{directory}: {id}"
            );
        }
        for (soa, chapters, expected) in [
            (true, false, vec![650, 651]),
            (false, true, vec![650, 652]),
            (false, false, vec![650]),
            (true, true, vec![650]),
        ] {
            let mut selection = baseline.normalized_selection.to_selection();
            selection.set_feature("feature:chriz-bg-modpack:component-650", true);
            selection.set_feature("feature:chriz-bg-modpack:component-651", soa);
            selection.set_feature("feature:chriz-bg-modpack:component-652", chapters);
            let result = evaluate(&manifest, &selection).unwrap();
            assert_eq!(
                result.plan.components_for(run).map(<[u32]>::to_vec),
                Some(expected),
                "{directory}: 651={soa} 652={chapters}"
            );
        }
        // Without 650 neither cap policy installs.
        let mut selection = baseline.normalized_selection.to_selection();
        selection.set_feature("feature:chriz-bg-modpack:component-650", false);
        selection.set_feature("feature:chriz-bg-modpack:component-652", true);
        let result = evaluate(&manifest, &selection).unwrap();
        assert_eq!(result.plan.components_for(run), None, "{directory}");
    }
}

#[test]
fn hexxat_choices_are_mutually_exclusive_and_shadowdancer_is_the_default() {
    let manifest = recipe();
    for component in [221, 222, 223] {
        let feature = manifest
            .collection
            .features
            .iter()
            .find(|feature| feature.id == format!("feature:chriz-bg-modpack:component-{component}"))
            .unwrap_or_else(|| panic!("missing Hexxat component {component}"));
        let conflicts = feature
            .conflicts
            .iter()
            .map(|conflict| conflict.feature_id.as_str())
            .collect::<Vec<_>>();
        assert_eq!(conflicts.len(), 3);
        for other in [221, 222, 223] {
            if component != other {
                assert!(conflicts
                    .contains(&format!("feature:chriz-bg-modpack:component-{other}").as_str()));
            }
        }
        assert!(conflicts.contains(&"feature:artisanskitpack-npc:component-7104"));
    }

    let artisan_hexxat = manifest
        .collection
        .features
        .iter()
        .find(|feature| feature.id == "feature:artisanskitpack-npc:component-7104")
        .expect("Artisan Hexxat option");
    assert_eq!(artisan_hexxat.decision, Decision::Optional);
    for component in [221, 222, 223] {
        assert!(artisan_hexxat.conflicts.iter().any(|conflict| {
            conflict.feature_id == format!("feature:chriz-bg-modpack:component-{component}")
        }));
    }

    let defaults = evaluate(&manifest, &Selection::defaults("windows")).unwrap();
    let artisan_control = defaults
        .view
        .control("feature:artisanskitpack-npc:component-7104")
        .expect("Artisan Hexxat control");
    assert!(!artisan_control.selected);
    assert!(!artisan_control.interactive);
    assert!(artisan_control
        .unavailable_reason
        .as_deref()
        .expect("active alternative reason")
        .contains("Shadowdancer"));

    let mut fighter_thief = Selection::defaults("windows");
    fighter_thief.set_feature("feature:chriz-bg-modpack:component-221", false);
    fighter_thief.set_feature("feature:chriz-bg-modpack:component-222", true);
    let evaluation = evaluate(&manifest, &fighter_thief).unwrap();
    let components = evaluation
        .plan
        .components_for("chriz-bg-modpack-pre-continuity-bg2")
        .expect("modpack companion run");
    assert!(!components.contains(&221));
    assert!(components.contains(&222));
    assert!(!components.contains(&223));

    let mut from_artisan = Selection::defaults("windows");
    from_artisan.set_feature("feature:chriz-bg-modpack:component-221", false);
    from_artisan.set_feature("feature:artisanskitpack-npc:component-7104", true);
    let artisan_evaluation = evaluate(&manifest, &from_artisan).unwrap();
    assert!(artisan_evaluation
        .plan
        .components_for("artisanskitpack-npc-bg2")
        .expect("Artisan NPC run")
        .contains(&7104));

    from_artisan.set_feature("feature:artisanskitpack-npc:component-7104", false);
    from_artisan.set_feature("feature:chriz-bg-modpack:component-221", true);
    let shadowdancer_evaluation = evaluate(&manifest, &from_artisan).unwrap();
    assert!(shadowdancer_evaluation
        .plan
        .components_for("chriz-bg-modpack-pre-continuity-bg2")
        .expect("modpack companion run")
        .contains(&221));
    assert!(!shadowdancer_evaluation
        .plan
        .components_for("artisanskitpack-npc-bg2")
        .expect("Artisan NPC run")
        .contains(&7104));

    let mut no_artisan = Selection::defaults("windows");
    no_artisan.set_feature("mod:artisanskitpack-npc", false);
    let no_artisan_evaluation = evaluate(&manifest, &no_artisan).unwrap();
    assert!(no_artisan_evaluation
        .plan
        .components_for("chriz-bg-modpack-pre-continuity-bg2")
        .expect("modpack run remains independent")
        .contains(&221));
}

#[test]
fn modpack_can_be_disabled_and_conditional_fixes_follow_their_dependencies() {
    let manifest = recipe();
    let mut defaults = Selection::defaults("windows");
    defaults.set_feature("mod:chriz-bg-modpack", false);
    assert_eq!(
        evaluate(&manifest, &defaults)
            .unwrap()
            .plan
            .components_for("chriz-bg-modpack-bg2"),
        None
    );

    let fade_fix = manifest
        .collection
        .features
        .iter()
        .find(|feature| feature.id == "feature:chriz-bg-modpack:component-110")
        .expect("Fade fix feature");
    assert!(fade_fix
        .conflicts
        .iter()
        .any(|conflict| conflict.feature_id == "feature:fade:component-2"));

    let yeslick_fix = manifest
        .collection
        .features
        .iter()
        .find(|feature| feature.id == "feature:chriz-bg-modpack:component-410")
        .expect("Yeslick/Keldorn fix feature");
    assert!(yeslick_fix
        .requires
        .iter()
        .any(|required| required == "feature:yeslicknpc:component-1"));
    assert!(yeslick_fix
        .requires
        .iter()
        .any(|required| required == "feature:stratagems:component-3540"));
    assert!(yeslick_fix
        .conflicts
        .iter()
        .any(|conflict| conflict.feature_id == "feature:stratagems:component-3541"));

    let mut alternate_dispel = Selection::defaults("windows");
    alternate_dispel.set_feature("mod:chriz-bg-modpack", true);
    alternate_dispel.set_feature("mod:fade", true);
    alternate_dispel.set_feature("feature:chriz-bg-modpack:component-110", true);
    alternate_dispel.set_feature("feature:yeslicknpc:component-1", true);
    alternate_dispel.set_feature("mod:stratagems", true);
    alternate_dispel.set_feature("feature:stratagems:component-3540", false);
    alternate_dispel.set_feature("feature:stratagems:component-3541", true);
    let evaluation = evaluate(&manifest, &alternate_dispel).unwrap();
    let components = evaluation
        .plan
        .components_for("chriz-bg-modpack-bg2")
        .expect("remaining selected modpack components");
    assert!(!components.contains(&410));
}

#[test]
fn story_xp_is_default_and_appearance_is_an_independent_optional_choice() {
    for directory in ["manifest", "recipes/curated-full-current"] {
        let manifest = Manifest::load(&recipe_root().join("..").join(directory)).unwrap();
        let baseline = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        let run = "chriz-bg-modpack-bg2";
        let components = baseline.plan.components_for(run).unwrap();
        assert!(components.contains(&611));
        assert!(!components.contains(&610));
        assert!(!components.contains(&630));
        for (old, story, expected) in [
            (true, false, vec![610]),
            (false, true, vec![611]),
            (false, false, vec![]),
            (true, true, vec![]),
        ] {
            let mut selection = baseline.normalized_selection.to_selection();
            selection.set_feature("feature:chriz-bg-modpack:component-610", old);
            selection.set_feature("feature:chriz-bg-modpack:component-611", story);
            let result = evaluate(&manifest, &selection).unwrap();
            let actual: Vec<_> = result
                .plan
                .components_for(run)
                .unwrap()
                .iter()
                .copied()
                .filter(|c| [610, 611].contains(c))
                .collect();
            assert_eq!(actual, expected);
        }
        let mut selection = baseline.normalized_selection.to_selection();
        selection.set_feature("feature:chriz-bg-modpack:component-630", true);
        // CIR handles cursed-item disguise removal headlessly in cir_setup.rs instead of a WeiDU component-570 conflict.
        let appearance = evaluate(&manifest, &selection).unwrap();
        assert!(appearance.plan.components_for(run).unwrap().contains(&630));
        assert!(appearance
            .plan
            .components_for("randomiser-bg2")
            .unwrap()
            .contains(&0));
        let root_log = bg_engine::weidu::log::parse_active_entries(
            "~SETUP-CHRIZ-BG-MODPACK.TP2~ #0 #630 // Hide Unidentified Item Appearance\n",
        )
        .unwrap();
        assert!(root_log
            .iter()
            .any(bg_engine::cir_setup::is_modpack_630_entry));
        let (_, template_body) = bg_engine::cir_setup::build_template_body(
            &serde_json::json!({
                "id": "eet-original",
                "items": "extended",
                "targets": "extended",
                "options": {}
            }),
            root_log
                .iter()
                .any(bg_engine::cir_setup::is_modpack_630_entry),
        )
        .unwrap();
        assert_eq!(
            template_body["options"]["cursed_disguise"],
            serde_json::Value::Bool(false)
        );
        assert!(
            appearance
                .view
                .control("feature:chriz-bg-modpack:component-611")
                .unwrap()
                .selected
        );
        selection.set_feature("mod:eeex", false);
        let without_eeex = evaluate(&manifest, &selection).unwrap();
        assert!(!without_eeex
            .plan
            .components_for(run)
            .unwrap()
            .iter()
            .any(|c| [610, 611, 630].contains(c)));
        assert!(evaluate_preset(&manifest, "chris-recommended", "linux").is_err());
        let positions = |id: &str| {
            manifest
                .collection
                .runs
                .iter()
                .position(|r| r.run_id == id)
                .unwrap()
        };
        for earlier in [
            "stratagems-bg2",
            "eet-end-bg2",
            "chriz-bg-rebalance-bg2",
            "chriz-sod-remix-bg2",
        ] {
            assert!(positions(earlier) < positions(run));
        }
        assert!(positions(run) < positions("randomiser-bg2"));
    }
}

#[test]
fn edwin_follows_the_selected_conversion_and_baeloth_remains_an_optional_late_choice() {
    for directory in ["manifest", "recipes/curated-full-current"] {
        let manifest = Manifest::load(&recipe_root().join("..").join(directory)).unwrap();
        let baseline = evaluate_preset(&manifest, "chris-recommended", "windows").unwrap();
        let edwin_run = "chriz-bg-modpack-edwin-bg2";
        let baeloth_run = "chriz-bg-modpack-baeloth-bg2";
        assert_eq!(baseline.plan.components_for(edwin_run), Some(&[236][..]));
        assert_eq!(baseline.plan.components_for(baeloth_run), Some(&[235][..]));

        let mut without_baeloth = baseline.normalized_selection.to_selection();
        without_baeloth.set_feature("feature:chriz-bg-modpack:component-235", false);
        let without_baeloth = evaluate(&manifest, &without_baeloth).unwrap();
        assert_eq!(without_baeloth.plan.components_for(baeloth_run), None);

        for disabled in [
            "feature:artisanskitpack-npc:component-5102",
            "mod:artisanskitpack-npc",
            "mod:chriz-bg-modpack",
        ] {
            let mut selection = baseline.normalized_selection.to_selection();
            selection.set_feature(disabled, false);
            selection.set_feature("feature:chriz-bg-modpack:component-236", true);
            let result = evaluate(&manifest, &selection).unwrap();
            assert_eq!(
                result.plan.components_for(edwin_run),
                None,
                "{directory}: {disabled}"
            );
        }

        let position = |run_id: &str| {
            manifest
                .collection
                .runs
                .iter()
                .position(|run| run.run_id == run_id)
                .unwrap()
        };
        assert_eq!(position("artisanskitpack-npc-bg2") + 1, position(edwin_run));
        assert!(position(edwin_run) < position("spell-rev-npc-spellbooks-bg2"));
        assert!(position("spell-rev-npc-spellbooks-bg2") < position(baeloth_run));
        assert!(position(baeloth_run) < position("buffbot-bg2"));
    }
}

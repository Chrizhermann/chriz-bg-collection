use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{Cursor, Write};
use std::path::PathBuf;

use bg_engine::updates::{
    classify_updates, diff_recipe_packages, ensure_change_coverage, load_release, RecipeChange,
    RecipeDifference, RecipeRelease, SaveApplicability, UpdateDisposition, Urgency,
};
use semver::Version;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

/// Subject kinds that `diff_recipe_packages` emits. A ledger cover of any other kind can
/// never match a recipe difference, so it covers nothing.
const DIFF_SUBJECT_KINDS: [&str; 5] = ["artifact", "feature", "game-profile", "input", "run"];

/// Covers of other kinds in ledgers that are already published. Those ledgers are history
/// and stay unchanged (#7); the entries are harmless, because coverage only requires every
/// real difference to be covered. No new ledger may add one.
const SHIPPED_DEAD_COVERS: [(&str, &str); 4] = [
    ("0.1.0-alpha.1", "release:initial"),
    ("0.1.0-alpha.12", "mod:chriz-sod-remix"),
    ("0.1.0-alpha.12", "release:customization-presentation"),
    ("0.1.0-alpha.13", "mod:chriz-bg-rebalance"),
];

/// Recorded semantic differences of released recipes, as `{version, from_commit,
/// to_commit, subjects}` objects in version order.
fn released_snapshots() -> Vec<serde_json::Value> {
    let snapshots: serde_json::Value = serde_json::from_str(include_str!(
        "fixtures/updates/released-recipe-differences.json"
    ))
    .unwrap();
    snapshots.as_array().unwrap().clone()
}

fn snapshot_differences(snapshot: &serde_json::Value) -> Vec<RecipeDifference> {
    snapshot["subjects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|subject| RecipeDifference {
            subject: subject.as_str().unwrap().to_owned(),
            cosmetic_only: false,
        })
        .collect()
}

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/updates")
        .join(name)
}

fn release(version: &str, supersedes: Option<&str>, app: &str) -> RecipeRelease {
    RecipeRelease {
        schema: 1,
        recipe_id: "chriz-bg-collection".to_owned(),
        version: version.to_owned(),
        published_at: "2026-09-04T00:00:00Z".to_owned(),
        minimum_app_version: app.to_owned(),
        supersedes: supersedes.map(str::to_owned),
        changes: vec![RecipeChange {
            id: format!("change-{}", version.replace('.', "-")),
            title: "A change".to_owned(),
            summary: "Authored guidance.".to_owned(),
            save_applicability: SaveApplicability::NextPlaythrough,
            urgency: Urgency::Informational,
            condition_note: None,
            covers: vec!["feature:example".to_owned()],
        }],
    }
}

fn zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Stored)
        .last_modified_time(zip::DateTime::default());
    for (name, bytes) in entries {
        writer.start_file(name, options).unwrap();
        writer.write_all(bytes).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

#[test]
fn loads_strict_ledger_with_all_authored_classifications() {
    let ledger = load_release(&fixture("v0.1.0-alpha.1.toml")).unwrap();
    assert_eq!(ledger.version, "0.1.0-alpha.1");
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.0-alpha.0"));
    assert_eq!(
        ledger
            .changes
            .iter()
            .map(|change| change.save_applicability)
            .collect::<BTreeSet<_>>(),
        BTreeSet::from([
            SaveApplicability::CurrentSave,
            SaveApplicability::BeforeNpcJoin,
            SaveApplicability::BeforeAreaVisit,
            SaveApplicability::BeforeEvent,
            SaveApplicability::NextPlaythrough,
            SaveApplicability::NewGameOnly,
            SaveApplicability::Unknown,
        ])
    );
}

#[test]
fn ledger_errors_name_path_and_reject_unknown_fields_values_and_duplicates() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("bad.toml");
    let valid = fs::read_to_string(fixture("v0.1.0-alpha.1.toml")).unwrap();
    for broken in [
        format!("{valid}\nunknown_field = true\n"),
        valid.replace("current-save", "invented"),
        valid.replace("id = \"before-npc\"", "id = \"current\""),
    ] {
        fs::write(&path, broken).unwrap();
        let error = load_release(&path).unwrap_err().to_string();
        assert!(error.contains(path.to_str().unwrap()), "{error}");
    }
}

#[test]
fn classifier_preserves_urgency_and_handles_deferred_current_unknown_and_app_prerequisite() {
    let mut next = release("0.1.0-alpha.1", Some("0.1.0-alpha.0"), "0.1.0");
    next.changes[0].urgency = Urgency::Critical;
    assert_eq!(
        classify_updates("0.1.0-alpha.0", "0.1.0", &[next.clone()])
            .unwrap()
            .disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    for (applicability, expected) in [
        (
            SaveApplicability::CurrentSave,
            UpdateDisposition::MayAffectCurrentPlaythrough,
        ),
        (
            SaveApplicability::BeforeNpcJoin,
            UpdateDisposition::MayAffectCurrentPlaythrough,
        ),
        (
            SaveApplicability::BeforeAreaVisit,
            UpdateDisposition::MayAffectCurrentPlaythrough,
        ),
        (
            SaveApplicability::BeforeEvent,
            UpdateDisposition::MayAffectCurrentPlaythrough,
        ),
        (
            SaveApplicability::Unknown,
            UpdateDisposition::UnknownApplicability,
        ),
    ] {
        next.changes[0].save_applicability = applicability;
        next.changes[0].condition_note = applicability
            .needs_guidance_for_test()
            .then(|| "Applies only before the named condition.".to_owned());
        assert_eq!(
            classify_updates("0.1.0-alpha.0", "0.1.0", &[next.clone()])
                .unwrap()
                .disposition,
            expected
        );
    }
    next.minimum_app_version = "0.2.0".to_owned();
    let result = classify_updates("0.1.0-alpha.0", "0.1.0", &[next]).unwrap();
    assert_eq!(result.disposition, UpdateDisposition::AppUpdateRequired);
    assert_eq!(result.minimum_app_version.as_deref(), Some("0.2.0"));
    assert_eq!(result.changes[0].urgency, Urgency::Critical);
}

trait ApplicabilityTestExt {
    fn needs_guidance_for_test(self) -> bool;
}

impl ApplicabilityTestExt for SaveApplicability {
    fn needs_guidance_for_test(self) -> bool {
        matches!(
            self,
            Self::BeforeNpcJoin | Self::BeforeAreaVisit | Self::BeforeEvent
        )
    }
}

#[test]
fn skipped_releases_accumulate_in_chain_order_and_reject_broken_or_duplicate_chains() {
    let first = release("0.1.0-alpha.1", Some("0.1.0-alpha.0"), "0.1.0");
    let second = release("0.1.0-alpha.2", Some("0.1.0-alpha.1"), "0.1.0");
    let result =
        classify_updates("0.1.0-alpha.0", "0.1.0", &[second.clone(), first.clone()]).unwrap();
    assert_eq!(result.changes[0].id, first.changes[0].id);
    assert_eq!(result.changes[1].id, second.changes[0].id);

    let broken = release("0.1.0-alpha.3", Some("0.1.0-alpha.0"), "0.1.0");
    assert!(classify_updates("0.1.0-alpha.1", "0.1.0", &[broken])
        .unwrap_err()
        .to_string()
        .contains("supersedes"));
    let mut duplicate = second;
    duplicate.changes[0].id = first.changes[0].id.clone();
    assert!(classify_updates("0.1.0-alpha.0", "0.1.0", &[first, duplicate]).is_err());
}

#[test]
fn semantic_diff_and_coverage_include_features_artifacts_runs_inputs_and_game_profiles() {
    let before_collection = b"schema=2\ngame_build='2.7'\n[[runs]]\nrun_id='r'\nmod_id='m'\nphase='main'\ncomponents=[0]\nargs=[]\n[[features]]\nid='f'\ntitle='Old'\ndescription='Same'\ncategory='rules'\ndecision='default'\nreadiness='ready'\ninputs=[{kind='boolean',id='i',default=false}]\n";
    let after_collection = b"schema=2\ngame_build='2.7'\n[[runs]]\nrun_id='r'\nmod_id='m'\nphase='main'\ncomponents=[0,1]\nargs=[]\n[[features]]\nid='f'\ntitle='New'\ndescription='Same'\ncategory='rules'\ndecision='default'\nreadiness='ready'\ninputs=[{kind='boolean',id='i',default=true}]\n";
    let before = zip(&[
        ("collection.toml", before_collection),
        ("artifacts/a.toml", b"id='a'\nversion='1'\n"),
        ("game-builds/steam.toml", b"build='1'\n"),
    ]);
    let after = zip(&[
        ("collection.toml", after_collection),
        ("artifacts/a.toml", b"id='a'\nversion='2'\n"),
        ("game-builds/steam.toml", b"build='2'\n"),
    ]);
    let differences = diff_recipe_packages(&before, &after).unwrap();
    assert_eq!(
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>(),
        BTreeSet::from([
            "artifact:a",
            "feature:f",
            "game-profile:steam.toml",
            "input:f/i",
            "run:r",
        ])
    );
    assert!(differences
        .iter()
        .find(|difference| difference.subject == "feature:f")
        .is_some_and(|difference| difference.cosmetic_only));
    // This payload pair changes every kind of address, so a new kind fails here until
    // DIFF_SUBJECT_KINDS, which the ledger cover check uses, names it too.
    assert_eq!(
        differences
            .iter()
            .map(|difference| difference.subject.split_once(':').unwrap().0)
            .collect::<BTreeSet<_>>(),
        BTreeSet::from(DIFF_SUBJECT_KINDS)
    );

    let mut ledger = release("0.1.0-alpha.1", Some("0.1.0-alpha.0"), "0.1.0");
    ledger.changes[0].covers = differences
        .iter()
        .take(4)
        .map(|difference| difference.subject.clone())
        .collect();
    assert!(ensure_change_coverage(&differences, &ledger).is_err());
    ledger.changes[0].covers = differences
        .iter()
        .map(|difference| difference.subject.clone())
        .collect();
    ensure_change_coverage(&differences, &ledger).unwrap();
}

#[test]
fn no_later_releases_is_up_to_date() {
    let result = classify_updates("0.1.0-alpha.1", "0.1.0", &[]).unwrap();
    assert_eq!(result.disposition, UpdateDisposition::UpToDate);
    assert!(result.changes.is_empty());
}

#[test]
fn alpha14_ledger_covers_armor_and_bardic_update_addresses() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let ledger = load_release(
        &root.join("recipes/curated-full-current/releases/v0.1.0-alpha.14/ledger.toml"),
    )
    .unwrap();
    // Artifact replacement reports both the removed and added identities. The
    // feature diff prefixes the authored ID, which itself starts with feature:.
    let differences = [
        "artifact:klatu-tweaks-1.7.4",
        "run:klatu-armor-thieving-bg2",
        "feature:feature:klatu:component-2150",
        "artifact:bardicwonders-v2.9c-balance.3",
        "artifact:bardicwonders-v2.9c-balance.4",
    ]
    .into_iter()
    .map(|subject| RecipeDifference {
        subject: subject.to_owned(),
        cosmetic_only: false,
    })
    .collect::<Vec<_>>();
    ensure_change_coverage(&differences, &ledger).unwrap();
}

#[test]
fn alpha18_records_emotion_default_and_stronghold_selection_fix_for_new_installs() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let ledger = load_release(
        &root.join("recipes/curated-full-current/releases/v0.1.0-alpha.18/ledger.toml"),
    )
    .unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.0-alpha.18/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.0-alpha.18");
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.0-alpha.17"));
    assert_eq!(ledger.minimum_app_version, "0.1.0-alpha.19");
    assert_eq!(ledger.changes.len(), 12);
    let change = &ledger.changes[0];
    assert_eq!(change.id, "emotion-courage-hope-exclusive-default");
    assert_eq!(
        change.save_applicability,
        SaveApplicability::NextPlaythrough
    );
    assert_eq!(change.urgency, Urgency::Recommended);
    let differences = [
        "artifact:chriz-bg-rebalance-0.4.0",
        "artifact:chriz-bg-rebalance-0.6.0",
        "run:chriz-bg-rebalance-bg2",
        "feature:feature:chriz-bg-rebalance:component-301",
    ]
    .into_iter()
    .map(|subject| RecipeDifference {
        subject: subject.to_owned(),
        cosmetic_only: false,
    })
    .collect::<Vec<_>>();
    ensure_change_coverage(&differences, &ledger).unwrap();
    let strongholds = &ledger.changes[1];
    assert_eq!(strongholds.id, "stronghold-selection-exclusions");
    assert_eq!(
        strongholds.save_applicability,
        SaveApplicability::NextPlaythrough
    );
    assert_eq!(strongholds.urgency, Urgency::Recommended);
    let subjects = [1160, 1161]
        .into_iter()
        .chain(1340..=1347)
        .map(|n| format!("feature:feature:cdtweaks:component-{n}"))
        .collect::<Vec<_>>();
    assert_eq!(strongholds.covers, subjects);
    let dependencies = &ledger.changes[2];
    assert_eq!(dependencies.id, "custom-selection-core-dependencies");
    assert_eq!(
        dependencies.save_applicability,
        SaveApplicability::NextPlaythrough
    );
    assert_eq!(dependencies.urgency, Urgency::Recommended);
    let mut dependency_subjects = vec!["feature:mod:stratagems".to_owned()];
    for n in [20, 30, 40, 50, 60, 70]
        .into_iter()
        .flat_map(|start| start..start + 5)
        .chain([110, 112, 113, 114, 131, 241])
    {
        dependency_subjects.push(format!("feature:feature:bg1npc:component-{n}"));
    }
    assert_eq!(dependencies.covers, dependency_subjects);
    for (index, id, subjects) in [
        (
            3,
            "artisan-chriz-1-6-refresh",
            vec![
                "artifact:artisans-kitpack-chriz-v1.5.0",
                "artifact:artisans-kitpack-chriz-v1.6.0",
                "feature:feature:artisanskitpack-tweak:component-20101",
            ],
        ),
        (
            4,
            "bardic-balance-6-refresh",
            vec![
                "artifact:bardicwonders-v2.9c-balance.5",
                "artifact:bardicwonders-v2.9c-balance.6",
            ],
        ),
        (
            5,
            "sod-remix-0-6-12-refresh",
            vec![
                "artifact:chriz-sod-remix-0.6.11",
                "artifact:chriz-sod-remix-0.6.12",
            ],
        ),
        (
            6,
            "buffbot-1-9-0-refresh",
            vec!["artifact:buffbot-1.8.4-alpha", "artifact:buffbot-1.9.0"],
        ),
    ] {
        let change = &ledger.changes[index];
        assert_eq!(change.id, id);
        assert_eq!(
            change.save_applicability,
            SaveApplicability::NextPlaythrough
        );
        assert_eq!(change.urgency, Urgency::Recommended);
        assert_eq!(change.covers, subjects);
        let differences = subjects
            .into_iter()
            .map(|subject| RecipeDifference {
                subject: subject.to_owned(),
                cosmetic_only: false,
            })
            .collect::<Vec<_>>();
        ensure_change_coverage(&differences, &ledger).unwrap();
    }
    let differences = subjects
        .into_iter()
        .map(|subject| RecipeDifference {
            subject,
            cosmetic_only: false,
        })
        .collect::<Vec<_>>();
    ensure_change_coverage(&differences, &ledger).unwrap();
    let summary = classify_updates("0.1.0-alpha.17", "0.1.0-alpha.19", &[ledger]).unwrap();
    assert_eq!(
        summary.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
}

#[test]
fn alpha20_requires_the_feature_group_app_and_waits_for_the_next_playthrough() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let ledger = load_release(
        &root.join("recipes/curated-full-current/releases/v0.1.0-alpha.20/ledger.toml"),
    )
    .unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.0-alpha.20/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.0-alpha.19"));
    // The recipe adds [[feature_groups]] (Challenge Mode), which alpha.19 apps cannot read.
    let old_app = classify_updates(
        "0.1.0-alpha.19",
        "0.1.0-alpha.19",
        std::slice::from_ref(&ledger),
    )
    .unwrap();
    assert_eq!(old_app.disposition, UpdateDisposition::AppUpdateRequired);
    assert_eq!(
        old_app.minimum_app_version.as_deref(),
        Some("0.1.0-alpha.20")
    );
    let new_app = classify_updates("0.1.0-alpha.19", "0.1.0-alpha.20", &[ledger]).unwrap();
    assert_eq!(new_app.latest_version.as_deref(), Some("0.1.0-alpha.20"));
    assert_eq!(
        new_app.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
}

#[test]
fn release_0_1_0_supersedes_alpha20_requires_the_0_1_0_app_and_waits_for_the_next_playthrough() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.0/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.0/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.0");
    assert_eq!(ledger.published_at, "2026-11-02T00:00:00Z");
    // The bundled recipe moved on to 0.1.1 (November 3); 0.1.0's ledger stays as published.
    // Alpha.21 was an app-only release that shipped the alpha.20 recipe, and the release
    // prepared as alpha.22 became 0.1.0 (Christopher, 2026-11-01) before publication.
    assert!(!curated.join("releases/v0.1.0-alpha.21").exists());
    assert!(!curated.join("releases/v0.1.0-alpha.22").exists());
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.0-alpha.20"));

    // The alpha.21 app cannot use this recipe: its engine rejects Challenge Mode's
    // `variants` and the `config_files` of Tweaks Anthology 3347, and without them its
    // public-alpha validation reports the quest mods' defaults as omitted. 0.1.0 orders
    // after every 0.1.0 pre-release, so alpha apps see it as newer.
    let old_app = classify_updates(
        "0.1.0-alpha.20",
        "0.1.0-alpha.21",
        std::slice::from_ref(&ledger),
    )
    .unwrap();
    assert_eq!(old_app.disposition, UpdateDisposition::AppUpdateRequired);
    assert_eq!(old_app.minimum_app_version.as_deref(), Some("0.1.0"));
    let new_app =
        classify_updates("0.1.0-alpha.20", "0.1.0", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(new_app.latest_version.as_deref(), Some("0.1.0"));
    assert_eq!(
        new_app.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(new_app.changes, ledger.changes);
    // Everything in this release is install-time content for new installations.
    assert!(ledger
        .changes
        .iter()
        .all(|change| change.save_applicability == SaveApplicability::NextPlaythrough));

    // An alpha.19 installation that skipped alpha.20 gets both releases once, in order.
    let alpha20 = load_release(&curated.join("releases/v0.1.0-alpha.20/ledger.toml")).unwrap();
    let skipped = classify_updates(
        "0.1.0-alpha.19",
        "0.1.0",
        &[ledger.clone(), alpha20.clone()],
    )
    .unwrap();
    assert_eq!(skipped.latest_version.as_deref(), Some("0.1.0"));
    assert_eq!(
        skipped.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(
        skipped.changes,
        [alpha20.changes, ledger.changes.clone()].concat()
    );

    // The ledger covers the recorded alpha.20 -> 0.1.0 differences and nothing else.
    // They were taken from payloads that chriz-bg-author package-recipe built from the
    // recipe trees of both commits; e0b5116 is the recipe that app alpha.20 and alpha.21
    // shipped. Renaming the release changed only release.json and the ledger, which the
    // recipe diff does not compare. The November 2 pins of Artisan's Kitpack chriz.6 and
    // BG Rebalance v0.8.9 (9bb496a) add their two artifacts.
    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.0")
        .expect("the 0.1.0 differences are recorded");
    assert_eq!(snapshot["from_commit"], "e0b5116");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 233);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_1_supersedes_0_1_0_with_bg1npc_optional_and_marek_s_dagger() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.1/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.1/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.1");
    assert_eq!(ledger.published_at, "2026-11-03T00:00:00Z");
    // The bundled recipe moved on to 0.1.2 (November 9); 0.1.1's ledger stays as published.
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.0"));
    // Nothing in this recipe needs a newer app than 0.1.0.
    assert_eq!(ledger.minimum_app_version, "0.1.0");

    // A 0.1.0 installation gets the change for its next playthrough, without an app
    // update; an alpha.20 installation gets 0.1.0 and 0.1.1 once each, in order.
    let current = classify_updates("0.1.0", "0.1.0", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.1"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    let v010 = load_release(&curated.join("releases/v0.1.0/ledger.toml")).unwrap();
    let skipped =
        classify_updates("0.1.0-alpha.20", "0.1.0", &[ledger.clone(), v010.clone()]).unwrap();
    assert_eq!(skipped.latest_version.as_deref(), Some("0.1.1"));
    assert_eq!(
        skipped.changes,
        [v010.changes, ledger.changes.clone()].concat()
    );

    // Since the recipe that 0.1.0 shipped, BG1 NPC Project left the defaults and Modpack
    // alpha.15 adds Marek's Boomerang Dagger 670 as a default (Christopher, 2026-11-03):
    // that mod feature's decision, the new Modpack artifact, the 670 feature and the main
    // post-EET_end Modpack run. The differences were taken from payloads that
    // chriz-bg-author package-recipe built from the curated trees of 9bb496a (and of the
    // 0.1.0 build source 50a4239, with the same result) and fa0edd6.
    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.1")
        .expect("the 0.1.1 differences are recorded");
    assert_eq!(snapshot["from_commit"], "9bb496a");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 4);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        BTreeSet::from([
            "artifact:chriz-bg-modpack-0.2.0-alpha.15",
            "feature:feature:chriz-bg-modpack:component-670",
            "feature:mod:bg1npc",
            "run:chriz-bg-modpack-bg2",
        ])
    );
    let dagger = ledger
        .changes
        .iter()
        .find(|change| change.id == "modpack-marek-boomerang-dagger")
        .expect("the 0.1.1 ledger names Marek's dagger");
    assert_eq!(dagger.title, "Marek carries the Boomerang Dagger +2");
}

#[test]
fn release_0_1_2_supersedes_0_1_1_requires_the_0_1_2_app_and_waits_for_the_next_playthrough() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.2/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.2/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.2");
    assert_eq!(ledger.published_at, "2026-11-10T00:00:00Z");
    // The bundled recipe moved on to 0.1.3 (November 16); 0.1.2's ledger stays as published.
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.1"));

    // The 0.1.1 app cannot use this recipe: its engine rejects the features'
    // `core_components` and the collection's `[[component_needs]]`, which the failed-component
    // question reads (PR 114).
    assert_eq!(ledger.minimum_app_version, "0.1.2");
    let old_app = classify_updates("0.1.1", "0.1.1", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(old_app.disposition, UpdateDisposition::AppUpdateRequired);
    assert_eq!(old_app.minimum_app_version.as_deref(), Some("0.1.2"));
    let new_app = classify_updates("0.1.1", "0.1.2", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(new_app.latest_version.as_deref(), Some("0.1.2"));
    assert_eq!(
        new_app.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(new_app.changes, ledger.changes);
    // Everything in this release is install-time content for new installations; a game in
    // progress gets BuffBot through its own update card, not through this ledger.
    assert!(ledger
        .changes
        .iter()
        .all(|change| change.save_applicability == SaveApplicability::NextPlaythrough));

    // A 0.1.0 installation that skipped 0.1.1 gets both releases once, in order.
    let v011 = load_release(&curated.join("releases/v0.1.1/ledger.toml")).unwrap();
    let skipped = classify_updates("0.1.0", "0.1.2", &[ledger.clone(), v011.clone()]).unwrap();
    assert_eq!(skipped.latest_version.as_deref(), Some("0.1.2"));
    assert_eq!(
        skipped.changes,
        [v011.changes, ledger.changes.clone()].concat()
    );

    // The differences since the recipe that 0.1.1 shipped (f855441, whose curated tree differs
    // from fa0edd6 only in the 0.1.1 ledger, which the recipe diff does not compare) up to
    // c95db24, the source of the 0.1.2 candidate lab, from which the recipe did not change:
    // the pins of BuffBot v1.16.1, BG Rebalance v0.8.11, Chriz BG Modpack alpha.16, SoD Remix
    // v0.6.17 and the voicepacks v1.2.0 (the artifact records of BuffBot v1.16.0 and BG
    // Rebalance v0.8.10 stay as history), rolled HP in Recommended and the `core_components`
    // of the failed-component question. They were taken from payloads that chriz-bg-author
    // package-recipe built from the curated trees of fa0edd6 (and of f855441, with the same
    // result) and 291cc82, using diff_recipe_packages.
    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.2")
        .expect("the 0.1.2 differences are recorded");
    assert_eq!(snapshot["from_commit"], "fa0edd6");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 35);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_3_supersedes_0_1_2_with_chriz_overhead_text_for_the_next_playthrough() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.3/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.3/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.3");
    assert_eq!(ledger.published_at, "2026-11-16T00:00:00Z");
    // The bundled recipe moved on to 0.1.4 (November 18); 0.1.3's ledger stays as published.
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.2"));
    assert_eq!(ledger.minimum_app_version, "0.1.2");

    let current = classify_updates("0.1.2", "0.1.2", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.3"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert!(ledger
        .changes
        .iter()
        .all(|change| change.save_applicability == SaveApplicability::NextPlaythrough));

    let v012 = load_release(&curated.join("releases/v0.1.2/ledger.toml")).unwrap();
    let skipped = classify_updates("0.1.1", "0.1.2", &[ledger.clone(), v012.clone()]).unwrap();
    assert_eq!(skipped.latest_version.as_deref(), Some("0.1.3"));
    assert_eq!(
        skipped.changes,
        [v012.changes, ledger.changes.clone()].concat()
    );

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.3")
        .expect("the 0.1.3 differences are recorded");
    assert_eq!(snapshot["from_commit"], "c95db24");
    assert_eq!(snapshot["to_commit"], "bc5fc11");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 3);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_4_supersedes_0_1_3_with_save_rest_fixes_round_clock_and_buffbot_for_the_next_playthrough(
) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.4/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.4/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.4");
    assert_eq!(ledger.published_at, "2026-11-18T00:00:00Z");
    // The bundled recipe moved on to 0.1.5 (November 29); 0.1.4's ledger stays as published.
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.3"));
    assert_eq!(ledger.minimum_app_version, "0.1.2");

    let current = classify_updates("0.1.3", "0.1.2", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.4"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 3);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::NextPlaythrough
            && change.urgency == Urgency::Informational
    }));

    let v013 = load_release(&curated.join("releases/v0.1.3/ledger.toml")).unwrap();
    let skipped = classify_updates("0.1.2", "0.1.2", &[ledger.clone(), v013.clone()]).unwrap();
    assert_eq!(skipped.latest_version.as_deref(), Some("0.1.4"));
    assert_eq!(
        skipped.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(
        skipped.changes,
        [v013.changes, ledger.changes.clone()].concat()
    );

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.4")
        .expect("the 0.1.4 differences are recorded");
    assert_eq!(snapshot["from_commit"], "bc5fc11");
    assert_eq!(snapshot["to_commit"], "d9585d0");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 7);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_5_supersedes_0_1_4_with_modpack_rebalance_kitpack_and_multiplayer_for_the_next_playthrough(
) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.5/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.5/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.5");
    assert_eq!(ledger.published_at, "2026-11-29T00:00:00Z");
    // The bundled recipe moved on to 0.1.6 (December 2); 0.1.5's ledger stays as published.
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.4"));
    assert_eq!(ledger.minimum_app_version, "0.1.2");

    let current = classify_updates("0.1.4", "0.1.2", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.5"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 4);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::NextPlaythrough
            && change.urgency == Urgency::Informational
    }));

    let v014 = load_release(&curated.join("releases/v0.1.4/ledger.toml")).unwrap();
    let skipped = classify_updates("0.1.3", "0.1.2", &[ledger.clone(), v014.clone()]).unwrap();
    assert_eq!(skipped.latest_version.as_deref(), Some("0.1.5"));
    assert_eq!(
        skipped.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(
        skipped.changes,
        [v014.changes, ledger.changes.clone()].concat()
    );

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.5")
        .expect("the 0.1.5 differences are recorded");
    assert_eq!(snapshot["from_commit"], "d9585d0");
    assert_eq!(snapshot["to_commit"], "b83d6af");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 26);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_6_supersedes_0_1_5_with_modpack_701_702_dragonspear_and_rebalance_303() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.6/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.6/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.6");
    assert_eq!(ledger.published_at, "2026-12-02T00:00:00Z");
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.5"));
    assert_eq!(ledger.minimum_app_version, "0.1.2");

    let current = classify_updates("0.1.5", "0.1.2", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.6"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 2);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::NextPlaythrough
            && change.urgency == Urgency::Informational
    }));

    let v015 = load_release(&curated.join("releases/v0.1.5/ledger.toml")).unwrap();
    let skipped = classify_updates("0.1.4", "0.1.2", &[ledger.clone(), v015.clone()]).unwrap();
    assert_eq!(skipped.latest_version.as_deref(), Some("0.1.6"));
    assert_eq!(
        skipped.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(
        skipped.changes,
        [v015.changes.clone(), ledger.changes.clone()].concat()
    );

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.6")
        .expect("the 0.1.6 differences are recorded");
    assert_eq!(snapshot["from_commit"], "b83d6af");
    assert_eq!(snapshot["to_commit"], "ddfbd17");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 10);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_7_supersedes_0_1_6_with_modpack_703_spell_audio_leveling() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.7/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.7/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.7");
    assert_eq!(ledger.published_at, "2026-12-02T00:00:00Z");
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.6"));
    assert_eq!(ledger.minimum_app_version, "0.1.2");

    let current = classify_updates("0.1.6", "0.1.2", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.7"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 1);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::NextPlaythrough
            && change.urgency == Urgency::Informational
    }));

    let v016 = load_release(&curated.join("releases/v0.1.6/ledger.toml")).unwrap();
    let skipped = classify_updates("0.1.5", "0.1.2", &[ledger.clone(), v016.clone()]).unwrap();
    assert_eq!(skipped.latest_version.as_deref(), Some("0.1.7"));
    assert_eq!(
        skipped.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(
        skipped.changes,
        [v016.changes, ledger.changes.clone()].concat()
    );

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.7")
        .expect("the 0.1.7 differences are recorded");
    assert_eq!(snapshot["from_commit"], "ddfbd17");
    assert_eq!(snapshot["to_commit"], "fc086ed");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 3);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_8_supersedes_0_1_7_with_modpack_704_combat_targeting_qol() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.8/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.8/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.8");
    assert_eq!(ledger.published_at, "2026-12-02T09:00:00Z");
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.7"));
    assert_eq!(ledger.minimum_app_version, "0.1.2");

    let current = classify_updates("0.1.7", "0.1.2", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.8"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 1);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::NextPlaythrough
            && change.urgency == Urgency::Informational
    }));

    let v017 = load_release(&curated.join("releases/v0.1.7/ledger.toml")).unwrap();
    let skipped = classify_updates("0.1.6", "0.1.2", &[ledger.clone(), v017.clone()]).unwrap();
    assert_eq!(skipped.latest_version.as_deref(), Some("0.1.8"));
    assert_eq!(
        skipped.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(
        skipped.changes,
        [v017.changes, ledger.changes.clone()].concat()
    );

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.8")
        .expect("the 0.1.8 differences are recorded");
    assert_eq!(snapshot["from_commit"], "fc086ed");
    assert_eq!(snapshot["to_commit"], "e96e6ec");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 3);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_9_supersedes_0_1_8_with_chriz_object_pool() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.9/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.9/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.9");
    assert_eq!(ledger.published_at, "2026-12-04T12:00:00Z");
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.8"));
    assert_eq!(ledger.minimum_app_version, "0.1.2");

    let current = classify_updates("0.1.8", "0.1.2", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.9"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 1);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::NextPlaythrough
            && change.urgency == Urgency::Informational
    }));

    let v018 = load_release(&curated.join("releases/v0.1.8/ledger.toml")).unwrap();
    let skipped = classify_updates("0.1.7", "0.1.2", &[ledger.clone(), v018.clone()]).unwrap();
    assert_eq!(skipped.latest_version.as_deref(), Some("0.1.9"));
    assert_eq!(
        skipped.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(
        skipped.changes,
        [v018.changes, ledger.changes.clone()].concat()
    );

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.9")
        .expect("the 0.1.9 differences are recorded");
    assert_eq!(snapshot["from_commit"], "e96e6ec");
    assert_eq!(snapshot["to_commit"], "9158624");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 3);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_10_supersedes_0_1_9_with_rebalance_0_8_15_wave1() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.10/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.10/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.10");
    assert_eq!(ledger.published_at, "2026-12-04T16:00:00Z");
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.9"));
    assert_eq!(ledger.minimum_app_version, "0.1.2");

    let current = classify_updates("0.1.9", "0.1.2", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.10"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 1);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::NextPlaythrough
            && change.urgency == Urgency::Informational
    }));

    let v019 = load_release(&curated.join("releases/v0.1.9/ledger.toml")).unwrap();
    let skipped = classify_updates("0.1.8", "0.1.2", &[ledger.clone(), v019.clone()]).unwrap();
    assert_eq!(skipped.latest_version.as_deref(), Some("0.1.10"));
    assert_eq!(
        skipped.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(
        skipped.changes,
        [v019.changes, ledger.changes.clone()].concat()
    );

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.10")
        .expect("the 0.1.10 differences are recorded");
    assert_eq!(snapshot["from_commit"], "9158624");
    assert_eq!(snapshot["to_commit"], "ce8e21a");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 10);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_11_supersedes_0_1_10_with_modpack_alpha29_chr_prologue_fix() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.11/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.11/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.11");
    assert_eq!(ledger.published_at, "2026-12-06T00:00:00Z");
    assert!(bg_engine::cli::recipe_release_version(&curated)
        .unwrap()
        .is_some());
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.10"));
    assert_eq!(ledger.minimum_app_version, "0.1.2");

    let current = classify_updates("0.1.10", "0.1.2", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.11"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 1);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::NextPlaythrough
            && change.urgency == Urgency::Informational
    }));

    let v0110 = load_release(&curated.join("releases/v0.1.10/ledger.toml")).unwrap();
    let skipped = classify_updates("0.1.9", "0.1.2", &[ledger.clone(), v0110.clone()]).unwrap();
    assert_eq!(skipped.latest_version.as_deref(), Some("0.1.11"));
    assert_eq!(
        skipped.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(
        skipped.changes,
        [v0110.changes, ledger.changes.clone()].concat()
    );

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.11")
        .expect("the 0.1.11 differences are recorded");
    assert_eq!(snapshot["from_commit"], "ce8e21a");
    assert_eq!(snapshot["to_commit"], "42d3f19");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 1);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_12_supersedes_0_1_11_with_fps_audit_and_ui_throttle() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.12/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.12/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.12");
    assert_eq!(ledger.published_at, "2026-12-09T01:00:00Z");
    assert!(matches!(
        bg_engine::cli::recipe_release_version(&curated)
            .unwrap()
            .as_deref(),
        Some(
            "0.1.12"
                | "0.1.13"
                | "0.1.14"
                | "0.1.15"
                | "0.1.16"
                | "0.1.17"
                | "0.1.18"
                | "0.1.19"
                | "0.1.20"
                | "0.1.21"
                | "0.1.22"
                | "0.1.23"
                | "0.1.24"
                | "0.1.25"
                | "0.1.26"
                | "0.1.27"
                | "0.1.28"
                | "0.1.29"
                | "0.1.30"
                | "0.1.31"
                | "0.1.32"
                | "0.1.33"
                | "0.1.34"
                | "0.1.35"
                | "0.1.36"
        )
    ));
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.11"));
    assert_eq!(ledger.minimum_app_version, "0.1.2");

    let current = classify_updates("0.1.11", "0.1.2", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.12"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 1);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::NextPlaythrough
            && change.urgency == Urgency::Informational
    }));

    let v0111 = load_release(&curated.join("releases/v0.1.11/ledger.toml")).unwrap();
    let skipped = classify_updates("0.1.10", "0.1.2", &[ledger.clone(), v0111.clone()]).unwrap();
    assert_eq!(skipped.latest_version.as_deref(), Some("0.1.12"));
    assert_eq!(
        skipped.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(
        skipped.changes,
        [v0111.changes, ledger.changes.clone()].concat()
    );

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.12")
        .expect("the 0.1.12 differences are recorded");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 5);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_13_supersedes_0_1_12_with_store_ui_and_sod_remix() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.13/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.13/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.13");
    assert_eq!(ledger.published_at, "2026-12-10T00:00:00Z");
    assert!(matches!(
        bg_engine::cli::recipe_release_version(&curated)
            .unwrap()
            .as_deref(),
        Some(
            "0.1.13"
                | "0.1.14"
                | "0.1.15"
                | "0.1.16"
                | "0.1.17"
                | "0.1.18"
                | "0.1.19"
                | "0.1.20"
                | "0.1.21"
                | "0.1.22"
                | "0.1.23"
                | "0.1.24"
                | "0.1.25"
                | "0.1.26"
                | "0.1.27"
                | "0.1.28"
                | "0.1.29"
                | "0.1.30"
                | "0.1.31"
                | "0.1.32"
                | "0.1.33"
                | "0.1.34"
                | "0.1.35"
                | "0.1.36"
        )
    ));
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.12"));
    assert_eq!(ledger.minimum_app_version, "0.1.2");

    let current = classify_updates("0.1.12", "0.1.2", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.13"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 1);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::NextPlaythrough
            && change.urgency == Urgency::Informational
    }));

    let v0112 = load_release(&curated.join("releases/v0.1.12/ledger.toml")).unwrap();
    let skipped = classify_updates("0.1.11", "0.1.2", &[ledger.clone(), v0112.clone()]).unwrap();
    assert_eq!(skipped.latest_version.as_deref(), Some("0.1.13"));
    assert_eq!(
        skipped.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(
        skipped.changes,
        [v0112.changes, ledger.changes.clone()].concat()
    );

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.13")
        .expect("the 0.1.13 differences are recorded");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 2);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_14_supersedes_0_1_13_with_buffbot_1_17_0() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.14/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.14/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.14");
    assert_eq!(ledger.published_at, "2026-12-10T12:00:00Z");
    assert!(matches!(
        bg_engine::cli::recipe_release_version(&curated)
            .unwrap()
            .as_deref(),
        Some(
            "0.1.14"
                | "0.1.15"
                | "0.1.16"
                | "0.1.17"
                | "0.1.18"
                | "0.1.19"
                | "0.1.20"
                | "0.1.21"
                | "0.1.22"
                | "0.1.23"
                | "0.1.24"
                | "0.1.25"
                | "0.1.26"
                | "0.1.27"
                | "0.1.28"
                | "0.1.29"
                | "0.1.30"
                | "0.1.31"
                | "0.1.32"
                | "0.1.33"
                | "0.1.34"
                | "0.1.35"
                | "0.1.36"
        )
    ));
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.13"));
    assert_eq!(ledger.minimum_app_version, "0.1.2");

    let current = classify_updates("0.1.13", "0.1.2", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.14"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 1);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::NextPlaythrough
            && change.urgency == Urgency::Informational
    }));

    let v0113 = load_release(&curated.join("releases/v0.1.13/ledger.toml")).unwrap();
    let skipped = classify_updates("0.1.12", "0.1.2", &[ledger.clone(), v0113.clone()]).unwrap();
    assert_eq!(skipped.latest_version.as_deref(), Some("0.1.14"));
    assert_eq!(
        skipped.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(
        skipped.changes,
        [v0113.changes, ledger.changes.clone()].concat()
    );

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.14")
        .expect("the 0.1.14 differences are recorded");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 1);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_15_supersedes_0_1_14_with_default_ui_search_and_buffbot_1_17_1() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.15/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.15/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.15");
    assert_eq!(ledger.published_at, "2026-12-11T11:30:00Z");
    assert!(matches!(
        bg_engine::cli::recipe_release_version(&curated)
            .unwrap()
            .as_deref(),
        Some(
            "0.1.15"
                | "0.1.16"
                | "0.1.17"
                | "0.1.18"
                | "0.1.19"
                | "0.1.20"
                | "0.1.21"
                | "0.1.22"
                | "0.1.23"
                | "0.1.24"
                | "0.1.25"
                | "0.1.26"
                | "0.1.27"
                | "0.1.28"
                | "0.1.29"
                | "0.1.30"
                | "0.1.31"
                | "0.1.32"
                | "0.1.33"
                | "0.1.34"
                | "0.1.35"
                | "0.1.36"
        )
    ));
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.14"));
    assert_eq!(ledger.minimum_app_version, "0.1.2");

    let current = classify_updates("0.1.14", "0.1.2", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.15"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 2);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::NextPlaythrough
            && change.urgency == Urgency::Informational
    }));

    let v0114 = load_release(&curated.join("releases/v0.1.14/ledger.toml")).unwrap();
    let skipped = classify_updates("0.1.13", "0.1.2", &[ledger.clone(), v0114.clone()]).unwrap();
    assert_eq!(skipped.latest_version.as_deref(), Some("0.1.15"));
    assert_eq!(
        skipped.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(
        skipped.changes,
        [v0114.changes, ledger.changes.clone()].concat()
    );

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.15")
        .expect("the 0.1.15 differences are recorded");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 4);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_16_supersedes_0_1_15_with_rebalance_0_8_17() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.16/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.16/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.16");
    assert_eq!(ledger.published_at, "2026-12-12T01:00:00Z");
    assert!(matches!(
        bg_engine::cli::recipe_release_version(&curated)
            .unwrap()
            .as_deref(),
        Some(
            "0.1.16"
                | "0.1.17"
                | "0.1.18"
                | "0.1.19"
                | "0.1.20"
                | "0.1.21"
                | "0.1.22"
                | "0.1.23"
                | "0.1.24"
                | "0.1.25"
                | "0.1.26"
                | "0.1.27"
                | "0.1.28"
                | "0.1.29"
                | "0.1.30"
                | "0.1.31"
                | "0.1.32"
                | "0.1.33"
                | "0.1.34"
                | "0.1.35"
                | "0.1.36"
        )
    ));
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.15"));
    assert_eq!(ledger.minimum_app_version, "0.1.2");

    let current = classify_updates("0.1.15", "0.1.2", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.16"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 1);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::NextPlaythrough
            && change.urgency == Urgency::Informational
    }));

    let v0115 = load_release(&curated.join("releases/v0.1.15/ledger.toml")).unwrap();
    let skipped = classify_updates("0.1.14", "0.1.2", &[ledger.clone(), v0115.clone()]).unwrap();
    assert_eq!(skipped.latest_version.as_deref(), Some("0.1.16"));
    assert_eq!(
        skipped.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(
        skipped.changes,
        [v0115.changes, ledger.changes.clone()].concat()
    );

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.16")
        .expect("the 0.1.16 differences are recorded");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 4);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_17_supersedes_0_1_16_with_rebalance_0_8_18() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.17/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.17/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.17");
    assert_eq!(ledger.published_at, "2026-12-15T00:00:00Z");
    assert!(matches!(
        bg_engine::cli::recipe_release_version(&curated)
            .unwrap()
            .as_deref(),
        Some(
            "0.1.17"
                | "0.1.18"
                | "0.1.19"
                | "0.1.20"
                | "0.1.21"
                | "0.1.22"
                | "0.1.23"
                | "0.1.24"
                | "0.1.25"
                | "0.1.26"
                | "0.1.27"
                | "0.1.28"
                | "0.1.29"
                | "0.1.30"
                | "0.1.31"
                | "0.1.32"
                | "0.1.33"
                | "0.1.34"
                | "0.1.35"
                | "0.1.36"
        )
    ));
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.16"));
    assert_eq!(ledger.minimum_app_version, "0.1.2");

    let current = classify_updates("0.1.16", "0.1.2", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.17"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 2);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::NextPlaythrough
            && change.urgency == Urgency::Informational
    }));

    let v0116 = load_release(&curated.join("releases/v0.1.16/ledger.toml")).unwrap();
    let skipped = classify_updates("0.1.15", "0.1.2", &[ledger.clone(), v0116.clone()]).unwrap();
    assert_eq!(skipped.latest_version.as_deref(), Some("0.1.17"));
    assert_eq!(
        skipped.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(
        skipped.changes,
        [v0116.changes, ledger.changes.clone()].concat()
    );

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.17")
        .expect("the 0.1.17 differences are recorded");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 4);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_18_supersedes_0_1_17_with_ingame_qol() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.18/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.18/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.18");
    assert_eq!(ledger.published_at, "2026-12-16T00:00:00Z");
    assert!(matches!(
        bg_engine::cli::recipe_release_version(&curated)
            .unwrap()
            .as_deref(),
        Some(
            "0.1.18"
                | "0.1.19"
                | "0.1.20"
                | "0.1.21"
                | "0.1.22"
                | "0.1.23"
                | "0.1.24"
                | "0.1.25"
                | "0.1.26"
                | "0.1.27"
                | "0.1.28"
                | "0.1.29"
                | "0.1.30"
                | "0.1.31"
                | "0.1.32"
                | "0.1.33"
                | "0.1.34"
                | "0.1.35"
                | "0.1.36"
        )
    ));
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.17"));
    assert_eq!(ledger.minimum_app_version, "0.1.2");

    let current = classify_updates("0.1.17", "0.1.2", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.18"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 1);

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.18")
        .expect("the 0.1.18 differences are recorded");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 9);
    ensure_change_coverage(&differences, &ledger).unwrap();
}

#[test]
fn release_0_1_19_supersedes_0_1_18_with_safana_abettor_and_container_qol() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.19/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.19/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.19");
    assert_eq!(ledger.published_at, "2026-12-19T15:30:00Z");
    assert!(matches!(
        bg_engine::cli::recipe_release_version(&curated)
            .unwrap()
            .as_deref(),
        Some(
            "0.1.19"
                | "0.1.20"
                | "0.1.21"
                | "0.1.22"
                | "0.1.23"
                | "0.1.24"
                | "0.1.25"
                | "0.1.26"
                | "0.1.27"
                | "0.1.28"
                | "0.1.29"
                | "0.1.30"
                | "0.1.31"
                | "0.1.32"
                | "0.1.33"
                | "0.1.34"
                | "0.1.35"
                | "0.1.36"
        )
    ));
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.18"));
    assert_eq!(ledger.minimum_app_version, "0.1.2");

    let current = classify_updates("0.1.18", "0.1.2", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.19"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 3);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::NextPlaythrough
            && change.urgency == Urgency::Informational
    }));

    let v0118 = load_release(&curated.join("releases/v0.1.18/ledger.toml")).unwrap();
    let skipped = classify_updates("0.1.17", "0.1.2", &[ledger.clone(), v0118.clone()]).unwrap();
    assert_eq!(skipped.latest_version.as_deref(), Some("0.1.19"));
    assert_eq!(
        skipped.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(
        skipped.changes,
        [v0118.changes, ledger.changes.clone()].concat()
    );

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.19")
        .expect("the 0.1.19 differences are recorded");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 6);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_20_supersedes_0_1_19_with_once_per_spell_scribing_xp() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.20/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.20/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.20");
    assert!(matches!(
        bg_engine::cli::recipe_release_version(&curated)
            .unwrap()
            .as_deref(),
        Some(
            "0.1.20"
                | "0.1.21"
                | "0.1.22"
                | "0.1.23"
                | "0.1.24"
                | "0.1.25"
                | "0.1.26"
                | "0.1.27"
                | "0.1.28"
                | "0.1.29"
                | "0.1.30"
                | "0.1.31"
                | "0.1.32"
                | "0.1.33"
                | "0.1.34"
                | "0.1.35"
                | "0.1.36"
        )
    ));
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.19"));
    assert_eq!(ledger.minimum_app_version, "0.1.2");

    let current = classify_updates("0.1.19", "0.1.2", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.20"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 1);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::NextPlaythrough
            && change.urgency == Urgency::Informational
    }));

    let v0119 = load_release(&curated.join("releases/v0.1.19/ledger.toml")).unwrap();
    let skipped = classify_updates("0.1.18", "0.1.2", &[ledger.clone(), v0119.clone()]).unwrap();
    assert_eq!(skipped.latest_version.as_deref(), Some("0.1.20"));
    assert_eq!(
        skipped.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(
        skipped.changes,
        [v0119.changes, ledger.changes.clone()].concat()
    );

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.20")
        .expect("the 0.1.20 differences are recorded");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 2);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_21_supersedes_0_1_20_with_chriz_summon_formations() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.21/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.21/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.21");
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.20"));
    assert_eq!(ledger.minimum_app_version, "0.1.2");

    let current = classify_updates("0.1.20", "0.1.2", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.21"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 1);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::NextPlaythrough
            && change.urgency == Urgency::Informational
    }));

    let v0120 = load_release(&curated.join("releases/v0.1.20/ledger.toml")).unwrap();
    let skipped = classify_updates("0.1.19", "0.1.2", &[ledger.clone(), v0120.clone()]).unwrap();
    assert_eq!(skipped.latest_version.as_deref(), Some("0.1.21"));
    assert_eq!(
        skipped.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(
        skipped.changes,
        [v0120.changes, ledger.changes.clone()].concat()
    );

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.21")
        .expect("the 0.1.21 differences are recorded");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 3);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_22_supersedes_0_1_21_with_bg_rebalance_0_8_19() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.22/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.22/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.22");
    assert!(matches!(
        bg_engine::cli::recipe_release_version(&curated)
            .unwrap()
            .as_deref(),
        Some(
            "0.1.22"
                | "0.1.23"
                | "0.1.24"
                | "0.1.25"
                | "0.1.26"
                | "0.1.27"
                | "0.1.28"
                | "0.1.29"
                | "0.1.30"
                | "0.1.31"
                | "0.1.32"
                | "0.1.33"
                | "0.1.34"
                | "0.1.35"
                | "0.1.36"
        )
    ));
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.21"));
    assert_eq!(ledger.minimum_app_version, "0.1.2");

    let current = classify_updates("0.1.21", "0.1.2", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.22"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 1);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::NextPlaythrough
            && change.urgency == Urgency::Informational
    }));

    let v0121 = load_release(&curated.join("releases/v0.1.21/ledger.toml")).unwrap();
    let skipped = classify_updates("0.1.20", "0.1.2", &[ledger.clone(), v0121.clone()]).unwrap();
    assert_eq!(skipped.latest_version.as_deref(), Some("0.1.22"));
    assert_eq!(
        skipped.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(
        skipped.changes,
        [v0121.changes, ledger.changes.clone()].concat()
    );

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.22")
        .expect("the 0.1.22 differences are recorded");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 1);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_23_supersedes_0_1_22_with_live_options_and_kitpack_chriz9() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.23/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.23/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.23");
    assert!(matches!(
        bg_engine::cli::recipe_release_version(&curated)
            .unwrap()
            .as_deref(),
        Some(
            "0.1.23"
                | "0.1.24"
                | "0.1.25"
                | "0.1.26"
                | "0.1.27"
                | "0.1.28"
                | "0.1.29"
                | "0.1.30"
                | "0.1.31"
                | "0.1.32"
                | "0.1.33"
                | "0.1.34"
                | "0.1.35"
                | "0.1.36"
        )
    ));
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.22"));
    assert_eq!(ledger.minimum_app_version, "0.1.2");

    let current = classify_updates("0.1.22", "0.1.2", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.23"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 1);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::NextPlaythrough
            && change.urgency == Urgency::Informational
    }));

    let v0122 = load_release(&curated.join("releases/v0.1.22/ledger.toml")).unwrap();
    let skipped = classify_updates("0.1.21", "0.1.2", &[ledger.clone(), v0122.clone()]).unwrap();
    assert_eq!(skipped.latest_version.as_deref(), Some("0.1.23"));
    assert_eq!(
        skipped.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(
        skipped.changes,
        [v0122.changes, ledger.changes.clone()].concat()
    );

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.23")
        .expect("the 0.1.23 differences are recorded");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 3);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_24_supersedes_0_1_23_with_sod_remix_0_6_19() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.24/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.24/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.24");
    assert!(matches!(
        bg_engine::cli::recipe_release_version(&curated)
            .unwrap()
            .as_deref(),
        Some(
            "0.1.24"
                | "0.1.25"
                | "0.1.26"
                | "0.1.27"
                | "0.1.28"
                | "0.1.29"
                | "0.1.30"
                | "0.1.31"
                | "0.1.32"
                | "0.1.33"
                | "0.1.34"
                | "0.1.35"
                | "0.1.36"
        )
    ));
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.23"));
    assert_eq!(ledger.minimum_app_version, "0.1.2");

    let current = classify_updates("0.1.23", "0.1.2", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.24"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 1);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::NextPlaythrough
            && change.urgency == Urgency::Informational
    }));

    let v0123 = load_release(&curated.join("releases/v0.1.23/ledger.toml")).unwrap();
    let skipped = classify_updates("0.1.22", "0.1.2", &[ledger.clone(), v0123.clone()]).unwrap();
    assert_eq!(skipped.latest_version.as_deref(), Some("0.1.24"));
    assert_eq!(
        skipped.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(
        skipped.changes,
        [v0123.changes, ledger.changes.clone()].concat()
    );

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.24")
        .expect("the 0.1.24 differences are recorded");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 1);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_25_supersedes_0_1_24_with_cir_v1_1_2() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.25/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.25/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.25");
    assert!(matches!(
        bg_engine::cli::recipe_release_version(&curated)
            .unwrap()
            .as_deref(),
        Some(
            "0.1.25"
                | "0.1.26"
                | "0.1.27"
                | "0.1.28"
                | "0.1.29"
                | "0.1.30"
                | "0.1.31"
                | "0.1.32"
                | "0.1.33"
                | "0.1.34"
                | "0.1.35"
                | "0.1.36"
        )
    ));
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.24"));
    assert_eq!(ledger.minimum_app_version, "0.1.28");

    let current = classify_updates("0.1.24", "0.1.28", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.25"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 1);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::NextPlaythrough
            && change.urgency == Urgency::Informational
    }));

    let v0124 = load_release(&curated.join("releases/v0.1.24/ledger.toml")).unwrap();
    let skipped = classify_updates("0.1.23", "0.1.28", &[ledger.clone(), v0124.clone()]).unwrap();
    assert_eq!(skipped.latest_version.as_deref(), Some("0.1.25"));
    assert_eq!(
        skipped.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(
        skipped.changes,
        [v0124.changes, ledger.changes.clone()].concat()
    );

    let older_app = classify_updates("0.1.24", "0.1.27", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(older_app.disposition, UpdateDisposition::AppUpdateRequired);
    assert_eq!(older_app.minimum_app_version.as_deref(), Some("0.1.28"));

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.25")
        .expect("the 0.1.25 differences are recorded");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 16);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_26_supersedes_0_1_25_with_run_modes_and_certificates() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.26/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.26/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.26");
    assert!(matches!(
        bg_engine::cli::recipe_release_version(&curated)
            .unwrap()
            .as_deref(),
        Some(
            "0.1.26"
                | "0.1.27"
                | "0.1.28"
                | "0.1.29"
                | "0.1.30"
                | "0.1.31"
                | "0.1.32"
                | "0.1.33"
                | "0.1.34"
                | "0.1.35"
                | "0.1.36"
        )
    ));
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.25"));
    assert_eq!(ledger.minimum_app_version, "0.1.29");

    let current = classify_updates("0.1.25", "0.1.29", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.26"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 1);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::NextPlaythrough
            && change.urgency == Urgency::Informational
    }));

    let v0125 = load_release(&curated.join("releases/v0.1.25/ledger.toml")).unwrap();
    let skipped = classify_updates("0.1.24", "0.1.29", &[ledger.clone(), v0125.clone()]).unwrap();
    assert_eq!(skipped.latest_version.as_deref(), Some("0.1.26"));
    assert_eq!(
        skipped.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(
        skipped.changes,
        [v0125.changes, ledger.changes.clone()].concat()
    );

    let older_app = classify_updates("0.1.25", "0.1.28", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(older_app.disposition, UpdateDisposition::AppUpdateRequired);
    assert_eq!(older_app.minimum_app_version.as_deref(), Some("0.1.29"));

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.26")
        .expect("the 0.1.26 differences are recorded");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 14);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_27_supersedes_0_1_26_with_rebalance_0822_and_modpack_alpha39() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.27/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.27/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.27");
    assert!(matches!(
        bg_engine::cli::recipe_release_version(&curated)
            .unwrap()
            .as_deref(),
        Some(
            "0.1.27"
                | "0.1.28"
                | "0.1.29"
                | "0.1.30"
                | "0.1.31"
                | "0.1.32"
                | "0.1.33"
                | "0.1.34"
                | "0.1.35"
                | "0.1.36"
        )
    ));
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.26"));
    assert_eq!(ledger.minimum_app_version, "0.1.30");

    let current = classify_updates("0.1.26", "0.1.30", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.27"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 1);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::NextPlaythrough
            && change.urgency == Urgency::Informational
    }));

    let older_app = classify_updates("0.1.26", "0.1.29", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(older_app.disposition, UpdateDisposition::AppUpdateRequired);
    assert_eq!(older_app.minimum_app_version.as_deref(), Some("0.1.30"));

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.27")
        .expect("the 0.1.27 differences are recorded");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 2);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_28_supersedes_0_1_27_with_buffbot_1_18_1() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.28/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.28/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.28");
    assert!(matches!(
        bg_engine::cli::recipe_release_version(&curated)
            .unwrap()
            .as_deref(),
        Some(
            "0.1.28"
                | "0.1.29"
                | "0.1.30"
                | "0.1.31"
                | "0.1.32"
                | "0.1.33"
                | "0.1.34"
                | "0.1.35"
                | "0.1.36"
        )
    ));
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.27"));
    assert_eq!(ledger.minimum_app_version, "0.1.32");

    let current = classify_updates("0.1.27", "0.1.32", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.28"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 1);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::NextPlaythrough
            && change.urgency == Urgency::Informational
    }));

    let older_app = classify_updates("0.1.27", "0.1.31", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(older_app.disposition, UpdateDisposition::AppUpdateRequired);
    assert_eq!(older_app.minimum_app_version.as_deref(), Some("0.1.32"));

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.28")
        .expect("the 0.1.28 differences are recorded");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 1);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_29_supersedes_0_1_28_with_rebalance_and_buffbot() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.29/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.29/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.29");
    assert!(matches!(
        bg_engine::cli::recipe_release_version(&curated)
            .unwrap()
            .as_deref(),
        Some("0.1.29" | "0.1.30" | "0.1.31" | "0.1.32" | "0.1.33" | "0.1.34" | "0.1.35" | "0.1.36")
    ));
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.28"));
    assert_eq!(ledger.minimum_app_version, "0.1.34");

    let current = classify_updates("0.1.28", "0.1.34", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.29"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 2);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::NextPlaythrough
            && change.urgency == Urgency::Informational
    }));

    let older_app = classify_updates("0.1.28", "0.1.33", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(older_app.disposition, UpdateDisposition::AppUpdateRequired);
    assert_eq!(older_app.minimum_app_version.as_deref(), Some("0.1.34"));

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.29")
        .expect("the 0.1.29 differences are recorded");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 2);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_30_supersedes_0_1_29_with_sod_remix_0_6_21() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.30/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.30/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.30");
    assert!(matches!(
        bg_engine::cli::recipe_release_version(&curated)
            .unwrap()
            .as_deref(),
        Some("0.1.30" | "0.1.31" | "0.1.32" | "0.1.33" | "0.1.34" | "0.1.35" | "0.1.36")
    ));
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.29"));
    assert_eq!(ledger.minimum_app_version, "0.1.35");

    let current = classify_updates("0.1.29", "0.1.35", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.30"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 1);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::NextPlaythrough
            && change.urgency == Urgency::Informational
    }));

    let older_app = classify_updates("0.1.29", "0.1.34", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(older_app.disposition, UpdateDisposition::AppUpdateRequired);
    assert_eq!(older_app.minimum_app_version.as_deref(), Some("0.1.35"));

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.30")
        .expect("the 0.1.30 differences are recorded");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 1);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_31_supersedes_0_1_30_with_modpack_alpha40_dualclass() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.31/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.31/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.31");
    assert!(matches!(
        bg_engine::cli::recipe_release_version(&curated)
            .unwrap()
            .as_deref(),
        Some("0.1.31" | "0.1.32" | "0.1.33" | "0.1.34" | "0.1.35" | "0.1.36")
    ));
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.30"));
    assert_eq!(ledger.minimum_app_version, "0.1.36");

    let current = classify_updates("0.1.30", "0.1.36", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.31"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 1);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::NextPlaythrough
            && change.urgency == Urgency::Informational
    }));

    let older_app = classify_updates("0.1.30", "0.1.35", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(older_app.disposition, UpdateDisposition::AppUpdateRequired);
    assert_eq!(older_app.minimum_app_version.as_deref(), Some("0.1.36"));

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.31")
        .expect("the 0.1.31 differences are recorded");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 1);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_32_supersedes_0_1_31_with_sod_remix_0622() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.32/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.32/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.32");
    assert!(matches!(
        bg_engine::cli::recipe_release_version(&curated)
            .unwrap()
            .as_deref(),
        Some("0.1.32" | "0.1.33" | "0.1.34" | "0.1.35" | "0.1.36")
    ));
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.31"));
    assert_eq!(ledger.minimum_app_version, "0.1.37");

    let current = classify_updates("0.1.31", "0.1.37", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.32"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 1);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::NextPlaythrough
            && change.urgency == Urgency::Informational
    }));

    let older_app = classify_updates("0.1.31", "0.1.36", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(older_app.disposition, UpdateDisposition::AppUpdateRequired);
    assert_eq!(older_app.minimum_app_version.as_deref(), Some("0.1.37"));

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.32")
        .expect("the 0.1.32 differences are recorded");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 1);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_33_supersedes_0_1_32_with_modpack_alpha41_dual_class_level_up() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.33/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.33/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.33");
    assert!(matches!(
        bg_engine::cli::recipe_release_version(&curated)
            .unwrap()
            .as_deref(),
        Some("0.1.33" | "0.1.34" | "0.1.35" | "0.1.36")
    ));
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.32"));
    assert_eq!(ledger.minimum_app_version, "0.1.38");

    let current = classify_updates("0.1.32", "0.1.38", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.33"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 1);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::NextPlaythrough
            && change.urgency == Urgency::Informational
    }));

    let older_app = classify_updates("0.1.32", "0.1.37", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(older_app.disposition, UpdateDisposition::AppUpdateRequired);
    assert_eq!(older_app.minimum_app_version.as_deref(), Some("0.1.38"));

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.33")
        .expect("the 0.1.33 differences are recorded");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 1);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_34_supersedes_0_1_33_with_randomised_loot_identification() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.34/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.34/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.34");
    assert!(matches!(
        bg_engine::cli::recipe_release_version(&curated)
            .unwrap()
            .as_deref(),
        Some("0.1.34" | "0.1.35" | "0.1.36")
    ));
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.33"));
    assert_eq!(ledger.minimum_app_version, "0.1.39");

    let current = classify_updates("0.1.33", "0.1.39", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.34"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 1);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::NextPlaythrough
            && change.urgency == Urgency::Informational
    }));

    let older_app = classify_updates("0.1.33", "0.1.38", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(older_app.disposition, UpdateDisposition::AppUpdateRequired);
    assert_eq!(older_app.minimum_app_version.as_deref(), Some("0.1.39"));

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.34")
        .expect("the 0.1.34 differences are recorded");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 2);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_35_supersedes_0_1_34_with_soa_party_xp() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.35/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.35/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.35");
    assert!(matches!(
        bg_engine::cli::recipe_release_version(&curated)
            .unwrap()
            .as_deref(),
        Some("0.1.35" | "0.1.36")
    ));
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.34"));
    assert_eq!(ledger.minimum_app_version, "0.1.40");

    let current = classify_updates("0.1.34", "0.1.40", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.35"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::MayAffectCurrentPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 1);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::CurrentSave
            && change.urgency == Urgency::Informational
    }));

    let older_app = classify_updates("0.1.34", "0.1.39", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(older_app.disposition, UpdateDisposition::AppUpdateRequired);
    assert_eq!(older_app.minimum_app_version.as_deref(), Some("0.1.40"));

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.35")
        .expect("the 0.1.35 differences are recorded");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 2);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn release_0_1_36_supersedes_0_1_35_with_both_chargen_fixes() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let curated = root.join("recipes/curated-full-current");
    let ledger = load_release(&curated.join("releases/v0.1.36/ledger.toml")).unwrap();
    let source = load_release(&root.join("manifest/releases/v0.1.36/ledger.toml")).unwrap();
    assert_eq!(ledger, source);
    assert_eq!(ledger.version, "0.1.36");
    assert_eq!(
        bg_engine::cli::recipe_release_version(&curated)
            .unwrap()
            .as_deref(),
        Some("0.1.36")
    );
    assert_eq!(ledger.supersedes.as_deref(), Some("0.1.35"));
    assert_eq!(ledger.minimum_app_version, "0.1.41");

    let current = classify_updates("0.1.35", "0.1.41", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(current.latest_version.as_deref(), Some("0.1.36"));
    assert_eq!(
        current.disposition,
        UpdateDisposition::MayAffectCurrentPlaythrough
    );
    assert_eq!(current.changes, ledger.changes);
    assert_eq!(ledger.changes.len(), 2);
    assert!(ledger.changes.iter().all(|change| {
        change.save_applicability == SaveApplicability::CurrentSave
            && change.urgency == Urgency::Informational
    }));

    let older_app = classify_updates("0.1.35", "0.1.40", std::slice::from_ref(&ledger)).unwrap();
    assert_eq!(older_app.disposition, UpdateDisposition::AppUpdateRequired);
    assert_eq!(older_app.minimum_app_version.as_deref(), Some("0.1.41"));

    let snapshot = released_snapshots()
        .into_iter()
        .find(|snapshot| snapshot["version"] == "0.1.36")
        .expect("the 0.1.36 differences are recorded");
    let differences = snapshot_differences(&snapshot);
    assert_eq!(differences.len(), 3);
    ensure_change_coverage(&differences, &ledger).unwrap();
    assert_eq!(
        ledger
            .changes
            .iter()
            .flat_map(|change| change.covers.iter().map(String::as_str))
            .collect::<BTreeSet<_>>(),
        differences
            .iter()
            .map(|difference| difference.subject.as_str())
            .collect::<BTreeSet<_>>()
    );
}

#[test]
fn coverage_error_names_uncovered_subject() {
    let differences = vec![RecipeDifference {
        subject: "run:missing".to_owned(),
        cosmetic_only: false,
    }];
    let ledger = release("0.1.0-alpha.1", Some("0.1.0-alpha.0"), "0.1.0");
    assert!(ensure_change_coverage(&differences, &ledger)
        .unwrap_err()
        .to_string()
        .contains("run:missing"));
}

#[test]
fn ledger_covers_name_only_subject_kinds_the_recipe_diff_emits() {
    // Authoring check over both profiles. Runtime loading stays tolerant: an installed app
    // must not refuse a published ledger over a cover that merely matches nothing.
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let shipped = SHIPPED_DEAD_COVERS
        .iter()
        .map(|(version, cover)| ((*version).to_owned(), (*cover).to_owned()))
        .collect::<BTreeSet<_>>();
    for profile in ["manifest", "recipes/curated-full-current"] {
        let mut ledgers = 0;
        let mut dead = BTreeSet::new();
        for entry in fs::read_dir(root.join(profile).join("releases")).unwrap() {
            let path = entry.unwrap().path().join("ledger.toml");
            if !path.is_file() {
                continue;
            }
            ledgers += 1;
            let ledger = load_release(&path).unwrap();
            for cover in ledger.changes.iter().flat_map(|change| &change.covers) {
                let emitted = cover.split_once(':').is_some_and(|(kind, address)| {
                    DIFF_SUBJECT_KINDS.contains(&kind) && !address.is_empty()
                });
                if !emitted {
                    dead.insert((ledger.version.clone(), cover.clone()));
                }
            }
        }
        // alpha.1, alpha.12 to alpha.20 and 0.1.0 through 0.1.5; published ledgers are
        // never removed.
        assert!(ledgers >= 16, "{profile}: only {ledgers} ledgers found");
        assert_eq!(
            dead, shipped,
            "{profile}: covers that no recipe difference can match (kinds: {DIFF_SUBJECT_KINDS:?})"
        );
    }
}

#[test]
fn released_history_covers_real_differences_and_skipping_versions_does_not_duplicate_changes() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    // Captured by comparing the exact recipe Git objects named in the fixture,
    // using diff_recipe_packages' subject rules; not inferred from the ledgers.
    let snapshots = released_snapshots();
    for snapshot in &snapshots {
        let version = snapshot["version"].as_str().unwrap();
        let ledger = load_release(&root.join(format!(
            "recipes/curated-full-current/releases/v{version}/ledger.toml"
        )))
        .unwrap();
        ensure_change_coverage(&snapshot_differences(snapshot), &ledger).unwrap();
    }

    // No release gate can diff against the previous recipe (the app bundles the recipe
    // directory and CI checks out one commit), so this fixture is the coverage gate. Every
    // release from alpha.20 on needs its snapshot, recorded from the previous release's
    // commit; alpha.17 to alpha.19 were never recorded.
    let tracked_from = Version::parse("0.1.0-alpha.20").unwrap();
    let recorded = snapshots
        .iter()
        .map(|snapshot| {
            (
                Version::parse(snapshot["version"].as_str().unwrap()).unwrap(),
                snapshot,
            )
        })
        .filter(|(version, _)| *version >= tracked_from)
        .collect::<BTreeMap<_, _>>();
    let mut released = fs::read_dir(root.join("recipes/curated-full-current/releases"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.join("ledger.toml").is_file())
        .map(|path| load_release(&path.join("ledger.toml")).unwrap().version)
        .map(|version| Version::parse(&version).unwrap())
        .filter(|version| *version >= tracked_from)
        .collect::<Vec<_>>();
    released.sort();
    assert_eq!(
        recorded.keys().cloned().collect::<Vec<_>>(),
        released,
        "every release ledger from alpha.20 on needs its recorded differences"
    );
    for (previous, next) in recorded.values().zip(recorded.values().skip(1)) {
        assert_eq!(
            next["from_commit"], previous["to_commit"],
            "{} must be recorded from the commit that {} shipped",
            next["version"], previous["version"]
        );
    }

    let releases = (14..=18)
        .map(|number| {
            load_release(&root.join(format!(
                "recipes/curated-full-current/releases/v0.1.0-alpha.{number}/ledger.toml"
            )))
            .unwrap()
        })
        .collect::<Vec<_>>();
    let summary = classify_updates("0.1.0-alpha.13", "0.1.0-alpha.19", &releases).unwrap();
    assert_eq!(summary.latest_version.as_deref(), Some("0.1.0-alpha.18"));
    assert_eq!(
        summary.disposition,
        UpdateDisposition::DeferredForNextPlaythrough
    );
    assert_eq!(summary.changes.len(), 30); // September 29 adds pins, UI choices, Modpack and Wing Buffet defaults.
}

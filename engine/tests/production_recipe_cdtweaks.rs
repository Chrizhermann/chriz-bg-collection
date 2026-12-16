//! Tweaks Anthology choices in the curated recipe: verifies that out-of-combat movement and
//! casting speed (3340–3347) are no longer offered as install-time Tweaks Anthology choices now
//! that Chriz Easy BG provides them live in-game via Options → EEex Options → Quality of Life.

use std::path::PathBuf;

use bg_engine::validate::validate;
use bg_engine::Manifest;

fn curated() -> Manifest {
    Manifest::load(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../recipes/curated-full-current"),
    )
    .expect("curated recipe should load")
}

#[test]
fn ooc_speed_tweaks_are_excluded_in_favor_of_ingame_qol() {
    let manifest = curated();
    let declared = manifest
        .mods
        .values()
        .flat_map(|installer| {
            installer.components.iter().flat_map(move |component| {
                component.config_files.iter().map(move |file| {
                    (
                        installer.id.as_str(),
                        component.id,
                        file.path.as_str(),
                        file.content.as_str(),
                    )
                })
            })
        })
        .collect::<Vec<_>>();

    assert!(
        declared.is_empty(),
        "no component should ship cdtweaks/cdtweaks.txt once 3340–3347 are replaced by in-game QoL: {declared:#?}"
    );
    for component in 3340..=3347 {
        assert!(
            !manifest
                .collection
                .runs
                .iter()
                .any(|run| run.mod_id == "cdtweaks" && run.components.contains(&component)),
            "cdtweaks component {component} should be omitted"
        );
    }
    assert!(
        !validate(&manifest)
            .iter()
            .any(|finding| finding.rule == "component-config-files"),
        "{:#?}",
        validate(&manifest)
    );
}

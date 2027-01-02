"""December 2 intake: Chriz BG Modpack v0.2.0-alpha.28 (component 704 Combat & Targeting QoL) in BG and IWD.

Static verification only: release-intake evidence, v0.2.0-alpha.28 pin, default EEex component 704
(Combat & targeting quality of life) in Chriz Easy BG (chriz-bg-modpack-scrolls-bg2 after 703)
and Chriz Easy IWD (chriz-bg-modpack-main after 703), IWD 0.1.32 ledger + hotpatch digest, and
two-commit acceptance records.
"""

import json
from pathlib import Path
import tempfile
import tomllib
import unittest

from tools.curated_full_recipe import _effective_features, build_recipe


ROOT = Path(__file__).resolve().parents[2]
IWD_PROFILE = "recipes/iwd-current"
PIN_COMMIT = "e96e6ececd58975d343a4d6676b79d50c7aa007f"

EVIDENCE = "manifest/evidence/release-intake-20261202-chriz-bg-modpack-v0.2.0-alpha.28-chriz-easy-bg-chriz-easy-iwd.toml"
PREVIOUS_EVIDENCE = "manifest/evidence/release-intake-20261202-chriz-bg-modpack-v0.2.0-alpha.27-chriz-easy-bg-chriz-easy-iwd.toml"
MOD = "chriz-bg-modpack"
PIN = "chriz-bg-modpack-0.2.0-alpha.28"
PREVIOUS = "chriz-bg-modpack-0.2.0-alpha.27"
SUCCESSOR = "chriz-bg-modpack-0.2.0-alpha.44"
TAG = "v0.2.0-alpha.28"
SOURCE_COMMIT = "174f0719b247536d3fff72bded049671bed22925"
FILENAME = "chriz-bg-modpack-v0.2.0-alpha.28.zip"
URL = f"https://github.com/Chrizhermann/chriz-bg-modpack/releases/download/{TAG}/{FILENAME}"
LENGTH = 10_234_808
SHA256 = "0cc91338439773328d649846309f1332104d857ecb9e4291f6a1de78bb28cdc8"
TP2_SHA256 = "c551d288599115606dfc46fab8b3161b17b2779537725ca549dcaf7b309414c6"

COMPONENT = 704
FEATURE = f"feature:{MOD}:component-{COMPONENT}"
LABEL = "Combat & Targeting Quality of Life: ranged weapon depletion safety, quick-weapon target retention, item round refund, and 4:3 isometric cones (BG:EE, SoD, BG2:EE, EET, IWD:EE; EEex)"
BG_RUN = "chriz-bg-modpack-scrolls-bg2"
IWD_RUN = "chriz-bg-modpack-main"

DIGEST_IWD_0131 = "49a094ceea738103ac32504364dad1e26233a88fec927292602c69d30451bc5a"
DIGEST_IWD_0132 = "e57421479dfb8b2ac6f1175e3a4def77fc5b2345ddbd7f526b0c0619af927f42"

BG_MODPACK_RUNS = {
    "chriz-bg-modpack-bg2",
    "chriz-bg-modpack-pre-continuity-bg2",
    "chriz-bg-modpack-continuity-bg2",
    "chriz-bg-modpack-late-companions-bg2",
    "chriz-bg-modpack-edwin-bg2",
    "chriz-bg-modpack-baeloth-bg2",
    "chriz-bg-modpack-scrolls-bg2",
}


def _load(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


def _selected(collection: dict, selection: dict) -> set[tuple[str, int]]:
    state = _effective_features(collection, selection)
    return {
        (ref["run_id"], ref["component"])
        for feature in collection["features"]
        if state[feature["id"]]
        for ref in feature.get("components", [])
    }


class Dec02ModpackAlpha28CombatQolTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.temp = tempfile.TemporaryDirectory()
        cls.generated = Path(cls.temp.name) / "recipe"
        build_recipe(ROOT, cls.generated, "0" * 40)
        cls.evidence = _load(ROOT / EVIDENCE)
        (cls.record,) = cls.evidence["artifacts"]
        (cls.previous_record,) = _load(ROOT / PREVIOUS_EVIDENCE)["artifacts"]
        cls.bg_directories = [
            ROOT / "manifest",
            ROOT / "recipes/curated-full-current",
            cls.generated,
        ]

    @classmethod
    def tearDownClass(cls) -> None:
        cls.temp.cleanup()

    def test_evidence_freezes_v0_2_0_alpha_28_and_native_order_for_all_three_profiles(self) -> None:
        self.assertEqual(self.evidence["verified_on"], "2026-12-02")
        self.assertEqual(self.evidence["generator"], "tools/prepare_own_mod_pin.py")
        self.assertEqual(self.record["mod_id"], MOD)
        self.assertEqual(self.record["artifact_id"], PIN)
        self.assertEqual(
            self.record["recipe_profiles"],
            ["manifest", "recipes/curated-full-current", IWD_PROFILE],
        )
        self.assertEqual(self.record["source_reference"], TAG)
        self.assertEqual(self.record["source_commit"], SOURCE_COMMIT)
        self.assertEqual(self.record["immutable_source_url"], URL)
        self.assertEqual(self.record["actual_length"], LENGTH)
        self.assertEqual(self.record["actual_sha256"], SHA256)
        self.assertEqual(self.record["tp2_sha256"], TP2_SHA256)
        for flag in (
            "fresh_download",
            "fresh_extraction",
            "published_release_verified",
            "native_component_order_verified",
        ):
            self.assertIs(self.record[flag], True, flag)
        native = list(self.previous_record["native_components"])
        idx_703 = native.index(703)
        native.insert(idx_703 + 1, COMPONENT)
        self.assertEqual(self.record["native_components"], native)

    def test_bg_and_iwd_enable_704_by_default_with_eeex(self) -> None:
        iwd_root = ROOT / IWD_PROFILE
        for directory in [*self.bg_directories, iwd_root]:
            is_iwd = directory == iwd_root
            with self.subTest(profile=str(directory)):
                mod = _load(directory / f"mods/{MOD}.toml")
                self.assertIn(mod["artifact_id"], (PIN, SUCCESSOR))
                artifact = (
                    _load(directory / f"artifacts/{PIN}.toml")
                    if not (is_iwd and mod["artifact_id"] == SUCCESSOR)
                    else _load(directory / f"artifacts/{SUCCESSOR}.toml")
                )
                if is_iwd:
                    self.assertFalse((directory / f"artifacts/{PREVIOUS}.toml").exists())
                else:
                    previous = _load(directory / f"artifacts/{PREVIOUS}.toml")
                    self.assertEqual(artifact["archive"]["kind"], previous["archive"]["kind"])
                    self.assertEqual(
                        artifact["source"]["redirect_hosts"],
                        previous["source"]["redirect_hosts"],
                    )
                if mod["artifact_id"] == PIN:
                    self.assertEqual(artifact["version"], TAG.removeprefix("v"))
                    self.assertEqual(artifact["source"]["reference"], TAG)
                    self.assertEqual(artifact["source"]["url"], URL)
                    self.assertEqual(artifact["source"]["expected_filename"], FILENAME)
                    self.assertEqual(artifact["source"]["expected_length"], LENGTH)
                    self.assertEqual(artifact["source"]["sha256"], SHA256)

                collection = _load(directory / "collection.toml")
                preset = _load(directory / "presets/chris-recommended.toml").get("selections", {})
                features = {feature["id"]: feature for feature in collection["features"]}
                names = {item["id"]: item["name"] for item in mod["components"]}
                self.assertEqual(names[COMPONENT], LABEL)

                native = set(self.record["native_components"])
                for r in (r for r in collection["runs"] if r["mod_id"] == MOD):
                    self.assertTrue(set(r["components"]) - {705, 226, 706, 709, 710} <= native, r["run_id"])

                run_id = IWD_RUN if is_iwd else BG_RUN
                (run,) = [run for run in collection["runs"] if run["run_id"] == run_id]
                feat = features[FEATURE]
                self.assertEqual(
                    (feat["category"], feat["decision"], feat["readiness"]),
                    ("convenience", "default", "ready"),
                )
                self.assertEqual(feat["parent"], f"mod:{MOD}")
                self.assertEqual(feat["components"], [{"run_id": run_id, "component": COMPONENT}])

                if is_iwd:
                    self.assertEqual(feat.get("requires", []), ["feature:eeex:component-1"])
                    self.assertEqual(run["phase"], "main")
                    self.assertEqual(run["components"], [470, 690, 696, 699, 700, 701, 702, 703, COMPONENT, 705, 706, 709, 710])
                    base_sel = {
                        fid: "on" for fid, row in features.items() if row["decision"] == "default"
                    } | preset
                else:
                    self.assertEqual(feat.get("requires", []), ["feature:eeex:mandatory-components"])
                    self.assertEqual(run["phase"], "post-eet-end")
                    self.assertEqual(collection["runs"][-1]["run_id"], BG_RUN)
                    self.assertEqual(run["components"], [430, 702, 703, COMPONENT, 705, 706, 709, 710])
                    self.assertEqual(preset[FEATURE], "on")
                    (group,) = [g for g in collection["feature_groups"] if g["id"] == "challenge-mode"]
                    self.assertNotIn(FEATURE, group["members"])
                    base_sel = preset

                baseline = _selected(collection, base_sel)
                self.assertIn((run_id, COMPONENT), baseline)
                for disabled in ("mod:eeex", FEATURE, f"mod:{MOD}"):
                    self.assertNotIn(
                        (run_id, COMPONENT),
                        _selected(collection, {**base_sel, disabled: "off"}),
                        disabled,
                    )

    def test_iwd_0_1_32_release_ledger_hotpatch_and_docs(self) -> None:
        release = json.loads((ROOT / IWD_PROFILE / "release.json").read_text(encoding="utf-8"))
        self.assertIn(release["version"], ("0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36", "0.1.37", "0.1.38", "0.1.39", "0.1.40", "0.1.41", "0.1.42", "0.1.43", "0.1.44", "0.1.45", "0.1.46", "0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53", "0.1.54", "0.1.55", "0.1.56", "0.1.57", "0.1.58"))
        tauri_iwd = json.loads((ROOT / "app/src-tauri/tauri.iwd.conf.json").read_text(encoding="utf-8"))
        self.assertIn(tauri_iwd["version"], ("0.1.25", "0.1.26", "0.1.27", "0.1.28", "0.1.29", "0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36", "0.1.37", "0.1.38", "0.1.39", "0.1.40", "0.1.41", "0.1.42", "0.1.43", "0.1.44", "0.1.45", "0.1.46", "0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53"))
        ledger = _load(ROOT / f"{IWD_PROFILE}/releases/v0.1.32/ledger.toml")
        self.assertEqual(
            (ledger["recipe_id"], ledger["version"], ledger["supersedes"]),
            ("chriz-easy-iwd", "0.1.32", "0.1.31"),
        )
        (change,) = ledger["changes"]
        self.assertEqual(
            (change["id"], change["save_applicability"], change["urgency"]),
            ("chriz-bg-modpack-704-combat-targeting-qol", "new-game-only", "informational"),
        )
        self.assertEqual(
            set(change["covers"]),
            {
                f"artifact:{PREVIOUS}",
                f"artifact:{PIN}",
                f"feature:{FEATURE}",
                f"run:{IWD_RUN}",
            },
        )

        bases = {base["id"]: base for base in _load(ROOT / "hotpatches/iwd/catalog.toml")["bases"]}
        self.assertEqual(bases["iwd-0.1.31"]["content_sha256"], DIGEST_IWD_0131)
        self.assertEqual(bases["iwd-0.1.32"]["recipe_version"], "0.1.32")
        self.assertEqual(bases["iwd-0.1.32"]["label"], "Chriz Easy IWD 0.1.25")
        self.assertEqual(bases["iwd-0.1.32"]["content_sha256"], DIGEST_IWD_0132)

        curation = _load(ROOT / "manifest/curation-map.toml")
        targets = {target["id"]: target for target in curation["targets"]}
        self.assertEqual(targets[FEATURE]["kind"], "feature")
        self.assertEqual(targets[FEATURE]["rows"], [f"CHRIZ-BG-MODPACK:{COMPONENT}"])
        self.assertEqual(targets[FEATURE]["parent"], f"mod:{MOD}")

        catalog = (ROOT / "docs/curation/components/CHRIZ-BG-MODPACK.md").read_text(encoding="utf-8")
        for phrase in (
            "**v0.2.0-alpha.28**",
            "174f071",
            "Modpack PR #36",
            f"| {COMPONENT} | {LABEL} | chriz-bg-modpack: Gameplay tweaks | | | default |",
        ):
            self.assertIn(phrase, catalog)

    def test_static_acceptance_records_cite_pin_commit(self) -> None:
        mod = _load(ROOT / f"manifest/mods/{MOD}.toml")
        if not PIN_COMMIT or mod["artifact_id"] != PIN:
            return
        expected_artifact = "tools/tests/test_dec02_modpack_alpha28_combat_qol_recipe.py"
        for rel_path in (
            "manifest/releases/v0.1.0-alpha.1/acceptance.toml",
            "recipes/curated-full-current/releases/v0.1.0-alpha.1/acceptance.toml",
            f"{IWD_PROFILE}/releases/v0.1.0-alpha.1/acceptance.toml",
        ):
            data = _load(ROOT / rel_path)
            by_id = {
                entry.get("subject_id"): entry
                for entry in data.get("evidence", [])
                if entry.get("subject_kind") == "run"
            }
            targets = {IWD_RUN} if rel_path.startswith(IWD_PROFILE) else BG_MODPACK_RUNS
            for run_id in targets:
                entry = by_id[run_id]
                self.assertEqual(entry.get("commit"), PIN_COMMIT, f"{rel_path}:{run_id}")
                self.assertEqual(entry.get("test_artifact"), expected_artifact, f"{rel_path}:{run_id}")
                self.assertEqual(entry.get("date"), "2026-12-02", f"{rel_path}:{run_id}")
                self.assertEqual(entry.get("status"), "accepted", f"{rel_path}:{run_id}")


if __name__ == "__main__":
    unittest.main()

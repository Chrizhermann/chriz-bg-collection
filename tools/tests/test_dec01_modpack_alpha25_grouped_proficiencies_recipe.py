"""December 1 intake: Chriz BG Modpack v0.2.0-alpha.25 (702) in BG and IWD.

Static verification only: release-intake evidence, v0.2.0-alpha.25 pin, default pure-WeiDU
Classic Grouped Weapon Proficiencies (component 702) in Chriz Easy BG (very last in
chriz-bg-modpack-scrolls-bg2 after 430) and Chriz Easy IWD (chriz-bg-modpack-main after 701),
IWD 0.1.29 ledger + hotpatch digest, and two-commit acceptance records.
"""

import json
from pathlib import Path
import tempfile
import tomllib
import unittest

from tools.curated_full_recipe import _effective_features, build_recipe


ROOT = Path(__file__).resolve().parents[2]
IWD_PROFILE = "recipes/iwd-current"
PIN_COMMIT = "cc159a6edf341b875d82099273754a3ab2fe39df"

EVIDENCE = "manifest/evidence/release-intake-20261201-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml"
PREVIOUS_EVIDENCE = "manifest/evidence/release-intake-20261129-chriz-bg-modpack-v0.2.0-alpha.24-chriz-easy-bg-chriz-easy-iwd.toml"
MOD = "chriz-bg-modpack"
PIN = "chriz-bg-modpack-0.2.0-alpha.25"
PREVIOUS = "chriz-bg-modpack-0.2.0-alpha.24"
SUCCESSOR = "chriz-bg-modpack-0.2.0-alpha.44"
TAG = "v0.2.0-alpha.25"
SOURCE_COMMIT = "40a9a19d2866e4f94aeaa8529eddc4edaf6cc3d8"
FILENAME = "chriz-bg-modpack-v0.2.0-alpha.25.zip"
URL = f"https://github.com/Chrizhermann/chriz-bg-modpack/releases/download/{TAG}/{FILENAME}"
LENGTH = 9_651_134
SHA256 = "dab7c9afa04950143568a68067fce760eedebd0bd6b1743d1882d4827d0be213"
TP2_SHA256 = "6731a988b08fe35e2cf484919ad5cd4b1f9e5134be457c948251bc34b9bcab4d"

COMPONENT = 702
FEATURE = f"feature:{MOD}:component-{COMPONENT}"
LABEL = "Classic Grouped Weapon Proficiencies: 9 weapon groups and 4 fighting styles (BG:EE, SoD, BG2:EE, EET, IWD:EE)"
BG_RUN = "chriz-bg-modpack-scrolls-bg2"
IWD_RUN = "chriz-bg-modpack-main"

DIGEST_IWD_0128 = "0c6cd4a4df73ca6f67a8bcdd7a16588858d6cffb594a6b5469fc7563645a91c8"
DIGEST_IWD_0129 = "4ec61bbaa042bffd66ffcd5ce08215255e2c867a902f5e3187e6b4082dbb1a5e"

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


class Dec01ModpackAlpha25GroupedProficienciesTests(unittest.TestCase):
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

    def test_evidence_freezes_v0_2_0_alpha_25_and_native_order_for_all_three_profiles(self) -> None:
        self.assertEqual(self.evidence["verified_on"], "2026-12-01")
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
        idx_701 = native.index(701)
        native.insert(idx_701 + 1, COMPONENT)
        self.assertEqual(self.record["native_components"], native)

    def test_bg_and_iwd_enable_702_by_default_without_eeex(self) -> None:
        iwd_root = ROOT / IWD_PROFILE
        for directory in [*self.bg_directories, iwd_root]:
            is_iwd = directory == iwd_root
            with self.subTest(profile=str(directory)):
                mod = _load(directory / f"mods/{MOD}.toml")
                self.assertIn(mod["artifact_id"], (PIN, SUCCESSOR))
                artifact = _load(directory / f"artifacts/{PIN}.toml") if not (is_iwd and mod["artifact_id"] == SUCCESSOR) else _load(directory / f"artifacts/{SUCCESSOR}.toml")
                if is_iwd:
                    self.assertFalse((directory / f"artifacts/{PREVIOUS}.toml").exists())
                else:
                    previous = _load(directory / f"artifacts/{PREVIOUS}.toml")
                    self.assertEqual(artifact["archive"], previous["archive"])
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
                    self.assertTrue(set(r["components"]) - {703, 704, 705, 226, 706, 709, 710} <= native, r["run_id"])

                run_id = IWD_RUN if is_iwd else BG_RUN
                (run,) = [run for run in collection["runs"] if run["run_id"] == run_id]
                feat = features[FEATURE]
                self.assertEqual(
                    (feat["category"], feat["decision"], feat["readiness"]),
                    ("rules", "default", "ready"),
                )
                self.assertEqual(feat["parent"], f"mod:{MOD}")
                self.assertEqual(feat["components"], [{"run_id": run_id, "component": COMPONENT}])
                self.assertEqual(feat.get("requires", []), [])

                if is_iwd:
                    self.assertEqual(run["phase"], "main")
                    self.assertEqual(run["components"][:7], [470, 690, 696, 699, 700, 701, COMPONENT])
                    base_sel = {
                        fid: "on" for fid, row in features.items() if row["decision"] == "default"
                    } | preset
                else:
                    self.assertEqual(run["phase"], "post-eet-end")
                    self.assertEqual(collection["runs"][-1]["run_id"], BG_RUN)
                    self.assertEqual(run["components"][:2], [430, COMPONENT])
                    self.assertEqual(preset[FEATURE], "on")
                    (group,) = [g for g in collection["feature_groups"] if g["id"] == "challenge-mode"]
                    self.assertNotIn(FEATURE, group["members"])
                    base_sel = preset

                baseline = _selected(collection, base_sel)
                self.assertIn((run_id, COMPONENT), baseline)
                self.assertIn((run_id, COMPONENT), _selected(collection, {**base_sel, "mod:eeex": "off"}))
                for disabled in (FEATURE, f"mod:{MOD}"):
                    self.assertNotIn(
                        (run_id, COMPONENT),
                        _selected(collection, {**base_sel, disabled: "off"}),
                        disabled,
                    )

    def test_iwd_0_1_29_release_ledger_hotpatch_and_docs(self) -> None:
        release = json.loads((ROOT / IWD_PROFILE / "release.json").read_text(encoding="utf-8"))
        self.assertIn(release["version"], ("0.1.29", "0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36", "0.1.37", "0.1.38", "0.1.39", "0.1.40", "0.1.41", "0.1.42", "0.1.43", "0.1.44", "0.1.45", "0.1.46", "0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53", "0.1.54", "0.1.55", "0.1.56", "0.1.57", "0.1.58"))
        tauri_iwd = json.loads((ROOT / "app/src-tauri/tauri.iwd.conf.json").read_text(encoding="utf-8"))
        self.assertIn(tauri_iwd["version"], ("0.1.22", "0.1.23", "0.1.24", "0.1.25", "0.1.26", "0.1.27", "0.1.28", "0.1.29", "0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36", "0.1.37", "0.1.38", "0.1.39", "0.1.40", "0.1.41", "0.1.42", "0.1.43", "0.1.44", "0.1.45", "0.1.46", "0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53"))
        ledger = _load(ROOT / f"{IWD_PROFILE}/releases/v0.1.29/ledger.toml")
        self.assertEqual(
            (ledger["recipe_id"], ledger["version"], ledger["supersedes"]),
            ("chriz-easy-iwd", "0.1.29", "0.1.28"),
        )
        (change,) = ledger["changes"]
        self.assertEqual(
            (change["id"], change["save_applicability"], change["urgency"]),
            (PIN, "new-game-only", "informational"),
        )
        self.assertEqual(
            set(change["covers"]),
            {
                f"artifact:{PREVIOUS}",
                f"artifact:{PIN}",
                f"feature:mod:{MOD}",
                f"feature:{FEATURE}",
                f"run:{IWD_RUN}",
            },
        )

        bases = {base["id"]: base for base in _load(ROOT / "hotpatches/iwd/catalog.toml")["bases"]}
        self.assertEqual(bases["iwd-0.1.28"]["content_sha256"], DIGEST_IWD_0128)
        self.assertEqual(bases["iwd-0.1.29"]["recipe_version"], "0.1.29")
        self.assertEqual(bases["iwd-0.1.29"]["label"], "Chriz Easy IWD 0.1.22")
        self.assertEqual(bases["iwd-0.1.29"]["content_sha256"], DIGEST_IWD_0129)

        curation = _load(ROOT / "manifest/curation-map.toml")
        targets = {target["id"]: target for target in curation["targets"]}
        self.assertEqual(targets[FEATURE]["kind"], "feature")
        self.assertEqual(targets[FEATURE]["rows"], [f"CHRIZ-BG-MODPACK:{COMPONENT}"])
        self.assertEqual(targets[FEATURE]["parent"], f"mod:{MOD}")

        catalog = (ROOT / "docs/curation/components/CHRIZ-BG-MODPACK.md").read_text(encoding="utf-8")
        for phrase in (
            "**v0.2.0-alpha.25**",
            "40a9a19",
            "Modpack PR #33",
            f"| {COMPONENT} | {LABEL} | chriz-bg-modpack: Gameplay tweaks | | | default |",
            "85 current or historical entries; the collection exposes 67.",
        ):
            self.assertIn(phrase, catalog)

    def test_static_acceptance_records_cite_pin_commit(self) -> None:
        mod = _load(ROOT / f"manifest/mods/{MOD}.toml")
        if not PIN_COMMIT or mod["artifact_id"] != PIN:
            return
        expected_artifact = "tools/tests/test_dec01_modpack_alpha25_grouped_proficiencies_recipe.py"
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
                self.assertEqual(entry.get("date"), "2026-12-01", f"{rel_path}:{run_id}")
                self.assertEqual(entry.get("status"), "accepted", f"{rel_path}:{run_id}")


if __name__ == "__main__":
    unittest.main()

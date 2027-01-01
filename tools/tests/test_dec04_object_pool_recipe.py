"""December 4 intake: Chriz Object Pool v0.1.0 in both Chriz Easy installers and IWD hotpatch.

Eliminates the Infinity Engine Enhanced Edition 32,768th-game-object bug (instant game-overs,
lost selection circles, and crashes in long uninterrupted sessions without reloading) via pure
EEex runtime hooks (override/M_CZOP.lua). These are static source/package and recipe
assertions only, not a combined collection install or campaign gameplay acceptance.
"""

import json
from pathlib import Path
import tempfile
import tomllib
import unittest

from tools.curated_full_recipe import _effective_features, build_recipe


ROOT = Path(__file__).resolve().parents[2]
PIN_COMMIT = "915862400214ae931eaa4fb2c4db6fe7287ad8d0"
EVIDENCE = (
    "manifest/evidence/"
    "release-intake-20261204-chriz-object-pool-chriz-easy-bg-chriz-easy-iwd.toml"
)
MOD = "chriz-object-pool"
PIN = "chriz-object-pool-0.1.0"
TAG = "v0.1.0"
FILENAME = "chriz-object-pool-v0.1.0.zip"
URL = f"https://github.com/Chrizhermann/chriz-object-pool/releases/download/{TAG}/{FILENAME}"
SHA256 = "3a4cfc269c22ea194cc75962fa42091daec969e1944befdf7d825622380dba8c"
TP2 = "chriz_object_pool/setup-chriz_object_pool.tp2"
TP2_SHA256 = "4ba8f9f82b5b2e1fa02b7e802be3c92d3b89dc3d7125a09dbdeb9a3d1ca282af"
LENGTH = 1_277_510
TAG_COMMIT = "6daa555b642016aee19d319bc26bde4765880fba"
COMPONENTS = [0]
COMPONENT_TITLE = "Recycle game object IDs and slots across long sessions (EEex)"
BG_RUN = "chriz-object-pool-bg2"
IWD_RUN = "chriz-object-pool-main"
FEATURE_0 = "feature:chriz-object-pool:component-0"
MOD_FEATURE = "mod:chriz-object-pool"
HOTPATCH = "chriz-object-pool-0.1.0"


def load(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


def features(collection: dict) -> dict[str, dict]:
    return {feature["id"]: feature for feature in collection["features"]}


class Dec04ChrizObjectPoolIntakeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.temp = tempfile.TemporaryDirectory()
        cls.generated = Path(cls.temp.name) / "recipe"
        build_recipe(ROOT, cls.generated, "0" * 40)
        cls.evidence = load(ROOT / EVIDENCE)
        cls.records = {
            profile: record
            for record in cls.evidence["artifacts"]
            for profile in record["recipe_profiles"]
        }

    @classmethod
    def tearDownClass(cls) -> None:
        cls.temp.cleanup()

    def test_fresh_release_evidence_is_complete(self) -> None:
        self.assertEqual(self.evidence["verified_on"], "2026-12-04")
        self.assertIn("Chriz Object Pool v0.1.0", self.evidence["scope"])
        self.assertIn("campaign playthrough", self.evidence["scope"])
        for profile in ("manifest", "recipes/curated-full-current", "recipes/iwd-current"):
            record = self.records[profile]
            self.assertEqual(record["mod_id"], MOD)
            self.assertEqual(record["artifact_id"], PIN)
            self.assertEqual(record["source_reference"], TAG)
            self.assertEqual(record["source_commit"], TAG_COMMIT)
            self.assertEqual(record["immutable_source_url"], URL)
            self.assertEqual(record["actual_length"], LENGTH)
            self.assertEqual(record["actual_sha256"], SHA256)
            self.assertEqual(record["tp2_sha256"], TP2_SHA256)
            self.assertEqual(record["native_components"], COMPONENTS)
            for flag in (
                "fresh_download",
                "fresh_extraction",
                "published_release_verified",
                "native_component_order_verified",
            ):
                self.assertIs(record[flag], True, flag)

    def test_bg_profiles_pin_and_enable_component_0_after_multiplayer_fix(self) -> None:
        for profile, directory in (
            ("manifest", ROOT / "manifest"),
            ("recipes/curated-full-current", ROOT / "recipes/curated-full-current"),
            ("recipes/curated-full-current", self.generated),
        ):
            with self.subTest(profile=directory):
                record = self.records[profile]
                mod = load(directory / f"mods/{MOD}.toml")
                artifact = load(directory / f"artifacts/{PIN}.toml")
                self.assertEqual(mod["artifact_id"], PIN)
                self.assertEqual(mod["tp2"], TP2)
                self.assertEqual(artifact["version"], TAG.removeprefix("v"))
                self.assertEqual(artifact["source"]["reference"], TAG)
                self.assertEqual(artifact["source"]["expected_filename"], FILENAME)
                self.assertEqual(artifact["archive"]["publish_roots"], ["chriz_object_pool"])
                self.assertEqual(artifact["source"]["url"], record["immutable_source_url"])
                self.assertEqual(artifact["source"]["expected_length"], record["actual_length"])
                self.assertEqual(artifact["source"]["sha256"], record["actual_sha256"])

                collection = load(directory / "collection.toml")
                runs = collection["runs"]
                run_ids = [run["run_id"] for run in runs]
                (run,) = [run for run in runs if run["mod_id"] == MOD]
                self.assertEqual(run["run_id"], BG_RUN)
                self.assertEqual(run["phase"], "post-eet-end")
                self.assertEqual(run["components"], COMPONENTS)
                self.assertEqual(run_ids.index("chriz-multiplayer-fix-bg2") + 1, run_ids.index(BG_RUN))
                self.assertLess(run_ids.index(BG_RUN), run_ids.index("eeexremote-bg2"))

                feature = features(collection)[FEATURE_0]
                self.assertEqual(feature["title"], COMPONENT_TITLE)
                self.assertEqual(feature["category"], "fixes")
                self.assertEqual(feature["group_label"], "Fixes")
                self.assertEqual(feature["source_label"], "Chriz Object Pool")
                self.assertEqual(feature["decision"], "default")
                self.assertEqual(feature["readiness"], "ready")
                self.assertEqual(feature["requires"], ["feature:eeex:mandatory-components"])
                self.assertEqual(feature["components"], [{"run_id": BG_RUN, "component": 0}])

                preset = load(directory / "presets/chris-recommended.toml")["selections"]
                self.assertEqual(preset[FEATURE_0], "on")
                effective = _effective_features(collection, preset)
                self.assertTrue(effective[FEATURE_0])

        known = load(ROOT / "manifest/releases/v0.1.0-alpha.1/known-limitations.toml")
        tail = known["approved_tail_runs"]
        self.assertEqual(tail.index("chriz-multiplayer-fix-bg2") + 1, tail.index(BG_RUN))

        curation = load(ROOT / "manifest/curation-map.toml")
        self.assertIn({"id": "CHRIZ_OBJECT_POOL", "excluded": []}, curation["catalogs"])
        targets = {target["id"]: target for target in curation["targets"]}
        self.assertEqual(targets[FEATURE_0]["rows"], ["CHRIZ_OBJECT_POOL:0"])

    def test_iwd_recipe_hotpatch_docs_and_acceptance_records(self) -> None:
        iwd_dir = ROOT / "recipes/iwd-current"
        mod = load(iwd_dir / f"mods/{MOD}.toml")
        artifact = load(iwd_dir / f"artifacts/{PIN}.toml")
        self.assertEqual(mod["artifact_id"], PIN)
        self.assertEqual(mod["tp2"], TP2)
        self.assertEqual(artifact["source"]["sha256"], SHA256)

        collection = load(iwd_dir / "collection.toml")
        run_ids = [run["run_id"] for run in collection["runs"]]
        (run,) = [run for run in collection["runs"] if run["mod_id"] == MOD]
        self.assertEqual(run["run_id"], IWD_RUN)
        self.assertEqual(run["phase"], "main")
        self.assertEqual(run["components"], COMPONENTS)
        self.assertEqual(run_ids.index("chriz-bg-modpack-main") + 1, run_ids.index(IWD_RUN))
        self.assertLess(run_ids.index(IWD_RUN), run_ids.index("eeexremote-main"))

        by_id = features(collection)
        parent = by_id[MOD_FEATURE]
        self.assertEqual(parent["decision"], "default")
        self.assertEqual(parent["readiness"], "ready")
        child = by_id[FEATURE_0]
        self.assertEqual(child["decision"], "mandatory")
        self.assertEqual(child["parent"], MOD_FEATURE)
        self.assertEqual(child["requires"], ["feature:eeex:component-1"])
        self.assertEqual(child["components"], [{"run_id": IWD_RUN, "component": 0}])

        own_mods = load(ROOT / "manifest/own-mods.toml")
        entry = next(row for row in own_mods["mods"] if row["id"] == MOD)
        self.assertEqual(entry["repository"], "Chrizhermann/chriz-object-pool")

        pin_list = (ROOT / "docs/pin-list-2.7.md").read_text(encoding="utf-8")
        self.assertEqual(
            pin_list.count(f"| Chriz Object Pool | 0.1.0 | `{MOD}` | `{SHA256[:12]}…` |"),
            2,
        )

        iwd_release = json.loads((iwd_dir / "release.json").read_text(encoding="utf-8"))
        self.assertIn(iwd_release["version"], ("0.1.33", "0.1.34", "0.1.35", "0.1.36", "0.1.37", "0.1.38", "0.1.39", "0.1.40", "0.1.41", "0.1.42", "0.1.43", "0.1.44", "0.1.45", "0.1.46", "0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53", "0.1.54", "0.1.55", "0.1.56"))
        bg_release = json.loads((ROOT / "recipes/curated-full-current/release.json").read_text(encoding="utf-8"))
        self.assertIn(bg_release["version"], ("0.1.9", "0.1.10", "0.1.11", "0.1.12", "0.1.13", "0.1.14", "0.1.15", "0.1.16", "0.1.17", "0.1.18", "0.1.19", "0.1.20", "0.1.21", "0.1.22", "0.1.23", "0.1.24", "0.1.25", "0.1.26", "0.1.27", "0.1.28", "0.1.29", "0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34"))

        iwd_ledger = load(iwd_dir / "releases/v0.1.33/ledger.toml")
        self.assertEqual((iwd_ledger["recipe_id"], iwd_ledger["version"], iwd_ledger["supersedes"]), ("chriz-easy-iwd", "0.1.33", "0.1.32"))
        (change,) = iwd_ledger["changes"]
        self.assertEqual(change["save_applicability"], "current-save")
        self.assertEqual(change["urgency"], "recommended")

        catalog = load(ROOT / "hotpatches/iwd/catalog.toml")
        self.assertIn("chriz_object_pool.log", catalog["runtime_files"])
        self.assertIn("chriz_object_pool.log", load(ROOT / "hotpatches/bg/catalog.toml")["runtime_files"])
        (hotpatch,) = [row for row in catalog["hotpatches"] if row["id"] == HOTPATCH]
        earlier = [row["id"] for row in catalog["bases"] if row["id"] not in ("iwd-0.1.33", "iwd-0.1.34", "iwd-0.1.35", "iwd-0.1.36", "iwd-0.1.37", "iwd-0.1.38", "iwd-0.1.39", "iwd-0.1.40", "iwd-0.1.41", "iwd-0.1.42", "iwd-0.1.43", "iwd-0.1.44", "iwd-0.1.45", "iwd-0.1.46", "iwd-0.1.47", "iwd-0.1.48", "iwd-0.1.49", "iwd-0.1.50", "iwd-0.1.51", "iwd-0.1.52", "iwd-0.1.53", "iwd-0.1.54", "iwd-0.1.55", "iwd-0.1.56")]
        self.assertEqual(hotpatch["bases"], earlier)
        self.assertEqual(catalog["hotpatches"][-1]["id"], HOTPATCH)

        if PIN_COMMIT:
            for acceptance_path, subject_id in (
                ("manifest/releases/v0.1.0-alpha.1/acceptance.toml", BG_RUN),
                ("recipes/curated-full-current/releases/v0.1.0-alpha.1/acceptance.toml", BG_RUN),
                ("recipes/iwd-current/releases/v0.1.0-alpha.1/acceptance.toml", IWD_RUN),
            ):
                acceptance = load(ROOT / acceptance_path)
                row = next(r for r in acceptance["evidence"] if r["subject_id"] == subject_id)
                self.assertEqual(row["commit"], PIN_COMMIT)


if __name__ == "__main__":
    unittest.main()

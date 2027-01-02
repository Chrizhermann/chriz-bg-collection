"""November 29 sync intake: Modpack v0.2.0-alpha.23, BG Rebalance v0.8.13, Artisan chriz.8, Chriz IWD Party AI v0.1.0.

Static verification only: release-intake evidence, pins, component wiring in Chriz Easy BG
and Chriz Easy IWD, IWD 0.1.24 ledger + hotpatch digest, and two-commit acceptance records.
"""

import json
from pathlib import Path
import tempfile
import tomllib
import unittest

from tools.curated_full_recipe import _effective_features, build_recipe


ROOT = Path(__file__).resolve().parents[2]
IWD_PROFILE = "recipes/iwd-current"
PIN_COMMIT = "bcb544a6455f274ebc73cf76c93827528a4654b7"

MODPACK_EVIDENCE = "manifest/evidence/release-intake-20261129-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml"
REBALANCE_EVIDENCE = "manifest/evidence/release-intake-20261129-chriz-bg-rebalance-chriz-easy-bg-chriz-easy-iwd.toml"
ARTISAN_EVIDENCE = "manifest/evidence/release-intake-20261129-artisans-kitpack-chriz-easy-bg.toml"
IWD_PARTY_AI_EVIDENCE = "manifest/evidence/release-intake-20261129-chriz-iwd-party-ai-v0.1.0-chriz-easy-iwd.toml"

DIGEST_IWD_0124 = "750b41f5b7cb425239a2d2565ce0a8e4a12310dbd673ab5668a5443a3678df4c"

BG_MODPACK_RUNS = {
    "chriz-bg-modpack-bg2",
    "chriz-bg-modpack-pre-continuity-bg2",
    "chriz-bg-modpack-continuity-bg2",
    "chriz-bg-modpack-late-companions-bg2",
    "chriz-bg-modpack-edwin-bg2",
    "chriz-bg-modpack-baeloth-bg2",
    "chriz-bg-modpack-scrolls-bg2",
}
BG_ARTISAN_RUNS = {
    "artisanskitpack-main-bg2",
    "artisanskitpack-npc-bg2",
    "artisanskitpack-tweak-early-bg2",
    "artisanskitpack-tweak-late-bg2",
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


class Nov29SyncIntakeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.temp = tempfile.TemporaryDirectory()
        cls.generated = Path(cls.temp.name) / "recipe"
        build_recipe(ROOT, cls.generated, "0" * 40)
        cls.bg_directories = [
            ROOT / "manifest",
            ROOT / "recipes/curated-full-current",
            cls.generated,
        ]

    @classmethod
    def tearDownClass(cls) -> None:
        cls.temp.cleanup()

    def test_all_four_release_intake_evidence_files_and_own_mods_exist(self) -> None:
        expected = {
            MODPACK_EVIDENCE: ("chriz-bg-modpack-0.2.0-alpha.23", "0cfb41c96569cdb502328b505f2065f43d2c361c",
                               9_612_234, "cf54aa1264711853d6e93e216ecdc4833acb2dea8baffd39aefa1d9487b73568"),
            REBALANCE_EVIDENCE: ("chriz-bg-rebalance-0.8.13", "1b2d752485c3feed186b11fb619b5c343e4d2954",
                                 1_810_682, "8fc34f46cd9506515fe323c3d8d75bd7d862fa4aba14e5faeae1b5e2e4e67db8"),
            ARTISAN_EVIDENCE: ("artisans-kitpack-4.81a-dev.85928f9-chriz.8", "84d915f3cb03474bdc26a6b198e3a831cbe617e7",
                               89_794_591, "e588ecf83afa92b49426038140a995ff1d593e82714cd7e34ff6b5b78df43a14"),
            IWD_PARTY_AI_EVIDENCE: ("chriz-iwd-party-ai-0.1.0", "c702d6d85ea6c118daa04eb276d77d2b20f31420",
                                    1_281_195, "30f8d759fd77f86ff8aea1f816f6a0a212e880235cec681e989e54229d7cbe78"),
        }
        for rel_path, (artifact_id, commit, length, sha256) in expected.items():
            with self.subTest(evidence=rel_path):
                data = _load(ROOT / rel_path)
                self.assertEqual(data["verified_on"], "2026-11-29")
                self.assertGreaterEqual(len(data["artifacts"]), 1)
                for record in data["artifacts"]:
                    self.assertEqual(record["artifact_id"], artifact_id)
                    self.assertEqual(record["source_commit"], commit)
                    self.assertEqual(record["actual_length"], length)
                    self.assertEqual(record["actual_sha256"], sha256)
                    for flag in (
                        "fresh_download",
                        "fresh_extraction",
                        "published_release_verified",
                        "native_component_order_verified",
                    ):
                        self.assertIs(record[flag], True, flag)

        own_mods = {row["id"]: row for row in _load(ROOT / "manifest/own-mods.toml")["mods"]}
        self.assertEqual(own_mods["chriz-iwd-party-ai"]["repository"], "Chrizhermann/chriz-iwd-party-ai")

    def test_bg_profiles_pin_modpack_rebalance_and_artisan_with_102_136_690_defaults(self) -> None:
        for directory in self.bg_directories:
            with self.subTest(profile=str(directory)):
                self.assertEqual(_load(directory / "mods/chriz-bg-modpack.toml")["artifact_id"], "chriz-bg-modpack-0.2.0-alpha.44")
                self.assertEqual(_load(directory / "mods/chriz-bg-rebalance.toml")["artifact_id"], "chriz-bg-rebalance-0.8.23")
                for mod_id in ("artisanskitpack", "artisanskitpack-npc", "artisanskitpack-tweak"):
                    self.assertEqual(
                        _load(directory / f"mods/{mod_id}.toml")["artifact_id"],
                        "artisans-kitpack-4.81a-dev.85928f9-chriz.9",
                        mod_id,
                    )
                self.assertFalse((directory / "mods/chriz-iwd-party-ai.toml").exists())

                collection = _load(directory / "collection.toml")
                preset = _load(directory / "presets/chris-recommended.toml")["selections"]
                features = {row["id"]: row for row in collection["features"]}
                runs = {row["run_id"]: row for row in collection["runs"]}

                self.assertIn(136, runs["chriz-bg-modpack-bg2"]["components"])
                self.assertIn(690, runs["chriz-bg-modpack-bg2"]["components"])
                self.assertIn(102, runs["chriz-bg-rebalance-bg2"]["components"])

                baseline = _selected(collection, preset)
                self.assertIn(("chriz-bg-modpack-bg2", 136), baseline)
                self.assertIn(("chriz-bg-modpack-bg2", 690), baseline)
                self.assertIn(("chriz-bg-rebalance-bg2", 102), baseline)

                self.assertEqual(features["feature:chriz-bg-modpack:component-690"]["requires"], ["feature:eeex:mandatory-components"])
                self.assertNotIn(("chriz-bg-modpack-bg2", 690), _selected(collection, {**preset, "mod:eeex": "off"}))
                self.assertEqual(features["feature:chriz-bg-modpack:component-136"]["requires"], ["feature:eet:mandatory-components"])

    def test_iwd_profile_wires_modpack_690_696_rebalance_0813_party_ai_and_0124_ledger(self) -> None:
        iwd = ROOT / IWD_PROFILE
        self.assertEqual(_load(iwd / "mods/chriz-bg-modpack.toml")["artifact_id"], "chriz-bg-modpack-0.2.0-alpha.44")
        self.assertEqual(_load(iwd / "mods/chriz-bg-rebalance.toml")["artifact_id"], "chriz-bg-rebalance-0.8.23")
        self.assertEqual(_load(iwd / "mods/chriz-iwd-party-ai.toml")["artifact_id"], "chriz-iwd-party-ai-0.1.0")

        collection = _load(iwd / "collection.toml")
        features = {row["id"]: row for row in collection["features"]}
        runs = {row["run_id"]: row for row in collection["runs"]}
        order = [row["run_id"] for row in collection["runs"]]

        self.assertEqual(runs["chriz-bg-modpack-main"]["components"], [470, 690, 696, 699, 700, 701, 702, 703, 704, 705, 706, 709, 710])
        self.assertEqual(runs["chriz-iwd-party-ai-main"]["components"], [0])
        self.assertEqual(order.index("chriz-iwd-party-dialog-main") + 1, order.index("chriz-iwd-party-ai-main"))
        self.assertLess(order.index("chriz-iwd-party-ai-main"), order.index("chriz-bg-rebalance-main"))

        choices = {fid: "on" for fid, row in features.items() if row["decision"] == "default"}
        baseline = _selected(collection, choices)
        self.assertIn(("chriz-iwd-party-ai-main", 0), baseline)
        self.assertIn(("chriz-bg-modpack-main", 470), baseline)
        self.assertIn(("chriz-bg-modpack-main", 690), baseline)
        self.assertNotIn(("chriz-bg-modpack-main", 696), baseline)

        self.assertIn(("chriz-iwd-party-ai-main", 0), _selected(collection, {**choices, "mod:eeex": "off"}))
        self.assertNotIn(("chriz-bg-modpack-main", 690), _selected(collection, {**choices, "mod:eeex": "off"}))
        self.assertIn(("chriz-bg-modpack-main", 696), _selected(collection, {**choices, "feature:chriz-bg-modpack:component-696": "on"}))

        self.assertIn(json.loads((iwd / "release.json").read_text(encoding="utf-8"))["version"], ("0.1.24", "0.1.25", "0.1.26", "0.1.27", "0.1.28", "0.1.29", "0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36", "0.1.37", "0.1.38", "0.1.39", "0.1.40", "0.1.41", "0.1.42", "0.1.43", "0.1.44", "0.1.45", "0.1.46", "0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53", "0.1.54", "0.1.55", "0.1.56", "0.1.57", "0.1.58"))
        ledger = _load(iwd / "releases/v0.1.24/ledger.toml")
        self.assertEqual((ledger["recipe_id"], ledger["version"], ledger["supersedes"]), ("chriz-easy-iwd", "0.1.24", "0.1.23"))
        bases = {b["id"]: b for b in _load(ROOT / "hotpatches/iwd/catalog.toml")["bases"]}
        self.assertEqual(bases["iwd-0.1.24"]["recipe_version"], "0.1.24")
        self.assertEqual(bases["iwd-0.1.24"]["content_sha256"], DIGEST_IWD_0124)

    def test_static_acceptance_records_cite_pin_commit(self) -> None:
        if not PIN_COMMIT:
            return
        expected_artifact = "tools/tests/test_nov29_sync_modpack_rebalance_artisan_iwd_ai_recipe.py"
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
            unchanged_targets = (
                {"chriz-iwd-party-ai-main"}
                if rel_path.startswith(IWD_PROFILE)
                else set()
            )
            modpack_targets = (
                {"chriz-bg-modpack-main", "chriz-bg-rebalance-main"}
                if rel_path.startswith(IWD_PROFILE)
                else BG_MODPACK_RUNS | BG_ARTISAN_RUNS | {"chriz-bg-rebalance-bg2"}
            )
            for run_id in unchanged_targets:
                entry = by_id[run_id]
                self.assertEqual(entry.get("commit"), PIN_COMMIT, f"{rel_path}:{run_id}")
                self.assertEqual(entry.get("test_artifact"), expected_artifact, f"{rel_path}:{run_id}")
                self.assertEqual(entry.get("date"), "2026-11-29", f"{rel_path}:{run_id}")
                self.assertEqual(entry.get("status"), "accepted", f"{rel_path}:{run_id}")
            for run_id in modpack_targets:
                entry = by_id[run_id]
                self.assertEqual(len(entry.get("commit", "")), 40, f"{rel_path}:{run_id}")
                self.assertEqual(entry.get("status"), "accepted", f"{rel_path}:{run_id}")


if __name__ == "__main__":
    unittest.main()

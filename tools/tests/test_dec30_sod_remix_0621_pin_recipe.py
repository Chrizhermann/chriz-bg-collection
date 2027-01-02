"""December 30 intake: SoD Remix v0.6.21 replaces v0.6.20 in Chriz Easy BG 0.1.35 (0.1.30).

Removes the leftover iron elevator grate, four overhead chains, and orphaned wall occluders
from BD4600 (component 285), replaces them with a seamless carved-basalt floor and glowing
one-way portal, and opens a spoiler-free pure-WeiDU confirmation dialog from either the
center portal or plinth without changing component declarations, curation decisions, run
order, or Chris's Recommended selection. Static source/package assertions only.
"""

import json
from pathlib import Path
import tempfile
import tomllib
import unittest

from tools.curated_full_recipe import build_recipe


ROOT = Path(__file__).resolve().parents[2]
PIN_COMMIT = "04ddaa886a141062494486bfc0cda53a344a57a3"
EVIDENCE = "manifest/evidence/release-intake-20261230-chriz-sod-remix-chriz-easy-bg.toml"
MOD = "chriz-sod-remix"
PIN = "chriz-sod-remix-0.6.21"
PREVIOUS = "chriz-sod-remix-0.6.20"
TAG = "v0.6.21"
FILENAME = "chriz-sod-remix-v0.6.21.zip"
URL = f"https://github.com/Chrizhermann/chriz-sod-rebalance/releases/download/{TAG}/{FILENAME}"
SHA256 = "d5446859082a85ad676e13fffcf3f20d4171b36f01f700d3a281cb37f1f82996"
TP2_SHA256 = "77e09847fb9c63750b5058a81a8dae51e7d2a81c6d02702a9d93c1563fa2573c"
LENGTH = 3_181_467
TAG_COMMIT = "beadbd6146779ac023636ee4b0a05c668ff36308"
RUN_COMPONENTS = [
    100, 110, 115, 120, 130, 135, 140, 150, 145, 160, 170, 180, 175, 177, 185, 190, 195,
    210, 197, 198, 187, 200, 215, 220, 225, 245, 230, 240, 250, 255, 256, 257, 260, 265,
    266, 270, 280, 285, 290, 900, 910, 292, 293, 294,
]


def load(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


class Dec30SodRemixV0621PinTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.temp = tempfile.TemporaryDirectory()
        cls.generated = Path(cls.temp.name) / "recipe"
        build_recipe(ROOT, cls.generated, "0" * 40)
        cls.evidence = load(ROOT / EVIDENCE)
        (cls.record,) = cls.evidence["artifacts"]

    @classmethod
    def tearDownClass(cls) -> None:
        cls.temp.cleanup()

    def test_fresh_release_evidence_keeps_the_native_declarations(self) -> None:
        self.assertEqual(self.evidence["verified_on"], "2026-12-30")
        self.assertIn(f"replaces {PREVIOUS}", self.evidence["scope"])
        self.assertIn("not a WeiDU install or gameplay acceptance", self.evidence["scope"])
        self.assertEqual(self.record["artifact_id"], PIN)
        self.assertEqual(self.record["recipe_profiles"], ["manifest", "recipes/curated-full-current"])
        self.assertEqual(self.record["source_reference"], TAG)
        self.assertEqual(self.record["source_commit"], TAG_COMMIT)
        self.assertEqual(self.record["immutable_source_url"], URL)
        self.assertEqual(self.record["actual_length"], LENGTH)
        self.assertEqual(self.record["actual_sha256"], SHA256)
        self.assertEqual(self.record["tp2_sha256"], TP2_SHA256)
        self.assertEqual(len(self.record["native_components"]), 49)
        for flag in (
            "fresh_download",
            "fresh_extraction",
            "published_release_verified",
            "native_component_order_verified",
        ):
            self.assertIs(self.record[flag], True, flag)

    def test_both_bg_recipes_freeze_the_new_artifact_and_preserve_the_old_one(self) -> None:
        for directory in (ROOT / "manifest", ROOT / "recipes/curated-full-current", self.generated):
            with self.subTest(profile=directory):
                mod = load(directory / f"mods/{MOD}.toml")
                artifact = load(directory / f"artifacts/{PIN}.toml")
                self.assertEqual(mod["artifact_id"], "chriz-sod-remix-0.6.22")
                self.assertTrue((directory / f"artifacts/{PREVIOUS}.toml").is_file())
                self.assertEqual(artifact["version"], TAG.removeprefix("v"))
                self.assertEqual(artifact["source"]["reference"], TAG)
                self.assertEqual(artifact["source"]["expected_filename"], FILENAME)
                for key, evidence_key in (
                    ("url", "immutable_source_url"),
                    ("expected_length", "actual_length"),
                    ("sha256", "actual_sha256"),
                ):
                    self.assertEqual(artifact["source"][key], self.record[evidence_key], key)
                (run,) = [
                    run
                    for run in load(directory / "collection.toml")["runs"]
                    if run["mod_id"] == MOD
                ]
                self.assertEqual(run["components"], RUN_COMPONENTS)

    def test_historical_catalog_ledger_and_app_versions_match_pin(self) -> None:
        catalog = (ROOT / "docs/curation/components/CHRIZ-SOD-REMIX.md").read_text(encoding="utf-8")
        self.assertIn(f"The pinned `{TAG}` release", catalog)
        self.assertIn(f"`{TAG_COMMIT[:7]}`", catalog)
        self.assertIn(EVIDENCE, catalog)
        changelog = (ROOT / "docs/plans/2026-10-14-next-release-changelogs.md").read_text(encoding="utf-8")
        self.assertIn("SoD Remix v0.6.21 (was v0.6.20", changelog)
        bg_release = json.loads(
            (ROOT / "recipes/curated-full-current/release.json").read_text(encoding="utf-8")
        )
        self.assertIn(bg_release["version"], ("0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36"))
        bg_ledger = load(ROOT / "manifest/releases/v0.1.30/ledger.toml")
        self.assertEqual(bg_ledger, load(ROOT / "recipes/curated-full-current/releases/v0.1.30/ledger.toml"))
        self.assertEqual(
            (bg_ledger["recipe_id"], bg_ledger["version"], bg_ledger["supersedes"], bg_ledger["minimum_app_version"]),
            ("chriz-bg-collection", "0.1.30", "0.1.29", "0.1.35"),
        )
        self.assertIn(
            json.loads((ROOT / "app/src-tauri/tauri.conf.json").read_text(encoding="utf-8"))["version"],
            ("0.1.35", "0.1.36", "0.1.37", "0.1.38", "0.1.39", "0.1.40", "0.1.41", "0.1.42"),
        )
        diff_path = ROOT / "engine/tests/fixtures/updates/released-recipe-differences.json"
        (diff,) = [d for d in json.loads(diff_path.read_text(encoding="utf-8")) if d["version"] == "0.1.30"]
        self.assertEqual(diff["from_commit"], "bfffbd1")
        self.assertEqual(diff["subjects"], [f"artifact:{PIN}"])
        self.assertEqual(diff["to_commit"], PIN_COMMIT[:7])


if __name__ == "__main__":
    unittest.main()

"""December 28 intake: SoD Remix v0.6.19 replaces v0.6.18 in Chriz Easy BG 0.1.27 (0.1.24).

The release replaces the Korlasz dungeon bounce with a direct BD0103 Ducal Palace opening
and silent lump-sum XP, moves the Korlasz cellar jailbreak behind the Ducal War Council,
preserves Branwen's BG1 petrification state, and upgrades component 910 to an engine-native
pre-SoD 3-choice Skip modal menu without changing component declarations, curation decisions,
run order, or Chris's Recommended selection. Static source/package assertions only.
"""

import json
from pathlib import Path
import tempfile
import tomllib
import unittest

from tools.curated_full_recipe import build_recipe


ROOT = Path(__file__).resolve().parents[2]
PIN_COMMIT = "b0eccf674b20a438ab5f6de14ff0c6451bb56e7e"
EVIDENCE = "manifest/evidence/release-intake-20261228-chriz-sod-remix-chriz-easy-bg.toml"
MOD = "chriz-sod-remix"
PIN = "chriz-sod-remix-0.6.19"
PREVIOUS = "chriz-sod-remix-0.6.18"
TAG = "v0.6.19"
FILENAME = "chriz-sod-remix-v0.6.19.zip"
SHA256 = "6de6a34b679842769c060bffce008366318f2de325b2921f4c7f7ed4838043be"
TP2_SHA256 = "c26d462aa7e5e438ca2852d53930b4ad803c3c09e6093c06853d10a55fd08885"
LENGTH = 3_119_081
TAG_COMMIT = "a8b165f385681ce0a7a77c9fb785e97cb233027b"
RUN_COMPONENTS = [
    100, 110, 115, 120, 130, 135, 140, 150, 145, 160, 170, 180, 175, 177, 185, 190, 195,
    210, 197, 198, 187, 200, 215, 220, 225, 245, 230, 240, 250, 255, 256, 257, 260, 265,
    266, 270, 280, 285, 290, 900, 910, 292, 293, 294,
]


def load(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


class Dec28SodRemixV0619PinTests(unittest.TestCase):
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
        self.assertEqual(self.evidence["verified_on"], "2026-12-28")
        self.assertIn(f"replaces {PREVIOUS}", self.evidence["scope"])
        self.assertIn("not a WeiDU install or gameplay acceptance", self.evidence["scope"])
        self.assertEqual(self.record["artifact_id"], PIN)
        self.assertEqual(self.record["recipe_profiles"], ["manifest", "recipes/curated-full-current"])
        self.assertEqual(self.record["source_reference"], TAG)
        self.assertEqual(self.record["source_commit"], TAG_COMMIT)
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
                self.assertIn(mod["artifact_id"], (PIN, "chriz-sod-remix-0.6.20", "chriz-sod-remix-0.6.21", "chriz-sod-remix-0.6.22"))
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

    def test_catalog_draft_source_ledger_pin_list_and_app_version_match_pin(self) -> None:
        catalog = (ROOT / "docs/curation/components/CHRIZ-SOD-REMIX.md").read_text(encoding="utf-8")
        self.assertIn("Pinned public release **v0.6.22**", catalog)
        self.assertIn("`b85c610`", catalog)
        self.assertIn(EVIDENCE, catalog)
        changelog = (ROOT / "docs/plans/2026-10-14-next-release-changelogs.md").read_text(encoding="utf-8")
        self.assertIn("SoD Remix v0.6.22 (was v0.6.21", changelog)
        self.assertIn("SoD Remix v0.6.20 (was v0.6.19", changelog)
        sources = (ROOT / "manifest/mod-sources.tsv").read_text(encoding="utf-8")
        self.assertIn("CHRIZ-SOD-REMIX\tchriz-repo\tv0.5.0\tv0.6.22\t2027-01-01\t", sources)
        pin_list = (ROOT / "docs/pin-list-2.7.md").read_text(encoding="utf-8")
        self.assertEqual(
            pin_list.count(f"| CHRIZ-SOD-REMIX | 0.6.22 | `{MOD}` | `7fe5bd1729d1…` |"),
            2,
        )

        bg_release = json.loads(
            (ROOT / "recipes/curated-full-current/release.json").read_text(encoding="utf-8")
        )
        self.assertIn(bg_release["version"], ("0.1.24", "0.1.25", "0.1.26", "0.1.27", "0.1.28", "0.1.29", "0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36"))
        bg_ledger = load(ROOT / "manifest/releases/v0.1.24/ledger.toml")
        self.assertEqual(
            (bg_ledger["recipe_id"], bg_ledger["version"], bg_ledger["supersedes"]),
            ("chriz-bg-collection", "0.1.24", "0.1.23"),
        )
        self.assertIn(
            json.loads((ROOT / "app/src-tauri/tauri.conf.json").read_text(encoding="utf-8"))["version"],
            ("0.1.27", "0.1.28", "0.1.29", "0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36", "0.1.37", "0.1.38", "0.1.39", "0.1.40", "0.1.41", "0.1.42"),
        )

    def test_static_acceptance_record_cites_pin_commit(self) -> None:
        if not PIN_COMMIT:
            return
        expected_artifact = "tools/tests/test_dec28_sod_remix_0619_pin_recipe.py"
        for rel_path in (
            "manifest/releases/v0.1.0-alpha.1/acceptance.toml",
            "recipes/curated-full-current/releases/v0.1.0-alpha.1/acceptance.toml",
        ):
            by_id = {
                entry.get("subject_id"): entry
                for entry in load(ROOT / rel_path).get("evidence", [])
                if entry.get("subject_kind") == "run"
            }
            entry = by_id["chriz-sod-remix-bg2"]
            self.assertEqual(entry.get("status"), "accepted", rel_path)
            if entry.get("test_artifact") == expected_artifact:
                self.assertEqual(entry.get("commit"), PIN_COMMIT, rel_path)
                self.assertEqual(entry.get("date"), "2026-12-28", rel_path)
            else:
                self.assertIn(
                    entry.get("test_artifact"),
                    (
                        "tools/tests/test_dec29_run_modes_and_certificates_recipe.py",
                        "tools/tests/test_dec30_sod_remix_0621_pin_recipe.py",
                        "tools/tests/test_jan01_sod_remix_0622_pin_recipe.py",
                    ),
                    rel_path,
                )


if __name__ == "__main__":
    unittest.main()

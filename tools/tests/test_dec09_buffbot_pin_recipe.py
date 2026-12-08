"""December 9 intake: BuffBot v1.16.3 in both Chriz Easy installers.

Fixes multiplayer guest preset persistence across host save loads, restarts, and mid-session
Character Arbitration handovers by storing guest configs, Slot-0-aligned preset headers/summons,
and classifier overrides locally (`buffbot_mp_guest.lua` with hex `baldur.ini` fallback) while
keeping component declarations (`1`, `0`), order, defaults, and save schema (`v10`) unchanged.
Static source/package assertions only, not a WeiDU installation or gameplay acceptance.
"""

from pathlib import Path
import json
import tempfile
import tomllib
import unittest

from tools.curated_full_recipe import build_recipe


ROOT = Path(__file__).resolve().parents[2]
EVIDENCE = "manifest/evidence/release-intake-20261209-buffbot-chriz-easy-bg-chriz-easy-iwd.toml"
MOD = "buffbot"
PIN = "buffbot-1.16.3"
TAG = "v1.16.3"
FILENAME = "buffbot-v1.16.3.zip"
SHA256 = "bc5063ab60b63b3fdcd0a7f4e0e7cd6a0902e7a41298ec00d3d5055919ac12b9"
LENGTH = 5_799_358
TAG_COMMIT = "8393e7e8329fb4627175685fdf158b86a051c976"
PIN_COMMIT = "3a3dc9a963d78d748d784ab8a3afeb7f3f9f9094"
COMPONENTS = [1, 0]
DIGEST_IWD_0137 = "e7442b2d8d96a0edcc79ecf2b9703e426789e9da290582bb2d6864a0663c7962"


def load(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


class Dec09BuffBotV1163PinTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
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
    def tearDownClass(cls):
        cls.temp.cleanup()

    def test_fresh_release_evidence_is_complete(self):
        self.assertEqual(self.evidence["verified_on"], "2026-12-09")
        self.assertIn("replaces buffbot-1.16.2", self.evidence["scope"])
        self.assertIn("not a WeiDU install or gameplay acceptance", self.evidence["scope"])
        for record in self.records.values():
            self.assertEqual(record["artifact_id"], PIN)
            self.assertEqual(record["source_reference"], TAG)
            self.assertEqual(record["source_commit"], TAG_COMMIT)
            self.assertEqual(record["actual_length"], LENGTH)
            self.assertEqual(record["actual_sha256"], SHA256)
            self.assertEqual(record["native_components"], COMPONENTS)
            for flag in ("fresh_download", "fresh_extraction", "published_release_verified",
                         "native_component_order_verified"):
                self.assertIs(record[flag], True, flag)

    def test_all_shipped_recipes_freeze_the_new_artifact_and_run(self):
        profiles = [
            ("manifest", ROOT / "manifest"),
            ("recipes/curated-full-current", ROOT / "recipes/curated-full-current"),
            ("recipes/curated-full-current", self.generated),
            ("recipes/iwd-current", ROOT / "recipes/iwd-current"),
        ]
        for profile, directory in profiles:
            with self.subTest(profile=directory):
                record = self.records[profile]
                mod = load(directory / f"mods/{MOD}.toml")
                artifact = load(directory / f"artifacts/{PIN}.toml")
                self.assertEqual(mod["artifact_id"], PIN)
                self.assertEqual(artifact["version"], TAG.removeprefix("v"))
                self.assertEqual(artifact["source"]["reference"], TAG)
                self.assertEqual(artifact["source"]["expected_filename"], FILENAME)
                for key, evidence_key in (("url", "immutable_source_url"),
                                          ("expected_length", "actual_length"),
                                          ("sha256", "actual_sha256")):
                    self.assertEqual(artifact["source"][key], record[evidence_key], key)
                (run,) = [run for run in load(directory / "collection.toml")["runs"]
                          if run["mod_id"] == MOD]
                self.assertEqual(run["components"], COMPONENTS)

    def test_catalog_release_text_and_iwd_static_record_name_the_pin(self):
        catalog = (ROOT / "docs/curation/components/BUFFBOT.md").read_text(encoding="utf-8")
        self.assertIn(f"Target release: **{TAG}**", catalog)
        self.assertIn(f"`{TAG_COMMIT[:7]}`", catalog)
        self.assertIn(EVIDENCE, catalog)
        changelog = (ROOT / "docs/plans/2026-10-14-next-release-changelogs.md").read_text(encoding="utf-8")
        self.assertIn("**BuffBot v1.16.3**", changelog)
        self.assertIn("`artifact:buffbot-1.16.3`", changelog)
        acceptance = load(ROOT / "recipes/iwd-current/releases/v0.1.0-alpha.1/acceptance.toml")
        record = next(row for row in acceptance["evidence"] if row["subject_id"] == "buffbot-main")
        self.assertEqual(record["commit"], PIN_COMMIT)
        pin_list = (ROOT / "docs/pin-list-2.7.md").read_text(encoding="utf-8")
        self.assertEqual(pin_list.count(f"| BuffBot | 1.16.3 | `{MOD}` | `{SHA256[:12]}…` |"), 2)

    def test_iwd_0137_ledger_and_runtime_file_rules_cover_mp_guest_store(self):
        iwd_release = json.loads((ROOT / "recipes/iwd-current/release.json").read_text(encoding="utf-8"))
        self.assertEqual(iwd_release["version"], "0.1.37")
        ledger = load(ROOT / "recipes/iwd-current/releases/v0.1.37/ledger.toml")
        self.assertEqual(
            (ledger["recipe_id"], ledger["version"], ledger["supersedes"]),
            ("chriz-easy-iwd", "0.1.37", "0.1.36"),
        )
        self.assertEqual(
            ledger["changes"][0]["covers"],
            ["artifact:buffbot-1.16.2", f"artifact:{PIN}"],
        )
        bg_catalog = load(ROOT / "hotpatches/bg/catalog.toml")
        iwd_catalog = load(ROOT / "hotpatches/iwd/catalog.toml")
        self.assertIn("buffbot_mp_guest.lua", bg_catalog["runtime_files"])
        self.assertIn("buffbot_mp_guest.lua", iwd_catalog["runtime_files"])
        base = next(row for row in iwd_catalog["bases"] if row["id"] == "iwd-0.1.37")
        self.assertEqual(base["recipe_version"], "0.1.37")
        self.assertEqual(base["content_sha256"], DIGEST_IWD_0137)


if __name__ == "__main__":
    unittest.main()

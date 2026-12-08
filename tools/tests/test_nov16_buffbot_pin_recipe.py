"""November 16 intake: BuffBot v1.16.2 in both Chriz Easy installers.

The November 16 intake updates the Italian localization catalog (`buffbot/lang/italian/setup.tra`, 72 entries
updated across the 252-entry catalog) with no runtime Lua logic, `.menu`, component declaration,
order, selected plan or save-schema changes. Static source/package assertions only, not a WeiDU
installation or gameplay acceptance.
The December 9 intake (test_dec09_buffbot_pin_recipe) supersedes this pin with v1.16.3; the
v1.16.2 evidence record and BG historical artifacts stay as verified here.
"""

from pathlib import Path
import tempfile
import tomllib
import unittest

from tools.curated_full_recipe import build_recipe


ROOT = Path(__file__).resolve().parents[2]
EVIDENCE = "manifest/evidence/release-intake-20261116-buffbot-chriz-easy-bg-chriz-easy-iwd.toml"
MOD = "buffbot"
PIN = "buffbot-1.16.2"
SUCCESSOR = "buffbot-1.16.3"
TAG = "v1.16.2"
FILENAME = "buffbot-v1.16.2.zip"
SHA256 = "ab2d95f589111d49f0b1e62cce47c2203e1cede91e7cd2316ffe76ce6ba6924a"
LENGTH = 5_798_498
TAG_COMMIT = "268af1268b07375ac1261d4a16c815e639b0e155"
COMPONENTS = [1, 0]


def load(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


class Nov16BuffBotV1162PinTests(unittest.TestCase):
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
        self.assertEqual(self.evidence["verified_on"], "2026-11-16")
        self.assertIn("replaces buffbot-1.16.1", self.evidence["scope"])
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

    def test_historical_bg_artifacts_stay_and_iwd_replaces_its_artifact(self):
        profiles = [
            ("manifest", ROOT / "manifest", True),
            ("recipes/curated-full-current", ROOT / "recipes/curated-full-current", True),
            ("recipes/curated-full-current", self.generated, True),
            ("recipes/iwd-current", ROOT / "recipes/iwd-current", False),
        ]
        for profile, directory, keeps_history in profiles:
            with self.subTest(profile=directory):
                record = self.records[profile]
                mod = load(directory / f"mods/{MOD}.toml")
                self.assertEqual(mod["artifact_id"], SUCCESSOR)
                artifact_path = directory / f"artifacts/{PIN}.toml"
                if keeps_history:
                    artifact = load(artifact_path)
                    self.assertEqual(artifact["version"], TAG.removeprefix("v"))
                    self.assertEqual(artifact["source"]["reference"], TAG)
                    self.assertEqual(artifact["source"]["expected_filename"], FILENAME)
                    for key, evidence_key in (("url", "immutable_source_url"),
                                              ("expected_length", "actual_length"),
                                              ("sha256", "actual_sha256")):
                        self.assertEqual(artifact["source"][key], record[evidence_key], key)
                else:
                    self.assertFalse(artifact_path.exists())
                (run,) = [run for run in load(directory / "collection.toml")["runs"]
                          if run["mod_id"] == MOD]
                self.assertEqual(run["components"], COMPONENTS)

    def test_catalog_and_historical_release_text_keep_the_v1162_record(self):
        catalog = (ROOT / "docs/curation/components/BUFFBOT.md").read_text(encoding="utf-8")
        self.assertIn(TAG, catalog)
        self.assertIn(f"`{TAG_COMMIT[:7]}`", catalog)
        self.assertIn(EVIDENCE, catalog)
        changelog = (ROOT / "docs/plans/2026-10-14-next-release-changelogs.md").read_text(encoding="utf-8")
        self.assertIn("**BuffBot v1.16.2**", changelog)
        self.assertIn("`artifact:buffbot-1.16.2`", changelog)
        pin_list = (ROOT / "docs/pin-list-2.7.md").read_text(encoding="utf-8")
        self.assertNotIn("| BuffBot | 1.16.2 |", pin_list)


if __name__ == "__main__":
    unittest.main()

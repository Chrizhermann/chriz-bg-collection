"""December 9 intake: SoD Remix v0.6.18 replaces v0.6.17 in Chriz Easy BG.

The release preserves carried BG1/SoD companion continuity and locks Boareskyr
Bridge exits and resting during the post-Siege-Break demolition assault with an
active quest journal entry and guaranteed timer-expiry Game Over, without changing
component declarations, curation decisions, run order or Recommended selection.
Static source/package assertions only.
"""

from pathlib import Path
import tempfile
import tomllib
import unittest

from tools.curated_full_recipe import build_recipe


ROOT = Path(__file__).resolve().parents[2]
EVIDENCE = "manifest/evidence/release-intake-20261209-chriz-sod-remix-chriz-easy-bg.toml"
MOD = "chriz-sod-remix"
PIN = "chriz-sod-remix-0.6.18"
PREVIOUS = "chriz-sod-remix-0.6.17"
TAG = "v0.6.18"
FILENAME = "chriz-sod-remix-v0.6.18.zip"
SHA256 = "e97639ba2540a8bd82b64a15366eb0a266d5c933f55468507ddb46e81c3b8e22"
LENGTH = 3_096_463
TAG_COMMIT = "b74828ea548c3b08f2e2559db6cb0ff2d0abc185"
RUN_COMPONENTS = [
    100, 110, 115, 120, 130, 135, 140, 150, 145, 160, 170, 180, 175, 177, 185, 190, 195,
    210, 197, 198, 187, 200, 215, 220, 225, 245, 230, 240, 250, 255, 256, 257, 260, 265,
    266, 270, 280, 285, 290, 900, 910, 292, 293, 294,
]


def load(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


class Dec09SodRemixV0618PinTests(unittest.TestCase):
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
        self.assertEqual(self.evidence["verified_on"], "2026-12-09")
        self.assertIn(f"replaces {PREVIOUS}", self.evidence["scope"])
        self.assertIn("not a WeiDU install or gameplay acceptance", self.evidence["scope"])
        self.assertEqual(self.record["artifact_id"], PIN)
        self.assertEqual(self.record["recipe_profiles"], ["manifest", "recipes/curated-full-current"])
        self.assertEqual(self.record["source_reference"], TAG)
        self.assertEqual(self.record["source_commit"], TAG_COMMIT)
        self.assertEqual(self.record["actual_length"], LENGTH)
        self.assertEqual(self.record["actual_sha256"], SHA256)
        self.assertEqual(len(self.record["native_components"]), 49)
        for flag in ("fresh_download", "fresh_extraction", "published_release_verified",
                     "native_component_order_verified"):
            self.assertIs(self.record[flag], True, flag)

    def test_both_bg_recipes_freeze_the_new_artifact_and_preserve_the_old_one(self) -> None:
        for directory in (ROOT / "manifest", ROOT / "recipes/curated-full-current", self.generated):
            with self.subTest(profile=directory):
                mod = load(directory / f"mods/{MOD}.toml")
                artifact = load(directory / f"artifacts/{PIN}.toml")
                self.assertEqual(mod["artifact_id"], PIN)
                self.assertTrue((directory / f"artifacts/{PREVIOUS}.toml").is_file())
                self.assertEqual(artifact["version"], TAG.removeprefix("v"))
                self.assertEqual(artifact["source"]["reference"], TAG)
                self.assertEqual(artifact["source"]["expected_filename"], FILENAME)
                for key, evidence_key in (("url", "immutable_source_url"),
                                          ("expected_length", "actual_length"),
                                          ("sha256", "actual_sha256")):
                    self.assertEqual(artifact["source"][key], self.record[evidence_key], key)
                (run,) = [run for run in load(directory / "collection.toml")["runs"]
                          if run["mod_id"] == MOD]
                self.assertEqual(run["components"], RUN_COMPONENTS)

    def test_catalog_draft_source_ledger_and_pin_list_name_the_pin(self) -> None:
        catalog = (ROOT / "docs/curation/components/CHRIZ-SOD-REMIX.md").read_text(encoding="utf-8")
        self.assertIn(f"Pinned public release **{TAG}**", catalog)
        self.assertIn(f"`{TAG_COMMIT[:7]}`", catalog)
        self.assertIn(EVIDENCE, catalog)
        changelog = (ROOT / "docs/plans/2026-10-14-next-release-changelogs.md").read_text(encoding="utf-8")
        self.assertIn("SoD Remix v0.6.18 (was v0.6.17", changelog)
        self.assertIn("**SoD Remix v0.6.18**", changelog)
        sources = (ROOT / "manifest/mod-sources.tsv").read_text(encoding="utf-8")
        self.assertIn(f"\t{TAG}\t2026-12-09\t", sources)
        self.assertIn(self.record["immutable_source_url"], sources)
        pin_list = (ROOT / "docs/pin-list-2.7.md").read_text(encoding="utf-8")
        self.assertEqual(pin_list.count(f"| CHRIZ-SOD-REMIX | 0.6.18 | `{MOD}` | `{SHA256[:12]}…` |"), 2)


if __name__ == "__main__":
    unittest.main()

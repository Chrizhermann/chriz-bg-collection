"""December 20 intake: Chriz BG Modpack v0.2.0-alpha.36 Store & Fence UI.

Pins Chriz BG Modpack v0.2.0-alpha.36 across Chriz Easy BG (0.1.19) and
Chriz Easy IWD (0.1.45). Upgrades Component 701 (Store & Fence) to a 6-tier
immersive word readout by default, adds the live Show Exact Steal Numbers
toggle (+Alert) under EEex Options -> Store & Fence, and hides steal odds
and Tier I-IV badges when the selected character lacks active Pick Pockets
capability. Keeps 708 (app-managed M_CBMQOL.lua) and 710 (pending curation)
excluded. Static source/package assertions only.
"""

import json
from pathlib import Path
import tempfile
import tomllib
import unittest

from tools.curated_full_recipe import build_recipe


ROOT = Path(__file__).resolve().parents[2]
IWD_PROFILE = "recipes/iwd-current"
PIN_COMMIT = "39482300b1b2295df4679b477768a9850b94040c"

EVIDENCE = "manifest/evidence/release-intake-20261220-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml"
MOD = "chriz-bg-modpack"
PIN = "chriz-bg-modpack-0.2.0-alpha.36"
SUCCESSOR = "chriz-bg-modpack-0.2.0-alpha.44"
TAG = "v0.2.0-alpha.36"
SOURCE_COMMIT = "6dcc985686285efd4f2ced738adebd4f6d3fdcc9"
FILENAME = "chriz-bg-modpack-v0.2.0-alpha.36.zip"
URL = f"https://github.com/Chrizhermann/chriz-bg-modpack/releases/download/{TAG}/{FILENAME}"
LENGTH = 10_328_371
SHA256 = "cf35a096beca07302c735cbe51d5612f62a4038f95f2349829649922674ce64c"
TP2_SHA256 = "c83ff24bae0f12985a99a673d0431ce54b248817e8930000888cd1f65743d24e"

DIGEST_IWD_0145 = "2539c7a179b2800d154bbeb96b9c8c1e257606218829f444d26b8405ef253a4f"


def _load(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


class Dec20ModpackAlpha36ImmersiveStealUiTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.temp = tempfile.TemporaryDirectory()
        cls.generated = Path(cls.temp.name) / "recipe"
        build_recipe(ROOT, cls.generated, "0" * 40)

    @classmethod
    def tearDownClass(cls) -> None:
        cls.temp.cleanup()

    def test_fresh_release_evidence_matches_alpha36_pin(self) -> None:
        ev = _load(ROOT / EVIDENCE)
        self.assertEqual(ev["verified_on"], "2026-12-20")
        (rec,) = ev["artifacts"]
        self.assertEqual(rec["artifact_id"], PIN)
        self.assertEqual(rec["recipe_profiles"], ["manifest", "recipes/curated-full-current", IWD_PROFILE])
        self.assertEqual(rec["source_reference"], TAG)
        self.assertEqual(rec["source_commit"], SOURCE_COMMIT)
        self.assertEqual(rec["immutable_source_url"], URL)
        self.assertEqual(rec["actual_length"], LENGTH)
        self.assertEqual(rec["actual_sha256"], SHA256)
        self.assertEqual(rec["tp2_sha256"], TP2_SHA256)
        self.assertIn(701, rec["native_components"])
        self.assertIn(709, rec["native_components"])
        self.assertIn(710, rec["native_components"])
        for flag in ("fresh_download", "fresh_extraction", "published_release_verified", "native_component_order_verified"):
            self.assertIs(rec[flag], True, flag)

    def test_all_profiles_pin_alpha36_and_keep_708_710_excluded(self) -> None:
        for directory in (ROOT / "manifest", ROOT / "recipes/curated-full-current", self.generated, ROOT / IWD_PROFILE):
            mod = _load(directory / "mods" / f"{MOD}.toml")
            self.assertIn(mod["artifact_id"], (PIN, SUCCESSOR), str(directory))
            if directory != ROOT / IWD_PROFILE or mod["artifact_id"] == PIN:
                art = _load(directory / "artifacts" / f"{PIN}.toml")
                self.assertEqual(art["source"]["expected_length"], LENGTH)
                self.assertEqual(art["source"]["sha256"], SHA256)

        for curated_dir in (ROOT / "recipes/curated-full-current", self.generated):
            curated = _load(curated_dir / "collection.toml")
            ids = {f["id"] for f in curated["features"]}
            self.assertIn("feature:chriz-bg-modpack:component-701", ids)
            self.assertIn("feature:chriz-bg-modpack:component-709", ids)
            self.assertNotIn("feature:chriz-bg-modpack:component-708", ids)
            self.assertIn("feature:chriz-bg-modpack:component-710", ids)

    def test_iwd_release_0145_and_hotpatch_base(self) -> None:
        rel = json.loads((ROOT / IWD_PROFILE / "release.json").read_text(encoding="utf-8"))
        self.assertIn(rel["version"], ("0.1.45", "0.1.46", "0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53", "0.1.54", "0.1.55", "0.1.56", "0.1.57", "0.1.58"))
        ledger = _load(ROOT / IWD_PROFILE / "releases/v0.1.45/ledger.toml")
        self.assertEqual(ledger["supersedes"], "0.1.44")
        covers = {c for ch in ledger["changes"] for c in ch["covers"]}
        self.assertIn("artifact:chriz-bg-modpack-0.2.0-alpha.32", covers)
        self.assertIn(f"artifact:{PIN}", covers)
        self.assertFalse((ROOT / IWD_PROFILE / "artifacts/chriz-bg-modpack-0.2.0-alpha.34.toml").exists())
        catalog = _load(ROOT / "hotpatches/iwd/catalog.toml")
        base = next(b for b in catalog["bases"] if b["id"] == "iwd-0.1.45")
        self.assertEqual(base["recipe_version"], "0.1.45")
        self.assertEqual(base["content_sha256"], DIGEST_IWD_0145)

    def test_acceptance_records_point_to_alpha36_intake_test(self) -> None:
        for rel, run_id in (
            ("manifest/releases/v0.1.0-alpha.1/acceptance.toml", "chriz-bg-modpack-pre-continuity-bg2"),
            ("manifest/releases/v0.1.0-alpha.1/acceptance.toml", "chriz-bg-modpack-continuity-bg2"),
            ("manifest/releases/v0.1.0-alpha.1/acceptance.toml", "chriz-bg-modpack-late-companions-bg2"),
            ("recipes/iwd-current/releases/v0.1.0-alpha.1/acceptance.toml", "chriz-bg-modpack-main"),
        ):
            acc = _load(ROOT / rel)
            ev = next(e for e in acc["evidence"] if e["subject_id"] == run_id and e["kind"] == "static-test")
            self.assertIn(
                ev["test_artifact"],
                (
                    "tools/tests/test_dec20_modpack_alpha36_immersive_steal_ui_recipe.py",
                    "tools/tests/test_dec20_enable_modpack_710_spell_learn_xp_recipe.py",
                    "tools/tests/test_dec28_live_options_bundle_recipe.py",
                    "tools/tests/test_jan02_infinity_chargen_recipe.py",
                ),
                rel,
            )
            if ev["test_artifact"] == "tools/tests/test_dec20_modpack_alpha36_immersive_steal_ui_recipe.py":
                self.assertEqual(ev["commit"], PIN_COMMIT, rel)
                self.assertEqual(ev["date"], "2026-12-20")


if __name__ == "__main__":
    unittest.main()

"""December 19 intake: Chriz BG Modpack v0.2.0-alpha.34 Safana Abettor & Join-XP.

Pins Chriz BG Modpack v0.2.0-alpha.34 across Chriz Easy BG (curated recipe)
and Chriz Easy IWD (0.1.45). Adds default component 226 (Safana: Bard - Abettor
of Mask) in chriz-bg-modpack-pre-continuity-bg2 after 225, requiring mod:safana
and feature:bardicwonders:component-1004; keeps 708 (app-managed M_CBMQOL.lua)
and default EEex component 709 (Container QoL), keeping 708 (app-managed M_CBMQOL.lua)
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
PIN_COMMIT = "eb33660d232c39342bf1e66ddae4cda058d01f2a"

EVIDENCE = "manifest/evidence/release-intake-20261219-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml"
MOD = "chriz-bg-modpack"
PIN = "chriz-bg-modpack-0.2.0-alpha.34"
TAG = "v0.2.0-alpha.34"
SOURCE_COMMIT = "5115dba3e5b8c7c06fa9a9b2308d25f8927dda53"
FILENAME = "chriz-bg-modpack-v0.2.0-alpha.34.zip"
URL = f"https://github.com/Chrizhermann/chriz-bg-modpack/releases/download/{TAG}/{FILENAME}"
LENGTH = 10_315_325
SHA256 = "4048f1a4286d48f860cf01ac5cb2d5226b27814f87b06d786de7420a605e9701"
TP2_SHA256 = "494cb86844e8a6883d82fa698bf3377cf292baecfabcf91f24b92da0e50929b6"

DIGEST_IWD_0145 = "7d6f31e4aa902a028dd8eded22be918c7fd3fb6968d047f1db78d2b02ac03995"
FEATURE_226_ID = "feature:chriz-bg-modpack:component-226"


def _load(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


class Dec19ModpackAlpha34SafanaAbettorTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.temp = tempfile.TemporaryDirectory()
        cls.generated = Path(cls.temp.name) / "recipe"
        build_recipe(ROOT, cls.generated, "0" * 40)

    @classmethod
    def tearDownClass(cls) -> None:
        cls.temp.cleanup()

    def test_fresh_release_evidence_matches_alpha34_pin(self) -> None:
        ev = _load(ROOT / EVIDENCE)
        self.assertEqual(ev["verified_on"], "2026-12-19")
        (rec,) = ev["artifacts"]
        self.assertEqual(rec["artifact_id"], PIN)
        self.assertEqual(rec["recipe_profiles"], ["manifest", "recipes/curated-full-current", IWD_PROFILE])
        self.assertEqual(rec["source_reference"], TAG)
        self.assertEqual(rec["source_commit"], SOURCE_COMMIT)
        self.assertEqual(rec["immutable_source_url"], URL)
        self.assertEqual(rec["actual_length"], LENGTH)
        self.assertEqual(rec["actual_sha256"], SHA256)
        self.assertEqual(rec["tp2_sha256"], TP2_SHA256)
        self.assertIn(226, rec["native_components"])
        for flag in ("fresh_download", "fresh_extraction", "published_release_verified", "native_component_order_verified"):
            self.assertIs(rec[flag], True, flag)

    def test_all_profiles_pin_alpha34_and_wire_safana_abettor_226(self) -> None:
        for directory in (ROOT / "manifest", ROOT / "recipes/curated-full-current", self.generated, ROOT / IWD_PROFILE):
            mod = _load(directory / "mods" / f"{MOD}.toml")
            self.assertIn(mod["artifact_id"], (PIN, "chriz-bg-modpack-0.2.0-alpha.37", "chriz-bg-modpack-0.2.0-alpha.44"), str(directory))
            if mod["artifact_id"] == PIN or directory != ROOT / IWD_PROFILE:
                art = _load(directory / "artifacts" / f"{PIN}.toml")
                self.assertEqual(art["source"]["expected_length"], LENGTH)
                self.assertEqual(art["source"]["sha256"], SHA256)

        fallback = _load(ROOT / "manifest/collection.toml")
        f226_fb = next(f for f in fallback["features"] if f["id"] == FEATURE_226_ID)
        self.assertEqual(f226_fb["decision"], "default")
        self.assertEqual(f226_fb["readiness"], "blocked")
        self.assertEqual(f226_fb["requires"], ["mod:safana"])
        fb_lims = _load(ROOT / "manifest/releases/v0.1.0-alpha.1/known-limitations.toml")
        self.assertIn(FEATURE_226_ID, {o["feature_id"] for o in fb_lims["omissions"]})

        for curated_dir in (ROOT / "recipes/curated-full-current", self.generated):
            curated = _load(curated_dir / "collection.toml")
            run = next(r for r in curated["runs"] if r["run_id"] == "chriz-bg-modpack-pre-continuity-bg2")
            self.assertEqual(run["components"][run["components"].index(225) + 1], 226)
            f226 = next(f for f in curated["features"] if f["id"] == FEATURE_226_ID)
            self.assertEqual(f226["decision"], "default")
            self.assertEqual(f226["readiness"], "ready")
            self.assertEqual(f226["requires"], ["mod:safana", "feature:bardicwonders:component-1004"])
            self.assertNotIn("unavailable_reason", f226)
            ids = {f["id"] for f in curated["features"]}
            self.assertNotIn("feature:chriz-bg-modpack:component-708", ids)
            self.assertIn("feature:chriz-bg-modpack:component-709", ids)
            needs = [
                n for n in curated["component_needs"]
                if n["component"] == {"run_id": "chriz-bg-modpack-pre-continuity-bg2", "component": 226}
            ]
            self.assertEqual(needs, [{
                "component": {"run_id": "chriz-bg-modpack-pre-continuity-bg2", "component": 226},
                "needs": [{"run_id": "bardicwonders-bg2", "component": 1004}],
            }])
            lims = _load(curated_dir / "releases/v0.1.0-alpha.1/known-limitations.toml")
            self.assertNotIn(FEATURE_226_ID, {o["feature_id"] for o in lims["omissions"]})
            preset = _load(curated_dir / "presets/chris-recommended.toml")
            self.assertEqual(preset["selections"].get(FEATURE_226_ID), "on")

    def test_iwd_release_0145_and_hotpatch_base(self) -> None:
        rel = json.loads((ROOT / IWD_PROFILE / "release.json").read_text(encoding="utf-8"))
        self.assertIn(rel["version"], ("0.1.45", "0.1.46", "0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53", "0.1.54", "0.1.55", "0.1.56", "0.1.57", "0.1.58"))
        ledger = _load(ROOT / IWD_PROFILE / "releases/v0.1.45/ledger.toml")
        self.assertEqual(ledger["supersedes"], "0.1.44")
        covers = {c for ch in ledger["changes"] for c in ch["covers"]}
        self.assertIn("artifact:chriz-bg-modpack-0.2.0-alpha.32", covers)
        self.assertTrue(f"artifact:{PIN}" in covers or "artifact:chriz-bg-modpack-0.2.0-alpha.36" in covers)
        self.assertFalse((ROOT / IWD_PROFILE / "artifacts/chriz-bg-modpack-0.2.0-alpha.32.toml").exists())
        catalog = _load(ROOT / "hotpatches/iwd/catalog.toml")
        base = next(b for b in catalog["bases"] if b["id"] == "iwd-0.1.45")
        self.assertEqual(base["recipe_version"], "0.1.45")
        self.assertIn(base["content_sha256"], (DIGEST_IWD_0145, "2539c7a179b2800d154bbeb96b9c8c1e257606218829f444d26b8405ef253a4f"))

    def test_acceptance_records_point_to_alpha34_intake_test(self) -> None:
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
                    "tools/tests/test_dec19_modpack_alpha34_safana_abettor_recipe.py",
                    "tools/tests/test_dec20_modpack_alpha36_immersive_steal_ui_recipe.py",
                    "tools/tests/test_dec20_enable_modpack_710_spell_learn_xp_recipe.py",
                    "tools/tests/test_dec28_live_options_bundle_recipe.py",
                    "tools/tests/test_jan02_infinity_chargen_recipe.py",
                ),
                rel,
            )
            if ev["test_artifact"] == "tools/tests/test_dec19_modpack_alpha34_safana_abettor_recipe.py":
                self.assertEqual(ev["commit"], PIN_COMMIT, rel)
                self.assertEqual(ev["date"], "2026-12-19")


if __name__ == "__main__":
    unittest.main()

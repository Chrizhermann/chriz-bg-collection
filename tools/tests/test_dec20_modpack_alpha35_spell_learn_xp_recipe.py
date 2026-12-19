"""December 20 intake: Chriz BG Modpack v0.2.0-alpha.35 Once-per-spell scribing XP (710).

Pins Chriz BG Modpack v0.2.0-alpha.35 across Chriz Easy BG (0.1.24 / curated 0.1.20)
and Chriz Easy IWD (0.1.39 / 0.1.46). Adds optional Challenge Mode EEex component 710
(Once-per-spell scribing XP) in chriz-bg-modpack-scrolls-bg2 and challenge-mode (BG)
and chriz-bg-modpack-main (IWD), right after 709, keeping 226, 709, and app-managed 708
unchanged. Static source/package assertions only.
"""

import json
from pathlib import Path
import tempfile
import tomllib
import unittest

from tools.curated_full_recipe import build_recipe


ROOT = Path(__file__).resolve().parents[2]
IWD_PROFILE = "recipes/iwd-current"
PIN_COMMIT = "4fc4eaed3dd6eb6ff9e19548618edf62d2d42050"

EVIDENCE = "manifest/evidence/release-intake-20261220-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml"
MOD = "chriz-bg-modpack"
PIN = "chriz-bg-modpack-0.2.0-alpha.35"
TAG = "v0.2.0-alpha.35"
SOURCE_COMMIT = "c1d813784afd23f910cefed14ff8ba4b05ae2051"
FILENAME = "chriz-bg-modpack-v0.2.0-alpha.35.zip"
URL = f"https://github.com/Chrizhermann/chriz-bg-modpack/releases/download/{TAG}/{FILENAME}"
LENGTH = 10_326_390
SHA256 = "5985e64a21ef612b118b2f616929aa31ea9e89f6ca004f66434305b87b290207"
TP2_SHA256 = "22a3f5effa582aa14684177636ebd32d972456f7a41aee187069dbf6bd561114"

DIGEST_IWD_0146 = "9aeee16c2d56e6a16b8b30f8c5bad9d5a455547988ee7446b424f988150fec3b"
FEATURE_710_ID = "feature:chriz-bg-modpack:component-710"


def _load(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


class Dec20ModpackAlpha35SpellLearnXpTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.temp = tempfile.TemporaryDirectory()
        cls.generated = Path(cls.temp.name) / "recipe"
        build_recipe(ROOT, cls.generated, "0" * 40)

    @classmethod
    def tearDownClass(cls) -> None:
        cls.temp.cleanup()

    def test_fresh_release_evidence_matches_alpha35_pin(self) -> None:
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
        self.assertIn(710, rec["native_components"])
        for flag in ("fresh_download", "fresh_extraction", "published_release_verified", "native_component_order_verified"):
            self.assertIs(rec[flag], True, flag)

    def test_all_profiles_pin_alpha35_and_wire_710_optional(self) -> None:
        for directory in (ROOT / "manifest", ROOT / "recipes/curated-full-current", self.generated, ROOT / IWD_PROFILE):
            mod = _load(directory / "mods" / f"{MOD}.toml")
            self.assertEqual(mod["artifact_id"], PIN, str(directory))
            art = _load(directory / "artifacts" / f"{PIN}.toml")
            self.assertEqual(art["source"]["expected_length"], LENGTH)
            self.assertEqual(art["source"]["sha256"], SHA256)

        for bg_dir in (ROOT / "manifest", ROOT / "recipes/curated-full-current", self.generated):
            bg = _load(bg_dir / "collection.toml")
            cm = next(g for g in bg["feature_groups"] if g["id"] == "challenge-mode")
            self.assertIn(FEATURE_710_ID, cm["members"])
            run = next(r for r in bg["runs"] if r["run_id"] == "chriz-bg-modpack-scrolls-bg2")
            self.assertEqual(run["components"][run["components"].index(709) + 1], 710)
            f710 = next(f for f in bg["features"] if f["id"] == FEATURE_710_ID)
            self.assertEqual(f710["decision"], "optional")
            self.assertEqual(f710["readiness"], "ready")
            self.assertEqual(f710["requires"], ["feature:eeex:mandatory-components"])
            self.assertEqual(f710["components"], [{"run_id": "chriz-bg-modpack-scrolls-bg2", "component": 710}])
            preset = _load(bg_dir / "presets/chris-recommended.toml")
            self.assertNotEqual(preset["selections"].get(FEATURE_710_ID), "on")
            ids = {f["id"] for f in bg["features"]}
            self.assertNotIn("feature:chriz-bg-modpack:component-708", ids)
            self.assertIn("feature:chriz-bg-modpack:component-709", ids)

        iwd = _load(ROOT / IWD_PROFILE / "collection.toml")
        iwd_run = next(r for r in iwd["runs"] if r["run_id"] == "chriz-bg-modpack-main")
        self.assertEqual(iwd_run["components"][iwd_run["components"].index(709) + 1], 710)
        f710_iwd = next(f for f in iwd["features"] if f["id"] == FEATURE_710_ID)
        self.assertEqual(f710_iwd["decision"], "optional")
        self.assertEqual(f710_iwd["readiness"], "ready")
        self.assertEqual(f710_iwd["requires"], ["feature:eeex:component-1"])
        self.assertEqual(f710_iwd["components"], [{"run_id": "chriz-bg-modpack-main", "component": 710}])

    def test_iwd_release_0146_and_hotpatch_base(self) -> None:
        rel = json.loads((ROOT / IWD_PROFILE / "release.json").read_text(encoding="utf-8"))
        self.assertEqual(rel["version"], "0.1.46")
        ledger = _load(ROOT / IWD_PROFILE / "releases/v0.1.46/ledger.toml")
        self.assertEqual(ledger["supersedes"], "0.1.45")
        covers = {c for ch in ledger["changes"] for c in ch["covers"]}
        self.assertIn("artifact:chriz-bg-modpack-0.2.0-alpha.34", covers)
        self.assertIn(f"artifact:{PIN}", covers)
        self.assertFalse((ROOT / IWD_PROFILE / "artifacts/chriz-bg-modpack-0.2.0-alpha.34.toml").exists())
        catalog = _load(ROOT / "hotpatches/iwd/catalog.toml")
        base = next(b for b in catalog["bases"] if b["id"] == "iwd-0.1.46")
        self.assertEqual(base["recipe_version"], "0.1.46")
        self.assertEqual(base["content_sha256"], DIGEST_IWD_0146)

    def test_runtime_log_listed_in_hotpatch_catalogs(self) -> None:
        for rel in ("hotpatches/bg/catalog.toml", "hotpatches/iwd/catalog.toml"):
            cat = _load(ROOT / rel)
            self.assertIn("chriz_spell_learn_xp.log", cat["runtime_files"], rel)

    def test_acceptance_records_point_to_alpha35_intake_test(self) -> None:
        for rel, run_id in (
            ("manifest/releases/v0.1.0-alpha.1/acceptance.toml", "chriz-bg-modpack-scrolls-bg2"),
            ("recipes/iwd-current/releases/v0.1.0-alpha.1/acceptance.toml", "chriz-bg-modpack-main"),
        ):
            acc = _load(ROOT / rel)
            ev = next(e for e in acc["evidence"] if e["subject_id"] == run_id and e["kind"] == "static-test")
            self.assertEqual(ev["commit"], PIN_COMMIT, rel)
            self.assertEqual(ev["test_artifact"], "tools/tests/test_dec20_modpack_alpha35_spell_learn_xp_recipe.py")
            self.assertEqual(ev["date"], "2026-12-20")


if __name__ == "__main__":
    unittest.main()

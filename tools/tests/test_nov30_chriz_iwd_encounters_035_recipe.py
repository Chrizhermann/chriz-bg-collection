"""November 30 intake and release: Chriz IWD Encounters v0.3.5 in Chriz Easy IWD 0.1.19 (0.1.26)."""

import json
import tomllib
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
EVIDENCE = "manifest/evidence/release-intake-20261130-chriz-iwd-encounters-chriz-easy-iwd.toml"
MOD = "chriz-iwd-encounters"
PIN = "chriz-iwd-encounters-0.3.5"
SUCCESSOR = "chriz-iwd-encounters-0.3.6"
PRIOR_PIN = "chriz-iwd-encounters-0.3.4"
TAG = "v0.3.5"
FILENAME = "chriz-iwd-encounters-v0.3.5.zip"
URL = f"https://github.com/Chrizhermann/chriz-iwd-encounters/releases/download/{TAG}/{FILENAME}"
SHA256 = "83c838611358925aaa3e6cc3c6f83288319f8a0c20309fd1a894785d1690adfa"
TP2_SHA256 = "09481e7a2b31c1b501184291c64f630777d03349c90fa0270dd029676bd0683b"
LENGTH = 776_942
TAG_COMMIT = "987c97171bd346af29182a3e61fee8a6f6368f2e"
PIN_COMMIT = "142fcfbfde62dd5c8febd04b4824fa6db59c5eb2"
DIGEST_0126 = "fcbb1e606e7d647d8771dd796bf15cc01d2af2ddfbc77b4433e8f65201a8ae8e"
COMPONENTS = [100, 110, 120, 200, 300, 310, 320, 330, 340, 350, 360, 370, 380, 390, 400, 410, 420, 500]
HOTPATCH_ID = "chriz-iwd-encounters-0.3.5-yxunomei"
HOTPATCH_COMPONENTS = [100, 110, 120, 200, 300, 310, 315, 320, 330, 340, 350, 360, 370, 380, 390, 400, 410, 420, 425, 500]
RECIPE = "recipes/iwd-current"


def load(rel: str) -> dict:
    return tomllib.loads((ROOT / rel).read_text(encoding="utf-8"))


class Nov30ChrizIwdEncounters035RecipeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.evidence = load(EVIDENCE)
        (cls.record,) = cls.evidence["artifacts"]

    def test_fresh_release_evidence_matches_v0_3_5(self) -> None:
        self.assertEqual(self.evidence["verified_on"], "2026-11-30")
        self.assertEqual(self.record["artifact_id"], PIN)
        self.assertEqual(self.record["source_reference"], TAG)
        self.assertEqual(self.record["source_commit"], TAG_COMMIT)
        self.assertEqual(self.record["immutable_source_url"], URL)
        self.assertEqual(self.record["actual_length"], LENGTH)
        self.assertEqual(self.record["actual_sha256"], SHA256)
        self.assertEqual(self.record["tp2_sha256"], TP2_SHA256)
        self.assertEqual(self.record["native_components"], HOTPATCH_COMPONENTS)

    def test_iwd_recipe_pins_v0_3_5_and_hotpatch_315(self) -> None:
        mod = load(f"{RECIPE}/mods/{MOD}.toml")
        self.assertIn(mod["artifact_id"], (PIN, SUCCESSOR))
        self.assertEqual([item["id"] for item in mod["components"]], COMPONENTS)
        self.assertFalse((ROOT / f"{RECIPE}/artifacts/{PRIOR_PIN}.toml").exists())

        ledger = load(f"{RECIPE}/releases/v0.1.26/ledger.toml")
        self.assertEqual((ledger["recipe_id"], ledger["version"], ledger["supersedes"]), ("chriz-easy-iwd", "0.1.26", "0.1.25"))

        catalog = load("hotpatches/iwd/catalog.toml")
        bases = {base["id"]: base for base in catalog["bases"]}
        self.assertEqual(bases["iwd-0.1.26"]["recipe_version"], "0.1.26")
        self.assertEqual(bases["iwd-0.1.26"]["label"], "Chriz Easy IWD 0.1.19")
        if DIGEST_0126 != "0" * 64:
            self.assertEqual(bases["iwd-0.1.26"]["content_sha256"], DIGEST_0126)

        hotpatch = next(row for row in catalog["hotpatches"] if row["id"] == HOTPATCH_ID)
        self.assertEqual(hotpatch["artifact"], PIN)
        self.assertEqual(hotpatch["mod"], PIN)
        self.assertEqual(hotpatch["components"], [315])
        self.assertEqual(hotpatch["requires_components"], [{"mod": MOD, "any_of": [310]}])
        self.assertEqual(hotpatch["changes"][0]["save_applicability"], "before-event")

        if PIN_COMMIT and mod["artifact_id"] == PIN:
            acceptance = load(f"{RECIPE}/releases/v0.1.0-alpha.1/acceptance.toml")["evidence"]
            (record,) = [row for row in acceptance if row["subject_id"] == "chriz-iwd-encounters-main"]
            self.assertEqual(record["commit"], PIN_COMMIT)


if __name__ == "__main__":
    unittest.main()

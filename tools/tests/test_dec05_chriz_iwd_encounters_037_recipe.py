"""December 5 intake and candidate: Chriz IWD Encounters v0.3.7 in Chriz Easy IWD 0.1.28 (0.1.35)."""

import json
import tomllib
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
EVIDENCE = "manifest/evidence/release-intake-20261205-chriz-iwd-encounters-chriz-easy-iwd.toml"
MOD = "chriz-iwd-encounters"
PIN = "chriz-iwd-encounters-0.3.7"
PRIOR_PIN = "chriz-iwd-encounters-0.3.6"
TAG = "v0.3.7"
FILENAME = "chriz-iwd-encounters-v0.3.7.zip"
URL = f"https://github.com/Chrizhermann/chriz-iwd-encounters/releases/download/{TAG}/{FILENAME}"
SHA256 = "2e39afbb7248bfbb28a2714f2cee0f160c365b5fa19cb6782c556ad608f0c521"
TP2_SHA256 = "735074dd13dc8d0573ed3d8b2d656ae28162d0e4dd8e22cb3e74bde040905998"
LENGTH = 809_470
TAG_COMMIT = "7231d8098a0810f2b7f2d58009012367ee5fa111"
PIN_COMMIT = "987f577302fa861920e8300586502d9cab5ba9d4"
DIGEST_0135 = "a1525e4151a1da2dc9cdddae331c6693000897fecf052856ebb65e8c239eec20"
COMPONENTS = [100, 110, 120, 200, 300, 310, 320, 330, 340, 350, 360, 370, 380, 390, 400, 410, 420, 500]
HOTPATCH_ID = "chriz-iwd-encounters-0.3.7-hold-spells"
HOTPATCH_COMPONENTS = [100, 110, 120, 125, 200, 300, 310, 315, 320, 330, 340, 350, 360, 370, 380, 390, 400, 410, 420, 425, 426, 500]
RECIPE = "recipes/iwd-current"


def load(rel: str) -> dict:
    return tomllib.loads((ROOT / rel).read_text(encoding="utf-8"))


class Dec05ChrizIwdEncounters037RecipeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.evidence = load(EVIDENCE)
        (cls.record,) = cls.evidence["artifacts"]

    def test_candidate_evidence_matches_v0_3_7(self) -> None:
        self.assertEqual(self.evidence["verified_on"], "2026-12-05")
        self.assertEqual(self.record["artifact_id"], PIN)
        self.assertEqual(self.record["source_reference"], TAG)
        self.assertEqual(self.record["source_commit"], TAG_COMMIT)
        self.assertEqual(self.record["planned_source_url"], URL)
        self.assertEqual(self.record["actual_length"], LENGTH)
        self.assertEqual(self.record["actual_sha256"], SHA256)
        self.assertEqual(self.record["tp2_sha256"], TP2_SHA256)
        self.assertEqual(self.record["native_components"], HOTPATCH_COMPONENTS)
        self.assertTrue(self.record["native_component_order_verified"])

    def test_iwd_recipe_pins_v0_3_7_and_hotpatch_125(self) -> None:
        mod = load(f"{RECIPE}/mods/{MOD}.toml")
        self.assertEqual(mod["artifact_id"], PIN)
        self.assertEqual([item["id"] for item in mod["components"]], COMPONENTS)
        self.assertFalse((ROOT / f"{RECIPE}/artifacts/{PRIOR_PIN}.toml").exists())

        release = json.loads((ROOT / f"{RECIPE}/release.json").read_text(encoding="utf-8"))
        self.assertIn(release["version"], ("0.1.35", "0.1.36", "0.1.37", "0.1.38", "0.1.39", "0.1.40", "0.1.41", "0.1.42", "0.1.43", "0.1.44", "0.1.45", "0.1.46", "0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53", "0.1.54", "0.1.55", "0.1.56", "0.1.57", "0.1.58"))

        ledger = load(f"{RECIPE}/releases/v0.1.35/ledger.toml")
        self.assertEqual((ledger["recipe_id"], ledger["version"], ledger["supersedes"]), ("chriz-easy-iwd", "0.1.35", "0.1.34"))

        catalog = load("hotpatches/iwd/catalog.toml")
        bases = {base["id"]: base for base in catalog["bases"]}
        self.assertEqual(bases["iwd-0.1.35"]["recipe_version"], "0.1.35")
        self.assertEqual(bases["iwd-0.1.35"]["label"], "Chriz Easy IWD 0.1.28")
        if DIGEST_0135 != "0" * 64:
            self.assertEqual(bases["iwd-0.1.35"]["content_sha256"], DIGEST_0135)

        hotpatch = next(row for row in catalog["hotpatches"] if row["id"] == HOTPATCH_ID)
        self.assertEqual(hotpatch["artifact"], PIN)
        self.assertEqual(hotpatch["mod"], PIN)
        self.assertEqual(hotpatch["components"], [125])
        self.assertEqual(hotpatch.get("requires_components", []), [])
        # From 0.1.35 onward the recipe already installs this fix.
        earlier = [
            base["id"] for base in catalog["bases"]
            if tuple(map(int, base["recipe_version"].split("."))) < (0, 1, 35)
        ]
        self.assertEqual(hotpatch["bases"], earlier)
        self.assertEqual(len(hotpatch["changes"]), 1)
        self.assertEqual(hotpatch["changes"][0]["save_applicability"], "current-save")

        if PIN_COMMIT:
            acceptance = load(f"{RECIPE}/releases/v0.1.0-alpha.1/acceptance.toml")["evidence"]
            (record,) = [row for row in acceptance if row["subject_id"] == "chriz-iwd-encounters-main"]
            self.assertEqual(record["commit"], PIN_COMMIT)


if __name__ == "__main__":
    unittest.main()

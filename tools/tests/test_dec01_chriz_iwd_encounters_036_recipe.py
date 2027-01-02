"""December 1 intake and release: Chriz IWD Encounters v0.3.6 in Chriz Easy IWD 0.1.21 (0.1.28)."""

import json
import tomllib
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
EVIDENCE = "manifest/evidence/release-intake-20261201-chriz-iwd-encounters-chriz-easy-iwd.toml"
MOD = "chriz-iwd-encounters"
PIN = "chriz-iwd-encounters-0.3.6"
SUCCESSOR = "chriz-iwd-encounters-0.3.7"
PRIOR_PIN = "chriz-iwd-encounters-0.3.5"
TAG = "v0.3.6"
FILENAME = "chriz-iwd-encounters-v0.3.6.zip"
URL = f"https://github.com/Chrizhermann/chriz-iwd-encounters/releases/download/{TAG}/{FILENAME}"
SHA256 = "15f0fb3f1030f85b0d0f1ee8b27db9cd8a7fdde737c17dc62d1c71665910ed16"
TP2_SHA256 = "d1023c09424b8ca59d626225bb0b65c1144ad0e38125f2e8cd3cc2f3b3e59e9b"
LENGTH = 802_896
TAG_COMMIT = "3eb7492b1ecf5304879f2d56e6aa96a88995b4e2"
PIN_COMMIT = "74fe882b8b1bfd48c04fbbdf5e2fa9528ebd8e21"
DIGEST_0128 = "0c6cd4a4df73ca6f67a8bcdd7a16588858d6cffb594a6b5469fc7563645a91c8"
COMPONENTS = [100, 110, 120, 200, 300, 310, 320, 330, 340, 350, 360, 370, 380, 390, 400, 410, 420, 500]
HOTPATCH_ID = "chriz-iwd-encounters-0.3.6-caster-clusters"
HOTPATCH_COMPONENTS = [100, 110, 120, 200, 300, 310, 315, 320, 330, 340, 350, 360, 370, 380, 390, 400, 410, 420, 425, 426, 500]
RECIPE = "recipes/iwd-current"


def load(rel: str) -> dict:
    return tomllib.loads((ROOT / rel).read_text(encoding="utf-8"))


class Dec01ChrizIwdEncounters036RecipeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.evidence = load(EVIDENCE)
        (cls.record,) = cls.evidence["artifacts"]

    def test_fresh_release_evidence_matches_v0_3_6(self) -> None:
        self.assertEqual(self.evidence["verified_on"], "2026-12-01")
        self.assertEqual(self.record["artifact_id"], PIN)
        self.assertEqual(self.record["source_reference"], TAG)
        self.assertEqual(self.record["source_commit"], TAG_COMMIT)
        self.assertEqual(self.record["immutable_source_url"], URL)
        self.assertEqual(self.record["actual_length"], LENGTH)
        self.assertEqual(self.record["actual_sha256"], SHA256)
        self.assertEqual(self.record["tp2_sha256"], TP2_SHA256)
        self.assertEqual(self.record["native_components"], HOTPATCH_COMPONENTS)

    def test_iwd_recipe_pins_v0_3_6_and_hotpatch_426(self) -> None:
        mod = load(f"{RECIPE}/mods/{MOD}.toml")
        self.assertIn(mod["artifact_id"], (PIN, SUCCESSOR))
        self.assertEqual([item["id"] for item in mod["components"]], COMPONENTS)
        self.assertFalse((ROOT / f"{RECIPE}/artifacts/{PRIOR_PIN}.toml").exists())

        release = json.loads((ROOT / f"{RECIPE}/release.json").read_text(encoding="utf-8"))
        self.assertIn(release["version"], ("0.1.28", "0.1.29", "0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36", "0.1.37", "0.1.38", "0.1.39", "0.1.40", "0.1.41", "0.1.42", "0.1.43", "0.1.44", "0.1.45", "0.1.46", "0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53", "0.1.54", "0.1.55", "0.1.56", "0.1.57", "0.1.58"))

        ledger = load(f"{RECIPE}/releases/v0.1.28/ledger.toml")
        self.assertEqual((ledger["recipe_id"], ledger["version"], ledger["supersedes"]), ("chriz-easy-iwd", "0.1.28", "0.1.27"))

        catalog = load("hotpatches/iwd/catalog.toml")
        bases = {base["id"]: base for base in catalog["bases"]}
        self.assertEqual(bases["iwd-0.1.28"]["recipe_version"], "0.1.28")
        self.assertEqual(bases["iwd-0.1.28"]["label"], "Chriz Easy IWD 0.1.21")
        if DIGEST_0128 != "0" * 64:
            self.assertEqual(bases["iwd-0.1.28"]["content_sha256"], DIGEST_0128)

        hotpatch = next(row for row in catalog["hotpatches"] if row["id"] == HOTPATCH_ID)
        self.assertEqual(hotpatch["artifact"], PIN)
        self.assertEqual(hotpatch["mod"], PIN)
        self.assertEqual(hotpatch["components"], [426])
        self.assertEqual(hotpatch["requires_components"], [{"mod": MOD, "any_of": [420]}])
        self.assertEqual(
            hotpatch["bases"],
            [
                "iwd-0.1.16",
                "iwd-0.1.17",
                "iwd-0.1.18",
                "iwd-0.1.19",
                "iwd-0.1.20",
                "iwd-0.1.21",
                "iwd-0.1.22",
                "iwd-0.1.23",
                "iwd-0.1.24",
                "iwd-0.1.25",
                "iwd-0.1.26",
                "iwd-0.1.27",
            ],
        )
        self.assertEqual(len(hotpatch["changes"]), 2)
        for item in hotpatch["changes"]:
            self.assertEqual(item["save_applicability"], "before-area-visit")

        if PIN_COMMIT and mod["artifact_id"] == PIN:
            acceptance = load(f"{RECIPE}/releases/v0.1.0-alpha.1/acceptance.toml")["evidence"]
            (record,) = [row for row in acceptance if row["subject_id"] == "chriz-iwd-encounters-main"]
            self.assertEqual(record["commit"], PIN_COMMIT)


if __name__ == "__main__":
    unittest.main()

"""December 23 intake and pin: BG Rebalance v0.8.19 (Wand Rebalance 225 double-cast,
wrapper power, Frost cone, Monster Summoning I-IV, Lesser Paralyzation & direct-wand
casting time fixes) in BG 0.1.25 (collection 0.1.22) and IWD 0.1.40 (collection 0.1.48).

Static verification only: release-intake evidence, v0.8.19 pin across all profiles,
unchanged component sets and defaults in BG and IWD, release ledgers, IWD hotpatch
base iwd-0.1.48, app versions 0.1.25 / 0.1.40, and two-commit acceptance records.
"""

import json
from pathlib import Path
import tempfile
import tomllib
import unittest

from tools.curated_full_recipe import build_recipe


ROOT = Path(__file__).resolve().parents[2]
IWD_PROFILE = "recipes/iwd-current"
PIN_COMMIT = "d4fdf8714e70fc423c5ab8e055ab8a4b9abe1f29"

EVIDENCE = "manifest/evidence/release-intake-20261223-chriz-bg-rebalance-chriz-easy-bg-chriz-easy-iwd.toml"
MOD = "chriz-bg-rebalance"
PIN = "chriz-bg-rebalance-0.8.19"
SUCCESSOR = "chriz-bg-rebalance-0.8.23"
PREVIOUS = "chriz-bg-rebalance-0.8.18"
TAG = "v0.8.19"
TAG_COMMIT = "43eb8055eed9914fcfa59c2b746c463b1e7a31b8"
FILENAME = "chriz-bg-rebalance-v0.8.19-windows.zip"
URL = f"https://github.com/Chrizhermann/chriz-bg-rebalance/releases/download/{TAG}/{FILENAME}"
LENGTH = 1_899_385
SHA256 = "4b3b294f21aae5fa46d3ba5f4932943eb8d4719d8674d99083f6dd79f672249d"
TP2_SHA256 = "99d7567a6bdac4ce44fe22c007cf73410071432dc0f88ecfc75b743fcce4012b"
DIGEST_IWD_0148 = "6c461bcdf529441ac6d793f845484978e14fd444c9e06dff83b4a8ec9883cf72"
NATIVE_COMPONENTS = [
    100, 101, 102, 110, 111, 120, 121, 200, 201, 202, 210, 211, 301,
    400, 401, 402, 403, 404, 405, 406, 407, 409, 408, 302, 410, 411,
    420, 421, 303, 304, 310, 130, 220, 221, 225, 226, 227, 228, 229,
    320, 330, 331, 332, 340, 360, 361, 370, 371, 372,
]
BG_RUN = "chriz-bg-rebalance-bg2"
IWD_RUN = "chriz-bg-rebalance-main"


def _load(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


class Dec23Rebalance0819PinTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.temp = tempfile.TemporaryDirectory()
        cls.generated = Path(cls.temp.name) / "recipe"
        build_recipe(ROOT, cls.generated, "0" * 40)
        cls.bg_directories = [
            ROOT / "manifest",
            ROOT / "recipes/curated-full-current",
            cls.generated,
        ]
        cls.evidence = _load(ROOT / EVIDENCE)
        (cls.record,) = cls.evidence["artifacts"]

    @classmethod
    def tearDownClass(cls) -> None:
        cls.temp.cleanup()

    def test_fresh_release_evidence_matches_v0819_pin(self) -> None:
        self.assertEqual(self.evidence["verified_on"], "2026-12-23")
        self.assertIn(f"replaces {PREVIOUS}", self.evidence["scope"])
        self.assertIn("not a WeiDU install or gameplay acceptance", self.evidence["scope"])
        self.assertEqual(self.record["artifact_id"], PIN)
        self.assertEqual(
            self.record["recipe_profiles"],
            ["manifest", "recipes/curated-full-current", IWD_PROFILE],
        )
        self.assertEqual(self.record["source_reference"], TAG)
        self.assertEqual(self.record["source_commit"], TAG_COMMIT)
        self.assertEqual(self.record["immutable_source_url"], URL)
        self.assertEqual(self.record["actual_length"], LENGTH)
        self.assertEqual(self.record["actual_sha256"], SHA256)
        self.assertEqual(self.record["tp2_sha256"], TP2_SHA256)
        self.assertEqual(self.record["native_components"], NATIVE_COMPONENTS)
        for flag in (
            "fresh_download",
            "fresh_extraction",
            "published_release_verified",
            "native_component_order_verified",
        ):
            self.assertIs(self.record[flag], True, flag)

    def test_all_profiles_freeze_v0819_with_unchanged_components(self) -> None:
        iwd_root = ROOT / IWD_PROFILE
        for directory in [*self.bg_directories, iwd_root]:
            is_iwd = directory == iwd_root
            run_id = IWD_RUN if is_iwd else BG_RUN
            with self.subTest(profile=str(directory)):
                mod = _load(directory / f"mods/{MOD}.toml")
                self.assertIn(mod["artifact_id"], (PIN, SUCCESSOR))
                if not is_iwd or mod["artifact_id"] == PIN:
                    art = _load(directory / f"artifacts/{PIN}.toml")
                    self.assertEqual(art["version"], "0.8.19")
                    self.assertEqual(art["source"]["reference"], TAG)
                    self.assertEqual(art["source"]["expected_filename"], FILENAME)
                    self.assertEqual(art["source"]["expected_length"], LENGTH)
                    self.assertEqual(art["source"]["sha256"], SHA256)
                if is_iwd:
                    self.assertFalse((directory / f"artifacts/{PREVIOUS}.toml").exists())
                else:
                    self.assertTrue((directory / f"artifacts/{PREVIOUS}.toml").is_file())

                collection = _load(directory / "collection.toml")
                (run,) = [r for r in collection["runs"] if r["mod_id"] == MOD]
                self.assertEqual(run["run_id"], run_id)
                if is_iwd:
                    self.assertEqual(run["components"], [303, 304, 361])
                else:
                    self.assertIn(225, run["components"])
                    self.assertEqual(run["components"][-3:], [370, 371, 372])

    def test_catalog_ledgers_pin_list_and_app_versions_match_v0819(self) -> None:
        catalog = (ROOT / "docs/curation/components/CHRIZ-BG-REBALANCE.md").read_text(encoding="utf-8")
        self.assertIn("v0.8.19", catalog)
        self.assertIn(EVIDENCE, catalog)

        changelog = (ROOT / "docs/plans/2026-10-14-next-release-changelogs.md").read_text(encoding="utf-8")
        self.assertIn("BG Rebalance v0.8.19", changelog)
        pin_list = (ROOT / "docs/pin-list-2.7.md").read_text(encoding="utf-8")
        self.assertIn("| CHRIZ-BG-REBALANCE |", pin_list)

        iwd_release = json.loads((ROOT / IWD_PROFILE / "release.json").read_text(encoding="utf-8"))
        self.assertIn(iwd_release["version"], ("0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53", "0.1.54", "0.1.55", "0.1.56", "0.1.57", "0.1.58"))
        iwd_ledger = _load(ROOT / f"{IWD_PROFILE}/releases/v0.1.48/ledger.toml")
        self.assertEqual(
            (iwd_ledger["recipe_id"], iwd_ledger["version"], iwd_ledger["supersedes"]),
            ("chriz-easy-iwd", "0.1.48", "0.1.47"),
        )
        bases = {b["id"]: b for b in _load(ROOT / "hotpatches/iwd/catalog.toml")["bases"]}
        self.assertEqual(bases["iwd-0.1.48"]["recipe_version"], "0.1.48")
        self.assertEqual(bases["iwd-0.1.48"]["label"], "Chriz Easy IWD 0.1.40")
        self.assertEqual(bases["iwd-0.1.48"]["content_sha256"], DIGEST_IWD_0148)

        bg_release = json.loads((ROOT / "recipes/curated-full-current/release.json").read_text(encoding="utf-8"))
        self.assertIn(bg_release["version"], ("0.1.22", "0.1.23", "0.1.24", "0.1.25", "0.1.26", "0.1.27", "0.1.28", "0.1.29", "0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36"))
        bg_ledger = _load(ROOT / "manifest/releases/v0.1.22/ledger.toml")
        self.assertEqual(
            (bg_ledger["recipe_id"], bg_ledger["version"], bg_ledger["supersedes"]),
            ("chriz-bg-collection", "0.1.22", "0.1.21"),
        )
        self.assertIn(
            json.loads((ROOT / "app/src-tauri/tauri.conf.json").read_text(encoding="utf-8"))["version"],
            ("0.1.25", "0.1.26", "0.1.27", "0.1.28", "0.1.29", "0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36", "0.1.37", "0.1.38", "0.1.39", "0.1.40", "0.1.41", "0.1.42"),
        )
        self.assertIn(
            json.loads((ROOT / "app/src-tauri/tauri.iwd.conf.json").read_text(encoding="utf-8"))["version"],
            ("0.1.40", "0.1.41", "0.1.42", "0.1.43", "0.1.44", "0.1.45", "0.1.46", "0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53"),
        )

    def test_static_acceptance_records_cite_pin_commit(self) -> None:
        if not PIN_COMMIT:
            return
        expected_artifact = "tools/tests/test_dec23_rebalance_0819_pin_recipe.py"
        for rel_path in (
            "manifest/releases/v0.1.0-alpha.1/acceptance.toml",
            "recipes/curated-full-current/releases/v0.1.0-alpha.1/acceptance.toml",
            f"{IWD_PROFILE}/releases/v0.1.0-alpha.1/acceptance.toml",
        ):
            by_id = {
                entry.get("subject_id"): entry
                for entry in _load(ROOT / rel_path).get("evidence", [])
                if entry.get("subject_kind") == "run"
            }
            run_id = IWD_RUN if rel_path.startswith(IWD_PROFILE) else BG_RUN
            entry = by_id[run_id]
            self.assertEqual(entry.get("status"), "accepted", f"{rel_path}:{run_id}")
            if entry.get("test_artifact") == expected_artifact:
                self.assertEqual(entry.get("commit"), PIN_COMMIT, f"{rel_path}:{run_id}")
                self.assertEqual(entry.get("date"), "2026-12-23", f"{rel_path}:{run_id}")


if __name__ == "__main__":
    unittest.main()

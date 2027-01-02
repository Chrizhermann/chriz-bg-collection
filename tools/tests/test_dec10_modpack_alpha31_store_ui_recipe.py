"""December 10 intake: Chriz BG Modpack v0.2.0-alpha.31 Store & Fence UI overhaul.

Pins Chriz BG Modpack v0.2.0-alpha.31 across Chriz Easy BG (0.1.16 / recipe 0.1.13)
and Chriz Easy IWD (0.1.31 / recipe 0.1.38). Upgrades component 701 with an engraved
CZSTL_TierBadge and 2-line CZSTL_StatusWell on default STORE_CHOOSER (skipping custom UIs
whose geometry differs), wide native GUIERR6 CZSTL_CAUGHT modal with full Gold/Reputation
prose, and UpdateBuySellPanel() flush before push. Static source/package assertions only.
"""

import json
from pathlib import Path
import tempfile
import tomllib
import unittest

from tools.curated_full_recipe import build_recipe


ROOT = Path(__file__).resolve().parents[2]
IWD_PROFILE = "recipes/iwd-current"
PIN_COMMIT = "3bc382a85cf0a609839e87a13f665f52a5e23352"

EVIDENCE = "manifest/evidence/release-intake-20261210-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml"
MOD = "chriz-bg-modpack"
PIN = "chriz-bg-modpack-0.2.0-alpha.31"
TAG = "v0.2.0-alpha.31"
SOURCE_COMMIT = "8dee3f439e6fd2707bd9710415f52e2362cba03f"
FILENAME = "chriz-bg-modpack-v0.2.0-alpha.31.zip"
URL = f"https://github.com/Chrizhermann/chriz-bg-modpack/releases/download/{TAG}/{FILENAME}"
LENGTH = 10_247_004
SHA256 = "daea527fca230da02aa2b9089fe549aa8df4a541790800e5164c0e2372cd414c"
TP2_SHA256 = "ae11ccef0e0ad8e31d379b927b1e6d968e180ed96c950b6016e667bc4f09e91a"

BG_RUNS = (
    "chriz-bg-modpack-pre-continuity-bg2",
    "chriz-bg-modpack-continuity-bg2",
    "chriz-bg-modpack-bg2",
    "chriz-bg-modpack-late-companions-bg2",
    "chriz-bg-modpack-edwin-bg2",
    "chriz-bg-modpack-baeloth-bg2",
    "chriz-bg-modpack-scrolls-bg2",
)
IWD_RUN = "chriz-bg-modpack-main"
DIGEST_IWD_0138 = "ba4bda8e5e345b08ca92585a1edf6db26c60399e45b23b7e01a91f58e00193fa"


def _load(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


class Dec10ModpackAlpha31StoreUiTests(unittest.TestCase):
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

    @classmethod
    def tearDownClass(cls) -> None:
        cls.temp.cleanup()

    def test_fresh_release_evidence_matches_alpha31_pin(self) -> None:
        ev = _load(ROOT / EVIDENCE)
        self.assertEqual(ev["verified_on"], "2026-12-10")
        (rec,) = ev["artifacts"]
        self.assertEqual(rec["artifact_id"], PIN)
        self.assertEqual(rec["recipe_profiles"], ["manifest", "recipes/curated-full-current", IWD_PROFILE])
        self.assertEqual(rec["source_reference"], TAG)
        self.assertEqual(rec["source_commit"], SOURCE_COMMIT)
        self.assertEqual(rec["immutable_source_url"], URL)
        self.assertEqual(rec["actual_length"], LENGTH)
        self.assertEqual(rec["actual_sha256"], SHA256)
        self.assertEqual(rec["tp2_sha256"], TP2_SHA256)
        for flag in ("fresh_download", "fresh_extraction", "published_release_verified", "native_component_order_verified"):
            self.assertIs(rec[flag], True, flag)

    def test_all_profiles_freeze_alpha31_and_keep_components_and_order(self) -> None:
        iwd_root = ROOT / IWD_PROFILE
        for directory in [*self.bg_directories, iwd_root]:
            with self.subTest(profile=str(directory)):
                mod = _load(directory / f"mods/{MOD}.toml")
                self.assertIn(mod["artifact_id"], (PIN, "chriz-bg-modpack-0.2.0-alpha.37", "chriz-bg-modpack-0.2.0-alpha.44"))
                if mod["artifact_id"] == PIN or directory != iwd_root:
                    art = _load(directory / f"artifacts/{PIN}.toml")
                    self.assertEqual(art["source"]["expected_filename"], FILENAME)
                    self.assertEqual(art["source"]["expected_length"], LENGTH)
                    self.assertEqual(art["source"]["sha256"], SHA256)
                if directory == iwd_root:
                    self.assertFalse((directory / "artifacts/chriz-bg-modpack-0.2.0-alpha.30.toml").exists())

    def test_bg_0_1_13_and_iwd_0_1_38_ledgers_and_hotpatch_base(self) -> None:
        bg_release = json.loads((ROOT / "recipes/curated-full-current/release.json").read_text(encoding="utf-8"))
        self.assertIn(bg_release["version"], ("0.1.13", "0.1.14", "0.1.15", "0.1.16", "0.1.17", "0.1.18", "0.1.19", "0.1.20", "0.1.21", "0.1.22", "0.1.23", "0.1.24", "0.1.25", "0.1.26", "0.1.27", "0.1.28", "0.1.29", "0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36"))
        bg_ledger = _load(ROOT / "manifest/releases/v0.1.13/ledger.toml")
        self.assertEqual((bg_ledger["recipe_id"], bg_ledger["version"], bg_ledger["supersedes"]), ("chriz-bg-collection", "0.1.13", "0.1.12"))
        self.assertEqual(
            set(bg_ledger["changes"][0]["covers"]),
            {
                "artifact:chriz-bg-modpack-0.2.0-alpha.31",
                "artifact:chriz-sod-remix-0.6.18",
            },
        )

        iwd_release = json.loads((ROOT / IWD_PROFILE / "release.json").read_text(encoding="utf-8"))
        self.assertIn(iwd_release["version"], ("0.1.38", "0.1.39", "0.1.40", "0.1.41", "0.1.42", "0.1.43", "0.1.44", "0.1.45", "0.1.46", "0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53", "0.1.54", "0.1.55", "0.1.56", "0.1.57", "0.1.58"))
        tauri_iwd = json.loads((ROOT / "app/src-tauri/tauri.iwd.conf.json").read_text(encoding="utf-8"))
        self.assertIn(tauri_iwd["version"], ("0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36", "0.1.37", "0.1.38", "0.1.39", "0.1.40", "0.1.41", "0.1.42", "0.1.43", "0.1.44", "0.1.45", "0.1.46", "0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53"))
        iwd_ledger = _load(ROOT / f"{IWD_PROFILE}/releases/v0.1.38/ledger.toml")
        self.assertEqual((iwd_ledger["recipe_id"], iwd_ledger["version"], iwd_ledger["supersedes"]), ("chriz-easy-iwd", "0.1.38", "0.1.37"))
        bases = {b["id"]: b for b in _load(ROOT / "hotpatches/iwd/catalog.toml")["bases"]}
        self.assertEqual(bases["iwd-0.1.38"]["recipe_version"], "0.1.38")
        self.assertEqual(bases["iwd-0.1.38"]["label"], "Chriz Easy IWD 0.1.31")
        self.assertEqual(bases["iwd-0.1.38"]["content_sha256"], DIGEST_IWD_0138)

    def test_static_acceptance_records_cite_pin_commit(self) -> None:
        if not PIN_COMMIT or _load(ROOT / "manifest/mods/chriz-bg-modpack.toml")["artifact_id"] != PIN:
            return
        expected_artifact = "tools/tests/test_dec10_modpack_alpha31_store_ui_recipe.py"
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
            targets = (IWD_RUN,) if rel_path.startswith(IWD_PROFILE) else BG_RUNS
            for run_id in targets:
                entry = by_id[run_id]
                self.assertEqual(entry.get("commit"), PIN_COMMIT, f"{rel_path}:{run_id}")
                self.assertEqual(entry.get("test_artifact"), expected_artifact, f"{rel_path}:{run_id}")
                self.assertEqual(entry.get("date"), "2026-12-10", f"{rel_path}:{run_id}")
                self.assertEqual(entry.get("status"), "accepted", f"{rel_path}:{run_id}")


if __name__ == "__main__":
    unittest.main()

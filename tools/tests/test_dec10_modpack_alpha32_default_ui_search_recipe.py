"""December 10 intake: Chriz BG Modpack v0.2.0-alpha.32 Default UI Search Bars.

Pins Chriz BG Modpack v0.2.0-alpha.32 across Chriz Easy BG (0.1.16 / recipe 0.1.13)
and Chriz Easy IWD (0.1.31 / recipe 0.1.40). Adds default EEex component 706
(Default UI: Purist Inventory, Container/Bag & Shop Search) in chriz-bg-modpack-scrolls-bg2
and chriz-bg-modpack-main after 705, conflicting with custom full-UI replacements
(Infinity UI++, Lefreut's Enhanced UI, and Dragonspear UI++). Static source/package
assertions only.
"""

import json
from pathlib import Path
import tempfile
import tomllib
import unittest

from tools.curated_full_recipe import build_recipe


ROOT = Path(__file__).resolve().parents[2]
IWD_PROFILE = "recipes/iwd-current"
PIN_COMMIT = "fa8aaa68cabf9ac109dc0e15a27865fbb8728cdc"

EVIDENCE = "manifest/evidence/release-intake-20261210-chriz-bg-modpack-v0.2.0-alpha.32-chriz-easy-bg-chriz-easy-iwd.toml"
MOD = "chriz-bg-modpack"
PIN = "chriz-bg-modpack-0.2.0-alpha.32"
TAG = "v0.2.0-alpha.32"
SOURCE_COMMIT = "954463a6afc5ae90f2b18df1bfb76445878b1d68"
FILENAME = "chriz-bg-modpack-v0.2.0-alpha.32.zip"
URL = f"https://github.com/Chrizhermann/chriz-bg-modpack/releases/download/{TAG}/{FILENAME}"
LENGTH = 10_271_247
SHA256 = "dfa2a69df8a4c4d804bff6f74142d551b246f9e7ea2de397e0aa3940ec292039"
TP2_SHA256 = "cd84c17e077fc4dd6ee0de01d5d53cb1c6b7345b287384ad04686db94e1fc5a0"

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
DIGEST_IWD_0140 = "ae2fc46f5b59303d779b9a686d48af9c71269a5a85c4c259594ec4ce8110e570"

FEATURE_706_ID = "feature:chriz-bg-modpack:component-706"
COMP_706_NAME = "Default UI: Purist Inventory, Container/Bag & Shop Search (BG:EE, SoD, BG2:EE, EET, IWD:EE; EEex)"


def _load(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


class Dec10ModpackAlpha32DefaultUiSearchTests(unittest.TestCase):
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

    def test_fresh_release_evidence_matches_alpha32_pin(self) -> None:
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
        self.assertIn(706, rec["native_components"])
        for flag in ("fresh_download", "fresh_extraction", "published_release_verified", "native_component_order_verified"):
            self.assertIs(rec[flag], True, flag)

    def test_all_profiles_freeze_alpha32_and_keep_components_and_order(self) -> None:
        iwd_root = ROOT / IWD_PROFILE
        for directory in [*self.bg_directories, iwd_root]:
            with self.subTest(profile=str(directory)):
                mod = _load(directory / f"mods/{MOD}.toml")
                self.assertIn(mod["artifact_id"], (PIN, "chriz-bg-modpack-0.2.0-alpha.37", "chriz-bg-modpack-0.2.0-alpha.44"))
                comps = {c["id"]: c["name"] for c in mod["components"]}
                self.assertEqual(comps[706], COMP_706_NAME)
                if mod["artifact_id"] == PIN or directory != iwd_root:
                    art = _load(directory / f"artifacts/{PIN}.toml")
                    self.assertEqual(art["source"]["expected_filename"], FILENAME)
                    self.assertEqual(art["source"]["expected_length"], LENGTH)
                    self.assertEqual(art["source"]["sha256"], SHA256)
                if directory == iwd_root:
                    self.assertFalse((directory / "artifacts/chriz-bg-modpack-0.2.0-alpha.31.toml").exists())
                else:
                    self.assertTrue((directory / "artifacts/chriz-bg-modpack-0.2.0-alpha.31.toml").exists())

    def test_component_706_default_wiring_and_custom_ui_conflicts(self) -> None:
        for directory in self.bg_directories:
            with self.subTest(profile=str(directory)):
                collection = _load(directory / "collection.toml")
                runs = {r["run_id"]: r for r in collection["runs"]}
                self.assertEqual(runs["chriz-bg-modpack-scrolls-bg2"]["components"], [430, 702, 703, 704, 705, 706, 709, 710])
                features = {f["id"]: f for f in collection["features"]}
                f706 = features[FEATURE_706_ID]
                self.assertEqual(f706["decision"], "default")
                self.assertEqual(f706["category"], "interface")
                self.assertEqual(f706["requires"], ["feature:eeex:mandatory-components"])
                self.assertEqual(f706["components"], [{"run_id": "chriz-bg-modpack-scrolls-bg2", "component": 706}])
                conflict_ids = {c["feature_id"] for c in f706["conflicts"]}
                self.assertEqual(
                    conflict_ids,
                    {
                        "feature:game-interface:infinity",
                        "feature:game-interface:leui-bg2",
                        "feature:game-interface:leui-bg1",
                        "feature:game-interface:leui-sod",
                        "feature:game-interface:dragonspear",
                    },
                )
                preset = _load(directory / "presets/chris-recommended.toml")["selections"]
                self.assertEqual(preset.get(FEATURE_706_ID), "on")

        iwd_col = _load(ROOT / IWD_PROFILE / "collection.toml")
        iwd_runs = {r["run_id"]: r for r in iwd_col["runs"]}
        self.assertEqual(iwd_runs[IWD_RUN]["components"], [470, 690, 696, 699, 700, 701, 702, 703, 704, 705, 706, 709, 710])
        iwd_features = {f["id"]: f for f in iwd_col["features"]}
        iwd_706 = iwd_features[FEATURE_706_ID]
        self.assertEqual(iwd_706["decision"], "default")
        self.assertEqual(iwd_706["category"], "interface")
        self.assertEqual(iwd_706["requires"], ["feature:eeex:component-1"])
        self.assertEqual(
            {c["feature_id"] for c in iwd_706["conflicts"]},
            {"feature:leui-iwdee:component-0", "feature:infinity-ui:component-0"},
        )

    def test_iwd_0_1_40_ledger_and_hotpatch_base(self) -> None:
        iwd_release = json.loads((ROOT / IWD_PROFILE / "release.json").read_text(encoding="utf-8"))
        self.assertIn(iwd_release["version"], ("0.1.40", "0.1.41", "0.1.42", "0.1.43", "0.1.44", "0.1.45", "0.1.46", "0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53", "0.1.54", "0.1.55", "0.1.56", "0.1.57", "0.1.58"))
        iwd_ledger = _load(ROOT / f"{IWD_PROFILE}/releases/v0.1.40/ledger.toml")
        self.assertEqual((iwd_ledger["recipe_id"], iwd_ledger["version"], iwd_ledger["supersedes"]), ("chriz-easy-iwd", "0.1.40", "0.1.39"))
        self.assertEqual(
            set(iwd_ledger["changes"][0]["covers"]),
            {
                "artifact:chriz-bg-modpack-0.2.0-alpha.31",
                "artifact:chriz-bg-modpack-0.2.0-alpha.32",
                f"feature:{FEATURE_706_ID}",
                f"run:{IWD_RUN}",
            },
        )
        bases = {b["id"]: b for b in _load(ROOT / "hotpatches/iwd/catalog.toml")["bases"]}
        self.assertEqual(bases["iwd-0.1.40"]["recipe_version"], "0.1.40")
        self.assertEqual(bases["iwd-0.1.40"]["label"], "Chriz Easy IWD 0.1.31")
        self.assertEqual(bases["iwd-0.1.40"]["content_sha256"], DIGEST_IWD_0140)

    def test_static_acceptance_records_cite_pin_commit(self) -> None:
        if not PIN_COMMIT or _load(ROOT / "manifest/mods/chriz-bg-modpack.toml")["artifact_id"] != PIN:
            return
        expected_artifact = "tools/tests/test_dec10_modpack_alpha32_default_ui_search_recipe.py"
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

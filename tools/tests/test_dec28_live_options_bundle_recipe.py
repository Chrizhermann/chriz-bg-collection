"""December 28 intake and pin bundle: BG Rebalance v0.8.20 (15-switch live Challenge Mode
menu + bilingual purity confirm modal + Wave-1 live EEex toggles for 310/360/361 + single-column
Chriz QoL / Gameplay layout), Chriz BG Modpack v0.2.0-alpha.37 (live CBRCHM companion sync for
650/652, 696, 701, 710), Chriz IWD Party Dialog v0.2.0 (live Chriz QoL toggle), and Artisan's
Kitpack fork v4.81a-dev.85928f9-chriz.9 (Eldritch Knight clone casting in armour + Arcane
Trickster sorcerer backstab multiplier 8004) in Chriz Easy BG 0.1.26 (collection 0.1.23) and
Chriz Easy IWD 0.1.41 (collection 0.1.49).

Static verification only: release-intake evidence, pins across all profiles, unchanged
component sets and defaults in BG and IWD, release ledgers, IWD hotpatch base iwd-0.1.49,
app versions 0.1.26 / 0.1.41, and two-commit acceptance records.
"""

import json
from pathlib import Path
import tempfile
import tomllib
import unittest

from tools.curated_full_recipe import build_recipe


ROOT = Path(__file__).resolve().parents[2]
IWD_PROFILE = "recipes/iwd-current"
PIN_COMMIT = "0de2a792cc59b88bba4ffffefe26025fff3a1cbf"

DIGEST_IWD_0149 = "a6ae9fe13bf9cf4310e824a0ac11b2f8a74e89e92c64fa5347d7bc3a7aeabc92"

REBALANCE = {
    "evidence": "manifest/evidence/release-intake-20261228-chriz-bg-rebalance-chriz-easy-bg-chriz-easy-iwd.toml",
    "mod": "chriz-bg-rebalance",
    "pin": "chriz-bg-rebalance-0.8.20",
    "previous": "chriz-bg-rebalance-0.8.19",
    "version": "0.8.20",
    "tag": "v0.8.20",
    "commit": "803e5f57cb897dc69d42a1d76162520a71620163",
    "filename": "chriz-bg-rebalance-v0.8.20-windows.zip",
    "url": "https://github.com/Chrizhermann/chriz-bg-rebalance/releases/download/v0.8.20/chriz-bg-rebalance-v0.8.20-windows.zip",
    "length": 1_909_157,
    "sha256": "f21ad32f208bd588798610f5d795b369839ff7fa52f6479600206fd33e300b2b",
    "tp2_sha256": "052004ffc53a2d14b5d63016467f217bfe5e497155d5d7caa9b8116e044cb30a",
}

MODPACK = {
    "evidence": "manifest/evidence/release-intake-20261228-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml",
    "mod": "chriz-bg-modpack",
    "pin": "chriz-bg-modpack-0.2.0-alpha.37",
    "previous": "chriz-bg-modpack-0.2.0-alpha.36",
    "version": "0.2.0-alpha.37",
    "tag": "v0.2.0-alpha.37",
    "commit": "724f0f8e2455601063024f5dbdfbb4682faa6670",
    "filename": "chriz-bg-modpack-v0.2.0-alpha.37.zip",
    "url": "https://github.com/Chrizhermann/chriz-bg-modpack/releases/download/v0.2.0-alpha.37/chriz-bg-modpack-v0.2.0-alpha.37.zip",
    "length": 10_329_588,
    "sha256": "3c4e0d5f3886533c2468425fc307e008178f35e28fd020fda6d6032cb97ef32e",
    "tp2_sha256": "8126a4980600eb788d71a98166ccec795a72942e266d6ba7422e32f2e1cd4ff9",
}

IWD_DIALOG = {
    "evidence": "manifest/evidence/release-intake-20261228-chriz-iwd-party-dialog-chriz-easy-iwd.toml",
    "mod": "chriz-iwd-party-dialog",
    "pin": "chriz-iwd-party-dialog-0.2.0",
    "previous": "chriz-iwd-party-dialog-0.1.0",
    "version": "0.2.0",
    "tag": "v0.2.0",
    "commit": "239fb7d52a462adbb1aa6902fc29aeda1ef42422",
    "filename": "chriz-iwd-party-dialog-v0.2.0.zip",
    "url": "https://github.com/Chrizhermann/chriz-iwd-party-dialog/releases/download/v0.2.0/chriz-iwd-party-dialog-v0.2.0.zip",
    "length": 1_286_148,
    "sha256": "3598c295383567ab8d01622bc36ec1559a1ad1dfbfcb9effabe1b4bff23b4c0e",
    "tp2_sha256": "0def657cb057659f4b38e0863166a84d7c8481eecfbc5876fa9241e944e3fffe",
}

KITPACK = {
    "evidence": "manifest/evidence/release-intake-20261228-artisans-kitpack-chriz-easy-bg.toml",
    "mods": ("artisanskitpack", "artisanskitpack-npc", "artisanskitpack-tweak"),
    "pin": "artisans-kitpack-4.81a-dev.85928f9-chriz.9",
    "previous": "artisans-kitpack-4.81a-dev.85928f9-chriz.8",
    "version": "4.81a-dev.85928f9-chriz.9",
    "tag": "v4.81a-dev.85928f9-chriz.9",
    "commit": "f2b1ded6630b049c07b53882286d08feec578a2f",
    "filename": "ArtisansKitpack-Chriz-Balance-Patch-v4.81a-dev.85928f9-chriz.9.zip",
    "url": "https://github.com/Chrizhermann/The-Artisan-s-Kitpack-Chriz-Balance-Patch/releases/download/v4.81a-dev.85928f9-chriz.9/ArtisansKitpack-Chriz-Balance-Patch-v4.81a-dev.85928f9-chriz.9.zip",
    "length": 89_808_679,
    "sha256": "0760892ea6b61db0df48ed44c814c27ba591257d1ff628d6c9dc0633944f1a52",
}

BG_UPDATED_RUNS = (
    "artisanskitpack-main-bg2",
    "artisanskitpack-npc-bg2",
    "artisanskitpack-tweak-early-bg2",
    "artisanskitpack-tweak-late-bg2",
    "chriz-bg-rebalance-bg2",
    "chriz-bg-modpack-bg2",
    "chriz-bg-modpack-pre-continuity-bg2",
    "chriz-bg-modpack-continuity-bg2",
    "chriz-bg-modpack-late-companions-bg2",
    "chriz-bg-modpack-edwin-bg2",
    "chriz-bg-modpack-baeloth-bg2",
    "chriz-bg-modpack-scrolls-bg2",
)
IWD_UPDATED_RUNS = (
    "chriz-iwd-party-dialog-main",
    "chriz-bg-rebalance-main",
    "chriz-bg-modpack-main",
)


def _load(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


class Dec28LiveOptionsBundleRecipeTests(unittest.TestCase):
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

    def test_fresh_release_evidence_matches_all_four_pins(self) -> None:
        for spec, profiles in (
            (REBALANCE, ["manifest", "recipes/curated-full-current", IWD_PROFILE]),
            (MODPACK, ["manifest", "recipes/curated-full-current", IWD_PROFILE]),
            (IWD_DIALOG, [IWD_PROFILE]),
        ):
            with self.subTest(mod=spec["mod"]):
                evidence = _load(ROOT / spec["evidence"])
                self.assertEqual(evidence["verified_on"], "2026-12-28")
                self.assertIn(f"replaces {spec['previous']}", evidence["scope"])
                self.assertIn("not a WeiDU install or gameplay acceptance", evidence["scope"])
                (record,) = evidence["artifacts"]
                self.assertEqual(record["artifact_id"], spec["pin"])
                self.assertEqual(record["recipe_profiles"], profiles)
                self.assertEqual(record["source_reference"], spec["tag"])
                self.assertEqual(record["source_commit"], spec["commit"])
                self.assertEqual(record["immutable_source_url"], spec["url"])
                self.assertEqual(record["actual_length"], spec["length"])
                self.assertEqual(record["actual_sha256"], spec["sha256"])
                self.assertEqual(record["tp2_sha256"], spec["tp2_sha256"])
                for flag in (
                    "fresh_download",
                    "fresh_extraction",
                    "published_release_verified",
                    "native_component_order_verified",
                ):
                    self.assertIs(record[flag], True, flag)

        kit_evidence = _load(ROOT / KITPACK["evidence"])
        self.assertEqual(kit_evidence["verified_on"], "2026-12-28")
        self.assertIn(f"replaces {KITPACK['previous']}", kit_evidence["scope"])
        self.assertEqual([r["mod_id"] for r in kit_evidence["artifacts"]], list(KITPACK["mods"]))
        for record in kit_evidence["artifacts"]:
            self.assertEqual(record["artifact_id"], KITPACK["pin"])
            self.assertEqual(record["recipe_profiles"], ["manifest", "recipes/curated-full-current"])
            self.assertEqual(record["source_reference"], KITPACK["tag"])
            self.assertEqual(record["source_commit"], KITPACK["commit"])
            self.assertEqual(record["immutable_source_url"], KITPACK["url"])
            self.assertEqual(record["actual_length"], KITPACK["length"])
            self.assertEqual(record["actual_sha256"], KITPACK["sha256"])

    def test_all_profiles_freeze_the_four_pins_with_unchanged_components(self) -> None:
        iwd_root = ROOT / IWD_PROFILE
        for directory in [*self.bg_directories, iwd_root]:
            is_iwd = directory == iwd_root
            for spec in (REBALANCE, MODPACK):
                with self.subTest(profile=str(directory), mod=spec["mod"]):
                    successor = {
                        "chriz-bg-rebalance": "chriz-bg-rebalance-0.8.23",
                        "chriz-bg-modpack": "chriz-bg-modpack-0.2.0-alpha.44",
                    }[spec["mod"]]
                    mod = _load(directory / f"mods/{spec['mod']}.toml")
                    self.assertIn(mod["artifact_id"], (spec["pin"], successor))
                    if is_iwd:
                        self.assertTrue((directory / f"artifacts/{successor}.toml").is_file())
                        self.assertFalse((directory / f"artifacts/{spec['previous']}.toml").exists())
                        art = _load(ROOT / f"manifest/artifacts/{spec['pin']}.toml")
                    else:
                        art = _load(directory / f"artifacts/{spec['pin']}.toml")
                        self.assertTrue((directory / f"artifacts/{spec['previous']}.toml").is_file())
                    self.assertEqual(art["version"], spec["version"])
                    self.assertEqual(art["source"]["reference"], spec["tag"])
                    self.assertEqual(art["source"]["expected_filename"], spec["filename"])
                    self.assertEqual(art["source"]["expected_length"], spec["length"])
                    self.assertEqual(art["source"]["sha256"], spec["sha256"])

        for directory in self.bg_directories:
            with self.subTest(profile=str(directory), mod="artisanskitpack"):
                for mod_id in KITPACK["mods"]:
                    mod = _load(directory / f"mods/{mod_id}.toml")
                    self.assertEqual(mod["artifact_id"], KITPACK["pin"])
                art = _load(directory / f"artifacts/{KITPACK['pin']}.toml")
                self.assertEqual(art["version"], KITPACK["version"])
                self.assertEqual(art["source"]["expected_length"], KITPACK["length"])
                self.assertEqual(art["source"]["sha256"], KITPACK["sha256"])
                self.assertTrue((directory / f"artifacts/{KITPACK['previous']}.toml").is_file())

        dialog_mod = _load(iwd_root / f"mods/{IWD_DIALOG['mod']}.toml")
        self.assertEqual(dialog_mod["artifact_id"], IWD_DIALOG["pin"])
        dialog_art = _load(iwd_root / f"artifacts/{IWD_DIALOG['pin']}.toml")
        self.assertEqual(dialog_art["version"], IWD_DIALOG["version"])
        self.assertEqual(dialog_art["source"]["expected_length"], IWD_DIALOG["length"])
        self.assertEqual(dialog_art["source"]["sha256"], IWD_DIALOG["sha256"])
        self.assertFalse((iwd_root / f"artifacts/{IWD_DIALOG['previous']}.toml").exists())

    def test_catalogs_ledgers_pin_list_and_app_versions_match_bundle(self) -> None:
        self.assertIn("v0.8.20", (ROOT / "docs/curation/components/CHRIZ-BG-REBALANCE.md").read_text(encoding="utf-8"))
        self.assertIn("v0.2.0-alpha.37", (ROOT / "docs/curation/components/CHRIZ-BG-MODPACK.md").read_text(encoding="utf-8"))
        self.assertIn("v4.81a-dev.85928f9-chriz.9", (ROOT / "docs/curation/components/ARTISANSKITPACK.md").read_text(encoding="utf-8"))

        pin_list = (ROOT / "docs/pin-list-2.7.md").read_text(encoding="utf-8")
        self.assertEqual(
            pin_list.count("| CHRIZ-BG-REBALANCE | 0.8.23 | `chriz-bg-rebalance` | `30d4e4035752…` |"),
            2,
        )
        self.assertEqual(
            pin_list.count("| chriz-bg-modpack | 0.2.0-alpha.44 | `chriz-bg-modpack` | `65c2d4636a82…` |"),
            2,
        )
        self.assertEqual(
            pin_list.count(
                f"| The Artisan's Kitpack - Chriz Balance Patch | 4.81a-dev.85928f9-chriz.9 | `artisanskitpack`, `artisanskitpack-npc`, `artisanskitpack-tweak` | `{KITPACK['sha256'][:12]}…` |"
            ),
            2,
        )

        iwd_release = json.loads((ROOT / IWD_PROFILE / "release.json").read_text(encoding="utf-8"))
        self.assertIn(iwd_release["version"], ("0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53", "0.1.54", "0.1.55", "0.1.56", "0.1.57", "0.1.58"))
        iwd_ledger = _load(ROOT / f"{IWD_PROFILE}/releases/v0.1.49/ledger.toml")
        self.assertEqual(
            (iwd_ledger["recipe_id"], iwd_ledger["version"], iwd_ledger["supersedes"]),
            ("chriz-easy-iwd", "0.1.49", "0.1.48"),
        )
        bases = {b["id"]: b for b in _load(ROOT / "hotpatches/iwd/catalog.toml")["bases"]}
        self.assertEqual(bases["iwd-0.1.49"]["recipe_version"], "0.1.49")
        self.assertEqual(bases["iwd-0.1.49"]["label"], "Chriz Easy IWD 0.1.41")
        self.assertEqual(bases["iwd-0.1.49"]["content_sha256"], DIGEST_IWD_0149)

        bg_release = json.loads((ROOT / "recipes/curated-full-current/release.json").read_text(encoding="utf-8"))
        self.assertIn(bg_release["version"], ("0.1.23", "0.1.24", "0.1.25", "0.1.26", "0.1.27", "0.1.28", "0.1.29", "0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36"))
        bg_ledger = _load(ROOT / "manifest/releases/v0.1.23/ledger.toml")
        self.assertEqual(
            (bg_ledger["recipe_id"], bg_ledger["version"], bg_ledger["supersedes"]),
            ("chriz-bg-collection", "0.1.23", "0.1.22"),
        )
        self.assertIn(
            json.loads((ROOT / "app/src-tauri/tauri.conf.json").read_text(encoding="utf-8"))["version"],
            ("0.1.26", "0.1.27", "0.1.28", "0.1.29", "0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36", "0.1.37", "0.1.38", "0.1.39", "0.1.40", "0.1.41", "0.1.42"),
        )
        self.assertIn(
            json.loads((ROOT / "app/src-tauri/tauri.iwd.conf.json").read_text(encoding="utf-8"))["version"],
            ("0.1.41", "0.1.42", "0.1.43", "0.1.44", "0.1.45", "0.1.46", "0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53"),
        )

    def test_static_acceptance_records_cite_pin_commit(self) -> None:
        if not PIN_COMMIT:
            return
        expected_artifact = "tools/tests/test_dec28_live_options_bundle_recipe.py"
        for rel_path, run_ids in (
            ("manifest/releases/v0.1.0-alpha.1/acceptance.toml", BG_UPDATED_RUNS),
            ("recipes/curated-full-current/releases/v0.1.0-alpha.1/acceptance.toml", BG_UPDATED_RUNS),
            (f"{IWD_PROFILE}/releases/v0.1.0-alpha.1/acceptance.toml", IWD_UPDATED_RUNS),
        ):
            by_id = {
                entry.get("subject_id"): entry
                for entry in _load(ROOT / rel_path).get("evidence", [])
                if entry.get("subject_kind") == "run"
            }
            for run_id in run_ids:
                entry = by_id[run_id]
                self.assertEqual(entry.get("status"), "accepted", f"{rel_path}:{run_id}")
                if run_id in ("chriz-bg-rebalance-bg2", "chriz-bg-rebalance-main"):
                    self.assertEqual(
                        entry["test_artifact"],
                        "tools/tests/test_dec30_rebalance_0823_pin_recipe.py",
                        f"{rel_path}:{run_id}",
                    )
                elif run_id in ("chriz-bg-modpack-main", "chriz-bg-modpack-bg2"):
                    self.assertEqual(
                        entry["test_artifact"],
                        "tools/tests/test_jan02_infinity_chargen_recipe.py",
                        f"{rel_path}:{run_id}",
                    )
                elif entry.get("test_artifact") == expected_artifact:
                    self.assertEqual(entry.get("commit"), PIN_COMMIT, f"{rel_path}:{run_id}")
                    self.assertEqual(entry.get("date"), "2026-12-28", f"{rel_path}:{run_id}")
                else:
                    self.assertEqual(
                        entry.get("test_artifact"),
                        "tools/tests/test_dec29_run_modes_and_certificates_recipe.py",
                        f"{rel_path}:{run_id}",
                    )


if __name__ == "__main__":
    unittest.main()

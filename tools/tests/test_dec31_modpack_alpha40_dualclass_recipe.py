"""December 31 intake: Chriz BG Modpack v0.2.0-alpha.40 replaces v0.2.0-alpha.39
in Chriz Easy BG 0.1.36 (collection 0.1.31) and Chriz Easy IWD 0.1.48 (collection 0.1.54).

Fixes the Campaign XP Banking (650/652) Dual Class preview abort by reading
m_baseStats.m_proficiencies via EEex's :get(i) userdata accessor instead of table
indexing [i], without changing component declarations, curation decisions, run order,
or Chris's Recommended selections across BG and IWD. Static source/package assertions only.
"""

import json
from pathlib import Path
import tempfile
import tomllib
import unittest

from tools.curated_full_recipe import build_recipe


ROOT = Path(__file__).resolve().parents[2]
BG = "recipes/curated-full-current"
IWD = "recipes/iwd-current"
PIN_COMMIT = "8ca6a9a18439811d5d7dc18837f05aa40feac6f3"
EVIDENCE = "manifest/evidence/release-intake-20261231-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml"
MOD = "chriz-bg-modpack"
PIN = "chriz-bg-modpack-0.2.0-alpha.40"
PREVIOUS = "chriz-bg-modpack-0.2.0-alpha.39"
TAG = "v0.2.0-alpha.40"
VERSION = "0.2.0-alpha.40"
FILENAME = "chriz-bg-modpack-v0.2.0-alpha.40.zip"
URL = f"https://github.com/Chrizhermann/chriz-bg-modpack/releases/download/{TAG}/{FILENAME}"
SHA256 = "65e384109fad8d21db7d63006e4c3f9cdc6b7ad197c47c761a501b191feeb306"
TP2_SHA256 = "4186ed36f85b03f4a8dba320a1c02e6260f87ab44c7205adf3d69dae1ff38761"
LENGTH = 10_358_912
TAG_COMMIT = "789ecf3b37aa66fdb92add9c2cf5fc2a2b8a9411"
SUBJECTS = [f"artifact:{PIN}"]


def load(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


class Dec31ModpackAlpha40DualClassPinTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.temp = tempfile.TemporaryDirectory()
        cls.generated = Path(cls.temp.name) / "recipe"
        build_recipe(ROOT, cls.generated, "0" * 40)
        cls.evidence = load(ROOT / EVIDENCE)
        (cls.record,) = cls.evidence["artifacts"]

    @classmethod
    def tearDownClass(cls) -> None:
        cls.temp.cleanup()

    def test_fresh_release_evidence_keeps_native_declarations(self) -> None:
        self.assertEqual(self.evidence["verified_on"], "2026-12-31")
        self.assertIn(f"replaces {PREVIOUS}", self.evidence["scope"])
        self.assertIn("not a WeiDU install or gameplay acceptance", self.evidence["scope"])
        self.assertEqual(self.record["mod_id"], MOD)
        self.assertEqual(self.record["artifact_id"], PIN)
        self.assertEqual(self.record["recipe_profiles"], ["manifest", BG, IWD])
        self.assertEqual(self.record["source_reference"], TAG)
        self.assertEqual(self.record["source_commit"], TAG_COMMIT)
        self.assertEqual(self.record["immutable_source_url"], URL)
        self.assertEqual(self.record["actual_length"], LENGTH)
        self.assertEqual(self.record["actual_sha256"], SHA256)
        self.assertEqual(self.record["tp2_sha256"], TP2_SHA256)
        self.assertEqual(len(self.record["native_components"]), 69)
        for flag in (
            "fresh_download",
            "fresh_extraction",
            "published_release_verified",
            "native_component_order_verified",
        ):
            self.assertIs(self.record[flag], True, flag)

    def test_all_profiles_freeze_alpha40_with_unchanged_components(self) -> None:
        for directory in (ROOT / "manifest", ROOT / BG, self.generated, ROOT / IWD):
            with self.subTest(profile=directory):
                is_iwd = directory == ROOT / IWD
                mod = load(directory / f"mods/{MOD}.toml")
                artifact = load(directory / f"artifacts/{PIN}.toml")
                self.assertEqual(mod["artifact_id"], PIN)
                self.assertEqual((directory / f"artifacts/{PREVIOUS}.toml").is_file(), not is_iwd)
                self.assertEqual(artifact["version"], VERSION)
                self.assertEqual(artifact["source"]["reference"], TAG)
                self.assertEqual(artifact["source"]["expected_filename"], FILENAME)
                self.assertEqual(artifact["source"]["url"], URL)
                self.assertEqual(artifact["source"]["expected_length"], LENGTH)
                self.assertEqual(artifact["source"]["sha256"], SHA256)
                collection = load(directory / "collection.toml")
                runs = {run["run_id"]: run for run in collection["runs"] if run["mod_id"] == MOD}
                if is_iwd:
                    self.assertEqual(
                        runs["chriz-bg-modpack-main"]["components"],
                        [470, 690, 696, 699, 700, 701, 702, 703, 704, 705, 706, 709, 710],
                    )
                else:
                    self.assertEqual(runs["chriz-bg-modpack-campaign-xp-bg2"]["components"], [650, 651, 652])

    def test_catalog_draft_source_ledgers_pin_list_and_versions_match_pin(self) -> None:
        catalog = (ROOT / "docs/curation/components/CHRIZ-BG-MODPACK.md").read_text(encoding="utf-8")
        self.assertIn(f"**{TAG}**", catalog)
        self.assertIn(f"`{TAG_COMMIT[:7]}`", catalog)
        self.assertIn(EVIDENCE, catalog)

        changelog = (ROOT / "docs/plans/2026-10-14-next-release-changelogs.md").read_text(encoding="utf-8")
        self.assertIn("Chriz BG Modpack v0.2.0-alpha.40 (was v0.2.0-alpha.39", changelog)

        rows = (ROOT / "manifest/mod-sources.tsv").read_text(encoding="utf-8").splitlines()
        (source,) = [row.split("\t") for row in rows if row.startswith("CHRIZ-BG-MODPACK\t")]
        self.assertEqual((source[3], source[4], source[7]), (TAG, "2026-12-31", URL))
        for value in (TAG_COMMIT, str(LENGTH), SHA256):
            self.assertIn(value, source[9])

        pin_list = (ROOT / "docs/pin-list-2.7.md").read_text(encoding="utf-8")
        self.assertEqual(
            pin_list.count(f"| chriz-bg-modpack | {VERSION} | `{MOD}` | `{SHA256[:12]}…` |"),
            2,
        )

        bg_release = json.loads((ROOT / BG / "release.json").read_text(encoding="utf-8"))
        self.assertEqual(bg_release["version"], "0.1.31")
        bg_ledger = load(ROOT / "manifest/releases/v0.1.31/ledger.toml")
        self.assertEqual(bg_ledger, load(ROOT / BG / "releases/v0.1.31/ledger.toml"))
        self.assertEqual(
            (bg_ledger["recipe_id"], bg_ledger["version"], bg_ledger["supersedes"], bg_ledger["minimum_app_version"]),
            ("chriz-bg-collection", "0.1.31", "0.1.30", "0.1.36"),
        )
        self.assertEqual(
            sorted(key for change in bg_ledger["changes"] for key in change["covers"]),
            SUBJECTS,
        )

        iwd_release = json.loads((ROOT / IWD / "release.json").read_text(encoding="utf-8"))
        self.assertEqual(iwd_release["version"], "0.1.54")
        iwd_ledger = load(ROOT / IWD / "releases/v0.1.54/ledger.toml")
        self.assertEqual(
            (iwd_ledger["recipe_id"], iwd_ledger["version"], iwd_ledger["supersedes"]),
            ("chriz-easy-iwd", "0.1.54", "0.1.53"),
        )
        self.assertEqual(
            sorted(key for change in iwd_ledger["changes"] for key in change["covers"]),
            SUBJECTS,
        )

        self.assertEqual(
            json.loads((ROOT / "app/src-tauri/tauri.conf.json").read_text(encoding="utf-8"))["version"],
            "0.1.36",
        )
        self.assertEqual(
            json.loads((ROOT / "app/src-tauri/tauri.iwd.conf.json").read_text(encoding="utf-8"))["version"],
            "0.1.48",
        )

        bases = {b["id"]: b for b in load(ROOT / "hotpatches/iwd/catalog.toml")["bases"]}
        self.assertEqual(bases["iwd-0.1.54"]["recipe_version"], "0.1.54")
        self.assertEqual(bases["iwd-0.1.54"]["label"], "Chriz Easy IWD 0.1.48")

        diff_path = ROOT / "engine/tests/fixtures/updates/released-recipe-differences.json"
        (diff,) = [d for d in json.loads(diff_path.read_text(encoding="utf-8")) if d["version"] == "0.1.31"]
        self.assertEqual(diff["from_commit"], "04ddaa8")
        self.assertEqual(diff["subjects"], SUBJECTS)
        if PIN_COMMIT:
            self.assertEqual(diff["to_commit"], PIN_COMMIT[:7])

    def test_static_acceptance_records_cite_pin_commit(self) -> None:
        if not PIN_COMMIT:
            return
        for directory, run in (
            ("manifest", "chriz-bg-modpack-campaign-xp-bg2"),
            (BG, "chriz-bg-modpack-campaign-xp-bg2"),
            (IWD, "chriz-bg-modpack-main"),
        ):
            with self.subTest(recipe=directory, run=run):
                entries = load(ROOT / directory / "releases/v0.1.0-alpha.1/acceptance.toml")["evidence"]
                (entry,) = [e for e in entries if e["subject_kind"] == "run" and e["subject_id"] == run]
                self.assertEqual((entry["kind"], entry["status"]), ("static-test", "accepted"))
                self.assertEqual((entry["commit"], entry["date"]), (PIN_COMMIT, "2026-12-31"))
                self.assertEqual(
                    entry["test_artifact"],
                    "tools/tests/test_dec31_modpack_alpha40_dualclass_recipe.py",
                )
                self.assertIn(Path(EVIDENCE).name, entry["scope"])


if __name__ == "__main__":
    unittest.main()

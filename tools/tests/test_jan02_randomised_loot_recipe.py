"""Verify the two loot updates, the Windows randomiser and both installer recipes."""

import json
from pathlib import Path
import tempfile
import tomllib
import unittest

from tools.curated_full_recipe import build_recipe


ROOT = Path(__file__).resolve().parents[2]
BG = "recipes/curated-full-current"
IWD = "recipes/iwd-current"
PIN_COMMIT = "3a14a2959d9530655243421de36aa601b1e4e42f"
EVIDENCE = "manifest/evidence/release-intake-20270101-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml"
MOD = "chriz-bg-modpack"
PIN = "chriz-bg-modpack-0.2.0-alpha.42"
PREVIOUS = "chriz-bg-modpack-0.2.0-alpha.41"
TAG = "v0.2.0-alpha.42"
VERSION = "0.2.0-alpha.42"
FILENAME = "chriz-bg-modpack-v0.2.0-alpha.42.zip"
URL = f"https://github.com/Chrizhermann/chriz-bg-modpack/releases/download/{TAG}/{FILENAME}"
SHA256 = "7f5fbab033562fbd8b55a9243a0a4840ac6b0a22f7320731e7f65c5649147261"
TP2_SHA256 = "a83e4dcf15e9127a9fadf7b3357a269cc983a96d84d59758bbe2e5ed514fe4da"
LENGTH = 10_358_701
TAG_COMMIT = "6def48b1e145c5f3ccac7dd7187e27362a9d5214"
SUBJECTS = [f"artifact:{PIN}", "artifact:cir-1.1.3"]


def load(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


class Jan02ModpackLootPinTests(unittest.TestCase):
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
        self.assertEqual(self.evidence["verified_on"], "2027-01-01")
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

    def test_all_profiles_freeze_alpha42_with_unchanged_components(self) -> None:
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
                    self.assertFalse({650, 651, 652}.intersection(c for r in runs.values() for c in r["components"]))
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
        self.assertIn("Chriz BG Modpack v0.2.0-alpha.42 (was v0.2.0-alpha.41", changelog)

        rows = (ROOT / "manifest/mod-sources.tsv").read_text(encoding="utf-8").splitlines()
        (source,) = [row.split("\t") for row in rows if row.startswith("CHRIZ-BG-MODPACK\t")]
        self.assertEqual((source[3], source[4], source[7]), (TAG, "2027-01-02", URL))
        for value in (TAG_COMMIT, str(LENGTH), SHA256):
            self.assertIn(value, source[9])

        pin_list = (ROOT / "docs/pin-list-2.7.md").read_text(encoding="utf-8")
        self.assertEqual(
            pin_list.count(f"| chriz-bg-modpack | {VERSION} | `{MOD}` | `{SHA256[:12]}…` |"),
            2,
        )

        bg_release = json.loads((ROOT / BG / "release.json").read_text(encoding="utf-8"))
        self.assertEqual(bg_release["version"], "0.1.34")
        bg_ledger = load(ROOT / "manifest/releases/v0.1.34/ledger.toml")
        self.assertEqual(bg_ledger, load(ROOT / BG / "releases/v0.1.34/ledger.toml"))
        self.assertEqual(
            (bg_ledger["recipe_id"], bg_ledger["version"], bg_ledger["supersedes"], bg_ledger["minimum_app_version"]),
            ("chriz-bg-collection", "0.1.34", "0.1.33", "0.1.39"),
        )
        self.assertEqual(
            sorted(key for change in bg_ledger["changes"] for key in change["covers"]),
            SUBJECTS,
        )

        iwd_release = json.loads((ROOT / IWD / "release.json").read_text(encoding="utf-8"))
        self.assertEqual(iwd_release["version"], "0.1.56")
        iwd_ledger = load(ROOT / IWD / "releases/v0.1.56/ledger.toml")
        self.assertEqual(
            (iwd_ledger["recipe_id"], iwd_ledger["version"], iwd_ledger["supersedes"]),
            ("chriz-easy-iwd", "0.1.56", "0.1.55"),
        )
        self.assertEqual(
            sorted(key for change in iwd_ledger["changes"] for key in change["covers"]),
            [f"artifact:{PIN}"],
        )

        self.assertEqual(
            json.loads((ROOT / "app/src-tauri/tauri.conf.json").read_text(encoding="utf-8"))["version"],
            "0.1.39",
        )
        self.assertEqual(
            json.loads((ROOT / "app/src-tauri/tauri.iwd.conf.json").read_text(encoding="utf-8"))["version"],
            "0.1.51",
        )

        bases = {b["id"]: b for b in load(ROOT / "hotpatches/iwd/catalog.toml")["bases"]}
        self.assertEqual(bases["iwd-0.1.56"]["recipe_version"], "0.1.56")
        self.assertEqual(bases["iwd-0.1.56"]["label"], "Chriz Easy IWD 0.1.51")

        self.assertEqual(bases["iwd-0.1.56"]["content_sha256"], "85b463c983aa2bcc6f0421ad6c2543ad3422b91aca28652e9eed50f803f374d8")

        diff_path = ROOT / "engine/tests/fixtures/updates/released-recipe-differences.json"
        (diff,) = [d for d in json.loads(diff_path.read_text(encoding="utf-8")) if d["version"] == "0.1.34"]
        self.assertEqual(diff["from_commit"], "747c278")
        self.assertEqual(diff["subjects"], SUBJECTS)
        self.assertEqual(diff["to_commit"], PIN_COMMIT[:7])

    def test_randomiser_windows_package_and_identification_options(self) -> None:
        evidence = "manifest/evidence/release-intake-20270101-item-randomiser-chriz-easy-bg.toml"
        (record,) = load(ROOT / evidence)["artifacts"]
        self.assertEqual(record["recipe_profiles"], ["manifest", BG])
        self.assertEqual(record["source_commit"], "318e6c84bef8d19830200f244a1108944afae332")
        self.assertEqual(record["actual_sha256"], "2ee747072546b22254a75a9e8c3f063b905414eb9052b5a0318de3ed41cba116")
        self.assertEqual(record["actual_length"], 6_509_882)
        self.assertTrue(record["native_component_order_verified"])
        for directory in (ROOT / "manifest", ROOT / BG, self.generated):
            with self.subTest(recipe=directory):
                mod = load(directory / "mods/randomiser.toml")
                self.assertEqual(mod["artifact_id"], "cir-1.1.3")
                artifact = load(directory / "artifacts/cir-1.1.3.toml")
                self.assertEqual(artifact["source"]["expected_filename"], "cir-v1.1.3-windows.zip")
                self.assertEqual(artifact["source"]["sha256"], record["actual_sha256"])
                self.assertEqual(artifact["source"]["expected_length"], record["actual_length"])
                self.assertEqual(artifact["source"]["url"], record["immutable_source_url"])
                self.assertEqual(artifact["archive"]["publish_roots"], ["cir"])
                self.assertEqual([c["id"] for c in mod["components"]], [0, 9000, 10200, 10210, 10300])
                runs = {run["run_id"]: run for run in load(directory / "collection.toml")["runs"]}
                self.assertIn(630, runs["chriz-bg-modpack-bg2"]["components"])
                entries = load(directory / "releases/v0.1.0-alpha.1/acceptance.toml")["evidence"]
                (item,) = [e for e in entries if e["subject_id"] == "randomiser-bg2" and e["subject_kind"] == "run"]
                self.assertEqual(item["commit"], PIN_COMMIT)
                self.assertIn(Path(evidence).name, item["scope"])
        self.assertFalse((ROOT / IWD / "mods/randomiser.toml").exists())

    def test_static_acceptance_records_cite_pin_commit(self) -> None:
        for directory, run in (
            ("manifest", "chriz-bg-modpack-campaign-xp-bg2"),
            (BG, "chriz-bg-modpack-campaign-xp-bg2"),
            (IWD, "chriz-bg-modpack-main"),
        ):
            with self.subTest(recipe=directory, run=run):
                entries = load(ROOT / directory / "releases/v0.1.0-alpha.1/acceptance.toml")["evidence"]
                (entry,) = [e for e in entries if e["subject_kind"] == "run" and e["subject_id"] == run]
                self.assertEqual((entry["kind"], entry["status"]), ("static-test", "accepted"))
                self.assertEqual((entry["commit"], entry["date"]), (PIN_COMMIT, "2027-01-02"))
                self.assertEqual(
                    entry["test_artifact"],
                    "tools/tests/test_jan02_randomised_loot_recipe.py",
                )
                self.assertIn(Path(EVIDENCE).name, entry["scope"])


if __name__ == "__main__":
    unittest.main()

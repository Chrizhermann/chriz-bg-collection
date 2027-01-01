"""Verify the SoA party XP update and both installer recipes."""

import json
from pathlib import Path
import tempfile
import tomllib
import unittest

from tools.curated_full_recipe import build_recipe


ROOT = Path(__file__).resolve().parents[2]
BG = "recipes/curated-full-current"
IWD = "recipes/iwd-current"
PIN_COMMIT = "d1a689f021f4528db613c52215a47d7fee87c8ba"
EVIDENCE = "manifest/evidence/release-intake-20270102-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd-alpha43.toml"
MOD = "chriz-bg-modpack"
PIN = "chriz-bg-modpack-0.2.0-alpha.43"
PREVIOUS = "chriz-bg-modpack-0.2.0-alpha.42"
TAG = "v0.2.0-alpha.43"
VERSION = "0.2.0-alpha.43"
FILENAME = "chriz-bg-modpack-v0.2.0-alpha.43.zip"
URL = f"https://github.com/Chrizhermann/chriz-bg-modpack/releases/download/{TAG}/{FILENAME}"
SHA256 = "c45f740de373c01961b6b46d7b2dd237799fcb95920f2febd43eeff53954fcb9"
TP2_SHA256 = "e251d350a1993194ec44cf7f845ad9a8331e385e9d5b8da07772564df9269a38"
LENGTH = 10_360_244
TAG_COMMIT = "3a41bf47169283696336bb93e43367b014f4b0da"
SUBJECTS = [f"artifact:{PIN}", "feature:feature:chriz-bg-modpack:component-695"]


def load(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


class Jan02SoaPartyXpPinTests(unittest.TestCase):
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
        self.assertEqual(self.evidence["verified_on"], "2027-01-02")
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

    def test_all_profiles_freeze_alpha43_with_unchanged_components(self) -> None:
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
                    self.assertFalse({650, 651, 652, 695}.intersection(c for r in runs.values() for c in r["components"]))
                    self.assertEqual(
                        runs["chriz-bg-modpack-main"]["components"],
                        [470, 690, 696, 699, 700, 701, 702, 703, 704, 705, 706, 709, 710],
                    )
                else:
                    self.assertIn(695, runs["chriz-bg-modpack-bg2"]["components"])
                    (feature,) = [f for f in collection["features"]
                                  if f["id"] == "feature:chriz-bg-modpack:component-695"]
                    self.assertIn("Shadows of Amn", feature["title"])
                    self.assertEqual(feature["decision"], "default")
                    self.assertEqual(runs["chriz-bg-modpack-campaign-xp-bg2"]["components"], [650, 651, 652])

    def test_catalog_draft_source_ledgers_pin_list_and_versions_match_pin(self) -> None:
        catalog = (ROOT / "docs/curation/components/CHRIZ-BG-MODPACK.md").read_text(encoding="utf-8")
        self.assertIn(f"**{TAG}**", catalog)
        self.assertIn(f"`{TAG_COMMIT[:7]}`", catalog)
        self.assertIn(EVIDENCE, catalog)

        changelog = (ROOT / "docs/plans/2026-10-14-next-release-changelogs.md").read_text(encoding="utf-8")
        self.assertIn("Chriz BG Modpack v0.2.0-alpha.43 (was v0.2.0-alpha.42", changelog)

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
        self.assertEqual(bg_release["version"], "0.1.35")
        bg_ledger = load(ROOT / "manifest/releases/v0.1.35/ledger.toml")
        self.assertEqual(bg_ledger, load(ROOT / BG / "releases/v0.1.35/ledger.toml"))
        self.assertEqual(
            (bg_ledger["recipe_id"], bg_ledger["version"], bg_ledger["supersedes"], bg_ledger["minimum_app_version"]),
            ("chriz-bg-collection", "0.1.35", "0.1.34", "0.1.40"),
        )
        self.assertEqual(
            sorted(key for change in bg_ledger["changes"] for key in change["covers"]),
            SUBJECTS,
        )

        iwd_release = json.loads((ROOT / IWD / "release.json").read_text(encoding="utf-8"))
        self.assertEqual(iwd_release["version"], "0.1.57")
        iwd_ledger = load(ROOT / IWD / "releases/v0.1.57/ledger.toml")
        self.assertEqual(
            (iwd_ledger["recipe_id"], iwd_ledger["version"], iwd_ledger["supersedes"]),
            ("chriz-easy-iwd", "0.1.57", "0.1.56"),
        )
        self.assertEqual(
            sorted(key for change in iwd_ledger["changes"] for key in change["covers"]),
            [f"artifact:{PIN}"],
        )

        self.assertEqual(
            json.loads((ROOT / "app/src-tauri/tauri.conf.json").read_text(encoding="utf-8"))["version"],
            "0.1.40",
        )
        self.assertEqual(
            json.loads((ROOT / "app/src-tauri/tauri.iwd.conf.json").read_text(encoding="utf-8"))["version"],
            "0.1.52",
        )

        bases = {b["id"]: b for b in load(ROOT / "hotpatches/iwd/catalog.toml")["bases"]}
        self.assertEqual(bases["iwd-0.1.57"]["recipe_version"], "0.1.57")
        self.assertEqual(bases["iwd-0.1.57"]["label"], "Chriz Easy IWD 0.1.52")

        self.assertEqual(bases["iwd-0.1.57"]["content_sha256"], "7ae90c5a5413fd0650cb32c18d2d131939e553b0f934ef152a713e1a1f9babe3")

        diff_path = ROOT / "engine/tests/fixtures/updates/released-recipe-differences.json"
        (diff,) = [d for d in json.loads(diff_path.read_text(encoding="utf-8")) if d["version"] == "0.1.35"]
        self.assertEqual(diff["from_commit"], "3a14a29")
        self.assertEqual(diff["subjects"], SUBJECTS)
        self.assertEqual(diff["to_commit"], PIN_COMMIT[:7])

    def test_bg_soa_party_xp_can_be_updated_separately(self) -> None:
        folder = ROOT / "hotpatches/bg"
        (offer,) = [entry for entry in load(folder / "catalog.toml")["updates"]
                    if entry.get("runtime") == "soa-party-xp"]
        self.assertEqual((offer["mod"], offer["artifact"]), (MOD, PIN))
        self.assertEqual(
            load(folder / f"artifacts/{PIN}.toml"),
            load(ROOT / BG / f"artifacts/{PIN}.toml"),
        )
        (change,) = load(ROOT / BG / "releases/v0.1.35/ledger.toml")["changes"]
        self.assertEqual(change["save_applicability"], "current-save")

    def test_static_acceptance_records_cite_pin_commit(self) -> None:
        for directory, run in (
            ("manifest", "chriz-bg-modpack-bg2"),
            (BG, "chriz-bg-modpack-bg2"),
            (IWD, "chriz-bg-modpack-main"),
        ):
            with self.subTest(recipe=directory, run=run):
                entries = load(ROOT / directory / "releases/v0.1.0-alpha.1/acceptance.toml")["evidence"]
                (entry,) = [e for e in entries if e["subject_kind"] == "run" and e["subject_id"] == run]
                self.assertEqual((entry["kind"], entry["status"]), ("static-test", "accepted"))
                self.assertEqual((entry["commit"], entry["date"]), (PIN_COMMIT, "2027-01-02"))
                self.assertEqual(
                    entry["test_artifact"],
                    "tools/tests/test_jan02_soa_party_xp_recipe.py",
                )
                self.assertIn(Path(EVIDENCE).name, entry["scope"])


if __name__ == "__main__":
    unittest.main()

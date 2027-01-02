"""Verify the Infinity UI++ character creation update and both installer recipes."""

import json
from pathlib import Path
import tempfile
import tomllib
import unittest

from tools.curated_full_recipe import build_recipe


ROOT = Path(__file__).resolve().parents[2]
BG = "recipes/curated-full-current"
IWD = "recipes/iwd-current"
PIN_COMMIT = "291c95013289fd1367ea66167ed315c1f7a75293"
EVIDENCE = "manifest/evidence/release-intake-20270102-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd-alpha44.toml"
MOD = "chriz-bg-modpack"
PIN = "chriz-bg-modpack-0.2.0-alpha.44"
PREVIOUS = "chriz-bg-modpack-0.2.0-alpha.43"
TAG = "v0.2.0-alpha.44"
VERSION = "0.2.0-alpha.44"
FILENAME = "chriz-bg-modpack-v0.2.0-alpha.44.zip"
URL = f"https://github.com/Chrizhermann/chriz-bg-modpack/releases/download/{TAG}/{FILENAME}"
SHA256 = "65c2d4636a826eeacfa238e49630b8a9a519a41092ee661385a789f0a2c7a5a4"
TP2_SHA256 = "82e1eb8d8ff2793ec12eda6324e4fe85cdfa6e05efc51cefa83f18ac3dd491f4"
LENGTH = 10_360_828
TAG_COMMIT = "d7d814d655e9e337df88781d1928aac564704765"
CIR_COMMIT = "cbc82b54096766d569bb1bc8080541d54dcacc0b"
SUBJECTS = [f"artifact:{PIN}", "artifact:cir-1.1.4", "feature:feature:chriz-bg-modpack:component-705"]


def load(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


class Jan02InfinityChargenPinTests(unittest.TestCase):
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

    def test_all_profiles_freeze_alpha44_with_unchanged_components(self) -> None:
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
                                  if f["id"] == "feature:chriz-bg-modpack:component-705"]
                    self.assertIn("portrait selection", feature["title"])
                    self.assertIn(705, runs["chriz-bg-modpack-scrolls-bg2"]["components"])
                    self.assertIn("feature:game-interface:infinity", feature["requires"])
                    self.assertEqual(feature["decision"], "mandatory")
                    self.assertEqual(runs["chriz-bg-modpack-campaign-xp-bg2"]["components"], [650, 651, 652])

    def test_catalog_draft_source_ledgers_pin_list_and_versions_match_pin(self) -> None:
        catalog = (ROOT / "docs/curation/components/CHRIZ-BG-MODPACK.md").read_text(encoding="utf-8")
        self.assertIn(f"**{TAG}**", catalog)
        self.assertIn(f"`{TAG_COMMIT[:7]}`", catalog)
        self.assertIn(EVIDENCE, catalog)

        changelog = (ROOT / "docs/plans/2026-10-14-next-release-changelogs.md").read_text(encoding="utf-8")
        self.assertIn("Chriz BG Modpack v0.2.0-alpha.44 (was v0.2.0-alpha.43", changelog)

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
        self.assertEqual(bg_release["version"], "0.1.36")
        bg_ledger = load(ROOT / "manifest/releases/v0.1.36/ledger.toml")
        self.assertEqual(bg_ledger, load(ROOT / BG / "releases/v0.1.36/ledger.toml"))
        self.assertEqual(
            (bg_ledger["recipe_id"], bg_ledger["version"], bg_ledger["supersedes"], bg_ledger["minimum_app_version"]),
            ("chriz-bg-collection", "0.1.36", "0.1.35", "0.1.41"),
        )
        self.assertEqual(
            sorted(key for change in bg_ledger["changes"] for key in change["covers"]),
            SUBJECTS,
        )

        iwd_release = json.loads((ROOT / IWD / "release.json").read_text(encoding="utf-8"))
        self.assertEqual(iwd_release["version"], "0.1.58")
        iwd_ledger = load(ROOT / IWD / "releases/v0.1.58/ledger.toml")
        self.assertEqual(
            (iwd_ledger["recipe_id"], iwd_ledger["version"], iwd_ledger["supersedes"]),
            ("chriz-easy-iwd", "0.1.58", "0.1.57"),
        )
        self.assertEqual(
            sorted(key for change in iwd_ledger["changes"] for key in change["covers"]),
            [f"artifact:{PIN}"],
        )

        self.assertEqual(
            json.loads((ROOT / "app/src-tauri/tauri.conf.json").read_text(encoding="utf-8"))["version"],
            "0.1.42",
        )
        self.assertEqual(
            json.loads((ROOT / "app/src-tauri/tauri.iwd.conf.json").read_text(encoding="utf-8"))["version"],
            "0.1.53",
        )

        bases = {b["id"]: b for b in load(ROOT / "hotpatches/iwd/catalog.toml")["bases"]}
        self.assertEqual(bases["iwd-0.1.58"]["recipe_version"], "0.1.58")
        self.assertEqual(bases["iwd-0.1.58"]["label"], "Chriz Easy IWD 0.1.53")

        self.assertEqual(bases["iwd-0.1.58"]["content_sha256"], "c473466ce14ff22722c54cb3df4c59e3549937e463eb37c27e81934aa7e9e2ee")

        diff_path = ROOT / "engine/tests/fixtures/updates/released-recipe-differences.json"
        (diff,) = [d for d in json.loads(diff_path.read_text(encoding="utf-8")) if d["version"] == "0.1.36"]
        self.assertEqual(diff["from_commit"], "d1a689f")
        self.assertEqual(diff["subjects"], SUBJECTS)
        self.assertEqual(diff["to_commit"], CIR_COMMIT[:7])

    def test_bg_infinity_chargen_can_be_updated_separately(self) -> None:
        folder = ROOT / "hotpatches/bg"
        (offer,) = [entry for entry in load(folder / "catalog.toml")["updates"]
                    if entry.get("runtime") == "infinity-chargen"]
        self.assertEqual((offer["mod"], offer["artifact"]), (MOD, PIN))
        self.assertIn("component 705", offer["summary"])
        self.assertIn("No new run or reinstall", offer["summary"])
        self.assertNotIn("infinity-chargen", (ROOT / "hotpatches/iwd/catalog.toml").read_text(encoding="utf-8"))
        self.assertEqual(
            load(folder / f"artifacts/{PIN}.toml"),
            load(ROOT / BG / f"artifacts/{PIN}.toml"),
        )
        changes = load(ROOT / BG / "releases/v0.1.36/ledger.toml")["changes"]
        self.assertEqual(len(changes), 2)
        self.assertTrue(all(change["save_applicability"] == "current-save" for change in changes))

    def test_randomiser_new_game_fix_for_bg(self) -> None:
        evidence = "release-intake-20270102-item-randomiser-chriz-easy-bg.toml"
        (record,) = load(ROOT / "manifest/evidence" / evidence)["artifacts"]
        self.assertEqual(record["recipe_profiles"], ["manifest", BG])
        self.assertEqual(record["source_commit"], "834628d9d614835b4ed4862d2a5b9cf26074814e")
        self.assertEqual(record["actual_length"], 6_510_183)
        self.assertEqual(record["actual_sha256"], "0f5c8eabe4c480c591207b662d3b4f2c74def99bb45850b44b30e11f24056882")
        self.assertEqual(record["native_components"], [0, 9000, 10100, 10200, 10210, 10300])
        self.assertTrue(record["native_component_order_verified"])
        self.assertTrue(record["published_release_verified"])
        folder = ROOT / "hotpatches/bg"
        (offer,) = [entry for entry in load(folder / "catalog.toml")["updates"]
                    if entry.get("runtime") == "randomiser"]
        self.assertEqual(offer["artifact"], "cir-1.1.4")
        self.assertIn("crash before character creation", offer["summary"])
        self.assertIn("No new run or reinstall", offer["summary"])
        for directory in (ROOT / "manifest", ROOT / BG, self.generated):
            with self.subTest(recipe=directory):
                mod = load(directory / "mods/randomiser.toml")
                self.assertEqual(mod["artifact_id"], "cir-1.1.4")
                artifact = load(directory / "artifacts/cir-1.1.4.toml")
                self.assertEqual(artifact, load(folder / "artifacts/cir-1.1.4.toml"))
                self.assertEqual(artifact["source"]["expected_filename"], "cir-v1.1.4-windows.zip")
                self.assertEqual(artifact["source"]["sha256"], record["actual_sha256"])
                self.assertEqual(artifact["source"]["expected_length"], record["actual_length"])
                self.assertEqual(artifact["source"]["url"], record["immutable_source_url"])
                self.assertEqual(artifact["archive"]["publish_roots"], ["cir"])
                entries = load(directory / "releases/v0.1.0-alpha.1/acceptance.toml")["evidence"]
                (entry,) = [e for e in entries if e["subject_id"] == "randomiser-bg2" and e["subject_kind"] == "run"]
                self.assertEqual(entry["commit"], CIR_COMMIT)
                self.assertEqual(entry["test_artifact"], "tools/tests/test_jan02_infinity_chargen_recipe.py")
                self.assertIn(evidence, entry["scope"])
        self.assertFalse((ROOT / IWD / "mods/randomiser.toml").exists())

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
                    "tools/tests/test_jan02_infinity_chargen_recipe.py",
                )
                self.assertIn(Path(EVIDENCE).name, entry["scope"])


if __name__ == "__main__":
    unittest.main()

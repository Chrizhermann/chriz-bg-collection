"""Static checks for BuffBot v1.19.0 source, order and release metadata for both installers."""

import json
from pathlib import Path
import tempfile
import tomllib
import unittest

from tools.curated_full_recipe import build_recipe


ROOT = Path(__file__).resolve().parents[2]
BG = "recipes/curated-full-current"
IWD = "recipes/iwd-current"
PIN = "buffbot-1.19.0"
PIN_COMMIT = "bfffbd1436cfbe4f5e8f0b359fcaf6012144b1b8"
SOURCE = "5fd1e9a8486ca32431574b72f2b00fef7f3f7bbd"
URL = "https://github.com/Chrizhermann/bg-eeex-buffbot/releases/download/v1.19.0/buffbot-v1.19.0.zip"
LENGTH = 6_177_354
SHA256 = "058d86ac3cf58bc8cf0105e7a758fbba259ce607ccf7370673608610e5c096f0"
TP2_SHA256 = "e8e1605f59b7e032fa1553b3d2cd185eec8f127454368a36a4c8531ebbb936cf"
EVIDENCE = "manifest/evidence/release-intake-20261230-buffbot-chriz-easy-bg-chriz-easy-iwd.toml"
SUBJECTS = [f"artifact:{PIN}", "artifact:chriz-bg-rebalance-0.8.23"]


def load(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


class BuffBot1190PinTests(unittest.TestCase):
    def test_intake_checks_the_published_archive_and_both_components(self):
        evidence = load(ROOT / EVIDENCE)
        self.assertEqual(evidence["verified_on"], "2026-12-30")
        self.assertIn("replaces buffbot-1.18.1", evidence["scope"])
        (record,) = evidence["artifacts"]
        self.assertEqual(record["recipe_profiles"], ["manifest", BG, IWD])
        self.assertEqual((record["mod_id"], record["artifact_id"]), ("buffbot", PIN))
        self.assertEqual((record["source_reference"], record["source_commit"]), ("v1.19.0", SOURCE))
        self.assertEqual(record["immutable_source_url"], URL)
        self.assertEqual((record["actual_length"], record["actual_sha256"]), (LENGTH, SHA256))
        self.assertEqual(record["tp2_sha256"], TP2_SHA256)
        self.assertEqual(record["native_components"], [1, 0])
        self.assertEqual(
            record.get("native_order_recipe_profiles", record["recipe_profiles"]),
            ["manifest", BG, IWD],
        )
        for key in ("fresh_download", "fresh_extraction", "published_release_verified", "native_component_order_verified"):
            self.assertIs(record[key], True, key)

    def test_all_profiles_install_the_same_archive_in_native_order(self):
        with tempfile.TemporaryDirectory() as work:
            generated = Path(work) / "recipe"
            build_recipe(ROOT, generated, "0" * 40)
            for directory in (ROOT / "manifest", ROOT / BG, generated, ROOT / IWD):
                with self.subTest(recipe=directory):
                    iwd = directory == ROOT / IWD
                    self.assertEqual(load(directory / "mods/buffbot.toml")["artifact_id"], PIN)
                    art = load(directory / f"artifacts/{PIN}.toml")
                    self.assertEqual(art, load(ROOT / f"manifest/artifacts/{PIN}.toml"))
                    self.assertEqual((art["version"], art["acquisition"]), ("1.19.0", "fetch-only"))
                    source = art["source"]
                    self.assertEqual((source["reference"], source["url"]), ("v1.19.0", URL))
                    self.assertEqual(source["expected_filename"], "buffbot-v1.19.0.zip")
                    self.assertEqual((source["expected_length"], source["sha256"]), (LENGTH, SHA256))
                    self.assertEqual((directory / "artifacts/buffbot-1.18.1.toml").is_file(), not iwd)
                    collection = load(directory / "collection.toml")
                    (run,) = [row for row in collection["runs"] if row["mod_id"] == "buffbot"]
                    self.assertEqual(run["run_id"], "buffbot-main" if iwd else "buffbot-bg2")
                    self.assertEqual(run["components"], [1, 0])
                    (parent,) = [row for row in collection["features"] if row["id"] == "mod:buffbot"]
                    self.assertEqual(parent["decision"], "default")

    def test_both_ledgers_cover_the_two_updated_archives(self):
        for directory, recipe, policy in (
            ("manifest", "0.1.29", "next-playthrough"),
            (BG, "0.1.29", "next-playthrough"),
            (IWD, "0.1.53", "new-game-only"),
        ):
            with self.subTest(recipe=directory):
                ledger = load(ROOT / directory / f"releases/v{recipe}/ledger.toml")
                changes = ledger["changes"]
                self.assertEqual(len(changes), 2)
                self.assertEqual(sorted(key for c in changes for key in c["covers"]), SUBJECTS)
                for change in changes:
                    self.assertEqual((change["urgency"], change["save_applicability"]), ("informational", policy))
        catalog = (ROOT / "docs/curation/components/BUFFBOT.md").read_text(encoding="utf-8")
        self.assertIn("Target release: **v1.19.0**", catalog)
        self.assertIn(SOURCE[:7], catalog)
        self.assertIn(EVIDENCE, catalog)
        pins = (ROOT / "docs/pin-list-2.7.md").read_text(encoding="utf-8")
        self.assertEqual(pins.count(f"| BuffBot | 1.19.0 | `buffbot` | `{SHA256[:12]}…` |"), 2)

    def test_static_run_records_and_recipe_difference_cite_the_joint_pin(self):
        for directory, run in (("manifest", "buffbot-bg2"), (BG, "buffbot-bg2"), (IWD, "buffbot-main")):
            with self.subTest(recipe=directory):
                entries = load(ROOT / directory / "releases/v0.1.0-alpha.1/acceptance.toml")["evidence"]
                (entry,) = [e for e in entries if e["subject_kind"] == "run" and e["subject_id"] == run]
                self.assertEqual((entry["kind"], entry["status"]), ("static-test", "accepted"))
                self.assertEqual((entry["commit"], entry["date"]), (PIN_COMMIT, "2026-12-30"))
                self.assertEqual(entry["test_artifact"], "tools/tests/test_dec30_buffbot_1190_pin_recipe.py")
                self.assertIn(Path(EVIDENCE).name, entry["scope"])
        path = ROOT / "engine/tests/fixtures/updates/released-recipe-differences.json"
        (diff,) = [d for d in json.loads(path.read_text(encoding="utf-8")) if d["version"] == "0.1.29"]
        self.assertEqual((diff["from_commit"], diff["to_commit"]), ("ec4256d", PIN_COMMIT[:7]))
        self.assertEqual(diff["subjects"], SUBJECTS)


if __name__ == "__main__":
    unittest.main()

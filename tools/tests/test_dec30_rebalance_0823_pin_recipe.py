"""Static checks for the BG Rebalance v0.8.23 archive shared by BG and IWD."""

import json
from pathlib import Path
import tempfile
import tomllib
import unittest

from tools.curated_full_recipe import build_recipe


ROOT = Path(__file__).resolve().parents[2]
MOD = "chriz-bg-rebalance"
PIN = f"{MOD}-0.8.23"
PREVIOUS = f"{MOD}-0.8.22"
TAG = "v0.8.23"
PIN_COMMIT = "572d12b870b9e07f2d207fc5761a14d38a111fa6"
SOURCE_COMMIT = "efb8e2837e640a16662f7e36f741e05678e61572"
FILENAME = f"{MOD}-{TAG}-windows.zip"
URL = f"https://github.com/Chrizhermann/{MOD}/releases/download/{TAG}/{FILENAME}"
LENGTH = 2_029_090
SHA256 = "30d4e4035752877d9ed112ae0e86ca402d4c182803b524213233cf46b7433557"
TP2_SHA256 = "a2b2396859e0b0a27c1e5280a96ce1fc44effbadfdb79b8948223db5ebb7a280"
IWD_DIGEST = "184198ad24b86b2694ea2840f075a53624e2c68bf309c7a155c9381cdbc588cc"
BG = "recipes/curated-full-current"
IWD = "recipes/iwd-current"
EVIDENCE = f"manifest/evidence/release-intake-20261230-{MOD}-chriz-easy-bg-chriz-easy-iwd.toml"
NATIVE_COMPONENTS = [
    100, 101, 102, 110, 111, 120, 121, 200, 201, 202, 210, 211, 301,
    400, 401, 402, 403, 404, 405, 406, 407, 409, 408, 302, 410, 411,
    420, 421, 303, 304, 310, 130, 220, 221, 225, 226, 227, 228, 229,
    320, 330, 331, 332, 340, 360, 361, 370, 371, 372,
]


def load(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


def version(path: str) -> str:
    return json.loads((ROOT / path).read_text(encoding="utf-8"))["version"]


class Rebalance0823PinTests(unittest.TestCase):
    def test_release_intake_freezes_the_download_and_native_order(self):
        evidence = load(ROOT / EVIDENCE)
        self.assertEqual(evidence["verified_on"], "2026-12-30")
        self.assertIn(f"replaces {PREVIOUS}", evidence["scope"])
        (record,) = evidence["artifacts"]
        self.assertEqual(record["recipe_profiles"], ["manifest", BG, IWD])
        self.assertEqual((record["mod_id"], record["artifact_id"]), (MOD, PIN))
        self.assertEqual((record["source_reference"], record["source_commit"]), (TAG, SOURCE_COMMIT))
        self.assertEqual(record["immutable_source_url"], URL)
        self.assertEqual((record["actual_length"], record["actual_sha256"]), (LENGTH, SHA256))
        self.assertEqual(record["tp2_sha256"], TP2_SHA256)
        self.assertEqual(record["native_components"], NATIVE_COMPONENTS)
        self.assertEqual(
            record.get("native_order_recipe_profiles", record["recipe_profiles"]),
            ["manifest", BG, IWD],
        )
        for flag in (
            "fresh_download", "fresh_extraction", "published_release_verified",
            "native_component_order_verified",
        ):
            self.assertIs(record[flag], True, flag)

    def test_recipes_use_the_same_artifact_and_keep_run_modes_bg_only(self):
        with tempfile.TemporaryDirectory() as folder:
            generated = Path(folder) / "generated"
            build_recipe(ROOT, generated, "0" * 40)
            for directory in (ROOT / "manifest", ROOT / BG, generated, ROOT / IWD):
                with self.subTest(recipe=directory):
                    iwd = directory == ROOT / IWD
                    mod = load(directory / f"mods/{MOD}.toml")
                    self.assertEqual(mod["artifact_id"], PIN)
                    artifact = load(directory / f"artifacts/{PIN}.toml")
                    self.assertEqual(artifact, load(ROOT / f"manifest/artifacts/{PIN}.toml"))
                    source = artifact["source"]
                    self.assertEqual(artifact["version"], "0.8.23")
                    self.assertEqual((source["reference"], source["url"]), (TAG, URL))
                    self.assertEqual(source["expected_filename"], FILENAME)
                    self.assertEqual((source["expected_length"], source["sha256"]), (LENGTH, SHA256))
                    self.assertEqual((directory / f"artifacts/{PREVIOUS}.toml").is_file(), not iwd)
                    collection = load(directory / "collection.toml")
                    (run,) = [r for r in collection["runs"] if r["mod_id"] == MOD]
                    self.assertEqual(run["run_id"], f"{MOD}-main" if iwd else f"{MOD}-bg2")
                    expected = [303, 304, 361] if iwd else [
                        c for c in NATIVE_COMPONENTS if c not in (402, 403, 406, 409)
                    ]
                    self.assertEqual(run["components"], expected)
                    feature = f"feature:{MOD}:component-370"
                    features = {f["id"]: f for f in collection["features"]}
                    if iwd:
                        self.assertNotIn(feature, features)
                    else:
                        group = next(g for g in collection["feature_groups"] if g["id"] == "challenge-mode")
                        self.assertIn(feature, group["members"])
                        self.assertEqual(features[feature]["decision"], "default")
                        preset = load(directory / "presets/chris-recommended.toml")
                        self.assertEqual(preset["selections"][feature], "on")

    def test_release_ledgers_and_iwd_hotpatch_base(self):
        for directory, config, app, apps, recipe, recipes, prior in (
            (BG, "tauri.conf.json", "0.1.34", ("0.1.34", "0.1.35", "0.1.36", "0.1.37", "0.1.38", "0.1.39", "0.1.40", "0.1.41", "0.1.42"), "0.1.29", ("0.1.29", "0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36"), "0.1.28"),
            (IWD, "tauri.iwd.conf.json", "0.1.47", ("0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53"), "0.1.53", ("0.1.53", "0.1.54", "0.1.55", "0.1.56", "0.1.57", "0.1.58"), "0.1.52"),
        ):
            with self.subTest(recipe=directory):
                self.assertIn(version(f"app/src-tauri/{config}"), apps)
                self.assertIn(version(f"{directory}/release.json"), recipes)
                ledger = load(ROOT / directory / f"releases/v{recipe}/ledger.toml")
                self.assertEqual((ledger["version"], ledger["supersedes"]), (recipe, prior))
                (change,) = [item for item in ledger["changes"] if f"artifact:{PIN}" in item["covers"]]
                self.assertEqual(change["covers"], [f"artifact:{PIN}"])
                if directory == BG:
                    self.assertEqual(ledger, load(ROOT / f"manifest/releases/v{recipe}/ledger.toml"))
                    self.assertEqual(ledger["minimum_app_version"], app)
                    self.assertEqual(change["save_applicability"], "next-playthrough")
                else:
                    self.assertEqual(change["save_applicability"], "new-game-only")
        catalog = load(ROOT / "hotpatches/iwd/catalog.toml")
        (base,) = [entry for entry in catalog["bases"] if entry["id"] == "iwd-0.1.53"]
        self.assertEqual(base["label"], "Chriz Easy IWD 0.1.47")
        self.assertEqual(base["recipe_version"], "0.1.53")
        self.assertEqual(base["content_sha256"], IWD_DIGEST)
        for patch in catalog["hotpatches"]:
            self.assertNotIn(base["id"], patch["bases"])

    def test_catalog_and_generated_pin_list_match_evidence(self):
        catalog = (ROOT / "docs/curation/components/CHRIZ-BG-REBALANCE.md").read_text(encoding="utf-8")
        self.assertIn(f"Both installers pin **{TAG}**", catalog)
        self.assertIn(SOURCE_COMMIT[:7], catalog)
        self.assertIn(EVIDENCE, catalog)
        rows = (ROOT / "manifest/mod-sources.tsv").read_text(encoding="utf-8").splitlines()
        (source,) = [row.split("\t") for row in rows if row.startswith("CHRIZ-BG-REBALANCE\t")]
        self.assertEqual((source[3], source[4], source[7]), (TAG, "2026-12-30", URL))
        for value in (SOURCE_COMMIT, str(LENGTH), SHA256):
            self.assertIn(value, source[9])
        pins = (ROOT / "docs/pin-list-2.7.md").read_text(encoding="utf-8")
        self.assertEqual(pins.count(f"| CHRIZ-BG-REBALANCE | 0.8.23 | `{MOD}` | `{SHA256[:12]}…` |"), 2)

    def test_static_run_records_and_recipe_difference_cite_the_pin(self):
        for directory, run in (("manifest", f"{MOD}-bg2"), (BG, f"{MOD}-bg2"), (IWD, f"{MOD}-main")):
            with self.subTest(recipe=directory):
                entries = load(ROOT / directory / "releases/v0.1.0-alpha.1/acceptance.toml")["evidence"]
                (entry,) = [e for e in entries if e["subject_kind"] == "run" and e["subject_id"] == run]
                self.assertEqual((entry["kind"], entry["status"]), ("static-test", "accepted"))
                self.assertEqual((entry["commit"], entry["date"]), (PIN_COMMIT, "2026-12-30"))
                self.assertEqual(entry["test_artifact"], "tools/tests/test_dec30_rebalance_0823_pin_recipe.py")
                self.assertIn(Path(EVIDENCE).name, entry["scope"])
        path = ROOT / "engine/tests/fixtures/updates/released-recipe-differences.json"
        (diff,) = [d for d in json.loads(path.read_text(encoding="utf-8")) if d["version"] == "0.1.29"]
        self.assertEqual(diff["from_commit"], "ec4256d")
        self.assertEqual(diff["subjects"], ["artifact:buffbot-1.19.0", f"artifact:{PIN}"])


if __name__ == "__main__":
    unittest.main()

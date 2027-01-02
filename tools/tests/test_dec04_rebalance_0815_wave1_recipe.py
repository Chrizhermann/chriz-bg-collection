"""December 4 intake and release: BG Rebalance v0.8.15 (Challenge Mode Wave 1) in BG 0.1.13 (0.1.10) and IWD 0.1.27 (0.1.34).

Static verification only: release-intake evidence, v0.8.15 pin across both installers,
default Wave 1 components 221, 225-229 after 220 and 371 after 361 in Chriz Easy BG,
optional Challenge Mode EEex member 370 in challenge-mode, IWD keeping 303 & 361,
release ledgers, IWD hotpatch base iwd-0.1.34, and two-commit acceptance records.
"""

import json
import tempfile
import tomllib
import unittest
from pathlib import Path

from tools.curated_full_recipe import _effective_features, build_recipe


ROOT = Path(__file__).resolve().parents[2]
IWD_PROFILE = "recipes/iwd-current"
PIN_COMMIT = "ce8e21a41bd550458fdfcf28670f5eb6f7876427"

EVIDENCE = "manifest/evidence/release-intake-20261205-chriz-bg-rebalance-chriz-easy-bg-chriz-easy-iwd.toml"
MOD = "chriz-bg-rebalance"
PIN = "chriz-bg-rebalance-0.8.15"
SUCCESSOR = "chriz-bg-rebalance-0.8.23"
PRIOR_PIN = "chriz-bg-rebalance-0.8.14"
TAG = "v0.8.15"
FILENAME = "chriz-bg-rebalance-v0.8.15-windows.zip"
URL = f"https://github.com/Chrizhermann/chriz-bg-rebalance/releases/download/{TAG}/{FILENAME}"
SHA256 = "b4fa56036b56fd1ebabfdf7e44ee47e77296c26cba2c58861988bbf0bb1d6bb9"
TP2_SHA256 = "332bc24c4f5ccfbf106ceede5111493d15f8511e7c1dee2d20859917b7246d7e"
LENGTH = 1_870_815
TAG_COMMIT = "4d3ff11d35137465b323cca999dd003e19d08619"
DIGEST_0134 = "89730029aea722554a459f52b84472c553fd1c2a794fd1b62e89f835b0f93252"
NATIVE_COMPONENTS = [
    100, 101, 102, 110, 111, 120, 121, 200, 201, 202, 210, 211, 301,
    400, 401, 402, 403, 404, 405, 406, 407, 409, 408, 302, 410, 411,
    420, 421, 303, 310, 130, 220, 221, 225, 226, 227, 228, 229, 320,
    330, 331, 332, 340, 360, 361, 370, 371,
]
WAVE1_DEFAULTS = (221, 225, 226, 227, 228, 229, 371)
WAVE1_OPTIONAL = 370
WAVE1_ALL = (*WAVE1_DEFAULTS, WAVE1_OPTIONAL)
BG_RUN = "chriz-bg-rebalance-bg2"
IWD_RUN = "chriz-bg-rebalance-main"


def _load(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


def _selected(collection: dict, selection: dict) -> set[tuple[str, int]]:
    state = _effective_features(collection, selection)
    return {
        (ref["run_id"], ref["component"])
        for feature in collection["features"]
        if state[feature["id"]]
        for ref in feature.get("components", [])
    }


class Dec04Rebalance0815Wave1Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.temp = tempfile.TemporaryDirectory()
        cls.generated = Path(cls.temp.name) / "recipe"
        build_recipe(ROOT, cls.generated, "0" * 40)
        cls.evidence = _load(ROOT / EVIDENCE)
        (cls.record,) = cls.evidence["artifacts"]
        cls.bg_directories = [
            ROOT / "manifest",
            ROOT / "recipes/curated-full-current",
            cls.generated,
        ]

    @classmethod
    def tearDownClass(cls) -> None:
        cls.temp.cleanup()

    def test_fresh_release_evidence_matches_v0_8_15(self) -> None:
        self.assertEqual(self.evidence["verified_on"], "2026-12-05")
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

    def test_bg_wires_wave1_in_tp2_order_and_iwd_keeps_303_and_361(self) -> None:
        iwd_root = ROOT / IWD_PROFILE
        for directory in [*self.bg_directories, iwd_root]:
            is_iwd = directory == iwd_root
            with self.subTest(profile=str(directory)):
                mod = _load(directory / f"mods/{MOD}.toml")
                self.assertIn(mod["artifact_id"], (PIN, SUCCESSOR))
                if mod["artifact_id"] == PIN or not is_iwd:
                    artifact = _load(directory / f"artifacts/{PIN}.toml")
                    self.assertEqual(artifact["version"], TAG.removeprefix("v"))
                    self.assertEqual(artifact["source"]["url"], URL)
                    self.assertEqual(artifact["source"]["expected_length"], LENGTH)
                    self.assertEqual(artifact["source"]["sha256"], SHA256)

                collection = _load(directory / "collection.toml")
                preset = _load(directory / "presets/chris-recommended.toml").get("selections", {})
                features = {feature["id"]: feature for feature in collection["features"]}
                names = {item["id"]: item["name"] for item in mod["components"]}

                if is_iwd:
                    self.assertFalse((directory / f"artifacts/{PRIOR_PIN}.toml").exists())
                    (run,) = [run for run in collection["runs"] if run["run_id"] == IWD_RUN]
                    self.assertEqual(run["phase"], "main")
                    self.assertEqual(run["components"], [303, 304, 361])
                    for cid in WAVE1_ALL:
                        self.assertNotIn(f"feature:{MOD}:component-{cid}", features)
                    continue

                self.assertTrue((directory / f"artifacts/{PRIOR_PIN}.toml").is_file())
                for cid in WAVE1_ALL:
                    self.assertIn(cid, names)

                expected = list(NATIVE_COMPONENTS)
                expected.insert(expected.index(303) + 1, 304)
                expected.append(372)
                (run,) = [run for run in collection["runs"] if run["run_id"] == BG_RUN]
                self.assertEqual(
                    run["components"],
                    [c for c in expected if c in run["components"]],
                )
                idx_220 = run["components"].index(220)
                idx_320 = run["components"].index(320)
                self.assertEqual(
                    run["components"][idx_220 + 1:idx_320],
                    [221, 225, 226, 227, 228, 229],
                )
                self.assertEqual(run["components"][-4:], [361, 370, 371, 372])

                baseline = _selected(collection, preset)
                for cid in WAVE1_DEFAULTS:
                    fid = f"feature:{MOD}:component-{cid}"
                    feat = features[fid]
                    self.assertEqual(feat["decision"], "default", fid)
                    self.assertEqual(feat["readiness"], "ready", fid)
                    self.assertEqual(feat["parent"], f"mod:{MOD}", fid)
                    self.assertEqual(feat.get("requires", []), [], fid)
                    self.assertEqual(preset[fid], "on", fid)
                    self.assertIn((BG_RUN, cid), baseline, fid)
                    self.assertNotIn((BG_RUN, cid), _selected(collection, {**preset, fid: "off"}), fid)
                    self.assertIn((BG_RUN, cid), _selected(collection, {**preset, "mod:eeex": "off"}), fid)

                fid_370 = f"feature:{MOD}:component-{WAVE1_OPTIONAL}"
                feat_370 = features[fid_370]
                self.assertEqual(
                    (feat_370["category"], feat_370["decision"], feat_370["readiness"]),
                    ("rules", "default", "ready"),
                )
                self.assertEqual(feat_370["parent"], f"mod:{MOD}")
                self.assertEqual(feat_370["requires"], ["feature:eeex:mandatory-components"])
                self.assertEqual(preset.get(fid_370), "on")
                self.assertIn((BG_RUN, WAVE1_OPTIONAL), baseline)
                self.assertNotIn((BG_RUN, WAVE1_OPTIONAL), _selected(collection, {**preset, fid_370: "off"}))
                self.assertNotIn(
                    (BG_RUN, WAVE1_OPTIONAL),
                    _selected(collection, {**preset, fid_370: "on", "mod:eeex": "off"}),
                )
                (group,) = [g for g in collection["feature_groups"] if g["id"] == "challenge-mode"]
                self.assertIn(fid_370, group["members"])

    def test_release_ledgers_iwd_base_curation_and_acceptance_records(self) -> None:
        bg_release = json.loads((ROOT / "recipes/curated-full-current/release.json").read_text(encoding="utf-8"))
        self.assertIn(bg_release["version"], ("0.1.10", "0.1.11", "0.1.12", "0.1.13", "0.1.14", "0.1.15", "0.1.16", "0.1.17", "0.1.18", "0.1.19", "0.1.20", "0.1.21", "0.1.22", "0.1.23", "0.1.24", "0.1.25", "0.1.26", "0.1.27", "0.1.28", "0.1.29", "0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36"))
        iwd_release = json.loads((ROOT / IWD_PROFILE / "release.json").read_text(encoding="utf-8"))
        self.assertIn(iwd_release["version"], ("0.1.34", "0.1.35", "0.1.36", "0.1.37", "0.1.38", "0.1.39", "0.1.40", "0.1.41", "0.1.42", "0.1.43", "0.1.44", "0.1.45", "0.1.46", "0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53", "0.1.54", "0.1.55", "0.1.56", "0.1.57", "0.1.58"))

        bg_ledger = _load(ROOT / "manifest/releases/v0.1.10/ledger.toml")
        self.assertEqual((bg_ledger["recipe_id"], bg_ledger["version"], bg_ledger["supersedes"]), ("chriz-bg-collection", "0.1.10", "0.1.9"))
        iwd_ledger = _load(ROOT / f"{IWD_PROFILE}/releases/v0.1.34/ledger.toml")
        self.assertEqual((iwd_ledger["recipe_id"], iwd_ledger["version"], iwd_ledger["supersedes"]), ("chriz-easy-iwd", "0.1.34", "0.1.33"))

        catalog = _load(ROOT / "hotpatches/iwd/catalog.toml")
        bases = {base["id"]: base for base in catalog["bases"]}
        self.assertEqual(bases["iwd-0.1.34"]["recipe_version"], "0.1.34")
        self.assertEqual(bases["iwd-0.1.34"]["label"], "Chriz Easy IWD 0.1.27")
        self.assertEqual(bases["iwd-0.1.34"]["content_sha256"], DIGEST_0134)

        curation = _load(ROOT / "manifest/curation-map.toml")
        targets = {target["id"]: target for target in curation["targets"]}
        for cid in WAVE1_ALL:
            fid = f"feature:{MOD}:component-{cid}"
            self.assertEqual(targets[fid]["rows"], [f"CHRIZ-BG-REBALANCE:{cid}"])

        if PIN_COMMIT and _load(ROOT / f"manifest/mods/{MOD}.toml")["artifact_id"] == PIN:
            for rel_path, subject in (
                ("manifest/releases/v0.1.0-alpha.1/acceptance.toml", BG_RUN),
                ("recipes/curated-full-current/releases/v0.1.0-alpha.1/acceptance.toml", BG_RUN),
                (f"{IWD_PROFILE}/releases/v0.1.0-alpha.1/acceptance.toml", IWD_RUN),
            ):
                entries = [
                    row
                    for row in _load(ROOT / rel_path)["evidence"]
                    if row.get("subject_id") == subject
                ]
                self.assertEqual(entries[0]["commit"], PIN_COMMIT, rel_path)
                self.assertEqual(
                    entries[0]["test_artifact"],
                    "tools/tests/test_dec04_rebalance_0815_wave1_recipe.py",
                    rel_path,
                )
                self.assertEqual(entries[0]["date"], "2026-12-04", rel_path)


if __name__ == "__main__":
    unittest.main()

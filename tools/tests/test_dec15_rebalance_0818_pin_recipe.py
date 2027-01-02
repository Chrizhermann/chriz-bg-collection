"""December 15 intake and pin: BG Rebalance v0.8.18 (standalone optional Challenge Mode
EEex component 372 combat exit locks & dungeon pursuit, Rule #24) in BG 0.1.17 and IWD 0.1.43.

Static verification only: release-intake evidence, v0.8.18 pin across all profiles, optional
Challenge Mode EEex member 372 after 371 in BG, unchanged IWD components (303, 304, 361),
release ledgers, IWD hotpatch base iwd-0.1.43, and two-commit acceptance records.
"""

import json
from pathlib import Path
import tempfile
import tomllib
import unittest

from tools.curated_full_recipe import _effective_features, build_recipe


ROOT = Path(__file__).resolve().parents[2]
IWD_PROFILE = "recipes/iwd-current"
PIN_COMMIT = "6cd7888ce28e193c36141f407ac7ca91d25c8b16"

EVIDENCE = "manifest/evidence/release-intake-20261215-chriz-bg-rebalance-chriz-easy-bg-chriz-easy-iwd.toml"
MOD = "chriz-bg-rebalance"
PIN = "chriz-bg-rebalance-0.8.18"
SUCCESSOR = "chriz-bg-rebalance-0.8.23"
PREVIOUS = "chriz-bg-rebalance-0.8.17"
TAG = "v0.8.18"
TAG_COMMIT = "6ceb1c9cb00cd825cd92ffab740c8b0339e96b91"
FILENAME = "chriz-bg-rebalance-v0.8.18-windows.zip"
URL = f"https://github.com/Chrizhermann/chriz-bg-rebalance/releases/download/{TAG}/{FILENAME}"
LENGTH = 1_896_550
SHA256 = "00cd7519f901a41f00ac38934dbc60714bdf883865215c4ea7ccfceaec6716fe"
TP2_SHA256 = "fa2f0637af606d4b4b068c33cbc1896dc75dee02b5ffa184e64a84088bf209b7"
DIGEST_IWD_0143 = "806cf6c9cbe109e650a7fbbb45a2a360d9126664ea7f446f1b7f124856588f54"
NATIVE_COMPONENTS = [
    100, 101, 102, 110, 111, 120, 121, 200, 201, 202, 210, 211, 301,
    400, 401, 402, 403, 404, 405, 406, 407, 409, 408, 302, 410, 411,
    420, 421, 303, 304, 310, 130, 220, 221, 225, 226, 227, 228, 229,
    320, 330, 331, 332, 340, 360, 361, 370, 371, 372,
]
FEATURE_372_ID = "feature:chriz-bg-rebalance:component-372"
BG_RUN = "chriz-bg-rebalance-bg2"
IWD_RUN = "chriz-bg-rebalance-main"


def _load(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


def _selected(collection: dict, selections: dict[str, str]) -> set[tuple[str, int]]:
    enabled = _effective_features(collection, selections)
    chosen: set[tuple[str, int]] = set()
    for feature in collection["features"]:
        if enabled.get(feature["id"]):
            for item in feature.get("components", []):
                chosen.add((item["run_id"], item["component"]))
    for rule in collection.get("conditional_components", []):
        if any(enabled.get(dep) for dep in rule.get("requires_any", [])) and all(
            enabled.get(dep) for dep in rule.get("requires", [])
        ):
            chosen.add((rule["component"]["run_id"], rule["component"]["component"]))
    return chosen


class Dec15Rebalance0818PinTests(unittest.TestCase):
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
        cls.evidence = _load(ROOT / EVIDENCE)
        (cls.record,) = cls.evidence["artifacts"]

    @classmethod
    def tearDownClass(cls) -> None:
        cls.temp.cleanup()

    def test_fresh_release_evidence_matches_v0818_pin(self) -> None:
        self.assertEqual(self.evidence["verified_on"], "2026-12-15")
        self.assertIn(f"replaces {PREVIOUS}", self.evidence["scope"])
        self.assertIn("not a WeiDU install or gameplay acceptance", self.evidence["scope"])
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

    def test_all_profiles_freeze_v0818_and_bg_wires_optional_challenge_mode_372(self) -> None:
        iwd_root = ROOT / IWD_PROFILE
        for directory in [*self.bg_directories, iwd_root]:
            is_iwd = directory == iwd_root
            run_id = IWD_RUN if is_iwd else BG_RUN
            with self.subTest(profile=str(directory)):
                mod = _load(directory / f"mods/{MOD}.toml")
                self.assertIn(mod["artifact_id"], (PIN, SUCCESSOR))
                if not is_iwd or mod["artifact_id"] == PIN:
                    art = _load(directory / f"artifacts/{PIN}.toml")
                    self.assertEqual(art["version"], "0.8.18")
                    self.assertEqual(art["source"]["reference"], TAG)
                    self.assertEqual(art["source"]["expected_filename"], FILENAME)
                    self.assertEqual(art["source"]["expected_length"], LENGTH)
                    self.assertEqual(art["source"]["sha256"], SHA256)
                if is_iwd:
                    self.assertFalse((directory / f"artifacts/{PREVIOUS}.toml").exists())
                else:
                    self.assertTrue((directory / f"artifacts/{PREVIOUS}.toml").is_file())

                collection = _load(directory / "collection.toml")
                (run,) = [r for r in collection["runs"] if r["mod_id"] == MOD]
                self.assertEqual(run["run_id"], run_id)
                features = {f["id"]: f for f in collection["features"]}
                preset = _load(directory / "presets/chris-recommended.toml").get("selections", {})

                if is_iwd:
                    self.assertEqual(run["components"], [303, 304, 361])
                    self.assertNotIn(FEATURE_372_ID, features)
                else:
                    self.assertEqual(run["components"][-3:], [370, 371, 372])
                    feat_372 = features[FEATURE_372_ID]
                    self.assertEqual(
                        (feat_372["category"], feat_372["decision"], feat_372["readiness"]),
                        ("rules", "default", "ready"),
                    )
                    self.assertEqual(feat_372["parent"], f"mod:{MOD}")
                    self.assertEqual(feat_372["requires"], ["feature:eeex:mandatory-components"])

                    group = next(g for g in collection["feature_groups"] if g["id"] == "challenge-mode")
                    self.assertIn(FEATURE_372_ID, group["members"])

                    baseline = _selected(collection, preset)
                    self.assertIn((run_id, 372), baseline)
                    self.assertNotIn((run_id, 372), _selected(collection, {**preset, FEATURE_372_ID: "off"}))
                    self.assertNotIn(
                        (run_id, 372),
                        _selected(collection, {**preset, FEATURE_372_ID: "on", "mod:eeex": "off"}),
                    )

    def test_catalog_curation_ledgers_and_pin_list_match_v0818(self) -> None:
        catalog = (ROOT / "docs/curation/components/CHRIZ-BG-REBALANCE.md").read_text(encoding="utf-8")
        self.assertIn("v0.8.18", catalog)
        self.assertIn("| 372 |", catalog)
        self.assertIn(EVIDENCE, catalog)

        curation = _load(ROOT / "manifest/curation-map.toml")
        targets = {t["id"]: t for t in curation["targets"]}
        self.assertEqual(targets[FEATURE_372_ID]["rows"], ["CHRIZ-BG-REBALANCE:372"])
        self.assertEqual(targets[FEATURE_372_ID]["parent"], f"mod:{MOD}")

        changelog = (ROOT / "docs/plans/2026-10-14-next-release-changelogs.md").read_text(encoding="utf-8")
        self.assertIn("BG Rebalance v0.8.18", changelog)
        pin_list = (ROOT / "docs/pin-list-2.7.md").read_text(encoding="utf-8")
        self.assertIn("| CHRIZ-BG-REBALANCE |", pin_list)

        iwd_release = json.loads((ROOT / IWD_PROFILE / "release.json").read_text(encoding="utf-8"))
        self.assertIn(iwd_release["version"], ("0.1.43", "0.1.44", "0.1.45", "0.1.46", "0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53", "0.1.54", "0.1.55", "0.1.56", "0.1.57", "0.1.58"))
        iwd_ledger = _load(ROOT / f"{IWD_PROFILE}/releases/v0.1.43/ledger.toml")
        self.assertEqual(
            (iwd_ledger["recipe_id"], iwd_ledger["version"], iwd_ledger["supersedes"]),
            ("chriz-easy-iwd", "0.1.43", "0.1.42"),
        )
        bases = {b["id"]: b for b in _load(ROOT / "hotpatches/iwd/catalog.toml")["bases"]}
        self.assertEqual(bases["iwd-0.1.43"]["recipe_version"], "0.1.43")
        self.assertEqual(bases["iwd-0.1.43"]["label"], "Chriz Easy IWD 0.1.36")
        self.assertEqual(bases["iwd-0.1.43"]["content_sha256"], DIGEST_IWD_0143)

        bg_release = json.loads((ROOT / "recipes/curated-full-current/release.json").read_text(encoding="utf-8"))
        self.assertIn(bg_release["version"], ("0.1.17", "0.1.18", "0.1.19", "0.1.20", "0.1.21", "0.1.22", "0.1.23", "0.1.24", "0.1.25", "0.1.26", "0.1.27", "0.1.28", "0.1.29", "0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36"))
        bg_ledger = _load(ROOT / "manifest/releases/v0.1.17/ledger.toml")
        self.assertEqual(
            (bg_ledger["recipe_id"], bg_ledger["version"], bg_ledger["supersedes"]),
            ("chriz-bg-collection", "0.1.17", "0.1.16"),
        )
        self.assertIn(
            json.loads((ROOT / "app/src-tauri/tauri.conf.json").read_text(encoding="utf-8"))["version"],
            ("0.1.21", "0.1.22", "0.1.23", "0.1.24", "0.1.25", "0.1.26", "0.1.27", "0.1.28", "0.1.29", "0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36", "0.1.37", "0.1.38", "0.1.39", "0.1.40", "0.1.41", "0.1.42"),
        )
        self.assertIn(
            json.loads((ROOT / "app/src-tauri/tauri.iwd.conf.json").read_text(encoding="utf-8"))["version"],
            ("0.1.36", "0.1.37", "0.1.38", "0.1.39", "0.1.40", "0.1.41", "0.1.42", "0.1.43", "0.1.44", "0.1.45", "0.1.46", "0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53"),
        )

    def test_static_acceptance_records_cite_pin_commit(self) -> None:
        if not PIN_COMMIT:
            return
        expected_artifact = "tools/tests/test_dec15_rebalance_0818_pin_recipe.py"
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
            run_id = IWD_RUN if rel_path.startswith(IWD_PROFILE) else BG_RUN
            entry = by_id[run_id]
            self.assertEqual(entry.get("status"), "accepted", f"{rel_path}:{run_id}")
            if entry.get("test_artifact") == expected_artifact:
                self.assertEqual(entry.get("commit"), PIN_COMMIT, f"{rel_path}:{run_id}")
                self.assertEqual(entry.get("date"), "2026-12-15", f"{rel_path}:{run_id}")


if __name__ == "__main__":
    unittest.main()

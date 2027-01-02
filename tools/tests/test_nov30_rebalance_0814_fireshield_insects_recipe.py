"""November 30 intake and release: BG Rebalance v0.8.14 (303) in Chriz Easy BG and Chriz Easy IWD 0.1.20 (0.1.27)."""

import json
import tempfile
import tomllib
import unittest
from pathlib import Path

from tools.curated_full_recipe import _effective_features, build_recipe


ROOT = Path(__file__).resolve().parents[2]
IWD_PROFILE = "recipes/iwd-current"
PIN_COMMIT = "39789070ad0217f5b646b999d54a85fabb59f0ff"

EVIDENCE = "manifest/evidence/release-intake-20261130-chriz-bg-rebalance-chriz-easy-bg-chriz-easy-iwd.toml"
MOD = "chriz-bg-rebalance"
PIN = "chriz-bg-rebalance-0.8.14"
SUCCESSOR = "chriz-bg-rebalance-0.8.23"
PRIOR_PIN = "chriz-bg-rebalance-0.8.13"
TAG = "v0.8.14"
FILENAME = "chriz-bg-rebalance-v0.8.14-windows.zip"
URL = f"https://github.com/Chrizhermann/chriz-bg-rebalance/releases/download/{TAG}/{FILENAME}"
SHA256 = "7c9f17ea12e9d6ca50226213f0ede622d3713b8ccf0489345d3e337b9c40b6a4"
TP2_SHA256 = "7781922174f09967ca6480bd99b2c119d4bdc713fe1cc009cfedd883e4a4737f"
LENGTH = 1_816_761
TAG_COMMIT = "32f32afef828ee6d0c2af20ed6744a1f0bddd58a"
DIGEST_0127 = "99ef6459531cca3a77abe359b36df4d0a15eae20f8070b4858f2409341902451"
NATIVE_COMPONENTS = [
    100, 101, 102, 110, 111, 120, 121, 200, 201, 202, 210, 211, 301,
    400, 401, 402, 403, 404, 405, 406, 407, 409, 408, 302, 410, 411,
    420, 421, 303, 310, 130, 220, 320, 330, 331, 332, 340, 360, 361,
]
COMPONENT = 303
FEATURE = f"feature:{MOD}:component-{COMPONENT}"
LABEL = "Fire Shield, Salamander & Elemental Transformation immunity to insect swarms (BG:EE / SoD / BG2:EE / EET / IWD:EE)"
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


class Nov30Rebalance0814FireshieldInsectsTests(unittest.TestCase):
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

    def test_fresh_release_evidence_matches_v0_8_14(self) -> None:
        self.assertEqual(self.evidence["verified_on"], "2026-11-30")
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

    def test_bg_and_iwd_enable_303_by_default_without_eeex(self) -> None:
        iwd_root = ROOT / IWD_PROFILE
        for directory in [*self.bg_directories, iwd_root]:
            is_iwd = directory == iwd_root
            with self.subTest(profile=str(directory)):
                mod = _load(directory / f"mods/{MOD}.toml")
                self.assertEqual(mod["artifact_id"], SUCCESSOR)
                if is_iwd:
                    self.assertFalse((directory / f"artifacts/{PIN}.toml").exists())
                    self.assertFalse((directory / f"artifacts/{PRIOR_PIN}.toml").exists())
                else:
                    artifact = _load(directory / f"artifacts/{PIN}.toml")
                    self.assertEqual(artifact["version"], TAG.removeprefix("v"))
                    self.assertEqual(artifact["source"]["url"], URL)
                    self.assertEqual(artifact["source"]["sha256"], SHA256)

                collection = _load(directory / "collection.toml")
                preset = _load(directory / "presets/chris-recommended.toml").get("selections", {})
                features = {feature["id"]: feature for feature in collection["features"]}
                names = {item["id"]: item["name"] for item in mod["components"]}
                self.assertEqual(names[COMPONENT], LABEL)

                run_id = IWD_RUN if is_iwd else BG_RUN
                (run,) = [run for run in collection["runs"] if run["run_id"] == run_id]
                feat = features[FEATURE]
                self.assertEqual(
                    (feat["category"], feat["decision"], feat["readiness"]),
                    ("spells", "default", "ready"),
                )
                self.assertEqual(feat["parent"], f"mod:{MOD}")
                self.assertEqual(feat["components"], [{"run_id": run_id, "component": COMPONENT}])
                self.assertEqual(feat.get("requires", []), [])

                if is_iwd:
                    self.assertEqual(run["phase"], "main")
                    self.assertEqual(run["components"], [COMPONENT, 304, 361])
                    base_sel = {
                        fid: "on" for fid, row in features.items() if row["decision"] == "default"
                    } | preset
                else:
                    idx_421 = run["components"].index(421)
                    idx_310 = run["components"].index(310)
                    self.assertEqual(run["components"][idx_421 + 1], COMPONENT)
                    self.assertLess(run["components"].index(COMPONENT), idx_310)
                    self.assertEqual(preset[FEATURE], "on")
                    base_sel = preset

                baseline = _selected(collection, base_sel)
                self.assertIn((run_id, COMPONENT), baseline)
                self.assertNotIn((run_id, COMPONENT), _selected(collection, {**base_sel, FEATURE: "off"}))
                self.assertNotIn((run_id, COMPONENT), _selected(collection, {**base_sel, f"mod:{MOD}": "off"}))
                # 303 works without EEex
                self.assertIn((run_id, COMPONENT), _selected(collection, {**base_sel, "mod:eeex": "off"}))

    def test_iwd_0_1_27_ledger_and_base(self) -> None:
        release = json.loads((ROOT / IWD_PROFILE / "release.json").read_text(encoding="utf-8"))
        self.assertIn(release["version"], ("0.1.27", "0.1.28", "0.1.29", "0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36", "0.1.37", "0.1.38", "0.1.39", "0.1.40", "0.1.41", "0.1.42", "0.1.43", "0.1.44", "0.1.45", "0.1.46", "0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53", "0.1.54", "0.1.55", "0.1.56", "0.1.57", "0.1.58"))

        ledger = _load(ROOT / f"{IWD_PROFILE}/releases/v0.1.27/ledger.toml")
        self.assertEqual((ledger["recipe_id"], ledger["version"], ledger["supersedes"]), ("chriz-easy-iwd", "0.1.27", "0.1.26"))

        catalog = _load(ROOT / "hotpatches/iwd/catalog.toml")
        bases = {base["id"]: base for base in catalog["bases"]}
        self.assertEqual(bases["iwd-0.1.27"]["recipe_version"], "0.1.27")
        self.assertEqual(bases["iwd-0.1.27"]["label"], "Chriz Easy IWD 0.1.20")
        if DIGEST_0127 != "0" * 64:
            self.assertEqual(bases["iwd-0.1.27"]["content_sha256"], DIGEST_0127)

        curation = _load(ROOT / "manifest/curation-map.toml")
        targets = {target["id"]: target for target in curation["targets"]}
        self.assertEqual(targets[FEATURE]["rows"], [f"CHRIZ-BG-REBALANCE:{COMPONENT}"])

        if PIN_COMMIT:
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
                self.assertEqual(len(entries[0]["commit"]), 40, rel_path)
                self.assertEqual(entries[0]["status"], "accepted", rel_path)


if __name__ == "__main__":
    unittest.main()

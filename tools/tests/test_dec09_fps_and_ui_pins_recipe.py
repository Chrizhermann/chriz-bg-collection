"""December 9 intake: FPS audit fixes, EEex_Options crash fix, and Infinity UI++ throttle.

Pins BuffBot v1.16.4 (gates list-render hook when closed), BG Rebalance v0.8.16 (0 idle Challenge
Mode scans and L_en_US tab label preservation), and Chriz BG Modpack v0.2.0-alpha.30 (fixes
CZSTL_Tab -> CBRCHM_Tab crash in 701, eliminates idle 696/698/610/611 scans, and adds mandatory
EEex + Infinity UI++ component 705) in both Chriz Easy BG (0.1.15 / recipe 0.1.12) and Chriz Easy
IWD (0.1.30 / recipe 0.1.37). Static source/package assertions only.
"""

import json
from pathlib import Path
import tempfile
import tomllib
import unittest

from tools.curated_full_recipe import _effective_features, build_recipe


ROOT = Path(__file__).resolve().parents[2]
IWD_PROFILE = "recipes/iwd-current"
PIN_COMMIT = "264b40029dbfabda2799fec573f1ab2e234c08ed"

PINS = {
    "buffbot": {
        "evidence": "manifest/evidence/release-intake-20261209-buffbot-chriz-easy-bg-chriz-easy-iwd.toml",
        "pin": "buffbot-1.16.4",
        "tag": "v1.16.4",
        "commit": "e0afe567d4930b7a0eb134527c041b6a27e9ba31",
        "filename": "buffbot-v1.16.4.zip",
        "url": "https://github.com/Chrizhermann/bg-eeex-buffbot/releases/download/v1.16.4/buffbot-v1.16.4.zip",
        "length": 5_800_357,
        "sha256": "1ba81374e3f7f33d2e209a32fea0d8a5489cb9f61180d8ee5feb267c4cf455a8",
        "tp2_sha256": "f21d28c5919f58c9a778212e2f9b1d5cb55c150f9dbf20102a4eef6876b826d7",
        "bg_runs": ("buffbot-bg2",),
        "iwd_run": "buffbot-main",
    },
    "chriz-bg-rebalance": {
        "evidence": "manifest/evidence/release-intake-20261209-chriz-bg-rebalance-chriz-easy-bg-chriz-easy-iwd.toml",
        "pin": "chriz-bg-rebalance-0.8.16",
        "tag": "v0.8.16",
        "commit": "96bcd3df5c3b6cc0db0d02299a1b786ed0027673",
        "filename": "chriz-bg-rebalance-v0.8.16-windows.zip",
        "url": "https://github.com/Chrizhermann/chriz-bg-rebalance/releases/download/v0.8.16/chriz-bg-rebalance-v0.8.16-windows.zip",
        "length": 1_872_489,
        "sha256": "62b7b7aeed973dd2159a5cc01b950e5308f7ff99dee99ac25d6bd7b1dba8343a",
        "tp2_sha256": "4440cc63f20e3a53281cea6d8b60a5370203f45f3386302be5421b21147ee06b",
        "bg_runs": ("chriz-bg-rebalance-bg2",),
        "iwd_run": "chriz-bg-rebalance-main",
    },
    "chriz-bg-modpack": {
        "evidence": "manifest/evidence/release-intake-20261209-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml",
        "pin": "chriz-bg-modpack-0.2.0-alpha.30",
        "tag": "v0.2.0-alpha.30",
        "commit": "5c7cdd87289e11c9736192ea49b2f6ddf59a8ab4",
        "filename": "chriz-bg-modpack-v0.2.0-alpha.30.zip",
        "url": "https://github.com/Chrizhermann/chriz-bg-modpack/releases/download/v0.2.0-alpha.30/chriz-bg-modpack-v0.2.0-alpha.30.zip",
        "length": 10_244_775,
        "sha256": "253cb5e064177443bb49cc3a64c2a6c1b0c9de9c3e74161120afbe6349e6a2bb",
        "tp2_sha256": "ba4a62dd5cc6a4e014a6b65b22e0ce290e5d8e3fa7bfae8e6822e6393f503a14",
        "bg_runs": (
            "chriz-bg-modpack-pre-continuity-bg2",
            "chriz-bg-modpack-continuity-bg2",
            "chriz-bg-modpack-bg2",
            "chriz-bg-modpack-late-companions-bg2",
            "chriz-bg-modpack-edwin-bg2",
            "chriz-bg-modpack-baeloth-bg2",
            "chriz-bg-modpack-scrolls-bg2",
        ),
        "iwd_run": "chriz-bg-modpack-main",
    },
}

DIGEST_IWD_0137 = "c293c0b6d2f35d5b3fd48ae043f3959f7a148bec47008420aad606f9ff27ee9f"
FEAT_705 = "feature:chriz-bg-modpack:component-705"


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


class Dec09FpsAndUiPinsTests(unittest.TestCase):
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

    def test_fresh_release_evidence_matches_all_three_pins(self) -> None:
        for mod_id, spec in PINS.items():
            with self.subTest(mod=mod_id):
                ev = _load(ROOT / spec["evidence"])
                self.assertEqual(ev["verified_on"], "2026-12-09")
                (rec,) = ev["artifacts"]
                self.assertEqual(rec["artifact_id"], spec["pin"])
                self.assertEqual(rec["recipe_profiles"], ["manifest", "recipes/curated-full-current", IWD_PROFILE])
                self.assertEqual(rec["source_reference"], spec["tag"])
                self.assertEqual(rec["source_commit"], spec["commit"])
                self.assertEqual(rec["immutable_source_url"], spec["url"])
                self.assertEqual(rec["actual_length"], spec["length"])
                self.assertEqual(rec["actual_sha256"], spec["sha256"])
                self.assertEqual(rec["tp2_sha256"], spec["tp2_sha256"])
                for flag in ("fresh_download", "fresh_extraction", "published_release_verified", "native_component_order_verified"):
                    self.assertIs(rec[flag], True, flag)

    def test_component_705_is_mandatory_when_eeex_and_infinity_ui_are_selected(self) -> None:
        iwd_root = ROOT / IWD_PROFILE
        for directory in [*self.bg_directories, iwd_root]:
            is_iwd = directory == iwd_root
            with self.subTest(profile=str(directory)):
                for mod_id, spec in PINS.items():
                    mod = _load(directory / f"mods/{mod_id}.toml")
                    if mod_id == "chriz-bg-modpack":
                        self.assertIn(mod["artifact_id"], (spec["pin"], "chriz-bg-modpack-0.2.0-alpha.31", "chriz-bg-modpack-0.2.0-alpha.34", "chriz-bg-modpack-0.2.0-alpha.36", "chriz-bg-modpack-0.2.0-alpha.37", "chriz-bg-modpack-0.2.0-alpha.44"))
                    elif mod_id == "buffbot":
                        self.assertIn(mod["artifact_id"], (spec["pin"], "buffbot-1.17.0", "buffbot-1.17.1", "buffbot-1.18.0", "buffbot-1.18.1", "buffbot-1.19.0"))
                    elif mod_id == "chriz-bg-rebalance":
                        self.assertIn(mod["artifact_id"], (spec["pin"], "chriz-bg-rebalance-0.8.17", "chriz-bg-rebalance-0.8.18", "chriz-bg-rebalance-0.8.19", "chriz-bg-rebalance-0.8.20", "chriz-bg-rebalance-0.8.22", "chriz-bg-rebalance-0.8.23"))
                    else:
                        self.assertEqual(mod["artifact_id"], spec["pin"])
                    if mod["artifact_id"] == spec["pin"] or not is_iwd:
                        art = _load(directory / f"artifacts/{spec['pin']}.toml")
                        self.assertEqual(art["source"]["expected_filename"], spec["filename"])
                        self.assertEqual(art["source"]["expected_length"], spec["length"])
                        self.assertEqual(art["source"]["sha256"], spec["sha256"])

                collection = _load(directory / "collection.toml")
                preset_data = _load(directory / "presets/chris-recommended.toml")
                preset = (
                    preset_data["selections"]
                    if "selections" in preset_data
                    else {f["id"]: "on" for f in collection["features"] if f.get("decision") == "default"}
                )
                features = {f["id"]: f for f in collection["features"]}
                f705 = features[FEAT_705]
                self.assertEqual(f705["decision"], "mandatory")
                self.assertEqual(f705["readiness"], "ready")

                baseline = _selected(collection, preset)
                run_id = "chriz-bg-modpack-main" if is_iwd else "chriz-bg-modpack-scrolls-bg2"
                self.assertNotIn((run_id, 705), baseline)

                with_inf = (
                    {**preset, "mod:infinity-ui": "on", "feature:infinity-ui:component-0": "on"}
                    if is_iwd
                    else {**preset, "feature:game-interface:infinity": "on"}
                )
                self.assertIn((run_id, 705), _selected(collection, with_inf))
                self.assertNotIn((run_id, 705), _selected(collection, {**with_inf, "mod:eeex": "off"}))

    def test_bg_0_1_12_and_iwd_0_1_37_ledgers_and_hotpatch_base(self) -> None:
        bg_release = json.loads((ROOT / "recipes/curated-full-current/release.json").read_text(encoding="utf-8"))
        self.assertIn(bg_release["version"], ("0.1.12", "0.1.13", "0.1.14", "0.1.15", "0.1.16", "0.1.17", "0.1.18", "0.1.19", "0.1.20", "0.1.21", "0.1.22", "0.1.23", "0.1.24", "0.1.25", "0.1.26", "0.1.27", "0.1.28", "0.1.29", "0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36"))
        bg_ledger = _load(ROOT / "manifest/releases/v0.1.12/ledger.toml")
        self.assertEqual((bg_ledger["recipe_id"], bg_ledger["version"], bg_ledger["supersedes"]), ("chriz-bg-collection", "0.1.12", "0.1.11"))
        self.assertEqual(
            set(bg_ledger["changes"][0]["covers"]),
            {
                "artifact:buffbot-1.16.4",
                "artifact:chriz-bg-rebalance-0.8.16",
                "artifact:chriz-bg-modpack-0.2.0-alpha.30",
                "feature:feature:chriz-bg-modpack:component-705",
                "run:chriz-bg-modpack-scrolls-bg2",
            },
        )

        iwd_release = json.loads((ROOT / IWD_PROFILE / "release.json").read_text(encoding="utf-8"))
        self.assertIn(iwd_release["version"], ("0.1.37", "0.1.38", "0.1.39", "0.1.40", "0.1.41", "0.1.42", "0.1.43", "0.1.44", "0.1.45", "0.1.46", "0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53", "0.1.54", "0.1.55", "0.1.56", "0.1.57", "0.1.58"))
        tauri_iwd = json.loads((ROOT / "app/src-tauri/tauri.iwd.conf.json").read_text(encoding="utf-8"))
        self.assertIn(tauri_iwd["version"], ("0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36", "0.1.37", "0.1.38", "0.1.39", "0.1.40", "0.1.41", "0.1.42", "0.1.43", "0.1.44", "0.1.45", "0.1.46", "0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53"))
        iwd_ledger = _load(ROOT / f"{IWD_PROFILE}/releases/v0.1.37/ledger.toml")
        self.assertEqual((iwd_ledger["recipe_id"], iwd_ledger["version"], iwd_ledger["supersedes"]), ("chriz-easy-iwd", "0.1.37", "0.1.36"))
        bases = {b["id"]: b for b in _load(ROOT / "hotpatches/iwd/catalog.toml")["bases"]}
        self.assertEqual(bases["iwd-0.1.37"]["recipe_version"], "0.1.37")
        self.assertEqual(bases["iwd-0.1.37"]["label"], "Chriz Easy IWD 0.1.30")
        self.assertEqual(bases["iwd-0.1.37"]["content_sha256"], DIGEST_IWD_0137)

    def test_static_acceptance_records_cite_pin_commit(self) -> None:
        if not PIN_COMMIT:
            return
        expected_artifact = "tools/tests/test_dec09_fps_and_ui_pins_recipe.py"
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
            modpack_active = _load(ROOT / "manifest/mods/chriz-bg-modpack.toml")["artifact_id"] == PINS["chriz-bg-modpack"]["pin"]
            buffbot_active = _load(ROOT / "manifest/mods/buffbot.toml")["artifact_id"] == PINS["buffbot"]["pin"]
            rebalance_active = _load(ROOT / "manifest/mods/chriz-bg-rebalance.toml")["artifact_id"] == PINS["chriz-bg-rebalance"]["pin"]
            for mod_id, spec in PINS.items():
                if mod_id == "chriz-bg-modpack" and not modpack_active:
                    continue
                if mod_id == "buffbot" and not buffbot_active:
                    continue
                if mod_id == "chriz-bg-rebalance" and not rebalance_active:
                    continue
                targets = (spec["iwd_run"],) if rel_path.startswith(IWD_PROFILE) else spec["bg_runs"]
                for run_id in targets:
                    entry = by_id[run_id]
                    self.assertEqual(entry.get("commit"), PIN_COMMIT, f"{rel_path}:{run_id}")
                    self.assertEqual(entry.get("test_artifact"), expected_artifact, f"{rel_path}:{run_id}")
                    self.assertEqual(entry.get("date"), "2026-12-09", f"{rel_path}:{run_id}")
                    self.assertEqual(entry.get("status"), "accepted", f"{rel_path}:{run_id}")


if __name__ == "__main__":
    unittest.main()

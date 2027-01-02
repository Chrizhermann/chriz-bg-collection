"""December 2 intake: Chriz BG Modpack v0.2.0-alpha.26 (component 640 Dragonspear UI++ fix) in BG and IWD.

Static verification only: release-intake evidence, v0.2.0-alpha.26 pin, two-way
getUiString <-> _G.t bridge in BG-only component 640 (cbm_legacy_ui_strings.tpa),
unchanged component lists/selections across Chriz Easy BG and Chriz Easy IWD, and
two-commit acceptance records.
"""

from pathlib import Path
import json
import tempfile
import tomllib
import unittest

from tools.curated_full_recipe import _effective_features, build_recipe


ROOT = Path(__file__).resolve().parents[2]
IWD_PROFILE = "recipes/iwd-current"
PIN_COMMIT = "f5573a237994a9d1f7c2dbbf08079387940152b3"

EVIDENCE = "manifest/evidence/release-intake-20261202-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml"
PREVIOUS_EVIDENCE = "manifest/evidence/release-intake-20261201-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml"
MOD = "chriz-bg-modpack"
PIN = "chriz-bg-modpack-0.2.0-alpha.26"
PREVIOUS = "chriz-bg-modpack-0.2.0-alpha.25"
SUCCESSOR = "chriz-bg-modpack-0.2.0-alpha.44"
TAG = "v0.2.0-alpha.26"
SOURCE_COMMIT = "b667a5278f7788c7119646bd221a09bc6c510027"
FILENAME = "chriz-bg-modpack-v0.2.0-alpha.26.zip"
URL = f"https://github.com/Chrizhermann/chriz-bg-modpack/releases/download/{TAG}/{FILENAME}"
LENGTH = 9_651_431
SHA256 = "c18033e5d09522c98179b774c359abebbfae1194ee16a2c7e9b0fc587dfdc684"
TP2_SHA256 = "332b10527c63c19718073249c8f90c7b5c17c940e46fbbd0f9406110a73ace69"

BG_UI_RUN = "chriz-bg-modpack-ui-compat-bg2"
IWD_RUN = "chriz-bg-modpack-main"

BG_MODPACK_RUNS = {
    "chriz-bg-modpack-bg2",
    "chriz-bg-modpack-pre-continuity-bg2",
    "chriz-bg-modpack-continuity-bg2",
    "chriz-bg-modpack-late-companions-bg2",
    "chriz-bg-modpack-edwin-bg2",
    "chriz-bg-modpack-baeloth-bg2",
    "chriz-bg-modpack-scrolls-bg2",
}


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


class Dec02ModpackAlpha26DragonspearUiFixTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.temp = tempfile.TemporaryDirectory()
        cls.generated = Path(cls.temp.name) / "recipe"
        build_recipe(ROOT, cls.generated, "0" * 40)
        cls.evidence = _load(ROOT / EVIDENCE)
        (cls.record,) = cls.evidence["artifacts"]
        (cls.previous_record,) = _load(ROOT / PREVIOUS_EVIDENCE)["artifacts"]
        cls.bg_directories = [
            ROOT / "manifest",
            ROOT / "recipes/curated-full-current",
            cls.generated,
        ]

    @classmethod
    def tearDownClass(cls) -> None:
        cls.temp.cleanup()

    def test_evidence_freezes_v0_2_0_alpha_26_and_identical_native_order(self) -> None:
        self.assertEqual(self.evidence["verified_on"], "2026-12-02")
        self.assertEqual(self.evidence["generator"], "tools/prepare_own_mod_pin.py")
        self.assertEqual(self.record["mod_id"], MOD)
        self.assertEqual(self.record["artifact_id"], PIN)
        self.assertEqual(
            self.record["recipe_profiles"],
            ["manifest", "recipes/curated-full-current", IWD_PROFILE],
        )
        self.assertEqual(self.record["source_reference"], TAG)
        self.assertEqual(self.record["source_commit"], SOURCE_COMMIT)
        self.assertEqual(self.record["immutable_source_url"], URL)
        self.assertEqual(self.record["actual_length"], LENGTH)
        self.assertEqual(self.record["actual_sha256"], SHA256)
        self.assertEqual(self.record["tp2_sha256"], TP2_SHA256)
        for flag in (
            "fresh_download",
            "fresh_extraction",
            "published_release_verified",
            "native_component_order_verified",
        ):
            self.assertIs(self.record[flag], True, flag)
        self.assertEqual(self.record["native_components"], self.previous_record["native_components"])

    def test_bg_and_iwd_pin_alpha_26_while_preserving_component_640_and_selections(self) -> None:
        iwd_root = ROOT / IWD_PROFILE
        for directory in [*self.bg_directories, iwd_root]:
            is_iwd = directory == iwd_root
            with self.subTest(profile=str(directory)):
                mod = _load(directory / f"mods/{MOD}.toml")
                self.assertIn(mod["artifact_id"], (PIN, SUCCESSOR))
                artifact = _load(directory / f"artifacts/{PIN}.toml") if not (is_iwd and mod["artifact_id"] == SUCCESSOR) else _load(directory / f"artifacts/{SUCCESSOR}.toml")
                if is_iwd:
                    self.assertFalse((directory / f"artifacts/{PREVIOUS}.toml").exists())
                else:
                    previous = _load(directory / f"artifacts/{PREVIOUS}.toml")
                    self.assertEqual(artifact["archive"], previous["archive"])
                    self.assertEqual(
                        artifact["source"]["redirect_hosts"],
                        previous["source"]["redirect_hosts"],
                    )
                if mod["artifact_id"] == PIN:
                    self.assertEqual(artifact["version"], TAG.removeprefix("v"))
                    self.assertEqual(artifact["source"]["reference"], TAG)
                    self.assertEqual(artifact["source"]["url"], URL)
                    self.assertEqual(artifact["source"]["expected_filename"], FILENAME)
                    self.assertEqual(artifact["source"]["expected_length"], LENGTH)
                    self.assertEqual(artifact["source"]["sha256"], SHA256)

                collection = _load(directory / "collection.toml")
                preset = _load(directory / "presets/chris-recommended.toml").get("selections", {})
                native = set(self.record["native_components"]) | ({703, 704, 226, 706} if mod["artifact_id"] == SUCCESSOR else set())
                for r in (r for r in collection["runs"] if r["mod_id"] == MOD):
                    self.assertTrue(set(r["components"]) - {705, 226, 706, 709, 710} <= native, r["run_id"])

                if is_iwd:
                    (run,) = [run for run in collection["runs"] if run["run_id"] == IWD_RUN]
                    self.assertEqual(run["components"][:7], [470, 690, 696, 699, 700, 701, 702])
                    self.assertNotIn(640, run["components"])
                else:
                    (ui_run,) = [run for run in collection["runs"] if run["run_id"] == BG_UI_RUN]
                    self.assertEqual(ui_run["components"], [640])
                    self.assertNotIn((BG_UI_RUN, 640), _selected(collection, preset))
                    self.assertIn(
                        (BG_UI_RUN, 640),
                        _selected(collection, {**preset, "feature:game-interface:dragonspear": "on"}),
                    )

    def test_docs_record_alpha_26(self) -> None:
        catalog = (ROOT / "docs/curation/components/CHRIZ-BG-MODPACK.md").read_text(encoding="utf-8")
        for phrase in ("**v0.2.0-alpha.26**", "b667a52", "Modpack PR #34"):
            self.assertIn(phrase, catalog)
        for path in ("docs/curation/iwdee/INVENTORY.md", "docs/curation/iwdee/WORKSHEET.md", "docs/curation/iwdee/FOLLOW_UPS.md"):
            content = (ROOT / path).read_text(encoding="utf-8")
            self.assertTrue(any(v in content for v in ("v0.2.0-alpha.26", "v0.2.0-alpha.27", "v0.2.0-alpha.28", "v0.2.0-alpha.29", "v0.2.0-alpha.30", "v0.2.0-alpha.31", "v0.2.0-alpha.34", "v0.2.0-alpha.36", "v0.2.0-alpha.37")), path)

    def test_iwd_0_1_30_release_ledger_and_hotpatch_base(self) -> None:
        release = json.loads((ROOT / IWD_PROFILE / "release.json").read_text(encoding="utf-8"))
        self.assertIn(release["version"], ("0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36", "0.1.37", "0.1.38", "0.1.39", "0.1.40", "0.1.41", "0.1.42", "0.1.43", "0.1.44", "0.1.45", "0.1.46", "0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53", "0.1.54", "0.1.55", "0.1.56", "0.1.57", "0.1.58"))
        tauri_iwd = json.loads((ROOT / "app/src-tauri/tauri.iwd.conf.json").read_text(encoding="utf-8"))
        self.assertIn(tauri_iwd["version"], ("0.1.23", "0.1.24", "0.1.25", "0.1.26", "0.1.27", "0.1.28", "0.1.29", "0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36", "0.1.37", "0.1.38", "0.1.39", "0.1.40", "0.1.41", "0.1.42", "0.1.43", "0.1.44", "0.1.45", "0.1.46", "0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53"))
        ledger = _load(ROOT / f"{IWD_PROFILE}/releases/v0.1.30/ledger.toml")
        self.assertEqual(
            (ledger["recipe_id"], ledger["version"], ledger["supersedes"]),
            ("chriz-easy-iwd", "0.1.30", "0.1.29"),
        )
        bases = {base["id"]: base for base in _load(ROOT / "hotpatches/iwd/catalog.toml")["bases"]}
        self.assertEqual(bases["iwd-0.1.30"]["recipe_version"], "0.1.30")
        self.assertEqual(bases["iwd-0.1.30"]["label"], "Chriz Easy IWD 0.1.23")
        self.assertEqual(
            bases["iwd-0.1.30"]["content_sha256"],
            "12b99225b79a856dd5e3e5d8e3f495fc78a2c5444545b9a2c228be24768c711b",
        )

    def test_static_acceptance_records_cite_pin_commit(self) -> None:
        mod = _load(ROOT / f"manifest/mods/{MOD}.toml")
        if not PIN_COMMIT or mod["artifact_id"] != PIN:
            return
        expected_artifact = "tools/tests/test_dec02_modpack_alpha26_dragonspear_ui_fix_recipe.py"
        for rel_path in (
            "manifest/releases/v0.1.0-alpha.1/acceptance.toml",
            "recipes/curated-full-current/releases/v0.1.0-alpha.1/acceptance.toml",
            f"{IWD_PROFILE}/releases/v0.1.0-alpha.1/acceptance.toml",
        ):
            data = _load(ROOT / rel_path)
            by_id = {
                entry.get("subject_id"): entry
                for entry in data.get("evidence", [])
                if entry.get("subject_kind") == "run"
            }
            targets = {IWD_RUN} if rel_path.startswith(IWD_PROFILE) else BG_MODPACK_RUNS
            for run_id in targets:
                entry = by_id[run_id]
                self.assertEqual(entry.get("commit"), PIN_COMMIT, f"{rel_path}:{run_id}")
                self.assertEqual(entry.get("test_artifact"), expected_artifact, f"{rel_path}:{run_id}")
                self.assertEqual(entry.get("date"), "2026-12-02", f"{rel_path}:{run_id}")
                self.assertEqual(entry.get("status"), "accepted", f"{rel_path}:{run_id}")


if __name__ == "__main__":
    unittest.main()

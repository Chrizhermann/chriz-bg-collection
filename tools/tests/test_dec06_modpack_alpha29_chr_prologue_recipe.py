"""December 6 intake: Chriz BG Modpack v0.2.0-alpha.29 (Candlekeep Prologue .CHR fix) in BG and IWD.

Static verification only: release-intake evidence, v0.2.0-alpha.29 pin across Chriz Easy BG
(0.1.14 / collection 0.1.11) and Chriz Easy IWD (0.1.29 / collection 0.1.36), unchanged component
lists/selections/order (with 650/652 staying optional Challenge Mode members in BG and omitted in
IWD), IWD 0.1.36 ledger + hotpatch base digest, and two-commit acceptance records.
"""

import json
from pathlib import Path
import tempfile
import tomllib
import unittest

from tools.curated_full_recipe import _effective_features, build_recipe


ROOT = Path(__file__).resolve().parents[2]
IWD_PROFILE = "recipes/iwd-current"
PIN_COMMIT = "42d3f19e9b5fc06da215e41fcd71d1792504f242"

EVIDENCE = "manifest/evidence/release-intake-20261206-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml"
PREVIOUS_EVIDENCE = "manifest/evidence/release-intake-20261202-chriz-bg-modpack-v0.2.0-alpha.28-chriz-easy-bg-chriz-easy-iwd.toml"
MOD = "chriz-bg-modpack"
PIN = "chriz-bg-modpack-0.2.0-alpha.29"
SUCCESSOR = "chriz-bg-modpack-0.2.0-alpha.44"
PREVIOUS = "chriz-bg-modpack-0.2.0-alpha.28"
TAG = "v0.2.0-alpha.29"
SOURCE_COMMIT = "363eafced28f4b5c13331b909fcbee17805e251e"
FILENAME = "chriz-bg-modpack-v0.2.0-alpha.29.zip"
URL = f"https://github.com/Chrizhermann/chriz-bg-modpack/releases/download/{TAG}/{FILENAME}"
LENGTH = 10_236_096
SHA256 = "b69a0c64bd462d1ad13d4749b9588ac9d97544b9569f99dacc0fcc2a736e1622"
TP2_SHA256 = "c3458b9838800ca4c4435abf7b3564c0a2c3541ff5dc94dfb6b7e96f7d5ece57"

DIGEST_IWD_0135 = "a1525e4151a1da2dc9cdddae331c6693000897fecf052856ebb65e8c239eec20"
DIGEST_IWD_0136 = "a0b030327a5d40658d8a3207d4fe5fc3fdad319fa7689914a068e7b45777fa8f"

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


class Dec06ModpackAlpha29ChrPrologueTests(unittest.TestCase):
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

    def test_evidence_freezes_v0_2_0_alpha_29_and_identical_native_order(self) -> None:
        self.assertEqual(self.evidence["verified_on"], "2026-12-06")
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

    def test_bg_and_iwd_pin_alpha_29_preserving_components_and_selections(self) -> None:
        iwd_root = ROOT / IWD_PROFILE
        for directory in [*self.bg_directories, iwd_root]:
            is_iwd = directory == iwd_root
            with self.subTest(profile=str(directory)):
                mod = _load(directory / f"mods/{MOD}.toml")
                self.assertIn(mod["artifact_id"], (PIN, SUCCESSOR))
                if mod["artifact_id"] == PIN or not is_iwd:
                    artifact = _load(directory / f"artifacts/{PIN}.toml")
                    if is_iwd:
                        self.assertFalse((directory / f"artifacts/{PREVIOUS}.toml").exists())
                    else:
                        previous = _load(directory / f"artifacts/{PREVIOUS}.toml")
                        self.assertEqual(artifact["archive"]["kind"], previous["archive"]["kind"])
                        self.assertEqual(
                            artifact["source"]["redirect_hosts"],
                            previous["source"]["redirect_hosts"],
                        )
                    self.assertEqual(artifact["version"], TAG.removeprefix("v"))
                    self.assertEqual(artifact["source"]["reference"], TAG)
                    self.assertEqual(artifact["source"]["url"], URL)
                    self.assertEqual(artifact["source"]["expected_filename"], FILENAME)
                    self.assertEqual(artifact["source"]["expected_length"], LENGTH)
                    self.assertEqual(artifact["source"]["sha256"], SHA256)

                collection = _load(directory / "collection.toml")
                preset = _load(directory / "presets/chris-recommended.toml").get("selections", {})
                native = set(self.record["native_components"])
                for r in (r for r in collection["runs"] if r["mod_id"] == MOD):
                    self.assertTrue(set(r["components"]) - {705, 226, 706, 709, 710} <= native, r["run_id"])

                if is_iwd:
                    (run,) = [run for run in collection["runs"] if run["run_id"] == IWD_RUN]
                    self.assertEqual(run["components"], [470, 690, 696, 699, 700, 701, 702, 703, 704, 705, 706, 709, 710])
                    for bg_only in (136, 650, 651, 652, 695, 697, 698):
                        self.assertNotIn(bg_only, run["components"])
                else:
                    (xp_run,) = [
                        run for run in collection["runs"] if run["run_id"] == "chriz-bg-modpack-campaign-xp-bg2"
                    ]
                    self.assertEqual(xp_run["components"], [650, 651, 652])
                    baseline = _selected(collection, preset)
                    self.assertIn(("chriz-bg-modpack-campaign-xp-bg2", 650), baseline)
                    self.assertIn(("chriz-bg-modpack-campaign-xp-bg2", 652), baseline)
                    self.assertNotIn(("chriz-bg-modpack-campaign-xp-bg2", 651), baseline)
                    (challenge,) = [g for g in collection["feature_groups"] if g["id"] == "challenge-mode"]
                    self.assertIn("feature:chriz-bg-modpack:component-650", challenge["members"])
                    self.assertIn("feature:chriz-bg-modpack:component-652", challenge["members"])
                    with_challenge = _selected(
                        collection,
                        {**preset, **{mid: "on" for mid in challenge["members"]}},
                    )
                    self.assertIn(("chriz-bg-modpack-campaign-xp-bg2", 650), with_challenge)
                    self.assertIn(("chriz-bg-modpack-campaign-xp-bg2", 652), with_challenge)

    def test_bg_0_1_11_and_iwd_0_1_36_ledgers_hotpatch_base_and_docs(self) -> None:
        bg_release = json.loads((ROOT / "recipes/curated-full-current/release.json").read_text(encoding="utf-8"))
        self.assertIn(bg_release["version"], ("0.1.11", "0.1.12", "0.1.13", "0.1.14", "0.1.15", "0.1.16", "0.1.17", "0.1.18", "0.1.19", "0.1.20", "0.1.21", "0.1.22", "0.1.23", "0.1.24", "0.1.25", "0.1.26", "0.1.27", "0.1.28", "0.1.29", "0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36"))
        bg_ledger = _load(ROOT / "manifest/releases/v0.1.11/ledger.toml")
        self.assertEqual(
            (bg_ledger["recipe_id"], bg_ledger["version"], bg_ledger["supersedes"]),
            ("chriz-bg-collection", "0.1.11", "0.1.10"),
        )
        self.assertEqual(
            bg_ledger["changes"][0]["covers"],
            [f"artifact:{PIN}"],
        )

        iwd_release = json.loads((ROOT / IWD_PROFILE / "release.json").read_text(encoding="utf-8"))
        self.assertIn(iwd_release["version"], ("0.1.36", "0.1.37", "0.1.38", "0.1.39", "0.1.40", "0.1.41", "0.1.42", "0.1.43", "0.1.44", "0.1.45", "0.1.46", "0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53", "0.1.54", "0.1.55", "0.1.56", "0.1.57", "0.1.58"))
        tauri_iwd = json.loads((ROOT / "app/src-tauri/tauri.iwd.conf.json").read_text(encoding="utf-8"))
        self.assertIn(tauri_iwd["version"], ("0.1.29", "0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36", "0.1.37", "0.1.38", "0.1.39", "0.1.40", "0.1.41", "0.1.42", "0.1.43", "0.1.44", "0.1.45", "0.1.46", "0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53"))
        iwd_ledger = _load(ROOT / f"{IWD_PROFILE}/releases/v0.1.36/ledger.toml")
        self.assertEqual(
            (iwd_ledger["recipe_id"], iwd_ledger["version"], iwd_ledger["supersedes"]),
            ("chriz-easy-iwd", "0.1.36", "0.1.35"),
        )
        bases = {base["id"]: base for base in _load(ROOT / "hotpatches/iwd/catalog.toml")["bases"]}
        self.assertEqual(bases["iwd-0.1.35"]["content_sha256"], DIGEST_IWD_0135)
        self.assertEqual(bases["iwd-0.1.36"]["recipe_version"], "0.1.36")
        self.assertEqual(bases["iwd-0.1.36"]["label"], "Chriz Easy IWD 0.1.29")
        self.assertEqual(bases["iwd-0.1.36"]["content_sha256"], DIGEST_IWD_0136)

        catalog = (ROOT / "docs/curation/components/CHRIZ-BG-MODPACK.md").read_text(encoding="utf-8")
        for phrase in ("**v0.2.0-alpha.29**", "363eafc", "Modpack PR #37"):
            self.assertIn(phrase, catalog)

    def test_static_acceptance_records_cite_pin_commit(self) -> None:
        if not PIN_COMMIT or _load(ROOT / f"manifest/mods/{MOD}.toml")["artifact_id"] != PIN:
            return
        expected_artifact = "tools/tests/test_dec06_modpack_alpha29_chr_prologue_recipe.py"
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
                self.assertEqual(entry.get("date"), "2026-12-06", f"{rel_path}:{run_id}")
                self.assertEqual(entry.get("status"), "accepted", f"{rel_path}:{run_id}")


if __name__ == "__main__":
    unittest.main()

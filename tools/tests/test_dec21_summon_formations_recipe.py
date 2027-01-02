"""December 21 intake: Chriz Summon Formations v0.1.0 in both Chriz Easy installers.

UI-independent EEex smart summon formations (override/M_CZSF.lua): keeps the player's
chosen party formation intact while placing frontline melee summons in a symmetric
Vanguard shield wall ahead (Close / Standard / Wide) or an outward-facing Protective
Ring, protects familiars and clones in the rear, sorts ranged and frail caster summons
behind the party, fixes the vanilla 6-slot movement clamp, and adds a rebindable 1-key
mode cycle (Left Alt+S) plus an optional experimental Find Traps auto-pause toggle.
Static source/package and recipe assertions only; not a combined collection install or
campaign gameplay acceptance.
"""

import json
from pathlib import Path
import tempfile
import tomllib
import unittest

from tools.curated_full_recipe import _effective_features, build_recipe


ROOT = Path(__file__).resolve().parents[2]
PIN_COMMIT = "92d4e8d54718c7a40d05e6d74fdcb273688bb30b"
EVIDENCE = (
    "manifest/evidence/"
    "release-intake-20261221-chriz-summon-formations-chriz-easy-bg-chriz-easy-iwd.toml"
)
MOD = "chriz-summon-formations"
PIN = "chriz-summon-formations-0.1.0"
TAG = "v0.1.0"
FILENAME = "chriz-summon-formations-v0.1.0.zip"
URL = f"https://github.com/Chrizhermann/chriz-summon-formations/releases/download/{TAG}/{FILENAME}"
SHA256 = "81b307628a179f89428463a18ef86b037ec4a93256d47856422ef523c001c2a1"
TP2 = "chriz_summon_formations/setup-chriz_summon_formations.tp2"
TP2_SHA256 = "3f3c6a147063b3aa9c200cb7db3a661bb58062d097c26019c6e9c688fe18b66e"
LENGTH = 1_288_952
TAG_COMMIT = "73ad4abd5f7c97c112ac4cbd7d4f323f19365b1e"
COMPONENTS = [0]
COMPONENT_TITLE = "Smart Summon Formations (EEex)"
BG_RUN = "chriz-summon-formations-bg2"
IWD_RUN = "chriz-summon-formations-main"
FEATURE_0 = "feature:chriz-summon-formations:component-0"
MOD_FEATURE = "mod:chriz-summon-formations"
IWD_0147_SHA256 = "df19ead191d983789fd13a9fbc77fd5705d0a09d657a514202620aa2d53fef9c"


def load(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


def features(collection: dict) -> dict[str, dict]:
    return {feature["id"]: feature for feature in collection["features"]}


class Dec21ChrizSummonFormationsIntakeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.temp = tempfile.TemporaryDirectory()
        cls.generated = Path(cls.temp.name) / "recipe"
        build_recipe(ROOT, cls.generated, "0" * 40)
        cls.evidence = load(ROOT / EVIDENCE)
        cls.records = {
            profile: record
            for record in cls.evidence["artifacts"]
            for profile in record["recipe_profiles"]
        }

    @classmethod
    def tearDownClass(cls) -> None:
        cls.temp.cleanup()

    def test_fresh_release_evidence_is_complete(self) -> None:
        self.assertEqual(self.evidence["verified_on"], "2026-12-21")
        self.assertIn("Chriz Summon Formations v0.1.0", self.evidence["scope"])
        self.assertIn("campaign playthrough", self.evidence["scope"])
        for profile in ("manifest", "recipes/curated-full-current", "recipes/iwd-current"):
            record = self.records[profile]
            self.assertEqual(record["mod_id"], MOD)
            self.assertEqual(record["artifact_id"], PIN)
            self.assertEqual(record["source_reference"], TAG)
            self.assertEqual(record["source_commit"], TAG_COMMIT)
            self.assertEqual(record["immutable_source_url"], URL)
            self.assertEqual(record["actual_length"], LENGTH)
            self.assertEqual(record["actual_sha256"], SHA256)
            self.assertEqual(record["tp2_sha256"], TP2_SHA256)
            self.assertEqual(record["native_components"], COMPONENTS)
            for flag in (
                "fresh_download",
                "fresh_extraction",
                "published_release_verified",
                "native_component_order_verified",
            ):
                self.assertIs(record[flag], True, flag)

    def test_bg_profiles_pin_and_enable_component_0_after_object_pool(self) -> None:
        for profile, directory in (
            ("manifest", ROOT / "manifest"),
            ("recipes/curated-full-current", ROOT / "recipes/curated-full-current"),
            ("recipes/curated-full-current", self.generated),
        ):
            with self.subTest(profile=directory):
                record = self.records[profile]
                mod = load(directory / f"mods/{MOD}.toml")
                artifact = load(directory / f"artifacts/{PIN}.toml")
                self.assertEqual(mod["artifact_id"], PIN)
                self.assertEqual(mod["tp2"], TP2)
                self.assertEqual(artifact["version"], TAG.removeprefix("v"))
                self.assertEqual(artifact["source"]["reference"], TAG)
                self.assertEqual(artifact["source"]["expected_filename"], FILENAME)
                self.assertEqual(artifact["archive"]["publish_roots"], ["chriz_summon_formations"])
                self.assertEqual(artifact["source"]["url"], record["immutable_source_url"])
                self.assertEqual(artifact["source"]["expected_length"], record["actual_length"])
                self.assertEqual(artifact["source"]["sha256"], record["actual_sha256"])

                collection = load(directory / "collection.toml")
                runs = collection["runs"]
                run_ids = [run["run_id"] for run in runs]
                (run,) = [run for run in runs if run["mod_id"] == MOD]
                self.assertEqual(run["run_id"], BG_RUN)
                self.assertEqual(run["phase"], "post-eet-end")
                self.assertEqual(run["components"], COMPONENTS)
                self.assertEqual(run_ids.index("chriz-object-pool-bg2") + 1, run_ids.index(BG_RUN))
                self.assertEqual(run_ids.index(BG_RUN) + 1, run_ids.index("eeexremote-bg2"))

                feature = features(collection)[FEATURE_0]
                self.assertEqual(feature["title"], COMPONENT_TITLE)
                self.assertEqual(feature["category"], "convenience")
                self.assertEqual(feature["group_label"], "Convenience")
                self.assertEqual(feature["source_label"], "Chriz Summon Formations")
                self.assertEqual(feature["decision"], "default")
                self.assertEqual(feature["readiness"], "ready")
                self.assertEqual(feature["requires"], ["feature:eeex:mandatory-components"])
                self.assertEqual(feature["components"], [{"run_id": BG_RUN, "component": 0}])

                preset = load(directory / "presets/chris-recommended.toml")["selections"]
                self.assertEqual(preset[FEATURE_0], "on")
                effective = _effective_features(collection, preset)
                self.assertTrue(effective[FEATURE_0])

        known = load(ROOT / "manifest/releases/v0.1.0-alpha.1/known-limitations.toml")
        tail = known["approved_tail_runs"]
        self.assertEqual(tail.index("chriz-object-pool-bg2") + 1, tail.index(BG_RUN))

        curation = load(ROOT / "manifest/curation-map.toml")
        self.assertIn({"id": "CHRIZ_SUMMON_FORMATIONS", "excluded": []}, curation["catalogs"])
        targets = {target["id"]: target for target in curation["targets"]}
        self.assertEqual(targets[FEATURE_0]["rows"], ["CHRIZ_SUMMON_FORMATIONS:0"])

    def test_iwd_recipe_ledgers_runtime_files_and_acceptance_records(self) -> None:
        iwd_dir = ROOT / "recipes/iwd-current"
        mod = load(iwd_dir / f"mods/{MOD}.toml")
        artifact = load(iwd_dir / f"artifacts/{PIN}.toml")
        self.assertEqual(mod["artifact_id"], PIN)
        self.assertEqual(mod["tp2"], TP2)
        self.assertEqual(artifact["source"]["sha256"], SHA256)

        collection = load(iwd_dir / "collection.toml")
        run_ids = [run["run_id"] for run in collection["runs"]]
        (run,) = [run for run in collection["runs"] if run["mod_id"] == MOD]
        self.assertEqual(run["run_id"], IWD_RUN)
        self.assertEqual(run["phase"], "main")
        self.assertEqual(run["components"], COMPONENTS)
        self.assertEqual(run_ids.index("chriz-object-pool-main") + 1, run_ids.index(IWD_RUN))
        self.assertEqual(run_ids.index(IWD_RUN) + 1, run_ids.index("eeexremote-main"))

        by_id = features(collection)
        parent = by_id[MOD_FEATURE]
        self.assertEqual(parent["decision"], "default")
        self.assertEqual(parent["readiness"], "ready")
        child = by_id[FEATURE_0]
        self.assertEqual(child["decision"], "mandatory")
        self.assertEqual(child["parent"], MOD_FEATURE)
        self.assertEqual(child["requires"], ["feature:eeex:component-1"])
        self.assertEqual(child["components"], [{"run_id": IWD_RUN, "component": 0}])

        own_mods = load(ROOT / "manifest/own-mods.toml")
        entry = next(row for row in own_mods["mods"] if row["id"] == MOD)
        self.assertEqual(entry["repository"], "Chrizhermann/chriz-summon-formations")

        pin_list = (ROOT / "docs/pin-list-2.7.md").read_text(encoding="utf-8")
        self.assertEqual(
            pin_list.count(f"| Chriz Summon Formations | 0.1.0 | `{MOD}` | `{SHA256[:12]}…` |"),
            2,
        )

        iwd_release = json.loads((iwd_dir / "release.json").read_text(encoding="utf-8"))
        self.assertIn(iwd_release["version"], ("0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53", "0.1.54", "0.1.55", "0.1.56", "0.1.57", "0.1.58"))
        bg_release = json.loads((ROOT / "recipes/curated-full-current/release.json").read_text(encoding="utf-8"))
        self.assertIn(bg_release["version"], ("0.1.21", "0.1.22", "0.1.23", "0.1.24", "0.1.25", "0.1.26", "0.1.27", "0.1.28", "0.1.29", "0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36"))

        iwd_ledger = load(iwd_dir / "releases/v0.1.47/ledger.toml")
        self.assertEqual((iwd_ledger["recipe_id"], iwd_ledger["version"], iwd_ledger["supersedes"]), ("chriz-easy-iwd", "0.1.47", "0.1.46"))
        (change,) = iwd_ledger["changes"]
        self.assertEqual(change["save_applicability"], "new-game-only")
        self.assertEqual(change["urgency"], "informational")

        bg_ledger = load(ROOT / "manifest/releases/v0.1.21/ledger.toml")
        self.assertEqual((bg_ledger["recipe_id"], bg_ledger["version"], bg_ledger["supersedes"]), ("chriz-bg-collection", "0.1.21", "0.1.20"))

        iwd_catalog = load(ROOT / "hotpatches/iwd/catalog.toml")
        self.assertIn("chriz_summon_formations.log", iwd_catalog["runtime_files"])
        self.assertIn("chriz_summon_formations.log", load(ROOT / "hotpatches/bg/catalog.toml")["runtime_files"])
        base = next(row for row in iwd_catalog["bases"] if row["id"] == "iwd-0.1.47")
        self.assertEqual(base["recipe_version"], "0.1.47")
        self.assertEqual(base["content_sha256"], IWD_0147_SHA256)

        if PIN_COMMIT:
            for acceptance_path, subject_id in (
                ("manifest/releases/v0.1.0-alpha.1/acceptance.toml", BG_RUN),
                ("recipes/curated-full-current/releases/v0.1.0-alpha.1/acceptance.toml", BG_RUN),
                ("recipes/iwd-current/releases/v0.1.0-alpha.1/acceptance.toml", IWD_RUN),
            ):
                acceptance = load(ROOT / acceptance_path)
                row = next(r for r in acceptance["evidence"] if r["subject_id"] == subject_id)
                self.assertEqual(row["commit"], PIN_COMMIT)


if __name__ == "__main__":
    unittest.main()

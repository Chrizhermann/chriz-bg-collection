"""December 29: Run Modes, Ironman Backups, Certificates & dormant-safe Challenge Mode defaults."""

from __future__ import annotations

import json
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PIN_COMMIT = "e85a8b9b9d1ec7f477d70d6269f02768a8456208"
CHALLENGE_MEMBERS = [
    "feature:chriz-bg-rebalance:component-301",
    "feature:chriz-bg-modpack:component-235",
    "feature:chriz-bg-rebalance:component-110",
    "feature:chriz-sod-remix:component-257",
    "feature:chriz-bg-modpack:component-650",
    "feature:chriz-bg-modpack:component-652",
    "feature:chriz-bg-modpack:component-680",
    "feature:chriz-bg-modpack:component-696",
    "feature:chriz-bg-rebalance:component-370",
    "feature:chriz-bg-rebalance:component-372",
    "feature:chriz-bg-modpack:component-710",
]
PINS = {
    "chriz-sod-remix": (
        "chriz-sod-remix-0.6.22",
        "0.6.22",
        3218398,
        "7fe5bd1729d15dd0ae36c705e929c767c0554380b407dc7f13b43fdacaa95628",
    ),
    "chriz-bg-rebalance": (
        "chriz-bg-rebalance-0.8.23",
        "0.8.23",
        2029090,
        "30d4e4035752877d9ed112ae0e86ca402d4c182803b524213233cf46b7433557",
    ),
    "chriz-bg-modpack": (
        "chriz-bg-modpack-0.2.0-alpha.44",
        "0.2.0-alpha.44",
        10360828,
        "65c2d4636a826eeacfa238e49630b8a9a519a41092ee661385a789f0a2c7a5a4",
    ),
}


def _load(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


class Dec29RunModesAndCertificatesRecipeTests(unittest.TestCase):
    def test_upstream_pins_match_across_profiles(self) -> None:
        for mod_id, (artifact_id, version, length, sha256) in PINS.items():
            profiles = ("manifest", "recipes/curated-full-current")
            if mod_id != "chriz-sod-remix":
                profiles += ("recipes/iwd-current",)
            for profile in profiles:
                with self.subTest(profile=profile, mod_id=mod_id):
                    mod = _load(ROOT / profile / f"mods/{mod_id}.toml")
                    self.assertEqual(mod["artifact_id"], artifact_id)
                    artifact = _load(ROOT / profile / f"artifacts/{artifact_id}.toml")
                    self.assertEqual(artifact["version"], version)
                    self.assertEqual(artifact["source"]["expected_length"], length)
                    self.assertEqual(artifact["source"]["sha256"], sha256)

    def test_bg_challenge_mode_members_are_default_on_without_330_or_2760(self) -> None:
        for profile in ("manifest", "recipes/curated-full-current"):
            with self.subTest(profile=profile):
                collection = _load(ROOT / profile / "collection.toml")
                preset = _load(ROOT / profile / "presets/chris-recommended.toml")["selections"]
                group = next(
                    g for g in collection["feature_groups"] if g["id"] == "challenge-mode"
                )
                self.assertEqual(group["members"], CHALLENGE_MEMBERS)
                self.assertEqual(group.get("variants", []), [])
                features = {f["id"]: f for f in collection["features"]}
                for member in CHALLENGE_MEMBERS:
                    self.assertEqual(features[member]["decision"], "default", member)
                    self.assertEqual(preset.get(member), "on", member)
                self.assertEqual(preset.get("feature:chriz-bg-rebalance:component-331"), "on")
                self.assertNotIn("feature:chriz-bg-rebalance:component-330", preset)

    def test_iwd_keeps_696_and_710_optional_and_off(self) -> None:
        collection = _load(ROOT / "recipes/iwd-current/collection.toml")
        preset = _load(ROOT / "recipes/iwd-current/presets/chris-recommended.toml").get("selections", {})
        features = {f["id"]: f for f in collection["features"]}
        for fid in (
            "feature:chriz-bg-modpack:component-696",
            "feature:chriz-bg-modpack:component-710",
        ):
            self.assertEqual(features[fid]["decision"], "optional", fid)
            self.assertNotEqual(preset.get(fid), "on", fid)

    def test_release_versions_ledgers_and_hotpatch_base(self) -> None:
        curated_release = json.loads(
            (ROOT / "recipes/curated-full-current/release.json").read_text(encoding="utf-8")
        )
        iwd_release = json.loads(
            (ROOT / "recipes/iwd-current/release.json").read_text(encoding="utf-8")
        )
        self.assertIn(curated_release["version"], ("0.1.26", "0.1.27", "0.1.28", "0.1.29", "0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36"))
        self.assertIn(iwd_release["version"], ("0.1.50", "0.1.51", "0.1.52", "0.1.53", "0.1.54", "0.1.55", "0.1.56", "0.1.57", "0.1.58"))
        ledger = _load(ROOT / "manifest/releases/v0.1.26/ledger.toml")
        self.assertEqual(ledger["supersedes"], "0.1.25")
        self.assertEqual(ledger["minimum_app_version"], "0.1.29")
        iwd_ledger = _load(ROOT / "recipes/iwd-current/releases/v0.1.50/ledger.toml")
        self.assertEqual(iwd_ledger["supersedes"], "0.1.49")
        catalog = _load(ROOT / "hotpatches/iwd/catalog.toml")
        base = next(b for b in catalog["bases"] if b["id"] == "iwd-0.1.50")
        self.assertEqual(base["label"], "Chriz Easy IWD 0.1.42")
        self.assertEqual(base["recipe_version"], "0.1.50")

    def test_static_acceptance_records_cite_pin_commit(self) -> None:
        expected_artifact = "tools/tests/test_dec29_run_modes_and_certificates_recipe.py"
        for rel_path, run_ids in (
            (
                "manifest/releases/v0.1.0-alpha.1/acceptance.toml",
                ("chriz-bg-modpack-baeloth-bg2", "chriz-bg-modpack-campaign-xp-bg2"),
            ),
            (
                "recipes/curated-full-current/releases/v0.1.0-alpha.1/acceptance.toml",
                ("chriz-bg-modpack-baeloth-bg2", "chriz-bg-modpack-campaign-xp-bg2"),
            ),
        ):
            by_id = {
                entry.get("subject_id"): entry
                for entry in _load(ROOT / rel_path).get("evidence", [])
                if entry.get("subject_kind") == "run"
            }
            for run_id in run_ids:
                entry = by_id[run_id]
                self.assertEqual(entry.get("status"), "accepted", f"{rel_path}:{run_id}")
                if run_id == "chriz-bg-modpack-campaign-xp-bg2":
                    self.assertEqual(
                        entry.get("test_artifact"),
                        "tools/tests/test_jan02_randomised_loot_recipe.py",
                        f"{rel_path}:{run_id}",
                    )
                else:
                    self.assertEqual(entry.get("commit"), PIN_COMMIT, f"{rel_path}:{run_id}")
                    self.assertEqual(entry.get("test_artifact"), expected_artifact, f"{rel_path}:{run_id}")
                    self.assertEqual(entry.get("date"), "2026-12-29", f"{rel_path}:{run_id}")


if __name__ == "__main__":
    unittest.main()

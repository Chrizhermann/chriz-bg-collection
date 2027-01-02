"""December 28: Chriz Item Randomiser v1.1.2 replaces Wisp v8.1.1 in Chriz Easy BG."""

from __future__ import annotations

import json
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PIN_COMMIT = "cbc82b54096766d569bb1bc8080541d54dcacc0b"
ARTIFACT_ID = "cir-1.1.2"
EXPECTED_SHA256 = "c59be752ae405f3dab6802e365362196c80caae72b706413ab8cf6141990f011"
EXPECTED_COMPONENTS = [0, 9000, 10200, 10210, 10300]
EXPECTED_MEMBERS = [
    "mod:randomiser",
    "feature:randomiser:component-9000",
    "feature:randomiser:component-10200",
    "feature:randomiser:component-10210",
    "feature:randomiser:component-10300",
]


def _load(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


class Dec28CirV112IntegrationRecipeTests(unittest.TestCase):
    def test_artifact_pin_and_metadata(self) -> None:
        for profile in ("manifest", "recipes/curated-full-current"):
            artifact = _load(ROOT / profile / "artifacts/cir-1.1.2.toml")
            with self.subTest(profile=profile):
                self.assertEqual(artifact["id"], ARTIFACT_ID)
                self.assertEqual(artifact["version"], "1.1.2")
                self.assertEqual(artifact["acquisition"], "fetch-only")
                self.assertEqual(artifact["source"]["sha256"], EXPECTED_SHA256)
                self.assertEqual(artifact["source"]["expected_length"], 6502398)
                self.assertEqual(artifact["archive"]["publish_roots"], ["cir"])
                self.assertEqual(artifact["archive"]["tp2_paths"], ["cir/cir.tp2"])

    def test_mod_components_zero_prompts_and_legacy_ids_removed(self) -> None:
        for profile in ("manifest", "recipes/curated-full-current"):
            mod = _load(ROOT / profile / "mods/randomiser.toml")
            with self.subTest(profile=profile):
                self.assertEqual(mod["artifact_id"], "cir-1.1.4")
                self.assertEqual(mod["tp2"], "cir/cir.tp2")
                ids = [component["id"] for component in mod["components"]]
                self.assertEqual(ids, EXPECTED_COMPONENTS)
                for component in mod["components"]:
                    self.assertEqual(component.get("prompts", []), [])
                    self.assertIsNone(component.get("stdin"))
                for legacy in (500, 510, 520, 530, 540, 550, 560, 570):
                    self.assertNotIn(legacy, ids)

    def test_feature_group_and_post_eet_end_placement(self) -> None:
        for profile in ("manifest", "recipes/curated-full-current"):
            collection = _load(ROOT / profile / "collection.toml")
            with self.subTest(profile=profile):
                group = next(
                    g for g in collection["feature_groups"] if g["id"] == "item-randomiser"
                )
                self.assertEqual(group["members"], EXPECTED_MEMBERS)
                features = {feature["id"]: feature for feature in collection["features"]}
                for member in EXPECTED_MEMBERS:
                    self.assertEqual(features[member]["decision"], "default", member)
                order = [run["run_id"] for run in collection["runs"]]
                run = next(r for r in collection["runs"] if r["run_id"] == "randomiser-bg2")
                self.assertEqual(run["phase"], "post-eet-end")
                self.assertEqual(run["components"], EXPECTED_COMPONENTS)
                self.assertLess(order.index("eet-end-bg2"), order.index("randomiser-bg2"))
                self.assertLess(order.index("randomiser-bg2"), order.index("buffbot-bg2"))
                if "klatu-armor-thieving-bg2" in order:
                    # Klatu stays immediately before buffbot-bg2 (test_klatu_armor_recipe.py).
                    self.assertEqual(
                        order.index("randomiser-bg2") + 1,
                        order.index("klatu-armor-thieving-bg2"),
                    )
                    self.assertEqual(
                        order.index("klatu-armor-thieving-bg2") + 1,
                        order.index("buffbot-bg2"),
                    )
                else:
                    self.assertEqual(
                        order.index("randomiser-bg2") + 1,
                        order.index("buffbot-bg2"),
                    )

    def test_own_mods_hold_removed_and_release_version_bumped(self) -> None:
        own_mods = _load(ROOT / "manifest/own-mods.toml")
        held_mods = {hold.get("mod") for hold in own_mods.get("holds", [])}
        self.assertNotIn("item-randomiser", held_mods)
        release = json.loads(
            (ROOT / "recipes/curated-full-current/release.json").read_text(encoding="utf-8")
        )
        self.assertIn(release["version"], ("0.1.25", "0.1.26", "0.1.27", "0.1.28", "0.1.29", "0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36"))
        ledger = _load(ROOT / "manifest/releases/v0.1.25/ledger.toml")
        self.assertEqual(ledger["supersedes"], "0.1.24")
        self.assertEqual(ledger["minimum_app_version"], "0.1.28")


    def test_static_acceptance_record_cites_pin_commit(self) -> None:
        expected_artifact = "tools/tests/test_jan02_infinity_chargen_recipe.py"
        for rel_path in (
            "manifest/releases/v0.1.0-alpha.1/acceptance.toml",
            "recipes/curated-full-current/releases/v0.1.0-alpha.1/acceptance.toml",
        ):
            by_id = {
                entry.get("subject_id"): entry
                for entry in _load(ROOT / rel_path).get("evidence", [])
                if entry.get("subject_kind") == "run"
            }
            entry = by_id["randomiser-bg2"]
            self.assertEqual(entry.get("commit"), PIN_COMMIT, rel_path)
            self.assertEqual(entry.get("test_artifact"), expected_artifact, rel_path)
            self.assertEqual(entry.get("date"), "2027-01-02", rel_path)
            self.assertEqual(entry.get("status"), "accepted", rel_path)


if __name__ == "__main__":
    unittest.main()

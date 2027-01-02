"""December 20 release: enable Chriz BG Modpack component 710 (once-per-spell scribing XP).

Enables optional EEex Challenge Mode component 710 on top of the existing
Chriz BG Modpack v0.2.0-alpha.36 pin across Chriz Easy BG (0.1.24 / recipe
0.1.20) and Chriz Easy IWD (0.1.39 / recipe 0.1.46). Static source/package
assertions only.
"""

import json
from pathlib import Path
import tempfile
import tomllib
import unittest

from tools.curated_full_recipe import build_recipe


ROOT = Path(__file__).resolve().parents[2]
IWD_PROFILE = "recipes/iwd-current"
PIN_COMMIT = "ec58aedaa62dacb0f4b59f63cc226f92e64547ba"

MOD = "chriz-bg-modpack"
PIN = "chriz-bg-modpack-0.2.0-alpha.36"
SUCCESSOR = "chriz-bg-modpack-0.2.0-alpha.44"
FEATURE_710 = "feature:chriz-bg-modpack:component-710"
DIGEST_IWD_0146 = "88aaaa75051f50f843e37511495f014d3bcc896f12ca7e8f38e77ccdf8175f7e"


def _load(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


class Dec20EnableModpack710SpellLearnXpTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.temp = tempfile.TemporaryDirectory()
        cls.generated = Path(cls.temp.name) / "recipe"
        build_recipe(ROOT, cls.generated, "0" * 40)

    @classmethod
    def tearDownClass(cls) -> None:
        cls.temp.cleanup()

    def test_bg_profiles_expose_710_as_optional_challenge_mode_member(self) -> None:
        for directory in (ROOT / "manifest", ROOT / "recipes/curated-full-current", self.generated):
            mod = _load(directory / "mods" / f"{MOD}.toml")
            self.assertIn(mod["artifact_id"], (PIN, SUCCESSOR), str(directory))
            self.assertIn(710, [c["id"] for c in mod["components"]], str(directory))

            col = _load(directory / "collection.toml")
            scrolls = next(r for r in col["runs"] if r["run_id"] == "chriz-bg-modpack-scrolls-bg2")
            self.assertEqual(scrolls["components"], [430, 702, 703, 704, 705, 706, 709, 710], str(directory))

            f710 = next(f for f in col["features"] if f["id"] == FEATURE_710)
            self.assertEqual(f710["decision"], "default")
            self.assertEqual(f710["readiness"], "ready")
            self.assertEqual(f710["requires"], ["feature:eeex:mandatory-components"])

            cm = next(g for g in col["feature_groups"] if g["id"] == "challenge-mode")
            self.assertIn(FEATURE_710, cm["members"], str(directory))

            preset = _load(directory / "presets/chris-recommended.toml")
            self.assertEqual(preset["selections"].get(FEATURE_710), "on", str(directory))

            ids = {f["id"] for f in col["features"]}
            self.assertNotIn("feature:chriz-bg-modpack:component-708", ids)

    def test_iwd_release_0146_exposes_710_optional_and_pins_digest(self) -> None:
        rel = json.loads((ROOT / IWD_PROFILE / "release.json").read_text(encoding="utf-8"))
        self.assertIn(rel["version"], ("0.1.46", "0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53", "0.1.54", "0.1.55", "0.1.56", "0.1.57", "0.1.58"))
        ledger = _load(ROOT / IWD_PROFILE / "releases/v0.1.46/ledger.toml")
        self.assertEqual((ledger["recipe_id"], ledger["version"], ledger["supersedes"]), ("chriz-easy-iwd", "0.1.46", "0.1.45"))

        mod = _load(ROOT / IWD_PROFILE / "mods" / f"{MOD}.toml")
        self.assertIn(mod["artifact_id"], (PIN, SUCCESSOR))
        self.assertIn(710, [c["id"] for c in mod["components"]])

        col = _load(ROOT / IWD_PROFILE / "collection.toml")
        main_run = next(r for r in col["runs"] if r["run_id"] == "chriz-bg-modpack-main")
        self.assertEqual(main_run["components"], [470, 690, 696, 699, 700, 701, 702, 703, 704, 705, 706, 709, 710])

        f710 = next(f for f in col["features"] if f["id"] == FEATURE_710)
        self.assertEqual(f710["decision"], "optional")
        self.assertEqual(f710["readiness"], "ready")
        self.assertEqual(f710["requires"], ["feature:eeex:component-1"])

        catalog = _load(ROOT / "hotpatches/iwd/catalog.toml")
        base = next(b for b in catalog["bases"] if b["id"] == "iwd-0.1.46")
        self.assertEqual(base["recipe_version"], "0.1.46")
        self.assertEqual(base["label"], "Chriz Easy IWD 0.1.39")
        self.assertEqual(base["content_sha256"], DIGEST_IWD_0146)

    def test_runtime_logs_ignore_chriz_spell_learn_xp_log(self) -> None:
        for flavor in ("bg", "iwd"):
            catalog = _load(ROOT / f"hotpatches/{flavor}/catalog.toml")
            self.assertIn("chriz_spell_learn_xp.log", catalog["runtime_files"], flavor)

    def test_acceptance_records_point_to_this_test(self) -> None:
        for rel, run_id in (
            ("manifest/releases/v0.1.0-alpha.1/acceptance.toml", "chriz-bg-modpack-scrolls-bg2"),
            ("recipes/iwd-current/releases/v0.1.0-alpha.1/acceptance.toml", "chriz-bg-modpack-main"),
        ):
            acc = _load(ROOT / rel)
            ev = next(e for e in acc["evidence"] if e["subject_id"] == run_id and e["kind"] == "static-test")
            self.assertIn(
                ev["test_artifact"],
                (
                    "tools/tests/test_dec20_enable_modpack_710_spell_learn_xp_recipe.py",
                    "tools/tests/test_dec28_live_options_bundle_recipe.py",
                    "tools/tests/test_dec29_run_modes_and_certificates_recipe.py",
                    "tools/tests/test_jan02_infinity_chargen_recipe.py",
                ),
                rel,
            )
            if ev["test_artifact"] == "tools/tests/test_dec20_enable_modpack_710_spell_learn_xp_recipe.py":
                self.assertEqual(ev["commit"], PIN_COMMIT, rel)
                self.assertEqual(ev["date"], "2026-12-20")


if __name__ == "__main__":
    unittest.main()

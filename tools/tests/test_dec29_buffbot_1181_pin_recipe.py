"""December 29 intake: BuffBot v1.18.1 memorized-only innates and spells discovery.

Pins BuffBot v1.18.1 across Chriz Easy BG (`manifest` and `recipes/curated-full-current`,
recipe 0.1.28 / app 0.1.32) and Chriz Easy IWD (`recipes/iwd-current`, recipe 0.1.52 /
app 0.1.45). Discovers CRE-baked innate abilities and spells stored directly in
`m_memorizedSpells*` without a matching `m_knownSpells*` entry (such as Dusk NPC's
Infused Valor `P_SP1D` and Heroic Defense `P_SP2D`), retains them at `count = 0`, and
falls back to cataloging valid castable `GetQuickButtons` SPL entries without changing
components `[1, 0]`, order, defaults, or `v10` save schema. Static assertions only.
"""

import json
from pathlib import Path
import tempfile
import tomllib
import unittest

from tools.curated_full_recipe import build_recipe


ROOT = Path(__file__).resolve().parents[2]
IWD_PROFILE = "recipes/iwd-current"
SUCCESSOR_COMMIT = "bfffbd1436cfbe4f5e8f0b359fcaf6012144b1b8"

EVIDENCE = "manifest/evidence/release-intake-20261229-buffbot-chriz-easy-bg-chriz-easy-iwd.toml"
MOD = "buffbot"
PIN = "buffbot-1.18.1"
PREVIOUS = "buffbot-1.18.0"
TAG = "v1.18.1"
SOURCE_COMMIT = "782b69316b5f7db8810d5f49c5572948b2e614f1"
FILENAME = "buffbot-v1.18.1.zip"
URL = f"https://github.com/Chrizhermann/bg-eeex-buffbot/releases/download/{TAG}/{FILENAME}"
LENGTH = 6_172_017
SHA256 = "f4c683335e6b0ef8faba46f1a7b35c663ecca596a1385fc6b70bc096a228619d"
TP2_SHA256 = "b691563412863a2ea438c7fab0256c64beef97090deca887b252eaae4f6bd416"
DIGEST_IWD_0152 = "69ad1ba46235ac83d149bf29039b982a65cafa6bff071f780cbb753b152ea852"


def _load(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


class Dec29BuffBot1181PinTests(unittest.TestCase):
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

    def test_fresh_release_evidence_matches_v1181_pin(self) -> None:
        self.assertEqual(self.evidence["verified_on"], "2026-12-29")
        self.assertIn(f"replaces {PREVIOUS}", self.evidence["scope"])
        self.assertIn("not a WeiDU install or gameplay acceptance", self.evidence["scope"])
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
        self.assertEqual(self.record["native_components"], [1, 0])
        for flag in (
            "fresh_download",
            "fresh_extraction",
            "published_release_verified",
            "native_component_order_verified",
        ):
            self.assertIs(self.record[flag], True, flag)

    def test_all_profiles_freeze_v1181_and_keep_components_and_order(self) -> None:
        iwd_root = ROOT / IWD_PROFILE
        for directory in [*self.bg_directories, iwd_root]:
            with self.subTest(profile=str(directory)):
                mod = _load(directory / f"mods/{MOD}.toml")
                self.assertEqual(mod["artifact_id"], "buffbot-1.19.0")
                if directory == iwd_root:
                    self.assertFalse((directory / f"artifacts/{PIN}.toml").exists())
                archive_dir = ROOT / "manifest" if directory == iwd_root else directory
                art = _load(archive_dir / f"artifacts/{PIN}.toml")
                self.assertEqual(art["version"], "1.18.1")
                self.assertEqual(art["source"]["reference"], TAG)
                self.assertEqual(art["source"]["expected_filename"], FILENAME)
                self.assertEqual(art["source"]["expected_length"], LENGTH)
                self.assertEqual(art["source"]["sha256"], SHA256)
                if directory == iwd_root:
                    self.assertFalse((directory / f"artifacts/{PREVIOUS}.toml").exists())
                else:
                    self.assertTrue((directory / f"artifacts/{PREVIOUS}.toml").is_file())
                collection = _load(directory / "collection.toml")
                (run,) = [r for r in collection["runs"] if r["mod_id"] == MOD]
                expected_run = "buffbot-main" if directory == iwd_root else "buffbot-bg2"
                self.assertEqual(run["run_id"], expected_run)
                self.assertEqual(run["components"], [1, 0])

    def test_catalog_changelog_ledgers_and_pin_list_name_v1181(self) -> None:
        catalog = (ROOT / "docs/curation/components/BUFFBOT.md").read_text(encoding="utf-8")
        self.assertIn("Target release: **v1.19.0**", catalog)
        self.assertIn(f"`{SOURCE_COMMIT[:7]}`", catalog)
        self.assertIn(EVIDENCE, catalog)
        changelog = (ROOT / "docs/plans/2026-10-14-next-release-changelogs.md").read_text(encoding="utf-8")
        self.assertIn("BuffBot v1.18.1 (was v1.18.0", changelog)
        pin_list = (ROOT / "docs/pin-list-2.7.md").read_text(encoding="utf-8")
        self.assertEqual(pin_list.count(f"| BuffBot | 1.19.0 | `{MOD}` | `058d86ac3cf5…` |"), 2)

        iwd_release = json.loads((ROOT / IWD_PROFILE / "release.json").read_text(encoding="utf-8"))
        self.assertIn(iwd_release["version"], ("0.1.52", "0.1.53", "0.1.54", "0.1.55", "0.1.56", "0.1.57", "0.1.58"))
        iwd_ledger = _load(ROOT / f"{IWD_PROFILE}/releases/v0.1.52/ledger.toml")
        self.assertEqual(
            (iwd_ledger["recipe_id"], iwd_ledger["version"], iwd_ledger["supersedes"]),
            ("chriz-easy-iwd", "0.1.52", "0.1.51"),
        )
        bases = {b["id"]: b for b in _load(ROOT / "hotpatches/iwd/catalog.toml")["bases"]}
        self.assertEqual(bases["iwd-0.1.52"]["recipe_version"], "0.1.52")
        self.assertEqual(bases["iwd-0.1.52"]["label"], "Chriz Easy IWD 0.1.45")
        self.assertEqual(bases["iwd-0.1.52"]["content_sha256"], DIGEST_IWD_0152)

        bg_release = json.loads((ROOT / "recipes/curated-full-current/release.json").read_text(encoding="utf-8"))
        self.assertIn(bg_release["version"], ("0.1.28", "0.1.29", "0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36"))
        bg_ledger = _load(ROOT / "manifest/releases/v0.1.28/ledger.toml")
        self.assertEqual(
            (bg_ledger["recipe_id"], bg_ledger["version"], bg_ledger["supersedes"]),
            ("chriz-bg-collection", "0.1.28", "0.1.27"),
        )
        self.assertIn(
            json.loads((ROOT / "app/src-tauri/tauri.conf.json").read_text(encoding="utf-8"))["version"],
            ("0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36", "0.1.37", "0.1.38", "0.1.39", "0.1.40", "0.1.41", "0.1.42"),
        )
        self.assertIn(
            json.loads((ROOT / "app/src-tauri/tauri.iwd.conf.json").read_text(encoding="utf-8"))["version"],
            ("0.1.45", "0.1.46", "0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53"),
        )

    def test_static_acceptance_records_cite_pin_commit(self) -> None:
        expected_artifact = "tools/tests/test_dec30_buffbot_1190_pin_recipe.py"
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
            run_id = "buffbot-main" if rel_path.startswith(IWD_PROFILE) else "buffbot-bg2"
            entry = by_id[run_id]
            self.assertEqual(entry.get("commit"), SUCCESSOR_COMMIT, f"{rel_path}:{run_id}")
            self.assertEqual(entry.get("test_artifact"), expected_artifact, f"{rel_path}:{run_id}")
            self.assertEqual(entry.get("date"), "2026-12-30", f"{rel_path}:{run_id}")
            self.assertEqual(entry.get("status"), "accepted", f"{rel_path}:{run_id}")


if __name__ == "__main__":
    unittest.main()

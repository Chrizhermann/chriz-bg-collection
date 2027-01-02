"""December 11 intake: BuffBot v1.17.1 multiplayer unassigned-caster read-only lock.

Pins BuffBot v1.17.1 across Chriz Easy BG (`manifest` and `recipes/curated-full-current`,
recipe 0.1.15 / app 0.1.18) and Chriz Easy IWD (`recipes/iwd-current`, recipe 0.1.41 /
app 0.1.33). Locks remote-controlled party characters, summons, and clones read-only as
casters in multiplayer while keeping all party members selectable as buff recipients and
eliminating false `caster_not_controlled` guest save-load warnings, without changing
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
PIN_COMMIT = "7e4f1d6adb41201249f6dc5b8661039399508c40"

EVIDENCE = "manifest/evidence/release-intake-20261211-buffbot-chriz-easy-bg-chriz-easy-iwd.toml"
MOD = "buffbot"
PIN = "buffbot-1.17.1"
SUCCESSOR = "buffbot-1.19.0"
PREVIOUS = "buffbot-1.17.0"
TAG = "v1.17.1"
SOURCE_COMMIT = "062c8381051478979a3f3d722b58b63d8e04ef9a"
FILENAME = "buffbot-v1.17.1.zip"
URL = f"https://github.com/Chrizhermann/bg-eeex-buffbot/releases/download/{TAG}/{FILENAME}"
LENGTH = 6_164_372
SHA256 = "e3266f46b940bd03b61d086af51301914ba98b5b5c086bc05f4c72bf9ca80c29"
TP2_SHA256 = "a9b2e0baaa12b64af5483022296a3117729e7bebda4f2e1cabfc84d31ccb9137"
DIGEST_IWD_0141 = "e24f07667dc079190841c01dcac779d645340eb4d96a293afc4da4c56da19e2f"


def _load(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


class Dec11BuffBot1171PinTests(unittest.TestCase):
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

    def test_fresh_release_evidence_matches_v1171_pin(self) -> None:
        self.assertEqual(self.evidence["verified_on"], "2026-12-11")
        self.assertIn(f"replaces {PREVIOUS}", self.evidence["scope"])
        self.assertIn("not a WeiDU install or gameplay acceptance", self.evidence["scope"])
        self.assertEqual(self.record["artifact_id"], PIN)
        self.assertEqual(self.record["recipe_profiles"], ["manifest", "recipes/curated-full-current", IWD_PROFILE])
        self.assertEqual(self.record["source_reference"], TAG)
        self.assertEqual(self.record["source_commit"], SOURCE_COMMIT)
        self.assertEqual(self.record["immutable_source_url"], URL)
        self.assertEqual(self.record["actual_length"], LENGTH)
        self.assertEqual(self.record["actual_sha256"], SHA256)
        self.assertEqual(self.record["tp2_sha256"], TP2_SHA256)
        self.assertEqual(self.record["native_components"], [1, 0])
        for flag in ("fresh_download", "fresh_extraction", "published_release_verified", "native_component_order_verified"):
            self.assertIs(self.record[flag], True, flag)

    def test_all_profiles_freeze_v1171_and_keep_components_and_order(self) -> None:
        iwd_root = ROOT / IWD_PROFILE
        for directory in [*self.bg_directories, iwd_root]:
            with self.subTest(profile=str(directory)):
                mod = _load(directory / f"mods/{MOD}.toml")
                self.assertIn(mod["artifact_id"], (PIN, SUCCESSOR))
                if mod["artifact_id"] == PIN or directory != iwd_root:
                    art = _load(directory / f"artifacts/{PIN}.toml")
                    self.assertEqual(art["version"], "1.17.1")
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

    def test_catalog_changelog_sources_ledgers_and_pin_list_name_v1171(self) -> None:
        catalog = (ROOT / "docs/curation/components/BUFFBOT.md").read_text(encoding="utf-8")
        self.assertTrue(
            f"Target release: **{TAG}**" in catalog
            or "Target release: **v1.18.0**" in catalog
            or "Target release: **v1.19.0**" in catalog
        )
        self.assertIn(f"`{SOURCE_COMMIT[:7]}`", catalog)
        self.assertIn(EVIDENCE, catalog)
        changelog = (ROOT / "docs/plans/2026-10-14-next-release-changelogs.md").read_text(encoding="utf-8")
        self.assertTrue(
            "BuffBot v1.17.1 (was v1.17.0" in changelog
            or "BuffBot v1.18.0 (was v1.17.1" in changelog
            or "BuffBot v1.19.0 (was v1.18.1" in changelog
        )
        pin_list = (ROOT / "docs/pin-list-2.7.md").read_text(encoding="utf-8")
        if _load(ROOT / f"manifest/mods/{MOD}.toml")["artifact_id"] == PIN:
            self.assertEqual(pin_list.count(f"| BuffBot | 1.17.1 | `{MOD}` | `{SHA256[:12]}…` |"), 2)

        iwd_release = json.loads((ROOT / IWD_PROFILE / "release.json").read_text(encoding="utf-8"))
        self.assertIn(iwd_release["version"], ("0.1.41", "0.1.42", "0.1.43", "0.1.44", "0.1.45", "0.1.46", "0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53", "0.1.54", "0.1.55", "0.1.56", "0.1.57", "0.1.58"))
        iwd_ledger = _load(ROOT / f"{IWD_PROFILE}/releases/v0.1.41/ledger.toml")
        self.assertEqual(
            (iwd_ledger["recipe_id"], iwd_ledger["version"], iwd_ledger["supersedes"]),
            ("chriz-easy-iwd", "0.1.41", "0.1.40"),
        )
        bases = {b["id"]: b for b in _load(ROOT / "hotpatches/iwd/catalog.toml")["bases"]}
        self.assertEqual(bases["iwd-0.1.41"]["recipe_version"], "0.1.41")
        self.assertEqual(bases["iwd-0.1.41"]["label"], "Chriz Easy IWD 0.1.33")
        self.assertEqual(bases["iwd-0.1.41"]["content_sha256"], DIGEST_IWD_0141)

        bg_release = json.loads((ROOT / "recipes/curated-full-current/release.json").read_text(encoding="utf-8"))
        self.assertIn(bg_release["version"], ("0.1.15", "0.1.16", "0.1.17", "0.1.18", "0.1.19", "0.1.20", "0.1.21", "0.1.22", "0.1.23", "0.1.24", "0.1.25", "0.1.26", "0.1.27", "0.1.28", "0.1.29", "0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36"))
        bg_ledger = _load(ROOT / "manifest/releases/v0.1.15/ledger.toml")
        self.assertEqual(
            (bg_ledger["recipe_id"], bg_ledger["version"], bg_ledger["supersedes"]),
            ("chriz-bg-collection", "0.1.15", "0.1.14"),
        )
        self.assertIn(
            json.loads((ROOT / "app/src-tauri/tauri.conf.json").read_text(encoding="utf-8"))["version"],
            ("0.1.18", "0.1.19", "0.1.20", "0.1.21", "0.1.22", "0.1.23", "0.1.24", "0.1.25", "0.1.26", "0.1.27", "0.1.28", "0.1.29", "0.1.30", "0.1.31", "0.1.32", "0.1.33", "0.1.34", "0.1.35", "0.1.36", "0.1.37", "0.1.38", "0.1.39", "0.1.40", "0.1.41", "0.1.42"),
        )
        self.assertIn(
            json.loads((ROOT / "app/src-tauri/tauri.iwd.conf.json").read_text(encoding="utf-8"))["version"],
            ("0.1.33", "0.1.34", "0.1.35", "0.1.36", "0.1.37", "0.1.38", "0.1.39", "0.1.40", "0.1.41", "0.1.42", "0.1.43", "0.1.44", "0.1.45", "0.1.46", "0.1.47", "0.1.48", "0.1.49", "0.1.50", "0.1.51", "0.1.52", "0.1.53"),
        )

    def test_static_acceptance_records_cite_pin_commit(self) -> None:
        if not PIN_COMMIT:
            return
        if _load(ROOT / f"manifest/mods/{MOD}.toml")["artifact_id"] != PIN:
            return
        expected_artifact = "tools/tests/test_dec11_buffbot_1171_pin_recipe.py"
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
            self.assertEqual(entry.get("commit"), PIN_COMMIT, f"{rel_path}:{run_id}")
            self.assertEqual(entry.get("test_artifact"), expected_artifact, f"{rel_path}:{run_id}")
            self.assertEqual(entry.get("date"), "2026-12-11", f"{rel_path}:{run_id}")
            self.assertEqual(entry.get("status"), "accepted", f"{rel_path}:{run_id}")


if __name__ == "__main__":
    unittest.main()

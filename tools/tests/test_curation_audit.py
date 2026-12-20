from __future__ import annotations

import tempfile
import tomllib
import unittest
from pathlib import Path

from tools.curation_audit import (
    AuditError,
    CatalogError,
    Decision,
    RowKey,
    audit_curation_map,
    coverage_report,
    decision_totals,
    load_curation_map,
    load_catalogs,
    parse_catalog_text,
)


HEADER = """\
| # | Component | Group | Subgroup | ✓ | Decision |
|---|---|---|---|---|---|
"""


class CatalogParserTests(unittest.TestCase):
    def test_reports_each_component_cell_with_normalized_semantics(self) -> None:
        rows = parse_catalog_text(
            "EXAMPLE",
            HEADER
            + """\
| 0 | Hidden row | Rules |  | ✓ | |
| 10 | Visible off | Rules | Speed |  | optional |
| 11 | Visible on | Rules | Speed | ✓ | default |
| 20 | Parent-owned child | Rules |  | ✓ | mandatory |
""",
            Path("EXAMPLE.md"),
        )

        self.assertEqual([row.catalog for row in rows], ["EXAMPLE"] * 4)
        self.assertEqual([row.component_id for row in rows], [0, 10, 11, 20])
        self.assertEqual([row.subgroup for row in rows], ["", "Speed", "Speed", ""])
        self.assertEqual([row.installed for row in rows], [True, False, True, True])
        self.assertEqual(
            [row.decision for row in rows],
            [
                Decision.EXCLUDED,
                Decision.OPTIONAL,
                Decision.DEFAULT,
                Decision.MANDATORY,
            ],
        )
        self.assertEqual([row.line_number for row in rows], [3, 4, 5, 6])

    def test_accepts_the_dev_installed_marker_header(self) -> None:
        rows = parse_catalog_text(
            "DEV",
            HEADER.replace("✓", "Dev")
            + "| 100 | Development preset | | | ✓ | default |\n",
            Path("DEV.md"),
        )
        self.assertTrue(rows[0].installed)

    def test_rejects_an_unknown_decision(self) -> None:
        with self.assertRaisesRegex(CatalogError, "unknown Decision.*recommended"):
            parse_catalog_text(
                "BAD",
                HEADER + "| 1 | Bad | | | | recommended |\n",
                Path("BAD.md"),
            )

    def test_rejects_duplicate_component_rows_with_both_locations(self) -> None:
        with self.assertRaisesRegex(CatalogError, r"duplicate component 1.*line 3.*line 4"):
            parse_catalog_text(
                "DUP",
                HEADER
                + "| 1 | First | | | | optional |\n"
                + "| 1 | Second | | | | default |\n",
                Path("DUP.md"),
            )

    def test_rejects_malformed_numeric_component_ids(self) -> None:
        with self.assertRaisesRegex(CatalogError, "malformed numeric component id.*1a"):
            parse_catalog_text(
                "BADID",
                HEADER + "| 1a | Bad | | | | optional |\n",
                Path("BADID.md"),
            )

    def test_rejects_raw_notes_inserted_between_component_rows(self) -> None:
        with self.assertRaisesRegex(CatalogError, r":4: raw text inside component table"):
            parse_catalog_text(
                "NOTE",
                HEADER
                + "| 1 | First | | | | optional |\n"
                + "This note belongs below the table.\n"
                + "| 2 | Second | | | | default |\n",
                Path("NOTE.md"),
            )

    def test_rejects_unknown_installed_markers(self) -> None:
        with self.assertRaisesRegex(CatalogError, "unknown installed marker.*yes"):
            parse_catalog_text(
                "MARKER",
                HEADER + "| 1 | Bad | | | yes | optional |\n",
                Path("MARKER.md"),
            )

    def test_load_catalogs_rejects_a_markdown_file_with_two_component_tables(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            (root / "DUP_TABLE.md").write_text(
                HEADER
                + "| 1 | First | | | | optional |\n\n"
                + HEADER
                + "| 2 | Second | | | | default |\n",
                encoding="utf-8",
            )
            with self.assertRaisesRegex(CatalogError, "multiple component tables"):
                load_catalogs(root)

    def test_reviewed_catalog_totals_are_frozen(self) -> None:
        root = Path(__file__).resolve().parents[2] / "docs" / "curation" / "components"
        rows = load_catalogs(root)

        # October 13 intake adds Modpack 237/238/650/651/660 and SoD 177/198/285.
        # October 14 intake adds Modpack 230-234, Rebalance 330-332 and 14 Tweaks
        # snapshot rows; the snapshot withdraws Tweaks 260 and 3470.
        # October 18: EEex v1.3.1 adds Attack Info 9 with an open Decision.
        # October 20: Modpack alpha.13 adds 239 and, with open Decisions, 135/460/652.
        # October 22: 18 player voicepack catalogs (CD_*) add one default row each.
        # October 23: SoD Remix v0.6.15 adds the Imoen choice 292 (default), 293/294.
        # October 23: six optional quest-mod catalogs add 55 rows (NTOTSC 17,
        # AC_QUEST 13, BLACKHEARTS 2, ZG_IWD_VOICES 1, THALAN 1, PPE 21).
        # October 26: Rebalance v0.8.5 adds Chris Revisions 340; Modpack alpha.14 adds no row.
        # October 28: Rebalance v0.8.6 adds the Time Stop and Haste effect clocks 360.
        # October 29: the SIRENE_BG1 catalog (Sirene NPC for BG:EE) adds 10 rows.
        # October 29: Rebalance v0.8.8 adds Druid weapons 410 and Alaghor of Clangeddin
        # weapons 411, and Artisan's Kitpack chriz.5 adds tweak 7205.
        # November 3: Modpack alpha.15 adds Marek's Boomerang Dagger 670.
        # November 16: the CHRIZ_OVERHEAD_TEXT catalog adds component 0.
        # November 18 adds the default Round Clock row for BG Rebalance 361.
        # November 22: Modpack 680 (no travel back into an earlier campaign) adds one
        # optional row.
        # November 22: the CHRIZ_MULTIPLAYER_FIX catalog adds components 0 and 1.
        # November 23: Modpack alpha.18 adds RAW specialist spell-scroll learning fix 470.
        # November 27: Modpack alpha.19 adds BG1 early-party XP boost 695.
        # November 27: Modpack alpha.20/alpha.21 add 696, 697, and 698;
        # alpha.22 adds optional mutually exclusive 699 and 700.
        # November 29: Rebalance v0.8.13 adds Ducal Palace Coronation 102;
        # Modpack alpha.23 adds Rasaad guard 136 and default Fast Traps 690;
        # Modpack alpha.24 adds default Store Vigilance & Fence 701.
        # November 30: Rebalance v0.8.14 adds default Fire Shield insect immunity 303.
        # December 1: Modpack alpha.25 adds default Classic Grouped Weapon Proficiencies 702.
        # December 2: Modpack alpha.27 adds default Leveled Spell Audio & Rest Buff-Expiry Coalescing 703.
        # December 2: Modpack alpha.28 adds default Combat & Targeting Quality of Life 704 (EEex).
        # December 4: Chriz Object Pool v0.1.0 adds default CGameObjectArray slot/ID recycling 0 (EEex).
        # December 4: BG Rebalance v0.8.15 adds Challenge Mode Wave 1 (7 defaults, 1 optional Challenge Mode).
        # December 9: Modpack alpha.30 adds mandatory Infinity UI++ frame throttle 705 (EEex + Infinity UI++).
        # December 10: Modpack alpha.32 adds default Default UI Search Bars 706 (EEex).
        # December 12: BG Rebalance v0.8.17 adds default AoE/Scorcher on-hit rider fix 304.
        # December 15: BG Rebalance v0.8.18 adds optional Challenge Mode combat exit locks & dungeon pursuit 372.
        # December 19: Modpack alpha.34 adds default Safana: Bard - Abettor of Mask 226 and default Container QoL 709; 708 (app-managed) stays excluded.
        # December 20: Modpack alpha.36 adds 710 (Once-per-spell learning XP, pending curation, excluded).
        # December 21: Chriz Summon Formations v0.1.0 adds default Smart Summon Formations 0 (EEex).
        self.assertEqual(len(rows), 1_390)
        self.assertEqual(
            decision_totals(rows),
            {
                # October 14: 11 new Tweaks rows are not offered, 260/3470 are gone,
                # and Tweaks 3220 plus SCS 3010/3021 are offered.
                # October 18: EEex 9 is not installed until Christopher decides.
                # October 20: neither are Modpack 135, 460 and 652.
                # October 23: nor Black Hearts 20005 (BG2:EE without EET) and PPE 310/320.
                # October 26: EEex 9 leaves the excluded rows (Christopher, 2026-10-25),
                # and so do Modpack 135, 460 and 652 with the alpha.14 pin.
                # October 29: Artisan tweak 1010000 leaves the excluded rows, and Sirene
                # BG1's other portraits 1, 2, 4 and 5 are not offered.
                # December 16: Tweaks Anthology 3340-3347 (OOC movement/casting speed) are excluded
                # in favor of the live in-game Quality of Life EEex Options tab (M_CBMQOL.lua).
                # December 19: Modpack 708 (app-managed QoL) stays excluded; 709 moved to default.
                # December 20: Modpack 710 (Once-per-spell scribing XP) moves to optional Challenge Mode.
                Decision.EXCLUDED: 536,
                # September 22 approval moves HGO 38 from optional to default.
                # October 12 moves Emotion 301 back to optional.
                # October 13 makes EET's desktop shortcut (EET 100) optional.
                # October 13 intake: campaign XP caps Modpack 650/651 are optional.
                # October 14: SCS 3010, Rebalance 330 and Tweaks 2760 are optional.
                # October 16: all 19 remaining default UB rows become optional.
                # October 23: SoD Imoen alternatives 293/294 are optional.
                # October 23: the 16 BG1UB defaults become optional, and so are 47 of the
                # 55 quest-mod rows (all but their 5 defaults and 3 excluded rows).
                # October 26: EEex Attack Info 9 is optional and off (Christopher, 2026-10-25),
                # and so is Modpack chapter XP caps 652, which needs 650.
                # October 27: Tweaks 2292 (druids level on the cleric XP table) is optional.
                # October 29: Sirene BG1's alternate classes 7, 8 and 9 are optional.
                # November 4: Tweaks 3000 and 3010 are optional (Christopher, 2026-11-04).
                # November 22: Modpack 680 is optional, on only with Challenge Mode
                # (Christopher, 2026-11-22).
                # November 27: Modpack 696 (disable Quick Loot during combat) is optional,
                # on only with Challenge Mode (Christopher, 2026-11-27), and 699/700 (unpaused
                # inventory always / combat only) are optional mutually exclusive (off by default).
                # December 4: Rebalance 370 (Challenge Mode runtime rules) is optional.
                # December 15: Rebalance 372 (Challenge Mode combat exit locks & dungeon pursuit) is optional.
                # December 16: Tweaks Anthology 3340-3347 leave optional (replaced by in-game QoL).
                # December 20: Modpack 710 (Once-per-spell scribing XP) joins optional Challenge Mode.
                Decision.OPTIONAL: 336,
                # Approved Rebalance 111/302 defaults; Artisan 51010 is optional.
                # October 13: bard ceilings Rebalance 420/421 and Bardic 3010 are defaults;
                # EET 100 (desktop shortcut) leaves the defaults.
                # October 13 intake: Modpack 237/238/660 are defaults and scrolls 430
                # moves from mandatory to default.
                # October 14: Modpack 230-234, Rebalance 331/332, SCS 3021 and
                # Tweaks 3220/3500/3510 are defaults.
                # October 16: UB leaves the defaults (19 rows move to optional).
                # October 20: Modpack EET join XP 239 is a default.
                # October 22: so are the 18 player voicepacks.
                # October 23: and SoD Imoen choice 292 (the vanilla BG2 dual-class).
                # October 23: BG1UB leaves the defaults (16 rows move to optional); the
                # quest mods' main components NTotSC 0 and PPE 0 and Ascalon's first
                # variants 2/5/10 are defaults inside their unchecked mods.
                # October 26: Rebalance Chris Revisions 340 is a default (Christopher, 2026-10-25),
                # and so are Modpack 135 (Dorn's ambush fix) and 460 (party AI Defensive Stance).
                # October 27: Tweaks 2292 leaves the defaults (Christopher, 2026-10-27).
                # October 28: Rebalance 360 is a default (Christopher, 2026-10-27).
                # October 29: Artisan tweak 1010000 is a default (Christopher, 2026-10-26),
                # and so are Sirene BG1 0, 3 and 6 (Christopher, 2026-10-29).
                # October 29: Rebalance 410 and 411 are defaults (Christopher, 2026-10-29),
                # and so is Artisan tweak 7205 (Christopher, 2026-10-29).
                # November 3: Modpack 670 (Marek's Boomerang Dagger) is a default
                # (Christopher, 2026-11-03).
                # November 4: Tweaks 3000 and 3010 leave the defaults (Christopher, 2026-11-04).
                # November 16: Chriz Overhead Text 0 is a default (Christopher, 2026-11-16).
                # November 22: Chriz Multiplayer Fix 0 and 1 are defaults (Christopher,
                # 2026-11-22).
                # November 23: Modpack 470 (RAW spell-scroll learning fix) is a default
                # (Christopher, 2026-11-22).
                # November 27: Modpack 695 (BG1 early-party XP boost) is a default
                # (Christopher, 2026-11-26).
                # November 27: Modpack 697 and 698 are defaults (Christopher, 2026-11-27).
                # November 29: Rebalance 102 and Modpack 136/690/701 are defaults.
                # November 30: Rebalance 303 is a default.
                # December 1: Modpack 702 is a default.
                # December 2: Modpack 703 is a default.
                # December 2: Modpack 704 is a default.
                # December 4: Chriz Object Pool 0 is a default.
                # December 4: Rebalance 221, 225-229, 371 are defaults.
                # December 10: Modpack 706 (Default UI Search Bars) is a default.
                # December 12: Rebalance 304 (AoE/Scorcher on-hit rider fix) is a default.
                # December 19: Modpack 226 (Safana: Bard - Abettor of Mask) and 709 (Container QoL) are defaults.
                # December 21: Chriz Summon Formations 0 (Smart Summon Formations) is a default.
                Decision.DEFAULT: 363,
                # October 13 intake: SoD 177/198/285 join the mandatory bundle (430 left it).
                # December 9: Modpack 705 (Infinity UI++ frame throttle) joins mandatory (needs EEex + Infinity UI++).
                Decision.MANDATORY: 155,
            },
        )


class CurationMapTests(unittest.TestCase):
    def _write_map(self, root: Path, text: str) -> Path:
        path = root / "curation-map.toml"
        path.write_text(text, encoding="utf-8")
        return path

    def test_audits_explicit_feature_omission_and_excluded_outcomes(self) -> None:
        rows = parse_catalog_text(
            "EXAMPLE",
            HEADER
            + "| 0 | Hidden | | | | |\n"
            + "| 1 | Root child | | | ✓ | mandatory |\n"
            + "| 2 | Choice A | | Mode | | optional |\n"
            + "| 3 | Choice B | | Mode | ✓ | default |\n"
            + "| 4 | Deferred | | | | default |\n",
            Path("EXAMPLE.md"),
        )
        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            map_path = self._write_map(
                root,
                """\
schema = 1
expected_rows = 5
expected_choice_groups = 1
expected_optional_none_groups = 0
parents = ["mod:EXAMPLE"]

[[catalogs]]
id = "EXAMPLE"
excluded = [0]

[[targets]]
id = "feature:example-core"
kind = "feature"
rows = ["EXAMPLE:1"]
parent = "mod:EXAMPLE"

[[targets]]
id = "feature:example-a"
kind = "feature"
rows = ["EXAMPLE:2"]

[[targets]]
id = "feature:example-b"
kind = "feature"
rows = ["EXAMPLE:3"]

[[targets]]
id = "omission:example-deferred"
kind = "omission"
rows = ["EXAMPLE:4"]
reason = "The required maintained implementation has not been released."

[[choice_groups]]
id = "choice:example-mode"
catalog = "EXAMPLE"
subgroup = "Mode"
options = ["EXAMPLE:2", "EXAMPLE:3"]
default = "EXAMPLE:3"
""",
            )

            curation_map = load_curation_map(map_path)
            result = audit_curation_map(rows, curation_map)

        self.assertEqual(result.mapped_rows, 5)
        self.assertEqual(result.feature_rows, 3)
        self.assertEqual(result.omission_rows, 1)
        self.assertEqual(result.excluded_rows, 1)
        self.assertEqual(result.choice_groups, 1)

    def test_rejects_a_blank_row_mapped_to_a_selectable_feature(self) -> None:
        rows = parse_catalog_text(
            "EXAMPLE",
            HEADER + "| 0 | Hidden | | | | |\n",
            Path("EXAMPLE.md"),
        )
        with tempfile.TemporaryDirectory() as temp_dir:
            map_path = self._write_map(
                Path(temp_dir),
                """\
schema = 1
expected_rows = 1
expected_choice_groups = 0
expected_optional_none_groups = 0
parents = []

[[catalogs]]
id = "EXAMPLE"
excluded = []

[[targets]]
id = "feature:hidden"
kind = "feature"
rows = ["EXAMPLE:0"]
""",
            )
            with self.assertRaisesRegex(AuditError, "blank Decision.*selectable"):
                audit_curation_map(rows, load_curation_map(map_path))

    def test_rejects_mandatory_row_without_parent_or_collection_root(self) -> None:
        rows = parse_catalog_text(
            "EXAMPLE",
            HEADER + "| 1 | Child | | | | mandatory |\n",
            Path("EXAMPLE.md"),
        )
        with tempfile.TemporaryDirectory() as temp_dir:
            map_path = self._write_map(
                Path(temp_dir),
                """\
schema = 1
expected_rows = 1
expected_choice_groups = 0
expected_optional_none_groups = 0
parents = []

[[catalogs]]
id = "EXAMPLE"
excluded = []

[[targets]]
id = "feature:orphan"
kind = "feature"
rows = ["EXAMPLE:1"]
""",
            )
            with self.assertRaisesRegex(AuditError, "mandatory.*parent or collection_root"):
                audit_curation_map(rows, load_curation_map(map_path))

    def test_rejects_duplicate_target_definitions(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            map_path = self._write_map(
                Path(temp_dir),
                """\
schema = 1
expected_rows = 0
expected_choice_groups = 0
expected_optional_none_groups = 0
parents = []
targets = [
  { id = "feature:same", kind = "feature", rows = ["EXAMPLE:1"] },
  { id = "feature:same", kind = "feature", rows = ["EXAMPLE:2"] },
]
""",
            )
            with self.assertRaisesRegex(AuditError, "duplicate target.*feature:same"):
                load_curation_map(map_path)

    def test_rejects_an_omission_without_an_authored_reason(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            map_path = self._write_map(
                Path(temp_dir),
                """\
schema = 1
expected_rows = 0
expected_choice_groups = 0
expected_optional_none_groups = 0
parents = []
targets = [
  { id = "omission:no-reason", kind = "omission", rows = ["EXAMPLE:1"] },
]
""",
            )
            with self.assertRaisesRegex(AuditError, "omission.*reason"):
                load_curation_map(map_path)

    def test_rejects_a_choice_group_with_multiple_authored_defaults(self) -> None:
        rows = parse_catalog_text(
            "EXAMPLE",
            HEADER
            + "| 1 | First default | | Mode | | default |\n"
            + "| 2 | Second default | | Mode | | default |\n",
            Path("EXAMPLE.md"),
        )
        with tempfile.TemporaryDirectory() as temp_dir:
            map_path = self._write_map(
                Path(temp_dir),
                """\
schema = 1
expected_rows = 2
expected_choice_groups = 1
expected_optional_none_groups = 0
parents = []

[[catalogs]]
id = "EXAMPLE"
excluded = []

[[targets]]
id = "feature:first"
kind = "feature"
rows = ["EXAMPLE:1"]

[[targets]]
id = "feature:second"
kind = "feature"
rows = ["EXAMPLE:2"]

[[choice_groups]]
id = "choice:ambiguous"
catalog = "EXAMPLE"
subgroup = "Mode"
options = ["EXAMPLE:1", "EXAMPLE:2"]
default = "none"
""",
            )
            with self.assertRaisesRegex(AuditError, "exactly one authored default"):
                audit_curation_map(rows, load_curation_map(map_path))

    def test_current_map_covers_every_reviewed_catalog_row(self) -> None:
        root = Path(__file__).resolve().parents[2]
        rows = load_catalogs(root / "docs" / "curation" / "components")
        curation_map = load_curation_map(root / "manifest" / "curation-map.toml")

        result = audit_curation_map(rows, curation_map)

        # October 18: EEex v1.3.1's Attack Info 9 is listed with an open Decision.
        # October 20: Modpack 239 maps to a feature; 135/460/652 have open Decisions.
        # October 22: each of the 18 voicepack rows maps to its own feature.
        # October 23: SoD Remix 292/293/294 map to one feature each.
        # October 23: the 52 offered quest-mod rows map to one feature each.
        # October 26: EEex 9 and Rebalance 340 map to one feature each, and so do
        # Modpack 135, 460 and 652 (alpha.14 pin).
        # October 28: Rebalance 360 maps to one feature (v0.8.6 pin).
        # October 29: Artisan tweak 1010000 moves from the excluded rows to its feature,
        # and the six offered SIRENE_BG1 rows map to one feature each.
        # October 29: Rebalance 410 and 411 map to one feature each (v0.8.8 pin), and so
        # does Artisan tweak 7205 (chriz.5 pin).
        # November 3: Modpack 670 maps to one feature (alpha.15 pin).
        # November 16: Chriz Overhead Text 0 maps to one feature.
        # November 18 adds the default Round Clock row for BG Rebalance 361.
        # Modpack 680 maps to one feature; Chriz Multiplayer Fix 0 and 1 map to one each.
        # November 23: Modpack 470 maps to one feature.
        # November 27: Modpack 695 maps to one feature; 696, 697, 698, 699, and 700 map to one each.
        # November 30: Rebalance 303 maps to one feature.
        # December 1: Modpack 702 maps to one feature.
        # December 2: Modpack 703 maps to one feature.
        # December 2: Modpack 704 maps to one feature.
        # December 4: Chriz Object Pool 0 maps to one feature.
        # December 4: BG Rebalance 221, 225-229, 370, 371 map to one feature each.
        # December 9: Modpack 705 maps to one feature.
        # December 10: Modpack 706 maps to one feature.
        # December 12: Rebalance 304 maps to one feature.
        # December 15: Rebalance 372 maps to one feature.
        # December 19: Modpack 709 maps to one feature.
        # December 20: Modpack 710 (once-per-spell scribing XP) moves to optional Challenge Mode.
        # December 21: Chriz Summon Formations 0 maps to one feature.
        self.assertEqual(result.mapped_rows, 1_390)
        self.assertEqual(result.excluded_rows, 536)
        self.assertEqual(result.feature_rows + result.omission_rows, 854)
        # October 14: Rebalance potion uniqueness and SCS fine weapons choices.
        # October 23: the SoD Remix Imoen in Shadows of Amn choice.
        # October 23: ten quest-mod choices (Ascalon's three with their first variant as
        # default; NTotSC's two and PPE's five with none preselected) and PPE's
        # single Jaheira portrait option as a fixed group.
        # October 27: the Tweaks Anthology druid level choice (2292) has none preselected.
        # October 29: Sirene BG1's class choice (True Paladin preselected) and its
        # single portrait option as a fixed group.
        # November 4: the Tweaks Anthology Higher HP on Level Up and Maximum HP Creatures
        # choices have none preselected.
        # December 16: Tweaks Anthology OOC movement/casting speed choice group (3340-3347) removed.
        self.assertEqual(result.choice_groups, 87)
        self.assertEqual(result.optional_none_groups, 32)
        self.assertEqual(result.fixed_groups, 12)
        self.assertIn("rows=1390", coverage_report(rows, result))

    def test_september16_intake_rows_match_the_approved_recipe_features(self) -> None:
        root = Path(__file__).resolve().parents[2]
        rows = {
            RowKey(row.catalog, row.component_id): row
            for row in load_catalogs(root / "docs/curation/components")
        }
        curation_map = load_curation_map(root / "manifest/curation-map.toml")
        target_by_row = {row: target for target in curation_map.targets for row in target.rows}
        collection = tomllib.loads((root / "manifest/collection.toml").read_text())
        features = {feature["id"]: feature for feature in collection["features"]}
        approved = {
            "CHRIZ-BG-MODPACK": ("chriz-bg-modpack", {188: "mandatory", 189: "mandatory", 199: "default", 620: "default"}),
            "CHRIZ-SOD-REMIX": ("chriz-sod-remix", {115: "mandatory", 135: "mandatory", 256: "mandatory", 257: "optional", 265: "mandatory", 266: "mandatory"}),
            "CHRIZ-BG-REBALANCE": ("chriz-bg-rebalance", {110: "optional", 111: "default"}),
            "SPELL_REV": ("spell-rev", {80: "default", 81: "optional"}),
            "SRCB_RR_COMPAT": ("srcb-rr-compat", {0: "mandatory"}),
        }
        for catalog, (mod_id, components) in approved.items():
            for component, decision in components.items():
                with self.subTest(catalog=catalog, component=component):
                    key = RowKey(catalog, component)
                    self.assertTrue(key in rows, f"missing approved catalog row {key}")
                    self.assertEqual(rows[key].decision.value, decision)
                    self.assertTrue(key in target_by_row, f"missing approved mapping {key}")
                    target = target_by_row[key]
                    feature = features[target.target_id]
                    self.assertEqual(target.kind, "feature")
                    self.assertEqual(target.parent, f"mod:{mod_id}")
                    self.assertEqual(feature["decision"], decision)
                    self.assertTrue(any(ref["component"] == component for ref in feature["components"]))

        lightning = next((group for group in curation_map.choice_groups
                          if group.group_id == "spell-rev-lightning-bolt"), None)
        self.assertIsNotNone(lightning, "missing approved Lightning Bolt choice group")
        self.assertEqual(lightning.options, (RowKey("SPELL_REV", 80), RowKey("SPELL_REV", 81)))
        self.assertEqual(lightning.default, "SPELL_REV:80")

    def test_current_map_freezes_reviewed_omissions_and_atomic_bundles(self) -> None:
        root = Path(__file__).resolve().parents[2]
        curation_map = load_curation_map(root / "manifest" / "curation-map.toml")
        targets = {target.target_id: target for target in curation_map.targets}

        omission_rows = {
            row
            for target in curation_map.targets
            if target.kind == "omission"
            for row in target.rows
        }
        self.assertEqual(
            omission_rows,
            {
                RowKey("ASCENSION", 40),
                RowKey("AURA_BG1_2_EET", 2),
                RowKey("AURA_BG1_2_EET", 3),
                RowKey("AURA_BG1_2_EET", 7),
                RowKey("AURA_BG1_2_EET", 14),
                RowKey("C0WARLOCK", 0),
                RowKey("DLCMERGER", 2),
                RowKey("DLCMERGER", 3),
                RowKey("HIDDENGAMEPLAYOPTIONS", 40),
                RowKey("IWDIFICATION", 120),
                RowKey("UB", 19),
            },
        )
        self.assertEqual(
            targets["feature:safana:mandatory-components"].rows,
            (RowKey("SAFANA", 0),),
        )
        self.assertEqual(
            targets["feature:artisanskitpack:component-5110"].rows,
            (RowKey("ARTISANSKITPACK", 5110),),
        )
        self.assertEqual(
            targets["feature:artisanskitpack-npc:component-20002"].rows,
            (RowKey("ARTISANSKITPACK_NPC", 20002),),
        )
        self.assertEqual(
            targets["feature:chriz-bg-rebalance:tempus-bundle"].rows,
            (
                RowKey("CHRIZ-BG-REBALANCE", 400),
                RowKey("CHRIZ-BG-REBALANCE", 401),
                RowKey("CHRIZ-BG-REBALANCE", 404),
                RowKey("CHRIZ-BG-REBALANCE", 405),
                RowKey("CHRIZ-BG-REBALANCE", 407),
                RowKey("CHRIZ-BG-REBALANCE", 408),
            ),
        )
        self.assertEqual(
            targets["feature:buffbot:mandatory-components"].rows,
            (RowKey("BUFFBOT", 1), RowKey("BUFFBOT", 0)),
        )
        self.assertEqual(
            targets["feature:eeex:mandatory-components"].rows,
            tuple(RowKey("EEEX", component_id) for component_id in range(9)),
        )
        self.assertEqual(
            targets["feature:chriz-sod-remix:mandatory-components"].rows,
            tuple(
                RowKey("CHRIZ-SOD-REMIX", component_id)
                for component_id in (
                    100,
                    110,
                    115,
                    120,
                    130,
                    135,
                    140,
                    150,
                    145,
                    160,
                    170,
                    180,
                    175,
                    177,
                    185,
                    190,
                    195,
                    210,
                    197,
                    198,
                    187,
                    200,
                    215,
                    220,
                    225,
                    245,
                    230,
                    240,
                    250,
                    255,
                    256,
                    260,
                    265,
                    266,
                    270,
                    280,
                    285,
                    290,
                    900,
                    910,
                )
            ),
        )
        self.assertEqual(
            targets["feature:chriz-bg-modpack:component-610"].rows,
            (RowKey("CHRIZ-BG-MODPACK", 610),),
        )
        hexxat = next(
            group
            for group in curation_map.choice_groups
            if group.group_id == "choice:chriz-bg-modpack:hexxat-class"
        )
        self.assertEqual(
            hexxat.options,
            tuple(RowKey("CHRIZ-BG-MODPACK", component) for component in (221, 222, 223)),
        )
        self.assertEqual(hexxat.default, "CHRIZ-BG-MODPACK:221")


if __name__ == "__main__":
    unittest.main()

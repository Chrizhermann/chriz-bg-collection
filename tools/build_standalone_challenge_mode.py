#!/usr/bin/env python3
"""Build the standalone Chriz Challenge Mode WeiDU package.

Stitches the 20 Challenge Mode components from chriz-bg-rebalance and
chriz-bg-modpack into a single self-contained `chriz_challenge_mode` mod
(`setup-chriz_challenge_mode.tp2` + `chriz_challenge_mode/`), plus:
- `chriz_challenge_mode/chriz_challenge_mode.ini`
- `README.md` (and `chriz_challenge_mode/README.md`)
- `LICENSE` and `WEIDU-LICENSE.txt`
- `chriz-challenge-mode-v<version>.zip` + `.sha256`

The generated mod rewrites all internal `chriz-bg-rebalance/` and
`chriz-bg-modpack/` paths to `chriz_challenge_mode/`, merges only the
required TRA entries without collisions, adds globally unique `LABEL`,
`DESIGNATED`, `GROUP`, `SUBCOMPONENT`, `REQUIRE_PREDICATE`, and
`FORBID_COMPONENT` guards against the equivalent full-suite components.
"""

from __future__ import annotations

import argparse
import hashlib
import re
import shutil
import sys
import zipfile
from dataclasses import dataclass
from pathlib import Path
from typing import Iterable

MOD_ID = "chriz_challenge_mode"
TP2_NAME = f"setup-{MOD_ID}.tp2"
AUTHOR = "Christopher Hermann (https://bg.chrizfader.org)"
HOMEPAGE = "https://bg.chrizfader.org/rules"
REPO_SLUG = "Chrizhermann/chriz-challenge-mode"
REPO_URL = f"https://github.com/{REPO_SLUG}"

REB_LIBS = [
    "challenge_mode_runtime.tpa",
    "challenge_combat_locks.tpa",
    "challenge_arrows_scarcity.tpa",
    "physical_resistance.tpa",
    "wand_rebalance.tpa",
    "magic_potions_and_scrolls.tpa",
    "protection_from_undead.tpa",
    "grenade_potions_and_blast_items.tpa",
    "potion_uniqueness.tpa",
    "wish_and_items_improved_haste.tpa",
    "slayer_ravager_rebalance.tpa",
    "emotion_hope_courage.tpa",
    "sr_bracers.tpa",
]

REB_RUNTIME_FILES = [
    "CBRCHM.lua",
    "CBRIRN.lua",
    "CBRRUN.lua",
    "CBRRUN.menu",
    "CBRCRT.lua",
    "CBRCRT.menu",
    "M_CBRCHM.lua",
    "CBRARD.lua",
    "CBRARN.lua",
    "M_CBRARN.lua",
    "M_CBRRES.lua",
    "CBRWND.lua",
    "M_CBRWND.lua",
    "CBRPU.lua",
    "M_CBRPU.lua",
]

MOD_LIBS = [
    "cbm_overwrite.tpa",
    "cbm_no_combat_quickloot.tpa",
    "cbm_once_per_spell_learn_xp.tpa",
    "cbm_store_vigilance.tpa",
    "cbm_campaign_xp.tpa",
    "cbm_chapter_xp_caps.tpa",
    "cbm_eet_world_progression.tpa",
    "cbm_collection_defaults.tpa",
    "cbm_baeloth_spellbook.tpa",
    "cbm_recruitment_xp.tpa",
    "cbm_join_xp_blocks.tpa",
]

MOD_SINGLE_FILES = [
    "combat-quickloot/m_czql.lua",
    "spell-learn-xp/m_czsxp.lua",
    "store-vigilance/czstl.lua",
    "store-vigilance/m_czstl.lua",
    "store-vigilance/czstl.menu",
    "imoen-xp/m_cbmixp.lua",
    "baf/cbm_baeloth_chapter_gate.baf",
    "data/eet_world_progression.2da",
    "data/descriptions.tpa",
    "data/progression/xplevel.2da",
    "data/progression/spell_defaults.tpa",
    "campaign-xp/bank_recruitment_patch.tpa",
    "campaign-xp/cbmbkcfg.lua",
    "campaign-xp/cbmbkchp.lua",
    "campaign-xp/cbmbksoa.lua",
    "campaign-xp/cbmdold.menu",
    "campaign-xp/m_cbmbnk.lua",
]

# Required TRA entries from chriz-bg-rebalance/languages/english/setup.tra
REB_TRA_IDS = [
    221, 225, 226, 227, 228, 229,
    301, 310, 330, 331, 370, 371, 372,
    1330,
    3011, 3012, 3013, 3014, 3015, 3016, 3017, 3018,
    3031, 3032, 3033, 3034, 3035, 3036, 3037, 3038,
    3302, 3304, 3307, 3308, 3310, 3710,
    9223, 9225, 9226, 9227, 9228, 9229, 9230, 9231, 9232, 9233, 9234,
    9300, 9315, 9316, 9318, 9330,
    9380, 9381, 9382, 9390, 9391, 9392, 9393, 9394,
]

# Required TRA entries from chriz-bg-modpack/languages/english/setup.tra
MOD_TRA_IDS = [
    194, 198,
    235, 650, 651, 652, 680, 696, 701, 710,
    1235,
    1650, 1651, 1653, 1654, 1655, 1656, 1657,
    6801, 6804,
    6961, 6962,
    7011, 7012, 7013, 7014,
    7101, 7102,
]

# Standalone TRA entries (50000+ range avoids any upstream collision).
STANDALONE_TRA: dict[int, str] = {
    50001: "Challenge Mode: Live EEex Menu & Runtime Rules",
    50002: "Challenge Mode: Wands, Scrolls, Potions & Ammunition",
    50003: "Challenge Mode: Spells, Transformations & Campaign Rules",
    50016: "Campaign XP caps & overflow bank (EET, Windows x64 EEex)",
    50020: "Chapter-by-chapter XP caps across BG1, SoD, SoA, and ToB (includes Baeloth Chapter 5+ gate)",
    50021: "Campaign XP caps across BG1, SoD, and SoA until ToB",
    50030: "This standalone component requires EEex (override/M___EEex.lua). Install EEex first.",
    50031: "This standalone component supports BG:EE, SoD, BG2:EE, EET, or IWD:EE.",
    50040: "Already installed via chriz-bg-rebalance component 370. Do not install both.",
    50041: "Already installed via chriz-bg-rebalance component 372. Do not install both.",
    50042: "Already installed via chriz-bg-modpack component 696. Do not install both.",
    50043: "Already installed via chriz-bg-modpack component 710. Do not install both.",
    50044: "Already installed via chriz-bg-modpack component 701. Do not install both.",
    50045: "Already installed via chriz-bg-rebalance component 310. Do not install both.",
    50046: "Already installed via chriz-bg-modpack component 650/651/652. Do not install both.",
    50050: "Already installed via chriz-bg-rebalance component 225. Do not install both.",
    50051: "Already installed via chriz-bg-rebalance component 226. Do not install both.",
    50052: "Already installed via chriz-bg-rebalance component 227. Do not install both.",
    50053: "Already installed via chriz-bg-rebalance component 371. Do not install both.",
    50054: "Already installed via chriz-bg-rebalance component 229. Do not install both.",
    50055: "Already installed via chriz-bg-rebalance component 330/331. Do not install both.",
    50060: "Already installed via chriz-bg-rebalance component 221. Do not install both.",
    50061: "Already installed via chriz-bg-rebalance component 228. Do not install both.",
    50062: "Already installed via chriz-bg-rebalance component 301. Do not install both.",
    50063: "Already installed via chriz-bg-modpack component 680. Do not install both.",
    50064: "Already installed via chriz-bg-modpack component 235. Do not install both.",
}


@dataclass(frozen=True)
class ComponentMeta:
    designated: int
    label: str
    group: str
    games: str
    eeex: str
    source: str
    conflicts: str
    subcomponent: str = ""
    title: str = ""


COMPONENTS: list[ComponentMeta] = [
    ComponentMeta(100, "ccm_challenge_runtime", "Live EEex Menu & Runtime Rules", "BG:EE, SoD, BG2:EE, EET", "Required (15-switch live menu)", "chriz-bg-rebalance 370", "rebalance 370"),
    ComponentMeta(110, "ccm_combat_exit_locks", "Live EEex Menu & Runtime Rules", "BG:EE, SoD, BG2:EE, EET", "Required", "chriz-bg-rebalance 372", "rebalance 372"),
    ComponentMeta(120, "ccm_no_combat_quickloot", "Live EEex Menu & Runtime Rules", "BG:EE, SoD, BG2:EE, EET, IWD:EE", "Required", "chriz-bg-modpack 696", "modpack 696"),
    ComponentMeta(130, "ccm_once_per_spell_learn_xp", "Live EEex Menu & Runtime Rules", "BG:EE, SoD, BG2:EE, EET, IWD:EE", "Required (Win x64)", "chriz-bg-modpack 710", "modpack 710"),
    ComponentMeta(140, "ccm_store_vigilance_and_fence", "Live EEex Menu & Runtime Rules", "BG:EE, SoD, BG2:EE, EET, IWD:EE", "Required", "chriz-bg-modpack 701", "modpack 701"),
    ComponentMeta(150, "ccm_party_physical_res_cap", "Live EEex Menu & Runtime Rules", "BG2:EE, EET", "Required", "chriz-bg-rebalance 310", "rebalance 310"),
    ComponentMeta(160, "ccm_chapter_xp_caps_eet", "Live EEex Menu & Runtime Rules", "EET", "Required (Win x64 + native DLLs)", "chriz-bg-modpack 650 + 652", "modpack 650/651/652", subcomponent="Campaign XP caps"),
    ComponentMeta(161, "ccm_campaign_xp_caps_eet", "Live EEex Menu & Runtime Rules", "EET", "Required (Win x64 + native DLLs)", "chriz-bg-modpack 650 + 651", "modpack 650/651/652", subcomponent="Campaign XP caps"),
    ComponentMeta(200, "ccm_wand_rebalance", "Wands, Scrolls, Potions & Ammunition", "BG:EE, BG2:EE, EET", "Optional (live enhancements if EEex present)", "chriz-bg-rebalance 225", "rebalance 225"),
    ComponentMeta(210, "ccm_magic_protection_rebalance", "Wands, Scrolls, Potions & Ammunition", "BG:EE, BG2:EE, EET", "No", "chriz-bg-rebalance 226", "rebalance 226"),
    ComponentMeta(220, "ccm_protection_from_undead_3stage", "Wands, Scrolls, Potions & Ammunition", "BG:EE, BG2:EE, EET", "Optional (live stage hook if EEex present)", "chriz-bg-rebalance 227", "rebalance 227"),
    ComponentMeta(230, "ccm_arrow_rebalance_scarcity", "Wands, Scrolls, Potions & Ammunition", "BG:EE, SoD, BG2:EE, EET", "No", "chriz-bg-rebalance 371", "rebalance 371"),
    ComponentMeta(240, "ccm_grenade_blast_items", "Wands, Scrolls, Potions & Ammunition", "BG:EE, BG2:EE, EET", "Optional", "chriz-bg-rebalance 229", "rebalance 229"),
    ComponentMeta(250, "ccm_potion_uniqueness_strict", "Wands, Scrolls, Potions & Ammunition", "BG2:EE, EET", "No", "chriz-bg-rebalance 330", "rebalance 330/331", subcomponent="Potion uniqueness"),
    ComponentMeta(251, "ccm_potion_uniqueness_standard", "Wands, Scrolls, Potions & Ammunition", "BG2:EE, EET", "No", "chriz-bg-rebalance 331", "rebalance 330/331", subcomponent="Potion uniqueness"),
    ComponentMeta(300, "ccm_improved_haste_item_wish_parity", "Spells, Transformations & Campaign Rules", "BG2:EE, EET", "No", "chriz-bg-rebalance 221", "rebalance 221"),
    ComponentMeta(310, "ccm_slayer_ravager_burnout", "Spells, Transformations & Campaign Rules", "BG2:EE, EET", "No", "chriz-bg-rebalance 228", "rebalance 228"),
    ComponentMeta(320, "ccm_emotion_exclusivity", "Spells, Transformations & Campaign Rules", "BG2:EE, EET", "No", "chriz-bg-rebalance 301", "rebalance 301"),
    ComponentMeta(330, "ccm_eet_campaign_boundary_locks", "Spells, Transformations & Campaign Rules", "EET", "No", "chriz-bg-modpack 680", "modpack 680"),
    ComponentMeta(340, "ccm_baeloth_legal_sorcerer", "Spells, Transformations & Campaign Rules", "BG:EE, SoD, BG2:EE, EET", "No", "chriz-bg-modpack 235", "modpack 235"),
]


def parse_tra_entries(text: str) -> dict[int, str]:
    """Parse WeiDU TRA entries, preserving multi-line ~...~ or \"...\" blocks verbatim."""
    entries: dict[int, str] = {}
    i = 0
    n = len(text)
    while i < n:
        # Skip single-line comments
        if text[i : i + 2] == "//":
            nl = text.find("\n", i)
            i = n if nl < 0 else nl + 1
            continue
        # Skip block comments
        if text[i : i + 2] == "/*":
            end = text.find("*/", i + 2)
            i = n if end < 0 else end + 2
            continue
        if text[i] == "@":
            m = re.match(r"@(\d+)\s*=\s*", text[i:])
            if m:
                key = int(m.group(1))
                val_start = i + m.end()
                if val_start >= n:
                    break
                delim = text[val_start]
                if delim in ("~", '"'):
                    val_end = text.find(delim, val_start + 1)
                    if val_end < 0:
                        raise ValueError(f"Unterminated TRA string for @{key}")
                    raw_value = text[val_start : val_end + 1]
                    # Preserve optional trailing sound reference [RESREF]
                    tail = text[val_end + 1 :]
                    tm = re.match(r"[ \t]*\[[^\]]+\]", tail)
                    if tm:
                        raw_value += tm.group(0)
                        i = val_end + 1 + tm.end()
                    else:
                        i = val_end + 1
                    entries[key] = raw_value
                    continue
                if delim == "%":
                    val_end = text.find("%", val_start + 1)
                    if val_end < 0:
                        raise ValueError(f"Unterminated percent TRA string for @{key}")
                    entries[key] = text[val_start : val_end + 1]
                    i = val_end + 1
                    continue
        i += 1
    return entries


def rewrite_paths(text: str) -> str:
    # Keep the full-suite root TP2 probe and map its alternate location to the
    # standalone strict-potion component. A TP2 identity is not a staged asset.
    text = text.replace(
        "MOD_IS_INSTALLED ~chriz-bg-rebalance/setup-chriz-bg-rebalance.tp2~ 330",
        f"MOD_IS_INSTALLED ~{TP2_NAME}~ 250",
    )
    text = text.replace("weidu_external/workspace/chriz-bg-rebalance", f"weidu_external/workspace/{MOD_ID}")
    text = text.replace("chriz-bg-rebalance/", f"{MOD_ID}/")
    text = text.replace("chriz-bg-modpack/", f"{MOD_ID}/")
    return text


def copy_text_rewritten(src: Path, dst: Path) -> None:
    if not src.is_file():
        raise FileNotFoundError(f"Missing source file: {src}")
    dst.parent.mkdir(parents=True, exist_ok=True)
    content = src.read_text(encoding="utf-8")
    rewritten = rewrite_paths(content)
    # Normalize to LF for deterministic cross-platform builds.
    rewritten = rewritten.replace("\r\n", "\n")
    dst.write_bytes(rewritten.encode("utf-8"))


def copy_binary(src: Path, dst: Path) -> None:
    if not src.is_file():
        raise FileNotFoundError(f"Missing source binary: {src}")
    dst.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(src, dst)


def extract_rebalance_301_body(tp2_path: Path) -> str:
    text = tp2_path.read_text(encoding="utf-8").replace("\r\n", "\n")
    start_marker = "LABEL ~cbr_emotion_hope_courage_exclusion~\n"
    start_idx = text.find(start_marker)
    if start_idx < 0:
        raise ValueError("Could not locate component 301 start marker in rebalance TP2")
    body_start = start_idx + len(start_marker)
    end_marker = "\n// ============================================================\n// Class and kit revisions (400-499)"
    end_idx = text.find(end_marker, body_start)
    if end_idx < 0:
        raise ValueError("Could not locate component 301 end marker in rebalance TP2")
    body = text[body_start:end_idx].strip()
    # Drop the duplicate REQUIRE_PREDICATE line since we emit it in the component header.
    body = re.sub(r"^REQUIRE_PREDICATE\s+\(GAME_IS\s+~bg2ee eet~\)\s+@9300\s*\n?", "", body)
    return rewrite_paths(body)


def render_tp2(version: str, emotion_body: str) -> str:
    lines = [
        f"BACKUP ~weidu_external/backup/{MOD_ID}~",
        f"AUTHOR ~{AUTHOR}~",
        f"VERSION ~v{version}~",
        "",
        "ALWAYS",
        f"  OUTER_SPRINT cbmo_data_root ~{MOD_ID}/data/progression~",
        f"  INCLUDE ~{MOD_ID}/lib/cbm_overwrite.tpa~",
        f"  INCLUDE ~{MOD_ID}/lib/emotion_hope_courage.tpa~",
        f"  INCLUDE ~{MOD_ID}/lib/physical_resistance.tpa~",
        f"  INCLUDE ~{MOD_ID}/lib/potion_uniqueness.tpa~",
        "",
        "  DEFINE_ACTION_FUNCTION cbr_setup_spell",
        "    STR_VAR symbol = ~~",
        "    RET resref",
        "  BEGIN",
        "    OUTER_SPRINT resref ~~",
        "    OUTER_SET cbr_setup_id = IDS_OF_SYMBOL (~spell~ ~%symbol%~)",
        "    ACTION_IF (cbr_setup_id >= 1000 AND cbr_setup_id < 5000) BEGIN",
        "      OUTER_SET cbr_setup_type = cbr_setup_id / 1000",
        "      OUTER_SET cbr_setup_slot = cbr_setup_id MODULO 1000",
        "      OUTER_SPRINT cbr_setup_prefix ~SPPR~",
        "      ACTION_IF cbr_setup_type = 2 BEGIN OUTER_SPRINT cbr_setup_prefix ~SPWI~ END",
        "      ACTION_IF cbr_setup_type = 3 BEGIN OUTER_SPRINT cbr_setup_prefix ~SPIN~ END",
        "      ACTION_IF cbr_setup_type = 4 BEGIN OUTER_SPRINT cbr_setup_prefix ~SPCL~ END",
        "      OUTER_SPRINT cbr_setup_digits ~%cbr_setup_slot%~",
        "      ACTION_IF cbr_setup_slot < 100 BEGIN OUTER_SPRINT cbr_setup_digits ~0%cbr_setup_digits%~ END",
        "      ACTION_IF cbr_setup_slot < 10 BEGIN OUTER_SPRINT cbr_setup_digits ~0%cbr_setup_digits%~ END",
        "      OUTER_SPRINT resref ~%cbr_setup_prefix%%cbr_setup_digits%~",
        "    END",
        "  END",
        "",
        "  DEFINE_ACTION_FUNCTION cbr_setup_stage",
        "    STR_VAR file = ~~",
        "  BEGIN",
        "    OUTER_SPRINT file EVALUATE_BUFFER ~%file%~",
        "    ACTION_IF FILE_EXISTS_IN_GAME ~%file%~ BEGIN",
        "      COPY_EXISTING ~%file%~ ~override/%file%~",
        "    END ELSE BEGIN PRINT ~CCM: optional target %file% is absent; continuing.~ END",
        "  END",
        "",
        "  <<<<<<<< .../ccm-empty.ids",
        "IDS V1.0",
        ">>>>>>>>",
        "",
        "  DEFINE_ACTION_FUNCTION cbr_setup_ids",
        "    STR_VAR file = ~~",
        "  BEGIN",
        "    OUTER_SPRINT file EVALUATE_BUFFER ~%file%~",
        "    ACTION_IF FILE_EXISTS ~override/%file%~ BEGIN",
        "      // Already available to file-backed writers.",
        "    END ELSE ACTION_IF FILE_EXISTS_IN_GAME ~%file%~ BEGIN",
        "      COPY_EXISTING ~%file%~ ~override/%file%~",
        "    END ELSE BEGIN",
        "      COPY ~.../ccm-empty.ids~ ~override/%file%~",
        "    END",
        "  END",
        "END // ALWAYS",
        "",
        f"AUTO_TRA ~{MOD_ID}/languages/%s~",
        f"LANGUAGE ~English~ ~english~ ~{MOD_ID}/languages/english/setup.tra~",
        "",
        "// ============================================================",
        "// Group 1: Live EEex Menu & Runtime Rules (100-199)",
        "// ============================================================",
        "",
        "BEGIN @370 DESIGNATED 100 GROUP @50001 LABEL ~ccm_challenge_runtime~",
        "REQUIRE_PREDICATE (GAME_IS ~bgee bg2ee eet~) @9380",
        "REQUIRE_PREDICATE (FILE_EXISTS_IN_GAME ~M___EEex.lua~) @9381",
        "FORBID_COMPONENT ~setup-chriz-bg-rebalance.tp2~ ~370~ @50040",
        f"INCLUDE ~{MOD_ID}/lib/challenge_mode_runtime.tpa~",
        "LAF cbr_install_challenge_mode_runtime END",
        "PRINT @9382",
        "",
        "BEGIN @372 DESIGNATED 110 GROUP @50001 LABEL ~ccm_combat_exit_locks~",
        "REQUIRE_PREDICATE (GAME_IS ~bgee bg2ee eet~) @9392",
        "REQUIRE_PREDICATE (FILE_EXISTS_IN_GAME ~M___EEex.lua~) @9393",
        "FORBID_COMPONENT ~setup-chriz-bg-rebalance.tp2~ ~372~ @50041",
        f"INCLUDE ~{MOD_ID}/lib/challenge_combat_locks.tpa~",
        "LAF cbr_install_challenge_combat_locks END",
        "PRINT @9394",
        "",
        "BEGIN @696 DESIGNATED 120 GROUP @50001 LABEL ~ccm_no_combat_quickloot~",
        "REQUIRE_PREDICATE (GAME_IS ~bgee bg2ee eet iwdee~) @50031",
        "REQUIRE_PREDICATE (FILE_EXISTS_IN_GAME ~M___EEex.lua~) @50030",
        "FORBID_COMPONENT ~setup-chriz-bg-modpack.tp2~ ~696~ @50042",
        f"INCLUDE ~{MOD_ID}/lib/cbm_no_combat_quickloot.tpa~",
        "",
        "BEGIN @710 DESIGNATED 130 GROUP @50001 LABEL ~ccm_once_per_spell_learn_xp~",
        "REQUIRE_PREDICATE (GAME_IS ~bgee bg2ee eet iwdee~) @50031",
        "REQUIRE_PREDICATE (FILE_EXISTS_IN_GAME ~M___EEex.lua~) @50030",
        "FORBID_COMPONENT ~setup-chriz-bg-modpack.tp2~ ~710~ @50043",
        f"INCLUDE ~{MOD_ID}/lib/cbm_once_per_spell_learn_xp.tpa~",
        "",
        "BEGIN @701 DESIGNATED 140 GROUP @50001 LABEL ~ccm_store_vigilance_and_fence~",
        "REQUIRE_PREDICATE (GAME_IS ~bgee bg2ee eet iwdee~) @50031",
        "REQUIRE_PREDICATE (FILE_EXISTS_IN_GAME ~M___EEex.lua~) @50030",
        "FORBID_COMPONENT ~setup-chriz-bg-modpack.tp2~ ~701~ @50044",
        f"INCLUDE ~{MOD_ID}/lib/cbm_store_vigilance.tpa~",
        "",
        "BEGIN @310 DESIGNATED 150 GROUP @50001 LABEL ~ccm_party_physical_res_cap~",
        "REQUIRE_PREDICATE (GAME_IS ~bg2ee eet~) @9315",
        "REQUIRE_PREDICATE (FILE_EXISTS_IN_GAME ~M___EEex.lua~) @9316",
        "FORBID_COMPONENT ~setup-chriz-bg-rebalance.tp2~ ~310~ @50045",
        "LAF cbr_setup_ids STR_VAR file = ~SPLSTATE.IDS~ END",
        "LAF cbr_apply_physical_resistance RET cbr_res_installed = installed END",
        "ACTION_IF cbr_res_installed BEGIN PRINT @9318 END",
        "",
        "BEGIN @50020 DESIGNATED 160 SUBCOMPONENT @50016 GROUP @50001 LABEL ~ccm_chapter_xp_caps_eet~",
        "REQUIRE_PREDICATE (GAME_IS ~eet~) @1650",
        "REQUIRE_PREDICATE (FILE_EXISTS ~override/M___EEex.lua~ AND FILE_EXISTS ~InfinityLoader.db~",
        "  AND FILE_EXISTS ~Baldur.exe~ AND FILE_EXISTS ~EEex.dll~ AND FILE_EXISTS ~LuaBindings.dll~",
        "  AND FILE_EXISTS ~LuaProvider.dll~ AND FILE_EXISTS ~InfinityLoaderDLL.dll~) @1651",
        "FORBID_COMPONENT ~setup-chriz-bg-modpack.tp2~ ~650~ @50046",
        "FORBID_COMPONENT ~setup-chriz-bg-modpack.tp2~ ~651~ @50046",
        "FORBID_COMPONENT ~setup-chriz-bg-modpack.tp2~ ~652~ @50046",
        f"INCLUDE ~{MOD_ID}/lib/cbm_campaign_xp.tpa~",
        f"INCLUDE ~{MOD_ID}/lib/cbm_chapter_xp_caps.tpa~",
        "",
        "BEGIN @50021 DESIGNATED 161 SUBCOMPONENT @50016 GROUP @50001 LABEL ~ccm_campaign_xp_caps_eet~",
        "REQUIRE_PREDICATE (GAME_IS ~eet~) @1650",
        "REQUIRE_PREDICATE (FILE_EXISTS ~override/M___EEex.lua~ AND FILE_EXISTS ~InfinityLoader.db~",
        "  AND FILE_EXISTS ~Baldur.exe~ AND FILE_EXISTS ~EEex.dll~ AND FILE_EXISTS ~LuaBindings.dll~",
        "  AND FILE_EXISTS ~LuaProvider.dll~ AND FILE_EXISTS ~InfinityLoaderDLL.dll~) @1651",
        "FORBID_COMPONENT ~setup-chriz-bg-modpack.tp2~ ~650~ @50046",
        "FORBID_COMPONENT ~setup-chriz-bg-modpack.tp2~ ~651~ @50046",
        "FORBID_COMPONENT ~setup-chriz-bg-modpack.tp2~ ~652~ @50046",
        f"INCLUDE ~{MOD_ID}/lib/cbm_campaign_xp.tpa~",
        f"COPY ~{MOD_ID}/campaign-xp/cbmbksoa.lua~ ~override/CBMBKCFG.lua~",
        "PRINT @1655",
        "",
        "// ============================================================",
        "// Group 2: Wands, Scrolls, Potions & Ammunition (200-299)",
        "// ============================================================",
        "",
        "BEGIN @225 DESIGNATED 200 GROUP @50002 LABEL ~ccm_wand_rebalance~",
        "REQUIRE_PREDICATE (GAME_IS ~bgee bg2ee eet~) @9225",
        "FORBID_COMPONENT ~setup-chriz-bg-rebalance.tp2~ ~225~ @50050",
        f"INCLUDE ~{MOD_ID}/lib/wand_rebalance.tpa~",
        "LAF cbr_install_wand_rebalance END",
        "",
        "BEGIN @226 DESIGNATED 210 GROUP @50002 LABEL ~ccm_magic_protection_rebalance~",
        "REQUIRE_PREDICATE (GAME_IS ~bgee bg2ee eet~) @9227",
        "FORBID_COMPONENT ~setup-chriz-bg-rebalance.tp2~ ~226~ @50051",
        f"INCLUDE ~{MOD_ID}/lib/magic_potions_and_scrolls.tpa~",
        "LAF cbr_install_magic_potions_and_scrolls END",
        "PRINT @9228",
        "",
        "BEGIN @227 DESIGNATED 220 GROUP @50002 LABEL ~ccm_protection_from_undead_3stage~",
        "REQUIRE_PREDICATE (GAME_IS ~bgee bg2ee eet~) @9229",
        "FORBID_COMPONENT ~setup-chriz-bg-rebalance.tp2~ ~227~ @50052",
        f"INCLUDE ~{MOD_ID}/lib/protection_from_undead.tpa~",
        "LAF cbr_install_protection_from_undead END",
        "PRINT @9230",
        "",
        "BEGIN @371 DESIGNATED 230 GROUP @50002 LABEL ~ccm_arrow_rebalance_scarcity~",
        "REQUIRE_PREDICATE (GAME_IS ~bgee bg2ee eet~) @9390",
        "FORBID_COMPONENT ~setup-chriz-bg-rebalance.tp2~ ~371~ @50053",
        f"INCLUDE ~{MOD_ID}/lib/challenge_arrows_scarcity.tpa~",
        "LAF cbr_install_challenge_arrows_scarcity END",
        "PRINT @9391",
        "",
        "BEGIN @229 DESIGNATED 240 GROUP @50002 LABEL ~ccm_grenade_blast_items~",
        "REQUIRE_PREDICATE (GAME_IS ~bgee bg2ee eet~) @9233",
        "FORBID_COMPONENT ~setup-chriz-bg-rebalance.tp2~ ~229~ @50054",
        f"INCLUDE ~{MOD_ID}/lib/grenade_potions_and_blast_items.tpa~",
        "LAF cbr_install_grenade_potions_and_blast_items END",
        "PRINT @9234",
        "",
        "BEGIN @330 DESIGNATED 250 SUBCOMPONENT @1330 GROUP @50002 LABEL ~ccm_potion_uniqueness_strict~",
        "REQUIRE_PREDICATE (GAME_IS ~bg2ee eet~) @9330",
        "FORBID_COMPONENT ~setup-chriz-bg-rebalance.tp2~ ~330~ @50055",
        "FORBID_COMPONENT ~setup-chriz-bg-rebalance.tp2~ ~331~ @50055",
        "LAF cbr_install_potion_uniqueness INT_VAR potions = 1 END",
        "",
        "BEGIN @331 DESIGNATED 251 SUBCOMPONENT @1330 GROUP @50002 LABEL ~ccm_potion_uniqueness_standard~",
        "REQUIRE_PREDICATE (GAME_IS ~bg2ee eet~) @9330",
        "FORBID_COMPONENT ~setup-chriz-bg-rebalance.tp2~ ~330~ @50055",
        "FORBID_COMPONENT ~setup-chriz-bg-rebalance.tp2~ ~331~ @50055",
        "LAF cbr_install_potion_uniqueness INT_VAR potions = 1 genius_exempt = 1 END",
        "",
        "// ============================================================",
        "// Group 3: Spells, Transformations & Campaign Rules (300-399)",
        "// ============================================================",
        "",
        "BEGIN @221 DESIGNATED 300 GROUP @50003 LABEL ~ccm_improved_haste_item_wish_parity~",
        "REQUIRE_PREDICATE (GAME_IS ~bg2ee eet~) @9223",
        "FORBID_COMPONENT ~setup-chriz-bg-rebalance.tp2~ ~221~ @50060",
        f"INCLUDE ~{MOD_ID}/lib/wish_and_items_improved_haste.tpa~",
        "LAF cbr_apply_wish_and_items_improved_haste END",
        "",
        "BEGIN @228 DESIGNATED 310 GROUP @50003 LABEL ~ccm_slayer_ravager_burnout~",
        "REQUIRE_PREDICATE (GAME_IS ~bg2ee eet~) @9231",
        "FORBID_COMPONENT ~setup-chriz-bg-rebalance.tp2~ ~228~ @50061",
        f"INCLUDE ~{MOD_ID}/lib/slayer_ravager_rebalance.tpa~",
        "LAF cbr_install_slayer_ravager_rebalance END",
        "PRINT @9232",
        "",
        "BEGIN @301 DESIGNATED 320 GROUP @50003 LABEL ~ccm_emotion_exclusivity~",
        "REQUIRE_PREDICATE (GAME_IS ~bg2ee eet~) @9300",
        "FORBID_COMPONENT ~setup-chriz-bg-rebalance.tp2~ ~301~ @50062",
        emotion_body,
        "",
        "BEGIN @680 DESIGNATED 330 GROUP @50003 LABEL ~ccm_eet_campaign_boundary_locks~",
        "REQUIRE_PREDICATE (GAME_IS ~eet~) @6801",
        "FORBID_COMPONENT ~setup-chriz-bg-modpack.tp2~ ~680~ @50063",
        f"INCLUDE ~{MOD_ID}/lib/cbm_eet_world_progression.tpa~",
        "LAF cbm_eet_world_progression_install END",
        "",
        "BEGIN @235 DESIGNATED 340 GROUP @50003 LABEL ~ccm_baeloth_legal_sorcerer~",
        "REQUIRE_PREDICATE (GAME_IS ~bgee bg2ee eet~) @1235",
        "FORBID_COMPONENT ~setup-chriz-bg-modpack.tp2~ ~235~ @50064",
        f"INCLUDE ~{MOD_ID}/lib/cbm_collection_defaults.tpa~",
        f"INCLUDE ~{MOD_ID}/lib/cbm_baeloth_spellbook.tpa~",
        "LAF cbm_baeloth_install END",
        "",
    ]
    return "\n".join(lines)


def render_ini(version: str) -> str:
    return "\n".join([
        "[Metadata]",
        "Name = Chriz Challenge Mode",
        "Author = Christopher Hermann",
        f"Description = Standalone Challenge Mode ruleset (v{version}) extracted from chriz-bg-rebalance and chriz-bg-modpack. Includes the 15-switch live EEex Challenge Mode menu with run-purity tracking and untainted-run confirmation dialog, plus anti-cheese combat, item, spell, economy, and progression rules. Works standalone without the Chriz Easy BG installer or BGSE AI.",
        f"Readme = {HOMEPAGE}",
        f"Homepage = {HOMEPAGE}",
        f"Download = {REPO_URL}",
        "LabelType = GloballyUnique",
        "Before = EET_end, generalized_biffing",
        "After = EET, eefixpack, EEex, cdtweaks, klature, spell_rev, chriz-bg-magic, stratagems, ascension",
        "",
    ])


def render_readme(version: str) -> str:
    rows = "\n".join(
        f"| `{c.designated}` | `{c.label}` | {c.group} | {c.games} | {c.eeex} |"
        for c in COMPONENTS
    )
    return "\n".join([
        f"# Chriz Challenge Mode (v{version})",
        "",
        "Standalone, WeiDU-packaged ruleset from the ChrizFader Baldur's Gate runs — usable directly in custom **BG:EE**, **SoD**, **BG2:EE**, **EET**, and **IWD:EE** installs (including **BIO / Born2BSalty's Infinity Orchestrator**) without requiring the Chriz Easy BG installer or BGSE AI.",
        "",
        f"Full player-friendly rule explanations: <{HOMEPAGE}>",
        "",
        "## Live In-Game Challenge Menu (15 Switches)",
        "",
        "Install component `100` (`ccm_challenge_runtime`) with EEex, then open **Options -> EEex Options -> Challenge Mode** in-game at any time:",
        "- **12 core purity switches** (auto-synced across installed Challenge components, including Combat Quick Loot, Once-per-Spell Scribing XP, Chapter XP Caps, Merchant Vigilance, and the 90% Physical Resistance Cap).",
        "- **3 optional non-tainting switches** (block wands, strict Time Stop damage lock, dungeon pursuit).",
        "- **Run-purity confirmation prompt:** turning off any core switch on an untainted save opens an *\"Are you sure?\"* modal before marking the save customized.",
        "",
        "## Components",
        "",
        "| ID | Label | Group | Games | EEex |",
        "|---:|---|---|---|---|",
        rows,
        "",
        "## Install Order & Conflicts",
        "",
        "- Install **after**: `EET`, `eefixpack`, `EEex`, `cdtweaks`, `klature`, `spell_rev`, `chriz-bg-magic`, `stratagems`, `ascension`.",
        "- Install **before**: `EET_end`, `generalized_biffing`.",
        "- Every component carries a `FORBID_COMPONENT` guard against the matching component inside `setup-chriz-bg-rebalance.tp2` / `setup-chriz-bg-modpack.tp2` so players cannot accidentally install both copies.",
        "- Zero interactive `READLN` prompts; fully unattended for mod managers and automated installs.",
        "",
    ])


def write_sha256_sidecar(archive_path: Path) -> Path:
    digest = hashlib.sha256(archive_path.read_bytes()).hexdigest().lower()
    sidecar = archive_path.with_name(f"{archive_path.name}.sha256")
    sidecar.write_bytes(f"{digest}  {archive_path.name}\n".encode("utf-8"))
    return sidecar


def create_reproducible_zip(stage_root: Path, zip_path: Path) -> None:
    tp2_file = stage_root / TP2_NAME
    mod_dir = stage_root / MOD_ID
    files_to_pack: list[Path] = [tp2_file]
    for extra_name in ("LICENSE", "WEIDU-LICENSE.txt", "README.md", f"setup-{MOD_ID}.exe"):
        extra = stage_root / extra_name
        if extra.is_file():
            files_to_pack.append(extra)
    files_to_pack.extend(sorted(p for p in mod_dir.rglob("*") if p.is_file()))
    files_to_pack.sort(key=lambda p: p.relative_to(stage_root).as_posix())

    if zip_path.exists():
        zip_path.unlink()
    with zipfile.ZipFile(zip_path, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as zf:
        for path in files_to_pack:
            arcname = path.relative_to(stage_root).as_posix()
            info = zipfile.ZipInfo(arcname, date_time=(2026, 1, 1, 0, 0, 0))
            info.compress_type = zipfile.ZIP_DEFLATED
            info.external_attr = 0o644 << 16
            zf.writestr(info, path.read_bytes())


def build_package(rebalance_dir: Path, modpack_dir: Path, out_dir: Path, version: str) -> dict[str, Path]:
    out_dir.mkdir(parents=True, exist_ok=True)
    mod_out = out_dir / MOD_ID
    if mod_out.exists():
        shutil.rmtree(mod_out)
    tp2_out = out_dir / TP2_NAME
    if tp2_out.exists():
        tp2_out.unlink()

    # 1. Stage rebalance libs, luas, and emotion_iwdee assets
    reb_root = rebalance_dir / "chriz-bg-rebalance"
    for name in REB_LIBS:
        copy_text_rewritten(reb_root / "lib" / name, mod_out / "lib" / name)
    for name in REB_RUNTIME_FILES:
        copy_text_rewritten(reb_root / "lua" / name, mod_out / "lua" / name)
    emotion_src = reb_root / "resources" / "emotion_iwdee"
    for item in sorted(emotion_src.iterdir()):
        if item.is_file() and item.name.lower() != "readme.md":
            copy_binary(item, mod_out / "resources" / "emotion_iwdee" / item.name)

    # 2. Stage modpack libs, data, scripts, campaign-xp runtime & native DLLs
    mod_root = modpack_dir / "chriz-bg-modpack"
    for name in MOD_LIBS:
        copy_text_rewritten(mod_root / "lib" / name, mod_out / "lib" / name)
    for rel in MOD_SINGLE_FILES:
        copy_text_rewritten(mod_root / rel, mod_out / rel)
    native_src = mod_root / "campaign-xp" / "native"
    for dll in sorted(native_src.glob("*.dll")):
        copy_binary(dll, mod_out / "campaign-xp" / "native" / dll.name)
    runtime_src = mod_root / "campaign-xp" / "runtime"
    for lua_file in sorted(runtime_src.rglob("*.lua")):
        rel = lua_file.relative_to(runtime_src)
        copy_text_rewritten(lua_file, mod_out / "campaign-xp" / "runtime" / rel)

    # 3. Build merged English setup.tra (no collisions)
    reb_tra_all = parse_tra_entries((reb_root / "languages" / "english" / "setup.tra").read_text(encoding="utf-8"))
    mod_tra_all = parse_tra_entries((mod_root / "languages" / "english" / "setup.tra").read_text(encoding="utf-8"))
    overlap = set(REB_TRA_IDS) & set(MOD_TRA_IDS)
    if overlap:
        raise ValueError(f"TRA ID collision detected: {sorted(overlap)}")

    tra_lines: list[str] = [
        f"// Auto-generated English TRA for {MOD_ID} v{version}",
        "// --- Rebalance entries ---",
    ]
    for tid in REB_TRA_IDS:
        if tid not in reb_tra_all:
            raise KeyError(f"Missing rebalance TRA @{tid}")
        tra_lines.append(f"@{tid} = {reb_tra_all[tid].replace(chr(13) + chr(10), chr(10))}")
    tra_lines.append("")
    tra_lines.append("// --- Modpack entries ---")
    for tid in MOD_TRA_IDS:
        if tid not in mod_tra_all:
            raise KeyError(f"Missing modpack TRA @{tid}")
        tra_lines.append(f"@{tid} = {mod_tra_all[tid].replace(chr(13) + chr(10), chr(10))}")
    tra_lines.append("")
    tra_lines.append("// --- Standalone entries ---")
    for tid, text in sorted(STANDALONE_TRA.items()):
        tra_lines.append(f"@{tid} = ~{text}~")
    tra_lines.append("")

    tra_out = mod_out / "languages" / "english" / "setup.tra"
    tra_out.parent.mkdir(parents=True, exist_ok=True)
    tra_out.write_bytes("\n".join(tra_lines).encode("utf-8"))

    # 4. Generate TP2, INI, README, licenses, optional setup EXE, ZIP, and SHA-256 sidecar
    emotion_body = extract_rebalance_301_body(rebalance_dir / "setup-chriz-bg-rebalance.tp2")
    tp2_out.write_bytes(render_tp2(version, emotion_body).encode("utf-8"))

    ini_out = mod_out / f"{MOD_ID}.ini"
    ini_out.write_bytes(render_ini(version).encode("utf-8"))

    readme_bytes = render_readme(version).encode("utf-8")
    readme_out = mod_out / "README.md"
    readme_out.write_bytes(readme_bytes)
    root_readme_out = out_dir / "README.md"
    root_readme_out.write_bytes(readme_bytes)

    result_paths: dict[str, Path] = {
        "tp2": tp2_out,
        "mod_dir": mod_out,
        "ini": ini_out,
        "readme": root_readme_out,
    }
    for lic_name in ("LICENSE", "WEIDU-LICENSE.txt"):
        lic_src = rebalance_dir / lic_name
        if lic_src.is_file():
            lic_dst = out_dir / lic_name
            copy_binary(lic_src, lic_dst)
            result_paths[lic_name.lower()] = lic_dst

    weidu_exe = rebalance_dir / "weidu.exe"
    if weidu_exe.is_file():
        setup_exe_dst = out_dir / f"setup-{MOD_ID}.exe"
        copy_binary(weidu_exe, setup_exe_dst)
        result_paths["setup_exe"] = setup_exe_dst

    zip_name = f"chriz-challenge-mode-v{version}.zip"
    zip_out = out_dir / zip_name
    create_reproducible_zip(out_dir, zip_out)
    sha_out = write_sha256_sidecar(zip_out)
    result_paths["zip"] = zip_out
    result_paths["sha256"] = sha_out

    return result_paths


def main(argv: Iterable[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Build standalone Chriz Challenge Mode WeiDU package")
    parser.add_argument("--rebalance-dir", type=Path, required=True, help="Path to chriz-bg-rebalance checkout")
    parser.add_argument("--modpack-dir", type=Path, required=True, help="Path to chriz-bg-modpack checkout")
    parser.add_argument("--out-dir", type=Path, required=True, help="Output directory for generated package")
    parser.add_argument("--version", default="0.1.0", help="Package version without leading v (default: 0.1.0)")
    args = parser.parse_args(list(argv) if argv is not None else None)

    result = build_package(
        rebalance_dir=args.rebalance_dir.resolve(),
        modpack_dir=args.modpack_dir.resolve(),
        out_dir=args.out_dir.resolve(),
        version=args.version.lstrip("v"),
    )
    print(f"Built {MOD_ID} v{args.version.lstrip('v')}:")
    for key, path in result.items():
        print(f"  {key}: {path}")
    return 0


if __name__ == "__main__":
    sys.exit(main())

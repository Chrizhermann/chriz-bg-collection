# Chriz Easy IWD — mod worksheet

This worksheet records Christopher's direction from 2026-09-08 through 2026-09-10 and
his mod-level selection of 2026-10-25. It does not supply executable component
decisions. Source versions and all applicable component menus must be reviewed before
the IWD recipe is frozen.

## Mod-level selection (2026-10-25)

Christopher chose from the neutral [inventory](INVENTORY.md). "On" and "off" mean
selected or unselected by default in the installer. Component menus are still to be
curated per mod.

| Decision | Mods |
|---|---|
| In, on by default | EEex; EE Fixpack; Bubb's Spell Menu Extended; BuffBot (after IWD:EE enablement); SCS; our own combat mod; Tweaks Anthology; IWD Unfinished Business; IWD Graphical Overhaul (IWDGO); companions Minerva, Karihi, Athanasios, Guldruk, Nirik, Cassia, Bethany, Dendjelion, Dusky, Hommet, Ina, L'anna, Oak-Maw, Orra, T'viy, Urchin, Vito; IWD Crossmod Banter Pack |
| In, off by default | EEex Remote Console; LeUI-IWDEE and Infinity UI++ (alternatives, so the installer offers at most one); Lava's quests Below & Below Inn, Night of the Blinking Dead, Snowytoes Hamlet, Tale of Our Lady Dreamless, Terror of the Skineater, The Rediscovery of Kuldahar, The War of Bloom and Rot, Will of the Wisps |
| In, default open | Hidden Gameplay Options |
| Later | Frostforged and The Artisan's Armory ("look at it later"); IWDEE Tweaks and Fixes (wants a closer look) |
| Out | Artisan's Kitpack and Bardic Wonders (changed from the September "if compatible"); Spell Revisions; all other inventory entries, including Kulyok's IWD NPC Project, Tipps and Geomantic Sorcerer, Talents of Faerûn, the subtledoctor and argent77 kit mods, Deities of Faerûn, Afaaq, Turald, Xikâsz, HoWMod, IWD:EE Reborn, the item mods, EEUITweaks, the lighting pack, the font pack and Premade Party Adder |
| Stream rule only | Reroll limit (at most 10 rerolls, 2 stored rolls); no installer feature |

Added later:
- Arszyk's Wonderful Decay, 2026-11-07, for the next version and not for his stream game
  ("Kannst du es noch hinzufügen für die nächste Version?"). On by default, as the other
  companions. It is a beta, and its quest also works without recruiting him.
- Klatu Tweaks and Fixes 1.7.4, component 2150 (thieves use their skills in any armor, no added
  penalties), 2026-11-09: on by default as in the BG installer ("Es ist einfach Quality of
  Life"). It runs after every mod that adds armor. His stream game got it the same day.
- Chriz Overhead Text 0.1.0, component 0 (keep spoken overhead text visible above Reveal Details
  nameplates and overhead HP labels via EEex), 2026-11-16: on by default in both installers. It
  copies only `override/M_CZOH.lua` after EEex.
- Chriz IWD Party Dialog 0.1.0, component 0 (party-wide class, kit, and race checks in world and
  quest dialogues with speaker/token handover via EEex), 2026-11-17: on by default in Chriz Easy
  IWD. It copies only `override/M_CIPDLG.lua` after EEex and keeps personal companion talks bound
  to `Player1`.
- Chriz IWD Party AI v0.1.0, component 0 (BG-style Advanced AI controls and repaired player scripts), 2026-11-29: on by default in Chriz Easy IWD after Chriz IWD Party Dialog (no EEex required).
- BG Rebalance v0.8.14 (was v0.8.13), updated 2026-11-30: selects default component 303 (Fire Shield, Salamander & Elemental Transformation insect-swarm immunity, no EEex required) followed by Round Clock (361, on by default with EEex) immediately after Chriz IWD Party AI.
- Chriz Multiplayer Fix 0.1.0, 2026-11-22: on by default in both installers. Component 0 (the
  crash fix after leaving the multiplayer lobby) always comes with the mod; component 1 (a Copy
  button per save on the Load screen, between single player and multiplayer) is on by default
  and can be turned off. Both need EEex and run directly after Chriz Overhead Text. Existing
  installations get both through the hotpatch `chriz-multiplayer-fix-0.1.0`.
- Chriz BG Modpack v0.2.0-alpha.36 (was alpha.18..alpha.34), 2026-12-20: enables mandatory RAW spell-scroll learning fix (470), default Fast Traps (690), and default Merchant Vigilance, Store Stealing & Fence Economy (701, with 6-tier immersive word readout, `Show Exact Steal Numbers` toggle & non-thief auto-hide) with EEex, default pure-WeiDU Classic Grouped Weapon Proficiencies (702), default Spell & Buff-Expiry Audio Leveling (703, WAV/PRO + optional EEex sound coalescing), default Combat & Targeting Quality of Life (704, EEex), mandatory Infinity UI++ HUD & effect bar frame throttle (705, requiring EEex + Infinity UI++ #0), default Default UI: Purist Inventory, Container/Bag & Shop Search (706, EEex, conflicts with `leui-iwdee` & `infinity-ui`), and default Container QoL: Store All + Direct Scroll, Identify & Potion Use (709, EEex), plus optional Challenge Mode combat Quick Loot disable (696), optional mutually exclusive unpaused-inventory choices (699 always / 700 combat only), and optional Challenge Mode once-per-spell scribing XP (710, EEex), off by default in Chris's Recommended; 708 stays excluded (native `M_CBMQOL.lua`), and components 136, 695, 697, and 698 stay BG-only.
- Chriz Object Pool v0.1.0, component 0, 2026-12-04: on by default in both installers with EEex; eliminates the 32,768th-game-object long-session crash / instant-death bug by recycling freed CGameObjectArray slots and ID tags via `override/M_CZOP.lua`. Runs directly after Chriz BG Modpack in IWD:EE; existing installations get it through the hotpatch `chriz-object-pool-0.1.0`.
- Chriz Summon Formations v0.1.0, component 0, 2026-12-21: on by default in both installers with EEex; UI-independent smart summon formations (Vanguard shield wall ahead of the intact party formation with Close / Standard / Wide spacing, outward-facing Protective Ring, Off, role-based frontline/ranged/caster sorting, familiar and clone rear protection, 1-key mode cycle `Left Alt+S`, optional experimental Find Traps auto-pause, and vanilla 6-slot formation unclamp) via `override/M_CZSF.lua`. Runs directly after Chriz Object Pool in IWD:EE.

Notes from the selection:
- The quest mods' compatibility with each other can be tested later; Christopher said
  it has no priority now.
- The Rediscovery of Kuldahar needs IWDGO installed first and a new game.
- Lava's downloads use per-visit tokens; automatic fetching is untested and needed for
  eleven companions and eight quests.

## Shared mods and adaptations

| Mod / family | Recorded direction | Next curation work |
|---|---|---|
| EE Fixpack | Include. | Verify the exact IWDEE core/text-update menu and supported game build. |
| EEex | Carryover candidate for the agreed feature set. | Review tiers/options and matched IWDEE build. |
| Bubb's Spell Menu | Carryover candidate for the agreed feature set. | Verify UI integration and conflicts. |
| BuffBot | Desired; source review suggests a small enablement task. | Enable/test IWDEE in its owning repo, then curate the supported release. |
| SCS | Include; additional conservative enhancements are desired for investigation. | Review IWD components and optional spell changes; audit existing coverage before designing patches. |
| Artisan's Kitpack | Desired if compatible. | Review kits, base-class changes and applicable late tweaks; omit BG companion assignments. |
| Bardic Wonders | Desired if compatible. | Review kits/songs/spells separately from BG-only content; check chosen NPCs. |
| CDTweaks | Include; re-curate components. | Compare BG choices, filter game availability, review unfamiliar IWD options. |
| Hidden Gameplay Options | Previously proposed candidate, component decisions open. | Review IWD options and any duplicates with shared UI/settings. |
| Existing Chriz patches | Investigate applicable fixes, particularly caster readiness. | Map each effect to an owning mod and verify the defect/need on IWDEE. |
| Other BG-list gameplay/UI mods | Inventory and assess individually. | Do not assume compatibility or include them merely because they were installed in BG. |
| New NPC/quest/item mods | Intake and curation desired; individual choices vary. | Use [the additions worksheet](ADDITIONAL-MODS.md). |

## Explicit omissions and deferrals

| Mod / family | Recorded direction |
|---|---|
| Spell Revisions | Omit; retain variety and enable a comparison with IWD's spell system. |
| Item Randomiser | Omit. |
| EET / EET_end / SoD and BG campaign content | Omit from IWD; game-specific stages remain available to BG. |
| BG NPC mods and BG companion kit assignments | Omit; choose IWD companions separately. |
| Frostforged | Deferred from the initial proposal because balance is a concern; no balance verdict established. |

DLC Merger is a conditional shared preparation tool, not a blanket omission or mandatory
IWD component. Decide from the supported source layout and exact archive requirements.

## First review batches

1. Source/build compatibility, EE Fixpack and EEex prerequisites.
2. SCS baseline: AI, optional spell changes, difficulty and prebuff behavior.
3. CDTweaks: convenience/cosmetics, then native rules/progression and IWD-specific options.
4. Artisan's/Bardic gameplay choices and supported UI/buff automation.
5. Additional NPCs, crossmod content and any selected quest/item candidates.
6. Proposed Chriz fixes/enhancements, independently from baseline mod selections.

The sequence is a workflow suggestion, not a change to existing curation. New discoveries
can add follow-ups without reopening decisions the user has already settled.

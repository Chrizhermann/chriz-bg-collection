# CHRIZ-BG-MODPACK — components

Refreshed for the October 7 target **v0.2.0-alpha.9**, retaining the choices
approved in the [September 16 candidate](../../alpha16-candidate-2026-09-16.md).
Rows `237`, `238`, `650`, `651` and `660` and the reworked `430` came with
**v0.2.0-alpha.11** (October 13 intake, see
[next batch intake](../../plans/2026-10-13-next-batch-intake.md)). **v0.2.0-alpha.12**
(2026-10-14) added the companion stat rows `230`–`234`. **v0.2.0-alpha.13**
(2026-10-20) added EET join XP `239`, Dorn's ambush fix `135`, the party AI fix `460` and
chapter XP caps `652`, and made campaign XP banking `650`/`651` work. **v0.2.0-alpha.14**
(published 2026-10-26) keeps scrolls `430` on for the whole session and stops `650` from
losing script variables; it adds and removes no component. With the alpha.14 pin the
collection also offers `135`, `460` and `652` (see below). The recipe now pins
**v0.2.0-alpha.15** (published 2026-11-03), which adds only Marek's Boomerang Dagger `670`,
a default for 0.1.1 (see below).
The recipe now pins **v0.2.0-alpha.16** (published 2026-11-08, annotated tag on public-main
squash commit `ee82f6b` of Modpack PR #19, built by the tagged release workflow). It keeps the
same components, order and Recommended choices. Every component writes the result it decides
regardless of edited game values, another mod's version or missing owned pieces; the bundled XP
table is copied by its tracked name `xplevel.2da`, so a case-sensitive WeiDU finds it. Fresh
source/package evidence is
`manifest/evidence/release-intake-20261108-chriz-bg-modpack-chriz-easy-bg.toml`, not a WeiDU
installation or gameplay acceptance.
The recipe now pins **v0.2.0-alpha.17** (published 2026-11-22, annotated tag on public-main
commit `5d93338` of Modpack PRs #20 and #21, built by the tagged release workflow). It adds
component `680` (EET story-consistent campaign boundaries and SoD backtracking fixes; optional,
on only with Challenge Mode)
after `670` and before `650` while keeping every earlier component and choice. Fresh source/package
evidence is `manifest/evidence/release-intake-20261122-chriz-bg-modpack-chriz-easy-bg.toml`,
not a full collection WeiDU installation or gameplay acceptance.
The recipe now pins **v0.2.0-alpha.18** (published 2026-11-22 21:13 UTC, annotated tag on public-main
commit `533913c` of Modpack PRs #24 and #25, built by the tagged release workflow). It adds
default component `470` (RAW specialist spell-scroll learning fix, requiring EEex) after `460`
in both Chriz Easy BG and Chriz Easy IWD (`470` is the sole Modpack component in IWD). Modpack
alpha.18 also ships component `690` (`cbm_fast_traps`, integrated in Modpack PR #23 with its
typed-write fix in PR #25), which remains unoffered and off in both installers until explicitly
approved. Fresh source/package evidence is
`manifest/evidence/release-intake-20261123-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml`,
not a combined collection WeiDU installation or full campaign gameplay.
The recipe now pins **v0.2.0-alpha.19** (published 2026-11-26 15:26 UTC, annotated tag on public-main
commit `6e6b364` of Modpack PR #26, built by the tagged release workflow). It adds default component
`695` (`cbm_bg1_early_party_xp`, BG1 early-party XP boost, requiring EEex) after `680` in Chriz
Easy BG only and omits it in Chriz Easy IWD (`470` stays the sole Modpack component in IWD; `690`
stays unoffered and off in both installers). Fresh source/package evidence is
`manifest/evidence/release-intake-20261127-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml`,
not a combined collection WeiDU installation or full campaign gameplay.
The recipe now pins **v0.2.0-alpha.21** (published 2026-11-26 22:16 UTC, annotated tag on public-main
commit `4e14389` of Modpack PR #29, built by the tagged release workflow, following `v0.2.0-alpha.20`
commit `099aaf4` of Modpack PR #28). In Chriz Easy BG only, it adds **optional** Challenge Mode
component `696` (`cbm_no_combat_quickloot`, disable Quick Loot during combat, requiring EEex and
off in Chris's Recommended) and **default** components `697` (`cbm_watchers_keep_teleporters`,
Watcher's Keep instant teleporters) and `698` (`cbm_area_effects_clear_on_leave`, clear lingering
room effects on leaving an area or hazard room, requiring EEex) after `695`; Chriz Easy IWD omits
all three (`470` stays the sole Modpack component in IWD; `690` stays unoffered and off in both
installers). Fresh source/package evidence is
`manifest/evidence/release-intake-20261127-chriz-bg-modpack-v0.2.0-alpha.21-chriz-easy-bg-chriz-easy-iwd.toml`,
not a combined collection WeiDU installation or full campaign gameplay.
The recipe now pins **v0.2.0-alpha.23** (tag commit `0cfb41c` of Modpack PR #31, following `v0.2.0-alpha.22` commit `283e59e` of Modpack PR #30). In Chriz Easy BG, it adds default component `136` (`cbm_rasaad_gamaz_guard`, keeps Gamaz's forced Rasaad interactions in his BG1 quest areas) after `135` and enables default EEex component `690` (`cbm_fast_traps`, Fast Traps ~1s checks) after `680`. In Chriz Easy IWD, it also enables default EEex component `690` and exposes optional Challenge Mode component `696` (`cbm_no_combat_quickloot`, disable Quick Loot during combat, off by default in Chris's Recommended) alongside mandatory `470` and optional mutually exclusive `699`/`700` (`695`, `697`, `698`, and `136` stay BG-only). Fresh source/package evidence is `manifest/evidence/release-intake-20261129-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml`, not a combined collection WeiDU installation or full campaign gameplay.
The recipe now pins **v0.2.0-alpha.25** (published 2026-12-01, annotated tag on public-main commit `40a9a19` of Modpack PR #33, following `v0.2.0-alpha.24` commit `71f945f` of Modpack PR #32). In both Chriz Easy BG (`chriz-bg-modpack-scrolls-bg2` after `430`) and Chriz Easy IWD (`chriz-bg-modpack-main` after `701`), it adds **default** pure-WeiDU component `702` (`cbm_grouped_proficiencies`, Classic Grouped Weapon Proficiencies: 9 weapon groups and 4 fighting styles) while preserving all earlier choices. Fresh source/package evidence is `manifest/evidence/release-intake-20261201-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml`, not a combined collection WeiDU installation or full campaign gameplay.
The recipe now pins **v0.2.0-alpha.26** (published 2026-12-01 14:40 UTC, tag on public-main commit `b667a52` of Modpack PR #34). It keeps the same component IDs, order, and selections across both Chriz Easy BG and Chriz Easy IWD, and updates BG-only component `640` (`cbm_legacy_ui_strings.tpa`) to use a two-way `getUiString` <-> `_G.t` translation bridge so Dragonspear UI++ `22.01.3` lazy-loads `UIStrings` cleanly on EET `2.7.3.0`. Fresh source/package evidence is `manifest/evidence/release-intake-20261202-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml`, not a combined collection WeiDU installation or full campaign gameplay.
The recipe now pins **v0.2.0-alpha.27** (published 2026-12-02, tag on public-main commit `2ae8c61` of Modpack PR #35). In both Chriz Easy BG (`chriz-bg-modpack-scrolls-bg2` after `702`) and Chriz Easy IWD (`chriz-bg-modpack-main` after `702`), it adds **default** component `703` (`cbm_spell_audio_leveling`, Spell & Buff-Expiry Audio Leveling: silent Grease/Web/Entangle area loops, updated `GREASE.PRO`/`WEB.PRO`, 18 peak-leveled clipping WAVs, and optional EEex `M_CBMSND.lua` + `CBMSND.db` sound & Rest/Travel buff-expiry coalescing) while preserving all earlier choices. Fresh source/package evidence is `manifest/evidence/release-intake-20261202-chriz-bg-modpack-v0.2.0-alpha.27-chriz-easy-bg-chriz-easy-iwd.toml`, not a combined collection WeiDU installation or full campaign gameplay.
The recipe now pins **v0.2.0-alpha.28** (published 2026-12-01 / 2026-12-02 UTC, tag on public-main commit `174f071` of Modpack PR #36). In both Chriz Easy BG (`chriz-bg-modpack-scrolls-bg2` after `703`) and Chriz Easy IWD (`chriz-bg-modpack-main` after `703`), it adds **default** EEex component `704` (`cbm_combat_targeting_qol`, Combat & Targeting Quality of Life: ranged & summoned weapon depletion safety, manual Quick Weapon target retention, cancelled item/wand/scroll/potion round refund, and true `4:3` isometric ground-space cone hit checks & smooth 2° cursor-aimed AoE templates) while preserving all earlier choices. Fresh source/package evidence is `manifest/evidence/release-intake-20261202-chriz-bg-modpack-v0.2.0-alpha.28-chriz-easy-bg-chriz-easy-iwd.toml`, not a combined collection WeiDU installation or full campaign gameplay.
The recipe now pins **v0.2.0-alpha.29** (published 2026-12-05 22:03 UTC, annotated tag on public-main commit `363eafc` of Modpack PR #37). It keeps the exact same component IDs, order, and Recommended choices across both Chriz Easy BG and Chriz Easy IWD, and fixes BG-only Challenge Mode Campaign XP Banking (`650`/`652`) `.CHR` character export/import reconciliation in the Candlekeep Prologue (`CHAPTER == 0`) with backward-compatible save healing on load (`bank_runtime.lua` + `R.ManualOwnership` paused unmarshal promotion). Fresh source/package evidence is `manifest/evidence/release-intake-20261206-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml`, not a combined collection WeiDU installation or full campaign gameplay.
The recipe now pins **v0.2.0-alpha.30** (published 2026-12-09 00:35 UTC, tag on public-main commit `5c7cdd8` of Modpack PR #38). In both Chriz Easy BG (`chriz-bg-modpack-scrolls-bg2` after `704`) and Chriz Easy IWD (`chriz-bg-modpack-main` after `704`), it adds **mandatory** EEex + Infinity UI++ component `705` (`cbm_infinity_ui_frame_throttle`, throttles Infinity UI++ per-frame EEex HUD effect-bar and NPC-bar scans and fixes the lingering script-ID leak across loads; stays unselected in Chris's Recommended because Infinity UI++ is optional and off), fixes the `CZSTL_Tab` -> `CBRCHM_Tab` `EEex_Options` desktop crash and translation loss (`701` `CZSTL.lua`), eliminates 15 Hz idle combat/enemy scans (`696` `m_czql.lua`), throttles `698` room-effect scans (`m_czrmfx.lua`), and adds O(1) fast exits to `610`/`611` utility XP handlers (`CBMUtilityXP`/`CBMStoryXP`). Fresh source/package evidence is `manifest/evidence/release-intake-20261209-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml`, not a combined collection WeiDU installation or full campaign gameplay.
The recipe now pins **v0.2.0-alpha.31** (published 2026-12-09, annotated tag on public-main commit `8dee3f4` of Modpack PR #39). Keeping the exact same component IDs, order, and selections across both Chriz Easy BG and Chriz Easy IWD, it replaces the plain grey `STORE_CHOOSER` shop badge on the default UI with an engraved `CZSTL_TierBadge` above `DONE` and a 2-line `CZSTL_StatusWell` right of the 4 store-mode buttons (skipping custom UIs whose `STORE_CHOOSER` geometry differs, pending community feedback) and replaces the narrow caught dialog with a wide native `GUIERR6` `CZSTL_CAUGHT` prompt (`Pay <N> Gold`, `Refuse (-<N> Reputation)`, single `Step Back` fallback on minor slip, full English `Gold`/`Reputation` copy without shorthand, stack counts stripped, and `UpdateBuySellPanel()` called before opening the modal). Fresh source/package evidence is `manifest/evidence/release-intake-20261210-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml`, not a combined collection WeiDU installation or full campaign gameplay.
The recipe now pins **v0.2.0-alpha.32** (published 2026-12-10 12:16 UTC, annotated tag on public-main commit `954463a` of Modpack PR #40). In both Chriz Easy BG (`chriz-bg-modpack-scrolls-bg2` after `705`) and Chriz Easy IWD (`chriz-bg-modpack-main` after `705`), it adds **default** EEex component `706` (`cbm_default_ui_search`, Default UI: Purist Inventory, Container/Bag & Shop Search — dark carved-stone `Ctrl+F` and toggle-icon search bars on default `INVENTORY`, `ITEM_DESCRIPTION`, and `STORE_BUYSELL`, with live matched-slot highlighting, companion badges, and closed holding-container badges; conflicts with Lefreut's Enhanced UI, Infinity UI++, and Dragonspear UI++) while preserving all earlier choices. Fresh source/package evidence is `manifest/evidence/release-intake-20261210-chriz-bg-modpack-v0.2.0-alpha.32-chriz-easy-bg-chriz-easy-iwd.toml`, not a combined collection WeiDU installation or full campaign gameplay.
The recipe now pins **v0.2.0-alpha.34** (published 2026-12-19 14:33 UTC, annotated tag on public-main commit `5115dba` of Modpack PR #43, also carrying alpha.33's `708` and `709`). In curated Chriz Easy BG (`chriz-bg-modpack-pre-continuity-bg2` after `225`), it adds **default** component `226` (`cbm_safana_abettor`, Safana: Bard - Abettor of Mask, requiring `mod:safana` and `feature:bardicwonders:component-1004`), updates `189` and `199` to reset `BD_JOINXP` on SoA arrival, and extends `239` to discover `SAFANA2.BCS` from SoA area scripts (`AR0000`–`AR2999`). In both Chriz Easy BG (`chriz-bg-modpack-scrolls-bg2` after `706`) and Chriz Easy IWD (`chriz-bg-modpack-main` after `706`), it enables **default** EEex component `709` (`cbm_container_qol`, Container QoL: Store All + Direct Scroll, Identify & Potion Use — `Store All` inside party-owned containers, party-wide Lore auto-identify and Spell/Scroll `Identify`, `Learnable` scroll tinting with direct arcane `Write Magic` even on a full backpack, and out-of-combat potion/tome use from owned bags while keeping merchant/fence windows blocked via native `CStore::CompressItems` trampoline). Component `708` stays excluded because Chriz Easy BG and Chriz Easy IWD manage `override/M_CBMQOL.lua` natively via `engine/src/ingame_qol.rs`. Fresh source/package evidence is `manifest/evidence/release-intake-20261219-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml`, not a combined collection WeiDU installation or full campaign gameplay.
The recipe now pins **v0.2.0-alpha.36** (published 2026-12-19 16:12 UTC, annotated tag on public-main commit `6dcc985` of Modpack PR #45, superseding un-tagged `v0.2.0-alpha.35` commit `c1d8137`). Keeping the exact same component IDs, order, and selections across both Chriz Easy BG and Chriz Easy IWD, it refines **701** (`cbm_store_vigilance_and_fence`, `CZSTL.lua`) with an immersive 6-tier word readout by default (zero raw numbers in the stone trough or combat log), an optional `Show Exact Steal Numbers` toggle (`+Alert` instead of `Vig`) under `EEex Options -> Store & Fence`, and automatic hiding of steal odds and `Tier I`–`IV` badges when the selected store character lacks active `Pick Pockets` capability (keeping fences, ban fines, and active `+10% Buy Prices` notices visible). Component `710` (`cbm_once_per_spell_learn_xp`, added in `alpha.35`) is now enabled as **optional** (member of the `challenge-mode` group in Chriz Easy BG, off by default in Chris's Recommended in both Chriz Easy BG `0.1.24` / `0.1.20` and Chriz Easy IWD `0.1.39` / `0.1.46`; live two-phase cold-restart quiet-lab proof on `BG2:EE 2.7.3.0 + EEex v1.3.1` passed separately). Fresh source/package evidence is `manifest/evidence/release-intake-20261220-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml`, not a combined collection WeiDU installation or full campaign gameplay.
The recipe now pins **v0.2.0-alpha.37** (published 2026-12-27 17:18 UTC, annotated tag on public-main commit `724f0f8` of Modpack PRs #46 and #47). Keeping the exact same component IDs, order, and selections across both Chriz Easy BG and Chriz Easy IWD, it wires live `CBRCHM` Challenge Mode menu sync (BG Rebalance `v0.8.20` component `370`) into `650`/`652` Campaign XP Caps (callback-lifetime-safe `_G.CBMBank_ChallengeCapActive` gate), `696` No Quick Loot During Combat (`m_czql.lua`), `701` Store Vigilance & Fence Economy (`CZSTL.lua`), and `710` Once-per-Spell Scribing XP (`m_czsxp.lua`). Fresh source/package evidence is `manifest/evidence/release-intake-20261228-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml`, not a combined collection WeiDU installation or full campaign gameplay.
The recipe now pins **v0.2.0-alpha.44** (`d7d814d`). For BG with Infinity UI++ and EEex, component 705 fixes the first portrait selection. Existing games can use **Character creation in Infinity UI++** in Updates, then continue the same save. Undo restores the previous script. Icewind Dale keeps its existing character creation flow. [Verified release intake](../../../manifest/evidence/release-intake-20270102-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd-alpha44.toml).

Previously, **v0.2.0-alpha.43** (`3a41bf4`). Component 695 adds the party XP bonus to Shadows of Amn. Players with 695 can update just its script in Updates and keep their save. Icewind Dale keeps its existing selection without 695. The [intake record](../../../manifest/evidence/release-intake-20270102-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd-alpha43.toml) covers the archive and all 69 component declarations.

Previously, **v0.2.0-alpha.42** (`6def48b`). With component `630` unidentified gear shows an ordinary picture for its type. The randomiser also provides this display in shuffled campaigns. Both use the same hooks. Easy IWD shares the archive and keeps its existing selection. The [intake record](../../../manifest/evidence/release-intake-20270101-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml) covers the archive and native component order.

Previously, **v0.2.0-alpha.41** (`003d045`). Campaign XP Banking (`650`/`652`) lets the active class level up after dual-classing within the chapter XP limit. Easy IWD shares the download and does not install these components. All 69 declarations, selections and run order stay unchanged. The [intake record](../../../manifest/evidence/release-intake-20270102-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml) covers the archive and native component order.

Previously, **v0.2.0-alpha.40** (published 2026-12-31 00:58 UTC, annotated tag on public-main commit `789ecf3` of Modpack PR #50: fixes Campaign XP Banking `650`/`652` Dual Class preview abort by reading `m_baseStats.m_proficiencies` via EEex's `:get(i)` userdata accessor instead of table indexing `[i]`; unchanged component IDs, order, and selections across *Chriz Easy BG* and *Chriz Easy IWD*). Fresh source/package evidence is `manifest/evidence/release-intake-20261231-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml`, not a combined collection WeiDU installation or full campaign gameplay. Previously, **v0.2.0-alpha.39** (published 2026-12-28 22:42 UTC, bank-record UI fix on normal startup for `650`/`652`: Information & Class tab Banked XP readout plus LeUI, Infinity UI++, and Dragonspear UI++ adapters; unchanged component IDs, order, and selections across *Chriz Easy BG* and *Chriz Easy IWD*). Fresh source/package evidence is `manifest/evidence/release-intake-20261229-chriz-bg-modpack-020alpha39-chriz-easy-bg-chriz-easy-iwd.toml`. Previously, **v0.2.0-alpha.38** (published 2026-12-28 18:35 UTC, annotated tag on public-main squash commit `7fa7889` of Modpack PR #48). Makes the remaining three static Challenge Mode rules (`235` Baeloth spellbook, `652` Baeloth Chapter 5+ gate & standalone XP-cap toggle, and `680` EET world progression) dormant-safe and live-toggleable under EEex (`CBRCHM`), enabling all 11 Challenge Mode members as `default` inside `challenge-mode` across both *Chriz Easy BG* profiles while *Chriz Easy IWD* keeps `696` and `710` optional and off. Fresh source/package evidence is `manifest/evidence/release-intake-20261229-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml`, not a combined collection WeiDU installation or full campaign gameplay.
85 current or historical entries; the collection exposes 67. Component `195` already includes the work from standalone component `160`; Hexxat's three class routes are one at-most-one choice, and unpaused inventory `699`/`700` are one at-most-one choice.
The four ✓ marks record the old reference install, not the new default recipe.

## Implementation status

- Baeloth `235` is optional: legal Sorcerer spells known with or without SR,
  applied after SR's NPC spellbooks (`60`). It does not enable a full Challenge Mode.
- Edwin `236` is default only with Artisan's Red Wizard assignment `5102`.
  It runs immediately after that assignment, before SR NPC spellbooks `60`,
  and makes the amulet removable while leaving extra slots to the kit.
  Other Edwin kits and saved actors are not rewritten by this fresh-install option.

- Companion stats `230`–`234` (alpha.12) are **default (Christopher's decision,
  2026-10-14)**: Rasaad DEX 17/CON 16, Dorn CON 16, Eldoth STR 17/CON 16/WIS 9/INT 14,
  Garrick DEX 17/INT 15 and Quayle CON 15. Each is independent and needs no class, kit
  or spell mod. They run at the end of the pre-continuity run, after `225` in TP2 order,
  so they follow the companion class/kit conversions and precede continuity `199` and
  EET_end, as the Modpack's companion stat guide requires. Stored HP and saved actors
  are unchanged.
- Evandra `224` (Sorcerer) and `225` (owner-created portrait) are released and
  pinned independent defaults requiring Evandra core. They run after class and
  NPC providers, before continuity and EET_end; the generator and packaging
  check enforce the delivery contract. See
  [Evandra handoff](../../handoffs/2026-09-29-evandra-default-restoration.md).
- The public alpha implements `110`, `130`, `140`, `160`, `170`, `190`, `192`–`198`,
  `188`, `189`, `199`, `220`–`225`, `400`, `410`, `430`, `440`, `450`, `610`, `611`, `620`, `630`, and `640`. It contains no advertised
  FAIL placeholders. Alpha.11 added `237`, `238`, `650`, `651` and `660`; alpha.12 added
  `230`–`234`; alpha.13 added `135`, `239`, `460` and `652`; alpha.14 added none;
  alpha.15 adds `670`; alpha.16 added none; alpha.17 adds `680`; alpha.18 adds offered default `470` (while `690` remains unoffered/off); alpha.19 adds offered default `695` in Chriz Easy BG (while `690` stays unoffered/off and IWD keeps `470` only); alpha.20 adds offered defaults `697` and `698` in Chriz Easy BG; alpha.21 adds optional Challenge Mode component `696` in Chriz Easy BG; alpha.22 adds optional mutually exclusive unpaused-inventory choices `699` (always) and `700` (combat only) in both Chriz Easy BG and Chriz Easy IWD (while IWD excludes `695`–`698` and both exclude `690`).
- Infinity UI++ frame throttle `705` (alpha.30) is **mandatory (Christopher's decision, 2026-12-09)** whenever both `EEex` and `Infinity UI++` are selected in Chriz Easy BG (`chriz-bg-modpack-scrolls-bg2` after `704`) or Chriz Easy IWD (`chriz-bg-modpack-main` after `704`), and stays unselected in Chris's Recommended (where Infinity UI++ is optional and off). Installs `M_CBMUIP.lua` to throttle Infinity UI++'s per-frame `RG_RADAR_PC` / `RG_RADAR_AREA` HUD scans (`5 ms`/party member/frame -> throttled lightweight cadence) and remove its un-freed temporary script-ID leak across loads. Verified offline with synthetic/extracted WeiDU `249` install/uninstall with and without EEex plus Lua unit checks, and live in `BuffBot-Dev` quiet lab (`BG2:EE 2.7.3.0 + EEex v1.3.1`, full E2E menu/UI/telemetry suite).
- Default UI search bars `706` (alpha.32) is **default (Christopher's decision, 2026-12-10)** in both Chriz Easy BG (`chriz-bg-modpack-scrolls-bg2` after `705`) and Chriz Easy IWD (`chriz-bg-modpack-main` after `705`), requires EEex, and conflicts with custom full-UI replacements (`Infinity UI++`, `Lefreut's Enhanced UI`, and `Dragonspear UI++`). Installs dark carved-stone `Ctrl+F` and icon-toggled search bars directly into default `INVENTORY`, `ITEM_DESCRIPTION` (open bags/containers), and `STORE_BUYSELL` with live gold matched-slot borders, companion portrait hit badges, closed holding-container item-hit badges, and non-destructive store item-list filtering (`storeCost == firstPrice` preserved). Verified offline across 61/67 pytest checks (`lua51`, `lua52`, `luajit21`, `weidu.exe` 249.00, archive/public-surface tests) and live in `BuffBot-Dev` quiet lab (`BG2:EE 2.7.3.0 + EEex v1.3.1`).
- Classic Grouped Weapon Proficiencies `702` (alpha.25) is **default (Christopher's decision, 2026-12-01)** in both Chriz Easy BG (late in `chriz-bg-modpack-scrolls-bg2` after `430`, post-randomizer and post-kits) and Chriz Easy IWD (`chriz-bg-modpack-main` after `701`), and needs no EEex (pure WeiDU). Restores classic 9-group weapon proficiencies (*Large Swords*, *Curved Blades*, *Small Swords*, *Blunt Weapons*, *Spiked Weapons*, *Axes*, *Polearms*, *Bows*, and *Missile Weapons*) across `BG:EE`, `SoD`, `BG2:EE`, `EET`, and `IWD:EE` while leaving all four fighting styles unchanged, dynamically remapping items, creatures, companion join levels, CLAB kits, and scripts/dialogs. Verified live in quiet labs (`2026-12-01`) on both `BG2:EE 2.7.3.0` and `IWD:EE 2.7.3.0`, plus offline WeiDU 249 / archive tests.
- Combat & Targeting Quality of Life `704` (alpha.28) is **default (Christopher's decision, 2026-12-02)** in both Chriz Easy BG (`chriz-bg-modpack-scrolls-bg2` after `703`) and Chriz Easy IWD (`chriz-bg-modpack-main` after `703`) and requires EEex. Installs `M_CBMRNG.lua` + `CBMRNG.db` (prevents bare-fist melee charges when ranged ammo or summoned `op111` weapons run out by switching to backup ranged ammo/weapons or equipping melee while halting active `Attack` orders, and preserves the current target across manual Quick Weapon switches), `M_CBMUSE.lua` + `CBMUSE.db` (refunds the 6-second personal round when an item, wand, scroll, or potion windup is cancelled before delivery without resetting pre-existing cooldowns), and `M_CBMCON.lua` + `CBMCON.db` (aligns cone hit detection and cursor-aimed AoE overlays in true `4:3` isometric ground space with `2°` arc steps and `24 px` forward close-range grace). Verified across all 19 universal `2.7.3.0` EXE patterns (`BG:EE`, `BG2:EE`/`EET`, `IWD:EE`), synthetic/extracted WeiDU `249` install/uninstall with and without EEex, Lua `5.2`/`LuaJIT` unit checks, and `10/10` live quiet-lab checks on `IWD:EE 2.7.3.0 + EEex v1.3.1` in `AR1104`.
- Spell & Buff-Expiry Audio Leveling `703` (alpha.27) is **default (Christopher's decision, 2026-12-02)** in both Chriz Easy BG (`chriz-bg-modpack-scrolls-bg2` after `702`) and Chriz Easy IWD (`chriz-bg-modpack-main` after `702`). Silences continuous full-volume ambient ground loops on *Grease* (`ARE_M01`, `EFF_M31B`), *Web* (`ARE_M03`, `EFF_M19`), and *Entangle* (`ARE_P01`), updates `GREASE.PRO` and `WEB.PRO` deployment cues (`CBMGRFIR`/`CBMGRHIT`, `TRA_47`/`CBMWEBHT`), replaces 18 clipping/overdriven spell and expiry `.wav` sounds with peak-leveled `<= -6.0 dBFS` assets without touching third-party `.SPL` files, and (when EEex is present) installs `M_CBMSND.lua` + `CBMSND.db` to coalesce identical same-tick sound effects and collapse Rest/Travel buff-expiry chimes into a single clean cue (`CBMSND.hook.done` idempotent alongside `chriz-bg-magic`). Verified across `2.7.3.0` PE checks (`BG:EE`, `BG2:EE`/`EET`, `IWD:EE`), Lua coalescing checks, synthetic/extracted WeiDU `249` install/uninstall across all 4 engines, and live `BG2:EE + EEex` hook/Rest/Grease/Web checks (`chriz-bg-magic` lab evidence).
- Merchant Vigilance, Store Stealing & Fence Economy `701` (alpha.24; polished UI in alpha.31) is **default (Christopher's decision, 2026-11-29)** in both Chriz Easy BG and Chriz Easy IWD and requires EEex. Replaces vanilla shop stealing across BG:EE, SoD, BG2:EE, EET, and IWD:EE with four store security tiers (`Tier I`–`IV`), S-curve `Pick Pockets` rolls against bundle value and bulk (relieved by genuine `Bags of Holding`), four visible vigilance stages (`Unnoticed`, `Watched`, `On Alert`, `Locked Down`) with persistent ledgers and anti-rest XP/purchase decay, no-reload-safe fines and shop bans instead of town-wide hostility, stack-laundering protection, underworld fences (`-20%` commission in BG; `-65%` frontier commission in IWD:EE across The Root Cellar in Kuldahar, Dirty Llew, Nym, and Hobart, plus relocated `STEAL_BUTTON` and live `.SAV`-cached `CStore` header upgrades), and (since `v0.2.0-alpha.31`) the engraved `CZSTL_TierBadge` + `CZSTL_StatusWell` HUD on default `STORE_CHOOSER` plus the wide native `GUIERR6` `CZSTL_CAUGHT` fine/refusal modal. Verified live in quiet labs on `BG2:EE 2.7.3.0` (`18/18` in `2026-11-29`, plus `6/6` HUD/fence/caught live E2E passes in `BuffBot-Dev` for `alpha.31`) and `IWD:EE 2.7.3.0` (`4/4`) with `EEex v1.3.1`, plus 297 `unittest` / 30 `pytest` checks.
- Unpaused inventory always `699` / in combat only `700` (alpha.22) are **optional, unchecked by default, and mutually exclusive (Christopher's decision, 2026-11-27)** in both Chriz Easy BG and Chriz Easy IWD and require EEex. Component `699` cancels active pause on Inventory open, resumes the simulation timer while Inventory remains open, suppresses pause requests inside Inventory, and leaves the world unpaused on close; component `700` keeps native pause in Inventory out of combat and unpauses / suppresses pausing only while combat is active (auto-unpauses when combat begins in Inventory and restores native pause once combat clears). Verified live in quiet lab on `BuffBot-Dev` (`BG2:EE 2.7.3.0 + EEex v1.3.1`, `11/11` checks across `699` and `700`, `tripped=false`, zero audio leak) plus offline Lua 5.2 / LuaJIT 2.1, Keystone/Unicorn x64 trampoline emulation, `2.7.3.0` EXE checks (`BG:EE`, `BG2:EE`, `IWD:EE`), real WeiDU `249.00` parse/install/exclusivity/uninstall tests, and deterministic archive checks.
- Disable Quick Loot during combat `696` (alpha.21) is **optional, unchecked and in the Challenge Mode group (Christopher's decision, 2026-11-27)** in Chriz Easy BG only (never offered/installed in IWD) and requires EEex. Disables `WORLD_QUICKLOOT` while in combat across BG:EE, SoD, BG2:EE, EET, and IWD:EE so items must be looted from corpses, ground piles, or containers directly, blocking toggle clicks (with deferred `InfinityUI++` `messagesRect` sync), `OnKeyDown` hotkey pushes, and slot/mass-pick/scroll actions while keeping `WORLD_CONTAINER` intact and automatically restoring Quick Loot once combat ends if open beforehand. Verified live in quiet lab on `BuffBot-Dev` (`BG2:EE 2.7.3.0 + EEex v1.3.1`, open-floor baseline, all 5 checks passing: OOC open, frame-1 combat suppression, toggle block, hotkey push block, OOC restore) plus offline Lua 5.1/5.2/LuaJIT 2.1, synthetic/extracted WeiDU 249 install/uninstall, and archive checks.
- Watcher's Keep instant teleporters `697` and clear lingering room effects on leave `698` (alpha.20) are **defaults (Christopher's decision, 2026-11-27)** in Chriz Easy BG only (never offered/installed in IWD). Component `697` replaces `FadeToColor`/`Wait`/`FadeFromColor` stalls in Watcher's Keep teleporters (`CUT202A`–`CUT202ZH`, `CUT211A`, `CUT246A`, `ITPORTAL`) while keeping gates, autosaves, and `CUT202Z -> cut207a` intact (no EEex required). Component `698` requires EEex and immediately clears lingering room-pulsed hazard debuffs (`SPIN646` Dead Magic, `SPIN645`/`SPIN778` Wild Magic, `OHNWILDX` Vicross field, `SPIN628`/`SPIN628A` `AR3016` Ice Library freeze) on room/area exit (including while paused + actionbar refresh), leaving combat rays and `OHBANTIM` untouched. Both verified live in `Magic-Lab-20261104` (`BG2:EE 2.7.3.0 + EEex v1.3.1`, `6/6` checks) and across 89 offline/WeiDU/archive checks.
- Component 695 also covers Shadows of Amn from alpha.43. Each extra living member adds 70% below 500,000 XP and 35% from there until 1,250,000 XP. The calculation uses each character's own XP, including banked and retired-class XP. It leaves solo and direct awards, Siege of Dragonspear and Throne of Bhaal unchanged. In existing managed games with 695, **Updates** offers **SoA party XP** for future shared awards. Undo restores the previous script.
- BG1 early-party XP boost `695` (alpha.19) is **default (Christopher's decision, 2026-11-26)** in Chriz Easy BG only (never offered/installed in IWD) and requires EEex and EET. For party-divided XP routed through `CInfGame::AddPartyXP` in BG1 (`STATE_DEAD` clear count `N`), it adds `+70%` per additional living companion to the party XP pool (`1.0x` solo, `1.7x` duo, `2.4x` trio, `3.1x` four, `3.8x` five, `4.5x` six -> `100%` down to `75%` per member) until each living character reaches `16,000` total XP (sum of active XP and any retired dual-class threshold / Challenge Mode banked old-class XP for both `Player1` and companions), clipping only the bonus at `16,000` without lowering normal `1/N` shares. Verified offline with real `EEex_PreprocessAssembly` + Keystone/Unicorn emulation and synthetic WeiDU 249 install/uninstall, and verified live in quiet labs (`2026-11-27`) across standalone `BG:EE 2.7.3.0` (`6/6`) and `EET 2.7.3.0` (`21/21`: `N = 2..6`, dead slot `1`, dual-class `XPLEVEL.2DA`, SoD/`CHAPTER` gates, and Challenge Mode `650`/`652` coexistence) with `EEex v1.3.1`; full combined-collection WeiDU installation and full campaign playthrough remain separate.
- Spell scroll learning RAW fix `470` (alpha.18) is **default (Christopher's decision, 2026-11-23)** in both Chriz Easy BG and Chriz Easy IWD and requires EEex. Restricts the ±15% specialist scribing modifier (`opcode 147`) to Mage-class characters carrying one or more of the 8 wizard specialist bits (`0x0040`–`0x2000`, including custom multi-bit specialists); all Bards (Blade, Jester, Skald, mod kits), Wild Mages, kitted dual-class Mages, and non-Mages stay at 0%. Verified live in quiet labs (`2026-11-23`) on BG2:EE `2.7.3.0` and IWD:EE `2.7.3.0` with EEex `v1.3.1` (`BG:EE / SoD` live lab pass pending).
- Dorn's ambush fix `135` (alpha.13) is **default (Christopher's decision,
  2026-10-25)**. When Dorn catches up with Senjak and Dorotea in BG1, the cutscene no
  longer locks the camera on Senjak, and Senjak's script releases a lock once he turns
  hostile. Leaving the area after a stalled conversation therefore no longer crashes the
  game; a completed conversation still ends in the fight. Its TP2 needs `CUTDN1B.BCS`,
  which this BG2-based install gets from EET's BG1 import, so the feature requires EET's
  core. It runs in the main post-EET_end Modpack run right after `130`, in TP2 order, so
  it follows EET and SCS, as its
  [guide](https://github.com/Chrizhermann/chriz-bg-modpack/blob/v0.2.0-alpha.14/docs/dorn-ambush-camera.md)
  requires (after the mods that change `CUTDN1B.BCS` or `SENJACK.BCS`).
- Party AI fix `460` (alpha.13) is **default (Christopher's decision, 2026-10-25)**: the
  party AI scripts use Defensive Stance only while "Use special abilities" is on. EET's
  BG1 stance block in the default party AI script `BDDEFAI` ignored that option
  ([Gibberlings3/EET#210](https://github.com/Gibberlings3/EET/issues/210)). It patches
  the scripts `PARTYAI.2DA` names and needs no other mod. It runs in the main
  post-EET_end Modpack run after `450`, in TP2 order, so it follows EET and every party
  AI writer in the earlier runs, as the Modpack README requires.
- Chapter XP caps `652` (alpha.13) are **optional, unchecked and experimental
  (Christopher's decision, 2026-10-25)**, because they need `650`; since 2026-11-10 they
  belong to Challenge Mode with `650` (see below). Instead of `651`'s
  single SoA cap they cap usable XP per chapter across BG1, SoD, SoA and ToB, from 16,000
  in BG1 Chapters 1-2 up to 8,900,000 in ToB Chapter 10, and bank the excess. The TP2
  makes `651` and `652` mutually exclusive, and so do their features. `652` also makes
  Baeloth's Larswood entrance (`BAINVI.BCS`) wait for Chapter 5, so his 40,000 starting XP
  fits under that chapter's cap; if another mod replaced the scene, it leaves the script
  unchanged and warns. It runs after `650` and `651` in the campaign XP run. The ToB
  Chapter 10 cap of 8,900,000 needs an XP cap remover such as Tweaks Anthology `2090`, a
  default in the curated recipe.
- The collection exposes every implemented component except standalone `160`, whose exact
  skill repair is invoked atomically by the default Skie component `195`.
- Component `400` remains visible but conditionally inactive unless its Branwen /
  Spell Revisions prerequisites are selected.
- Scrolls `430` (alpha.11) is default and no longer uses Tweaks Anthology `2170`: it
  requires Windows EEex and sets the casting level for every scroll reader (the reader's
  arcane or divine caster level; other readers, such as Use Any Item users, half their
  highest class level, minimum 1). At install time it hashes every scroll and the spells
  they cast, so it runs in its own final run `chriz-bg-modpack-scrolls-bg2`, after BuffBot
  and every other spell/item writer. Alpha.11 to alpha.13 turned it off for the session on
  2.7.3.0 with EEex v1.3.1 after a load, a new game, an NPC joining or opening a
  container, with an EEex message box; alpha.14 fixes this, and `430` stays a default
  (Christopher, 2026-10-25). Its fallback information goes to the loader log only; one
  box remains for the rare case that it cannot start cleanly and cannot undo its start.
  The loader-log check in the Recommended lab run is still open; see
  [FOLLOW_UPS](FOLLOW_UPS.md).
- Fade `237` and Evandra `238` are default whenever Fade or Evandra is selected: at the
  first SoA recruitment they raise the companion to the highest protagonist XP threshold
  reached (125,000 to 1,250,000), never lower XP and pay once. They run in the
  late-companion run in TP2 order, `189, 237, 238, 239, 620`.
- EET join XP `239` (alpha.13) is **default (Christopher's decision, 2026-10-18)**. It
  adds EET's own SoA join-XP ladder and ToB raise to joinable NPCs whose scripts lack
  them, found from EET's campaign tables and transition scripts, never lowers XP and
  leaves existing ladders of any owner unchanged. Its TP2 requires EET (`GAME_IS eet`); it
  needs no spell, class, kit, Spell Revisions or EEex component. It runs in the
  late-companion run after `238`, so it follows the NPC mods, SCS, EET_end and Safana,
  and precedes campaign XP `650` as the Modpack's
  [EET join-XP guide](https://github.com/Chrizhermann/chriz-bg-modpack/blob/v0.2.0-alpha.13/docs/eet-join-xp.md)
  requires. With `237`/`238` either order works.
- Campaign XP caps `650` (BG1 161,000, SoD 500,000; excess banked) and the SoA cap `651`
  (2,950,000, requires `650`) are optional, unchecked and experimental. Both require EEex
  and run in their own run `chriz-bg-modpack-campaign-xp-bg2` right after the
  late-companion run. Alpha.11 and alpha.12 refused every permanent XP award with `650`
  installed; alpha.13 fixes the banking, lab-verified on 2.7.3.0 with EEex v1.3.1. Up to
  alpha.13 an XP change the bank could not take stopped the rest of that character's
  effects, so script variables set behind it were lost at the next save
  ([#19](https://github.com/Chrizhermann/chriz-bg-collection/issues/19)); alpha.14 fixes
  this and writes `650`'s fallbacks to the loader log only. `651` and chapter caps `652`
  are either-or.
- **Challenge Mode includes `650` and `652` (Christopher, 2026-11-10)**: switching the
  [group](../../plans/2026-10-13-challenge-mode-group.md) on turns on campaign XP caps with
  chapter caps; `652` comes on with `650`, which it requires. `651` stays outside the group
  as a separate optional choice. A player who ticked `651` keeps it when switching Challenge
  Mode on, and `652` then stays off with its conflict reason. All three stay optional,
  unchecked and experimental, and Chris's Recommended keeps Challenge Mode off.
- Degrodel `660` is default: refusing to hand over the Helm of Balduran makes Degrodel
  and his servants attack; handing it over keeps the normal reward. It runs in the main
  post-EET_end Modpack run after `630`.
- Marek's Boomerang Dagger `670` (alpha.15) is **default (Christopher, 2026-11-03)**. Since
  BG1 NPC Project left the defaults, BG1 and SoD had no Boomerang Dagger +2 (`DAGG11`): its
  only source there was that mod's Kivan sea-elf quest. Both of Marek's creature files,
  `MAREK.CRE` (the first meeting in the north-east district of Baldur's Gate) and
  `MAREK1.CRE` (the antidote fight at the Blushing Mermaid), now carry one unequipped
  dagger in the backpack; only one Marek can die, so one dagger drops. When the Kivan
  quest's Shipwreck's Coast script already creates the dagger, `670` changes nothing, so
  ticking BG1 NPC Project needs no conflict rule. Its TP2 needs `MAREK.CRE` or `MAREK1.CRE`
  and `DAGG11.ITM`, which this BG2-based install gets from EET's BG1 import, so the feature
  requires EET's core. It runs in the main post-EET_end Modpack run after `660`, in TP2
  order, after SCS and every other mod of the recipe that changes Marek's files. The
  Modpack's guide asks for `670` before mods that read creature items, such as the Item
  Randomiser; the recipe's Randomiser fork v8.1.1 runs earlier, but `DAGG11` is only in its
  BG2 lists, so the Randomiser never handles Marek's dagger and the order changes nothing. If
  the dagger joins the Randomiser's BG1 pool (see [FOLLOW_UPS](FOLLOW_UPS.md)), `670` has to
  move before it.
  Not yet tested in a game: the two Marek fights and the drop.
- EET world progression and SoD backtracking fixes `680` (alpha.17). **Christopher's decision, 2026-11-22: on only with Challenge Mode, off by default.** It is an optional, unchecked feature and a member of the [Challenge Mode group](../../plans/2026-10-13-challenge-mode-group.md); Chris's Recommended leaves it off. It implements his 2026-11-01 Challenge Mode idea of no travel back into an earlier campaign (see [FOLLOW_UPS](FOLLOW_UPS.md)). Requires EET (`feature:eet:mandatory-components`) and `mod:eet-end`, and runs in `chriz-bg-modpack-bg2` after `670`. It preserves EET's single install and BG1/SoD/SoA/ToB new-game starts while closing cross-campaign backtracking exploits (`AR0020 <-> BG4800`, `BD1000 <-> BG0900`, `AR3000 -> Amn` on ToB entry, and post-SoD `BD4000.BCS` reopening), keeping the SoD Ch.8-10 road open until the Dragonspear assault, and fixing abandoned SoD camp NPC stranding, chest forwarding, Baeloth's pit cleanup, camp sentries, siege audio and duplicate Jegg. All area rules live in `eet_world_progression.2da`.
  Its Siege of Dragonspear camp fixes do not depend on the travel lock and are planned as their
  own default component in the next Modpack release (see [FOLLOW_UPS](FOLLOW_UPS.md)); until then
  they stay off in Recommended.
  Not yet tested in a game: no full playthrough across the campaign transitions.
- Kivan quest guard `130` is mandatory with BG1NPC Banters/Quests/Interjections `10`
  and SCS general AI `6000`, after EET import and SCS. It is independent of Kivan's
  Archer choice `198`; never add standalone `KIVAN_QUEST_FIX` alongside it. Its
  default inclusion was explicitly reconfirmed on 2026-09-09. Since BG1 NPC Project left the
  defaults (Christopher, 2026-11-03), `130` installs only when BG1NPC `10` is ticked; the
  known limitations record that omission.
- Yoshimo `220` is a default companion conversion. Hexxat `221` (Shadowdancer) is the
  default; `222` and `223` are unchecked alternatives, mutually exclusive with each other
  and with Artisan's Invisible Blade component `7104`.
- Story-stage utility XP `611` is the default; unchanged party-progress curve `610`
  remains optional. They are mutually exclusive, and either or neither can be chosen.
  Both require EEex and run after EET_end and earlier reward/XP tweaks; `611` requires EET.
- Unidentified appearance `630` is optional/off-default, Windows/EEex only, after
  item/art writers. Only Randomiser's appearance `570` conflicts; ordinary loot
  randomization remains compatible.
- Legacy text helper `640` is mandatory only when LeUI or Dragonspear is selected,
  after the final full UI and before Bubb. It has no HGO, EEex or optional Modpack
  gameplay-parent dependency. See [game interfaces](../game-interfaces.md).
- Yeslick `188` is automatic only with Yeslick NPC's Fighter/Alaghor component `1`;
  the vanilla class choice omits it. It runs with the other companion build changes
  before continuity `199`, which immediately precedes EET_end.
- Continuity `199` is default-checked and preserves Xan/Yeslick progression across EET,
  including vanilla class choices. It requires EET and is for new installations;
  it does not migrate saved actors.
- Safana `189` is automatic with official Safana core `0`, after that core and the
  final arrival-script writers. It clears inherited inventory once at first SoA arrival,
  preserving later equipment, and does not change her class or kit.
- Imoen `620` is default-checked, requires EEex, and runs in the late-companion slot
  before Spell Revisions spellbook processing. At first Spellhold recruitment it raises
  mage XP to the party average, capped at 3 million, without repeating on rejoin.
- Components `120`, `200`, `210`, and `300` are retired/superseded. The other historical
  numbers below remain excluded; component `600` is intentionally outside the fresh preset.
- See [Collection tail fixes](COLLECTION_TAIL_FIXES.md) for the complete mapping of all
  22 historical local-fix installers, their activation rules, and the items that live
  outside the modpack or do not yet have a maintained home.

| # | Component | Group | Subgroup | ✓ | Decision |
|---|---|---|---|---|---|
| 235 | Baeloth: legal Sorcerer spells known | chriz-bg-modpack: NPC fixes |  | | default |
| 236 | Edwin Red Wizard: removable amulet and corrected spell slots | chriz-bg-modpack: NPC fixes |  | | default |
| 100 | Aura + Safana: add Bard spells to CRE | chriz-bg-modpack: NPC fixes |  |  | |
| 110 | Fade NPC: Fighter/Thief multiclass conversion | chriz-bg-modpack: NPC fixes |  |  | default |
| 120 | Fade NPC: proficiency pips + amulet usability | chriz-bg-modpack: NPC fixes |  |  | |
| 130 | BG1NPC Kivan Sea Elf Quest — SCS compatibility fix | chriz-bg-modpack: NPC fixes |  |  | mandatory |
| 135 | Dorn's BG1 ambush: no camera lock on Senjak (prevents a crash after leaving the area) | chriz-bg-modpack: NPC fixes |  |  | default |
| 136 | Rasaad: restrict Gamaz's forced interactions to his BG1 quest areas | chriz-bg-modpack: NPC fixes |  |  | default |
| 140 | Mazzy: cap Short Bow at 4 pips, redistribute to Short Sword | chriz-bg-modpack: NPC fixes |  |  | mandatory |
| 150 | Safana: remove Thief Set Snare (SPCL412) from CRE | chriz-bg-modpack: NPC fixes |  |  | |
| 160 | Skie: redistribute Move Silently to Open Locks (Swashbuckler fix) | chriz-bg-modpack: NPC fixes |  |  | |
| 170 | Xan Eldritch Knight for EET (XAN_/4/6/TTXAN) | chriz-bg-modpack: NPC fixes |  |  | mandatory |
| 180 | Remove SR hidden subspells from joinable NPC spellbooks | chriz-bg-modpack: NPC fixes |  |  | |
| 188 | Yeslick: apply the selected Alaghor kit in BG1 | chriz-bg-modpack: NPC fixes |  |  | mandatory |
| 189 | Safana: clear carried-over arrival inventory once | chriz-bg-modpack: NPC fixes |  |  | mandatory |
| 190 | Sarah: Archer conversion and curated proficiencies | chriz-bg-modpack: NPC fixes |  |  | default |
| 192 | Viconia: permanent Cleric/Thief conversion | chriz-bg-modpack: NPC fixes |  |  | default |
| 193 | Shar-Teel: Wizard Slayer kit | chriz-bg-modpack: NPC fixes |  |  | default |
| 194 | Kagain: Dwarven Defender kit | chriz-bg-modpack: NPC fixes |  |  | default |
| 195 | Skie: Swashbuckler kit plus compatible thief skills | chriz-bg-modpack: NPC fixes |  |  | default |
| 196 | Faldorn: Avenger kit | chriz-bg-modpack: NPC fixes |  |  | default |
| 197 | Dynaheir: learn the installed Haste spell | chriz-bg-modpack: NPC fixes |  |  | default |
| 198 | Kivan: Archer kit | chriz-bg-modpack: NPC fixes |  |  | default |
| 199 | Xan and Yeslick: preserve progression across EET | chriz-bg-modpack: NPC fixes |  |  | default |
| 220 | Yoshimo: Swashbuckler | chriz-bg-modpack: NPC fixes |  |  | default |
| 221 | Shadowdancer | chriz-bg-modpack: NPC fixes | Hexxat: choose a class or kit |  | default |
| 222 | Fighter/Thief multiclass | chriz-bg-modpack: NPC fixes | Hexxat: choose a class or kit |  | optional |
| 223 | Assassin | chriz-bg-modpack: NPC fixes | Hexxat: choose a class or kit |  | optional |
| 224 | Evandra: Sorcerer build and starting spellbook | chriz-bg-modpack: NPC fixes | | | default |
| 225 | Evandra: custom portrait | chriz-bg-modpack: NPC fixes | | | default |
| 226 | Safana: Bard - Abettor of Mask | chriz-bg-modpack: NPC fixes | | | default |
| 230 | Rasaad: Dexterity 17 and Constitution 16 | chriz-bg-modpack: NPC fixes | | | default |
| 231 | Dorn: Constitution 16 | chriz-bg-modpack: NPC fixes | | | default |
| 232 | Eldoth: Strength 17, Constitution 16, Wisdom 9 and Intelligence 14 | chriz-bg-modpack: NPC fixes | | | default |
| 233 | Garrick: Dexterity 17 and Intelligence 15 | chriz-bg-modpack: NPC fixes | | | default |
| 234 | Quayle: Constitution 15 | chriz-bg-modpack: NPC fixes | | | default |
| 200 | Artisan Kitpack: fix missing multiclass proficiency stats | chriz-bg-modpack: Kit fixes |  |  | |
| 210 | Druid/Ranger: remove Elemental Prince Call (SPPR724) from CLAB tables | chriz-bg-modpack: Kit fixes |  |  | |
| 300 | Red Bearskin Mail: Rashemi Berserker kit usability fix | chriz-bg-modpack: Item fixes |  |  | |
| 310 | Edwin Amulet (MISC89): remove bonus spell slots | chriz-bg-modpack: Item fixes |  |  | |
| 400 | SR Branwen Spiritual Hammer (SPIN113): fix param1 for Create Weapon | chriz-bg-modpack: Spell fixes |  |  | mandatory |
| 410 | Dispel Magic (Yeslick + Keldorn): friendly-fire + Yeslick cap fix | chriz-bg-modpack: Spell fixes |  |  | mandatory |
| 420 | SPWI910 Imprisonment: extend duration via maze-reuse hack (BINARY REPLACE — install LAST) | chriz-bg-modpack: Spell fixes |  |  | |
| 430 | Scrolls: use the reader's active caster level, or half their active class level | chriz-bg-modpack: Spell fixes |  | ✓ | default |
| 440 | Ascension Improved Slayer Transformation: repair the EE Fixpack branch (fizzled transformation kills the player) | chriz-bg-modpack: Spell fixes |  | ✓ | mandatory |
| 450 | SCS shapeshift spell tweak: restore the five forms broken by EE Fixpack (Mind Flayer/Iron Golem/Giant Troll/Spider/Mustard Jelly) | chriz-bg-modpack: Spell fixes |  | ✓ | mandatory |
| 500 | NPC kit changes (Khalid/Sirene/Skie/Sarah/etc.) | chriz-bg-modpack: Meta / multi-fix |  |  | |
| 510 | Historical Ajantis BG2 kit-transfer migration slot (do not install) | chriz-bg-modpack: Meta / multi-fix |  |  | |
| 511 | Historical Branwen BG2 kit-transfer migration slot (do not install) | chriz-bg-modpack: Meta / multi-fix |  |  | |
| 512 | Historical EEex NPC stat-transfer migration slot (redesign required) | chriz-bg-modpack: Meta / multi-fix |  |  | |
| 513 | Historical evil-NPC reputation migration slot (superseded by CDTweaks `3121`) | chriz-bg-modpack: Meta / multi-fix |  |  | |
| 514 | Historical Edwin spell-slot migration slot (audit required) | chriz-bg-modpack: Meta / multi-fix |  |  | |
| 600 | Disable UB "Cat and Mouse" Bodhi hunts in the Spellhold maze (and fix the ultimatum deadlock under SCS) | chriz-bg-modpack: Gameplay tweaks |  | ✓ | |
| 610 | Progressive utility XP for locks, traps, and learning spells | chriz-bg-modpack: Gameplay tweaks | Utility XP scaling | | optional |
| 611 | Story-stage utility XP for locks, traps, and learning spells | chriz-bg-modpack: Gameplay tweaks | Utility XP scaling | | default |
| 620 | Imoen: bring mage XP up to the party average at Spellhold | chriz-bg-modpack: Gameplay tweaks |  |  | default |
| 237 | Fade: first-recruitment SoA XP catch-up (new recruitment actors) | chriz-bg-modpack: Gameplay tweaks |  |  | default |
| 238 | Evandra: first-recruitment SoA XP catch-up (new recruitment actors) | chriz-bg-modpack: Gameplay tweaks |  |  | default |
| 239 | EET: SoA and ToB join-XP catch-up for joinable NPCs whose scripts lack it | chriz-bg-modpack: Gameplay tweaks | | | default |
| 630 | Hide unidentified item appearance | chriz-bg-modpack: Gameplay tweaks | | | optional |
| 650 | Campaign XP caps - keep excess XP for later (BG1/SoD; experimental) | chriz-bg-modpack: Gameplay tweaks | | | default |
| 651 | Campaign XP caps - also cap SoA until ToB (requires 650; experimental) | chriz-bg-modpack: Gameplay tweaks | | | optional |
| 652 | Campaign XP caps - chapter-by-chapter XP caps across BG1, SoD, SoA, and ToB (requires 650; experimental) | chriz-bg-modpack: Gameplay tweaks | | | default |
| 660 | Degrodel: hand over the Helm of Balduran or keep it and fight him | chriz-bg-modpack: Gameplay tweaks | | | default |
| 670 | Marek: carry the Boomerang Dagger +2 in BG1 (drops it when he dies) | chriz-bg-modpack: Gameplay tweaks | | | default |
| 680 | EET: story-consistent campaign boundaries and SoD backtracking fixes | chriz-bg-modpack: Gameplay tweaks | | | default |
| 690 | Fast Traps: Find Traps checks about once per second (BG:EE, SoD, BG2:EE, EET, IWD:EE; Windows EEex) | chriz-bg-modpack: Gameplay tweaks | | | default |
| 695 | Early-party XP boost (Windows EEex) - BG1 to 16,000 XP and Shadows of Amn to 500,000 XP, then half bonus to 1,250,000 XP | chriz-bg-modpack: Gameplay tweaks | | | default |
| 696 | Challenge Mode: disable Quick Loot during combat (BG:EE, SoD, BG2:EE, EET, IWD:EE; EEex) | chriz-bg-modpack: Gameplay tweaks | | | default |
| 697 | Watcher's Keep: instant teleporters | chriz-bg-modpack: Gameplay tweaks | | | default |
| 698 | Clear lingering room effects when leaving an area or hazard room (BG:EE, SoD, BG2:EE, EET; Windows EEex) | chriz-bg-modpack: Gameplay tweaks | | | default |
| 699 | Inventory: always keep game unpaused while Inventory is open (BG:EE, SoD, BG2:EE, EET, IWD:EE; Windows EEex) | chriz-bg-modpack: Gameplay tweaks | | | optional |
| 700 | Inventory: keep game unpaused in Inventory during combat only (BG:EE, SoD, BG2:EE, EET, IWD:EE; Windows EEex) | chriz-bg-modpack: Gameplay tweaks | | | optional |
| 701 | Merchant Vigilance, Store Stealing & Fence Economy (BG:EE, SoD, BG2:EE, EET, IWD:EE; EEex) | chriz-bg-modpack: Gameplay tweaks | | | default |
| 702 | Classic Grouped Weapon Proficiencies: 9 weapon groups and 4 fighting styles (BG:EE, SoD, BG2:EE, EET, IWD:EE) | chriz-bg-modpack: Gameplay tweaks | | | default |
| 703 | Spell & buff-expiry audio leveling: quiet Grease/Web loops, leveled WAVs, and EEex sound deduplication (BG:EE, SoD, BG2:EE, EET, IWD:EE) | chriz-bg-modpack: Gameplay tweaks | | | default |
| 704 | Combat & Targeting Quality of Life: ranged weapon depletion safety, quick-weapon target retention, item round refund, and 4:3 isometric cones (BG:EE, SoD, BG2:EE, EET, IWD:EE; EEex) | chriz-bg-modpack: Gameplay tweaks | | | default |
| 705 | Infinity UI++: throttle per-frame EEex HUD effect-bar and NPC-bar scans (BG:EE, SoD, BG2:EE, EET, IWD:EE; EEex) | chriz-bg-modpack: Compatibility | | | mandatory |
| 706 | Default UI: Purist Inventory, Container/Bag & Shop Search (BG:EE, SoD, BG2:EE, EET, IWD:EE; EEex) | chriz-bg-modpack: Compatibility | | | default |
| 708 | In-Game Quality of Life Options (superseded by app-managed `M_CBMQOL.lua` in 0.1.22 / 0.1.37) | chriz-bg-modpack: Compatibility | | | |
| 709 | Container QoL: Store All + Direct Scroll, Identify & Potion Use (BG:EE, SoD, BG2:EE, EET, IWD:EE; EEex) | chriz-bg-modpack: Compatibility | | | default |
| 710 | Challenge Mode: grant spell-learning XP at most once per character and spell (BG:EE, SoD, BG2:EE, EET, IWD:EE; Windows EEex) | chriz-bg-modpack: Gameplay tweaks | | | default |
| 640 | Legacy UI translation helper compatibility | chriz-bg-modpack: Compatibility | | | mandatory |
| 460 | Party AI Defensive Stance: obey the "Use special abilities" option | chriz-bg-modpack: Compatibility | | | default |
| 470 | Spell Learning: restrict +/-15% specialist modifier to specialist mages (BG:EE, SoD, BG2:EE, EET, IWD:EE; Windows EEex) | chriz-bg-modpack: Spell and compatibility fixes | | | default |

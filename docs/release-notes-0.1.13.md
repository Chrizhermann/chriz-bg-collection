# Chriz Easy BG 0.1.13

App **0.1.13** bundles collection **0.1.10**. Chris's Recommended includes **490 default
components across 72 install runs and 58 mods**. See the
[package acceptance record](package-acceptance-0.1.13-2026-12-04.md) for release verification.

## Highlights

- **Challenge Mode Wave 1 (`BG Rebalance v0.8.15`, components `221`, `225`–`229`, `371` default ON;
  `370` optional Challenge Mode member with EEex):**
  - **Improved Haste gaps closed (`221`, default):** Routes *Ring of Gaxx*, *Amulet of Cheetah
    Speed*, *Improved Cloak of Protection*, *Darkfire/Tansheron's Bow*, *Wish* Improved Haste,
    and *Bracers of Blinding Strike* (if `220` was skipped) to self-only non-doubling `+1 APR`
    haste helpers with mutual non-stacking guards across all Haste/Improved Haste aliases.
  - **Wand Rebalance (`225`, default):** Gives wands real spell casting speed and aura cooldown,
    finite `1–5` charges that vanish when empty, tiered *Monster Summoning I–IV* and
    *Lesser/Greater Paralyzation*, `5d6` *Wand of Fire* Fireball without flat bonus, shop
    recharging removal (with EEex `CBRWND.lua` when EEex is installed), and tiered scarcity
    while preserving quest items, rods, kits, and bard flutes.
  - **Magic Protection potions & scroll (`226`, default):** Sets `POTN33` to *Minor Globe of
    Invulnerability*, `POTN34` to a non-additive `50%` Magic Resistance floor, and `POTN35` to
    `+5` all Saving Throws (`50%` resist kept), while removing *Protection from Magic* (`SCRL07`)
    from stores, chests, gifts, and random loot in Phase 1.
  - **Protection from Undead (`227`, default):** Replaces blanket undead invisibility on `SCRL09`
    with 3-stage Hit Dice scaling (`<=6 HD` ignored, `7–10 HD` weakened ward, `11+ HD` minor
    ward without concealment or Level Drain immunity) and limits availability (`1` in BG1, `3` in
    BG2/ToB).
  - **Slayer & Ascension Ravager rebalance (`228`, default):** Sets `FINSLAY4` to `60%` MR (keeping
    `+250` Max HP, `5 HP/s` regen, and `50%` physical DR), smooths earlier tiers, replaces
    fire-resistable burn with a raw-HP burn curve, fixes Ascension `op321`/`FINB*` bugs, and adds
    30s *Essence Burnout*.
  - **Grenade potions & instant blast items (`229`, default):** Sets Speed Factor `2–3`, nerfed
    damage/charges, save-for-half, and shop/drop scarcity on `POTN13`/`26`/`27`, `RING20`,
    `AMUL01`/`BDAMUL21`, and `RING33`/`C0AUTT09`, with EEex anti-recharge protection.
  - **Challenge Mode arrow scarcity (`371`, default):** Removes *Arrows of Detonation* from shops
    and dungeon jackpots and makes *Arrows of Dispelling* scarce (`<= 5` per curated store, `<= 2`
    enemy drops, capped chests).
  - **EEex Challenge Mode runtime (`370`, optional, Challenge Mode group member, requires EEex):**
    Adds `Options -> EEex Options -> Challenge Mode` with run-purity tracking (`CBR_CHM_PURE`),
    rogue trap limits, *Skull Trap* caps, *Wish*/*Time Stop* chain limits (plus optional 2e RAW
    no-hostile *Time Stop* toggle), in-combat party reform lock, and live-toggleable Ascension
    Balthazar persuasion gating.
- **Carries everything from `0.1.12`** (`Chriz Object Pool v0.1.0` 32,768th-game-object bug fix,
  `Combat & Targeting Quality of Life` `704`, `Leveled Spell Audio & Rest Buff-Expiry Coalescing`
  `703`, in-game Save & Debug ZIP exporter, `Dragonspear UI++` EET 2.7 startup bridge `640`,
  `Classic Grouped Weapon Proficiencies` `702`, `Merchant Vigilance, Store Stealing & Fence
  Economy` `701`, and `BG Rebalance` insect-swarm aura immunity `303`).

## Known issues

- Standalone `v0.8.15` passed its Wave 1 unit suite (`38/38` checks + `3/3` doc checks). A full
  combined 72-run EET installation and end-to-end campaign playthrough remain separate.
- The setup carries a Tauri updater signature. Windows may show an unknown-publisher warning
  because the setup has no Windows Authenticode signature.

## Installing and updating

- For a first-time setup, download
  [Chriz.Easy.BG_0.1.13_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.13/Chriz.Easy.BG_0.1.13_x64-setup.exe)
  from the [v0.1.13 release page](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.13).
  Run the setup and choose **New installation**.
- To update the app, choose **Updates -> Update CEBG app**. For collection **0.1.10**, choose
  **New installation** to build a separate installation for your next playthrough.
- For help, see the [troubleshooting and backup guide](troubleshooting.md).

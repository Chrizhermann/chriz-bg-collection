# Chriz Easy BG 0.1.11

App **0.1.11** bundles collection **0.1.8**. Chris's Recommended includes **482 default
components across 71 install runs and 57 mods**. See the
[package acceptance record](package-acceptance-0.1.11-2026-12-02.md) for release verification.

## Highlights

- **Combat & Targeting Quality of Life (`Chriz BG Modpack v0.2.0-alpha.28`, component `704`,
  default ON, EEex).** Smooths combat micro and targeting across BG:EE, SoD, BG2:EE, and EET:
  - **Ranged & Summoned Weapon Depletion Safety:** Automatically switches depleted quivers or
    thrown weapon stacks to a backup ranged stack/weapon (or equips melee) and halts active
    *Attack* orders so characters never charge into melee bare-fisted when ammo or summoned
    weapons expire, while keeping the current target across manual Quick Weapon switches.
  - **Interrupted Item Windup Round Refund:** Refunds the 6-second personal round when an item,
    wand, scroll, or potion windup is cancelled before delivery without resetting existing
    cooldowns.
  - **True `4:3` Isometric Cone Geometry:** Aligns cone spell hit detection and AoE targeting
    overlays in true `4:3` isometric ground space with smooth 2-degree arc steps and a 24-pixel
    forward close-range grace window.
- **Carries everything from `0.1.10`** (`Leveled Spell Audio & Rest Buff-Expiry Coalescing` `703`,
  in-game Save & Debug ZIP exporter, `Dragonspear UI++` EET 2.7 startup bridge `640`,
  `Classic Grouped Weapon Proficiencies` `702`, `Merchant Vigilance, Store Stealing & Fence
  Economy` `701`, and `BG Rebalance v0.8.14` insect-swarm aura immunity `303`).

## Known issues

- Static release-intake and collection checks passed for `v0.2.0-alpha.28` component `704` across
  all `2.7.3.0` executable patterns, synthetic/extracted WeiDU `249` install/uninstall fixtures,
  and live `IWD:EE 2.7.3.0 + EEex v1.3.1` + `BG2:EE 2.7.3.0` quiet labs. A full combined 71-run
  EET installation and end-to-end live playthrough remain separate.
- The setup carries a Tauri updater signature. Windows may show an unknown-publisher warning
  because the setup has no Windows Authenticode signature.

## Installing and updating

- For a first-time setup, download
  [Chriz.Easy.BG_0.1.11_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.11/Chriz.Easy.BG_0.1.11_x64-setup.exe)
  from the [v0.1.11 release page](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.11).
  Run the setup and choose **New installation**.
- To update the app, choose **Updates -> Update CEBG app**. For collection **0.1.8**, choose
  **New installation** to build a separate installation for your next playthrough.
- For help, see the [troubleshooting and backup guide](troubleshooting.md).

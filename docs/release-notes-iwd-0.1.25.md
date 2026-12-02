# Chriz Easy IWD 0.1.25

App **0.1.25** bundles collection **0.1.32** (hotpatch base `iwd-0.1.32`). Chris's Recommended
includes **155 default components across 37 install runs and 36 mods**, with **18 recruitable
companions**. See the [package acceptance record](package-acceptance-iwd-0.1.25-2026-12-02.md) for
release verification.

## Highlights

- **Pins `Chriz BG Modpack v0.2.0-alpha.28` and enables component `704` (*Combat & Targeting
  Quality of Life*, default ON, EEex).** Smooths combat micro and targeting across IWD:EE:
  - **Ranged & Summoned Weapon Depletion Safety:** Switches depleted quivers or thrown stacks to
    a backup ranged stack/weapon (or equips melee) and halts active *Attack* orders instead of
    charging bare-fisted when ammo or summoned weapons run out, and preserves the current target
    across manual Quick Weapon switches.
  - **Interrupted Item Windup Round Refund:** Refunds the 6-second personal round when an item,
    wand, scroll, or potion windup is cancelled before delivery without resetting existing
    cooldowns.
  - **True `4:3` Isometric Cone Geometry:** Aligns cone spell hit detection and AoE targeting
    overlays in true `4:3` isometric ground space with smooth 2-degree arc steps and a 24-pixel
    forward close-range grace window (verified live in quiet `IWD:EE 2.7.3.0 + EEex v1.3.1` lab
    testing).
- Carries everything from `0.1.19`–`0.1.24` (`Leveled Spell Audio & Rest Buff-Expiry Coalescing`
  `703`, in-game Save & Debug ZIP exporter, `Classic Grouped Weapon Proficiencies` `702`,
  `Chriz IWD Encounters v0.3.6` with hotpatch `426`, `BG Rebalance v0.8.14` insect-swarm aura
  immunity `303`, and `Chriz IWD Party AI v0.1.0`).

## Testing and verification

- Built from clean detached `origin/main` after PR merge, verified with zero test-only binary
  markers, passed Tauri Minisign verification and loopback NSIS updater download checks, and
  passed Windows Defender offline scan (`exit 0`).

## Installing and updating

- On app **0.1.7–0.1.24**, choose **Updates -> Update Chriz Easy IWD app**. Existing games remain
  untouched.
- On **0.1.1–0.1.6** or for a first-time setup, download and run
  [Chriz.Easy.IWD_0.1.25_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.25/Chriz.Easy.IWD_0.1.25_x64-setup.exe)
  from the [v0.1.25 release page](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.25).

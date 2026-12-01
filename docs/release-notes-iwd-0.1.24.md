# Chriz Easy IWD 0.1.24

App **0.1.24** bundles collection **0.1.31** (hotpatch base `iwd-0.1.31`). Chris's Recommended
includes **154 default components across 37 install runs and 36 mods**, with **18 recruitable
companions**. See the [package acceptance record](package-acceptance-iwd-0.1.24-2026-12-02.md) for
release verification.

## Highlights

- **Pins `Chriz BG Modpack v0.2.0-alpha.27` and enables component `703` (*Leveled Spell Audio
  & Rest Buff-Expiry Coalescing*, default ON, EEex).** Tames clipping and repetitive spell audio
  across IWD:EE without touching `.SPL` files: silences *Grease*, *Web*, and *Entangle* area loops,
  restricts *Grease* and *Web* hit sounds to initial entry, levels 18 clipping spell and expiry
  sounds, and coalesces simultaneous burst expiry sounds on rest and travel via `M_CBMSND.lua` +
  `CBMSND.db`.
- **In-game Save & Debug ZIP exporter (from PR #187).** Bundles the launcher and in-game Save &
  Debug diagnostic bundle exporter.
- Carries everything from `0.1.19`–`0.1.23` (`Classic Grouped Weapon Proficiencies` `702`,
  `Chriz IWD Encounters v0.3.6` with hotpatch `426`, `BG Rebalance v0.8.14` insect-swarm aura
  immunity `303`, and `Chriz IWD Party AI v0.1.0`).

## Testing and verification

- Built from clean detached `origin/main` after PR merge, verified with zero test-only binary
  markers, passed Tauri Minisign verification and loopback NSIS updater download checks, and
  passed Windows Defender offline scan (`exit 0`).

## Installing and updating

- On app **0.1.7–0.1.23**, choose **Updates -> Update Chriz Easy IWD app**. Existing games remain
  untouched.
- On **0.1.1–0.1.6** or for a first-time setup, download and run
  [Chriz.Easy.IWD_0.1.24_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.24/Chriz.Easy.IWD_0.1.24_x64-setup.exe)
  from the [v0.1.24 release page](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.24).

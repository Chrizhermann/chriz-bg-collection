# Chriz Easy IWD 0.1.30

App **0.1.30** bundles collection **0.1.37** (hotpatch base `iwd-0.1.37`). Chris's Recommended
includes **156 default components across 38 install runs and 37 mods**, with **18 recruitable
companions**. See the [package acceptance record](package-acceptance-iwd-0.1.30-2026-12-09.md) for
release verification.

## Highlights

- **High-FPS frame pacing & EEex Options stability (`BuffBot v1.16.4`, `BG Rebalance v0.8.16`, `Chriz BG Modpack v0.2.0-alpha.30`):**
  - **New Modpack component `705` (`cbm_infinity_ui_frame_throttle`, mandatory when EEex + Infinity UI++Core Component `0` are selected):** Throttles Infinity UI++'s per-frame `RG_RADAR_PC` party effect/NPC bar scans and caches IDS lookups so uncapped FPS remains smooth with companions.
  - **EEex Options tab-switch crash fix & label persistence (`701` `CZSTL.lua`, `BuffBot v1.16.4` `BfBotThm.lua`):** Guards `_G.storeScreen` C++ access behind `_IsStoreScreenActive()` so switching tabs in `EEex Options` with no open store no longer crashes, keeps `Store & Fence` and `BuffBot` labels translated across `L_en_US` reloads, eliminates idle `15 Hz` enemy scans in Combat Quick Loot (`696`), and gates BuffBot's global `BeforeListRenderingItem_Enabled` hook cleanly to `BUFFBOT_MAIN`.
- **Multiplayer guest preset persistence (`BuffBot v1.16.4`, carrying `v1.16.3`):** Connected multiplayer guests persist their BuffBot presets locally (`buffbot_mp_guest.lua` + `baldur.ini` fallback) across host save reloads (`hotpatches/*/catalog.toml` ignores `buffbot_mp_guest.lua` as runtime state).
- Carries everything from `0.1.20`–`0.1.29` (`Chriz IWD Encounters v0.3.7` *Hold Person* /
  *Hold Animal* fix + hotpatch `125`, `Chriz Object Pool v0.1.0`, `701`–`704`, and `Chriz IWD Party AI v0.1.0`).

## Installing and updating

- On app **0.1.7–0.1.29**, choose **Updates -> Update Chriz Easy IWD app**. Existing games and saves
  stay untouched (and existing installs can update BuffBot in-place via **Updates -> BuffBot**).
- On **0.1.1–0.1.6** or for a first-time setup, download and run
  [Chriz.Easy.IWD_0.1.30_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.30/Chriz.Easy.IWD_0.1.30_x64-setup.exe)
  from the [v0.1.30 release page](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.30).

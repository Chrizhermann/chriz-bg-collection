# Chriz Easy BG 0.1.15

App **0.1.15** bundles collection **0.1.12**. Chris's Recommended includes **490 default
components across 72 install runs and 58 mods**. See the
[package acceptance record](package-acceptance-0.1.15-2026-12-09.md) for release verification.

## Highlights

- **High-FPS frame pacing & zero idle background scans (`BuffBot v1.16.4`, `BG Rebalance v0.8.16`, `Chriz BG Modpack v0.2.0-alpha.30`):**
  - **New component `705` (`cbm_infinity_ui_frame_throttle`, mandatory when both EEex and Infinity UI++ are selected):** Throttles Infinity UI++'s per-frame `RG_RADAR_PC` party effect-bar and NPC-bar scans and caches IDS lookups so frame rates remain smooth as companions join under Uncap FPS.
  - **EEex Options tab-switch crash fix & label persistence (`701` `CZSTL.lua`, `370` `CBRCHM.lua`, `BuffBot v1.16.4` `BfBotThm.lua`):** Guards `_G.storeScreen` C++ access behind `_IsStoreScreenActive()` so switching away from **Store & Fence** without an open store (e.g. clicking **Challenge Mode** on the Title Screen) no longer crashes, skips redundant INI writes on tab close, and keeps `Challenge Mode`, `Store & Fence`, and `BuffBot` translations intact across `L_en_US` translation reloads.
  - **Zero idle background scans:** Removes idle `15 Hz` enemy line-of-sight scans in Challenge Mode (`370`) and Combat Quick Loot (`696`, 0 idle scans when closed), pre-parses `[ENEMY]` / `'See([EVILCUTOFF])'` / `'See([PC])'` (`121`) once instead of every tick, throttles room-effects (`698`) and utility XP (`610`/`611`) idle refreshes, and gates BuffBot's global `BeforeListRenderingItem_Enabled` hook so per-cell font sizing runs only while `BUFFBOT_MAIN` is open.
- **Multiplayer guest preset persistence (`BuffBot v1.16.4`, carrying `v1.16.3`):** Connected multiplayer guests retain their locally configured BuffBot presets, Quick Menu headers, classifiers, and summon/clone setups across host save reloads and mid-session character handovers (`buffbot_mp_guest.lua` + `baldur.ini` fallback).
- **Carries everything from `0.1.14`** (Candlekeep Prologue `.CHR` banking fix & save healing `650`/`652`, Challenge Mode Wave 1 across item/wand/potion/Slayer/grenade/arrow balance, `Chriz Object Pool v0.1.0` 32,768-object fix, `701`–`704`, and `303`).

## Known issues

- Verified across mod suites, WeiDU `249.00` archive/synthetic installs, and a live `BG2:EE 2.7.3.0` + `EEex v1.3.1` quiet-lab menu & 5-second idle-telemetry run (`0` crashes, `0` idle scans). A full combined 72-run EET installation remains separate.
- The setup carries a Tauri updater signature. Windows may show an unknown-publisher warning because the setup has no Windows Authenticode signature.

## Installing and updating

- For a first-time setup, download
  [Chriz.Easy.BG_0.1.15_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.15/Chriz.Easy.BG_0.1.15_x64-setup.exe)
  from the [v0.1.15 release page](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.15).
  Run the setup and choose **New installation**.
- To update the app, choose **Updates -> Update CEBG app**. Existing games and saves remain untouched (already installed games with BuffBot can also update BuffBot directly via **Updates -> BuffBot**).
- For help, see the [troubleshooting and backup guide](troubleshooting.md).

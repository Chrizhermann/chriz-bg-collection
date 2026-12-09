# Chriz Easy IWD 0.1.31

App **0.1.31** bundles collection **0.1.38** (hotpatch base `iwd-0.1.38`). Chris's Recommended
includes **156 default components across 38 install runs and 37 mods**, with **18 recruitable
companions**. See the [package acceptance record](package-acceptance-iwd-0.1.31-2026-12-10.md) for
release verification.

## Highlights

- **Native Store & Fence HUD and wide caught dialog (`Chriz BG Modpack v0.2.0-alpha.31`, component `701`):**
  - **Engraved `STORE_CHOOSER` HUD on default UI:** Replaces the plain grey store badge with an engraved `CZSTL_TierBadge` above `DONE` and a 2-line `CZSTL_StatusWell` placed cleanly to the right of the four store/temple/inn mode buttons so multi-service temple shops never overlap. Custom UIs (`Lefreut UI-IWDEE`, `Infinity UI++`) with different `STORE_CHOOSER` geometry skip the extra HUD safely while keeping the full stealing mechanics active (community UI feedback welcome).
  - **Wide native `GUIERR6` caught modal (`CZSTL_CAUGHT`):** Replaces the narrow popup with the full-width `GUIERR6` window, twin fine/refusal buttons, a single `Step Back` fallback on minor slips, full `Gold` / `Reputation` copy without shorthand, stack counts stripped from item names, and `UpdateBuySellPanel()` run immediately before opening the modal so stolen stock disappears cleanly.
- **Carries everything from `0.1.30`** (`BuffBot v1.16.4` + `BG Rebalance v0.8.16` + `Chriz BG Modpack v0.2.0-alpha.30` FPS pacing fixes, mandatory `EEex + Infinity UI++` component `705`, `EEex_Options` crash fix, multiplayer guest BuffBot preset persistence, `Chriz IWD Encounters v0.3.7`, `Chriz Object Pool v0.1.0`, and `Chriz IWD Party AI v0.1.0`).

## Installing and updating

- On app **0.1.7–0.1.30**, choose **Updates -> Update Chriz Easy IWD app**. Existing games and saves
  stay untouched (and existing installs can update BuffBot in-place via **Updates -> BuffBot**).
- On **0.1.1–0.1.6** or for a first-time setup, download and run
  [Chriz.Easy.IWD_0.1.31_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.31/Chriz.Easy.IWD_0.1.31_x64-setup.exe)
  from the [v0.1.31 release page](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.31).

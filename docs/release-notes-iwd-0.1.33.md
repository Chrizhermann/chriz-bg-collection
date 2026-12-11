# Chriz Easy IWD 0.1.33

App **0.1.33** bundles collection **0.1.41** (hotpatch base `iwd-0.1.41`). Chris's Recommended
includes **157 default components across 38 install runs and 37 mods**, with **18 recruitable
companions**. See the [package acceptance record](package-acceptance-iwd-0.1.33-2026-12-11.md) for
release verification.

## Highlights

- **Purist Default UI search bars (`Chriz BG Modpack v0.2.0-alpha.32`, component `706`):**
  - Adds native dark carved-stone search bars (`Ctrl+F` and icon toggles) cleanly into default `INVENTORY`, `ITEM_DESCRIPTION` (open bags/containers), and `STORE_BUYSELL` with live gold matched-slot borders, companion portrait hit badges, closed holding-container badges, and non-destructive store item-list filtering (requires EEex; skips `Lefreut's Enhanced UI` / `Infinity UI++`).
- **Multiplayer unassigned-caster read-only lock (`BuffBot v1.17.1`):**
  - Locks party characters, summons, and clones not assigned to the local player read-only as casters in multiplayer (dimmed tab tooltip and 9-language read-only notice, no `UDAux` edits on remote slots, auto-select of the first locally controlled character on open, and live refresh if Character Arbitration changes), while keeping all party members selectable as buff recipients and eliminating false `caster_not_controlled` warnings when guests load a host save.
- **Carries everything from `0.1.32`** (`BuffBot v1.17.0` Classic Enhanced Edition themes, IWD ice-slate HUD button & 3-slice search bar, `0.1.31` engraved `STORE_CHOOSER` HUD & wide `GUIERR6` Caught modal, `0.1.30` high-FPS pacing fixes + component `705`, `EEex_Options` crash fix, multiplayer guest BuffBot preset persistence, `Chriz IWD Encounters v0.3.7`, `Chriz Object Pool v0.1.0`, and `Chriz IWD Party AI v0.1.0`).

## Installing and updating

- On app **0.1.7–0.1.32**, choose **Updates -> Update Chriz Easy IWD app**. Existing games and saves
  stay untouched (and existing installs can update BuffBot in-place via **Updates -> BuffBot**).
- On **0.1.1–0.1.6** or for a first-time setup, download and run
  [Chriz.Easy.IWD_0.1.33_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.33/Chriz.Easy.IWD_0.1.33_x64-setup.exe)
  from the [v0.1.33 release page](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.33).

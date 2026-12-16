# Chriz Easy IWD 0.1.37

App **0.1.37** bundles collection **0.1.44** (hotpatch base `iwd-0.1.44`). Chris's Recommended
includes **158 default components across 38 install runs and 37 mods**, with **18 recruitable
companions**. See the [package acceptance record](package-acceptance-iwd-0.1.37-2026-12-16.md) for
release verification.

## Highlights

- **In-game Quality of Life (EEex Options -> Quality of Life):**
  - **Live in-game toggle menu (`M_CBMQOL.lua` v1.0.0):** Toggle quality-of-life conveniences directly in **Options -> EEex -> Quality of Life** at any time — saved in `Baldur.lua`, taking effect immediately without reinstalling or restarting.
  - **Out-of-Combat Movement Speed (`Off` / `+50%` / `+100%` / `+150%`, default `Off`):** Uses live EEex combat detection so the speed bonus drops immediately on enemy contact, stacks cleanly without permanent timed effects, and optionally extends to familiars and summons (*Affect Familiars & Summons*, default `On`).
  - **Out-of-Combat Casting Speed (`Off` / `On`, default `Off`):** Grants instant casting and zero aura delay strictly outside combat and restores original casting speed / gear modifiers the moment combat starts or the toggle is switched off.
  - **Fast Trap Detection (`On` by default):** Toggles the ~1-second (15-tick) trap detection interval live without reinstalling (coexists cleanly with existing `M_CZFT.lua` installs).
  - **Unpaused Inventory (`Off` / `In Combat Only` / `Always`, default `Off`):** Controls whether opening the inventory leaves the game world unpaused in combat or at all times.
  - **One-click patch for existing installations & automatic on new installs:** Existing installations can add or remove the in-game Quality of Life module at any time via **Updates -> In-game Quality of Life** without touching saves or WeiDU install order. Every new installation includes it automatically.
- **Cleaner Tweaks Anthology selection (`0.1.44`):**
  - Removes the legacy install-time Tweaks Anthology movement/casting speed choices (`3340–3347`) from new installations so there is no overlap or conflict with the live in-game EEex Quality of Life tab.
- **Carries everything from `0.1.36`, `0.1.35` & `0.1.34`** (`BuffBot v1.18.0` Auto-Pause: Spell Cast suppression during buff runs, `BG Rebalance v0.8.18`, `Chriz BG Modpack v0.2.0-alpha.32` `706` Purist Default UI `Ctrl+F` search bars, `Chriz IWD Encounters v0.3.7`, `Chriz Object Pool v0.1.0`, and `Chriz IWD Party AI v0.1.0`).

## Installing and updating

- On app **0.1.7–0.1.36**, choose **Updates -> Update Chriz Easy IWD app**. Existing games and saves
  stay untouched — once updated, open **Updates -> In-game Quality of Life** to patch the new EEex
  Quality of Life tab onto any existing installation in one click.
- On **0.1.1–0.1.6** or for a first-time setup, download and run
  [Chriz.Easy.IWD_0.1.37_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.37/Chriz.Easy.IWD_0.1.37_x64-setup.exe)
  from the [v0.1.37 release page](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.37).

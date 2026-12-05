# Chriz Easy IWD 0.1.28

App **0.1.28** bundles collection **0.1.35** (hotpatch base `iwd-0.1.35`). Chris's Recommended
includes **156 default components across 38 install runs and 37 mods**, with **18 recruitable
companions**. See the [package acceptance record](package-acceptance-iwd-0.1.28-2026-12-05.md) for
release verification.

## Highlights

- **Hold Person & Hold Animal fix (`Chriz IWD Encounters v0.3.7`, component `120` + hotpatch `125`):**
  - Repairs an EE Fixpack bug on IWD:EE where *Hold Person* (Priest `SPPR208`, Wizard `SPWI306`,
    trap/special `SPPR989`, Wild Mage `SPWM122`) and *Hold Animal* (`SPPR305`) had a `0%` success
    rate because a save-gated `GENERAL != 0` immunity filter aborted paralysis whenever a target
    failed its saving throw.
  - **Existing `0.1.1`–`0.1.27` installations:** Apply the one-click hotpatch
    `chriz-iwd-encounters-0.3.7-hold-spells` in the app's **Updates** tab; it fixes current saves
    immediately (just save and restart the game).
- **BG Rebalance v0.8.15 archive sync:** Carries the `chriz-bg-rebalance v0.8.15` sync from collection `0.1.34`.
- Carries everything from `0.1.20`–`0.1.27` (`Chriz Object Pool v0.1.0` 32,768-object fix +
  hotpatch, `BG Rebalance v0.8.15` `303`/`361`, `Combat & Targeting Quality of Life` `704`,
  `Leveled Spell Audio & Rest Buff-Expiry Coalescing` `703`, in-game Save & Debug ZIP exporter,
  `Classic Grouped Weapon Proficiencies` `702`, `Chriz IWD Encounters v0.3.6` with hotpatch `426`,
  and `Chriz IWD Party AI v0.1.0`).

## Installing and updating

- On app **0.1.7–0.1.27**, choose **Updates -> Update Chriz Easy IWD app** (and apply the
  **Hold Person & Hold Animal fix** hotpatch for existing installations). Existing games and saves
  stay untouched.
- On **0.1.1–0.1.6** or for a first-time setup, download and run
  [Chriz.Easy.IWD_0.1.28_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.28/Chriz.Easy.IWD_0.1.28_x64-setup.exe)
  from the [v0.1.28 release page](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.28).

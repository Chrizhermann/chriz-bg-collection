# Chriz Easy BG 0.1.14

App **0.1.14** bundles collection **0.1.11**. Chris's Recommended includes **490 default
components across 72 install runs and 58 mods**. See the
[package acceptance record](package-acceptance-0.1.14-2026-12-06.md) for release verification.

## Highlights

- **Candlekeep Prologue `.CHR` banking fix & automatic save healing (`Chriz BG Modpack
  v0.2.0-alpha.29`, Challenge Mode components `650` / `652`):**
  - Fixes a bug where exporting a character as `.CHR` during EET's Candlekeep Prologue
    (`CHAPTER == 0`) and importing them into a run left characters permanently stuck in
    `initializing + chrPending` with a blocked Level-Up button across Chapter 1, Chapter 2, and
    beyond.
  - `R.Export` now writes a valid `chrTransfer` receipt during prologue `.CHR` exports,
    `R.ReconcileCHR` reconciles prologue `.CHR` imports cleanly into Chapter 1+ (preserving dual-class
    thresholds), and `R.ManualOwnership` completes paused unmarshal/promotion when loading saves.
  - **Already affected saves heal automatically on load.** Players on existing `Chriz Easy BG
    <= 0.1.13` installations with Challenge Mode Campaign XP Banking (`650`/`652`) can also apply
    the standalone `bank_runtime.lua` drop-in file from the
    [Chriz BG Modpack v0.2.0-alpha.29 release](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.29)
    directly into `<game>/chriz-bg-modpack/campaign-xp/runtime/xp-banking-native/bank_runtime.lua`
    without reinstalling.
- **Carries everything from `0.1.13`** (`BG Rebalance v0.8.15` Challenge Mode Wave 1 across item,
  wand, potion, Slayer, grenade, and arrow balance + EEex `Challenge Mode` options tab,
  `Chriz Object Pool v0.1.0` 32,768th-game-object bug fix, `Combat & Targeting Quality of Life` `704`,
  `Leveled Spell Audio & Rest Buff-Expiry Coalescing` `703`, in-game Save & Debug ZIP exporter,
  `Dragonspear UI++` EET 2.7 startup bridge `640`, `Classic Grouped Weapon Proficiencies` `702`,
  `Merchant Vigilance, Store Stealing & Fence Economy` `701`, and `BG Rebalance` insect-swarm aura
  immunity `303`).

## Known issues

- Static release-intake and collection checks passed for `v0.2.0-alpha.29` (`49` synced Campaign XP
  package files, `3,054` modpack CI tests incl. 4 Candlekeep Prologue `.CHR` export/import & save
  healing regression tests, and deterministic archive verification). A full combined 72-run EET
  installation remains separate.
- The setup carries a Tauri updater signature. Windows may show an unknown-publisher warning
  because the setup has no Windows Authenticode signature.

## Installing and updating

- For a first-time setup, download
  [Chriz.Easy.BG_0.1.14_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.14/Chriz.Easy.BG_0.1.14_x64-setup.exe)
  from the [v0.1.14 release page](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.14).
  Run the setup and choose **New installation**.
- To update the app, choose **Updates -> Update CEBG app**. For collection **0.1.11**, choose
  **New installation** to build a separate installation for your next playthrough (or use the
  standalone `bank_runtime.lua` hotfix file from Modpack `v0.2.0-alpha.29` for existing `650`/`652`
  installs).
- For help, see the [troubleshooting and backup guide](troubleshooting.md).

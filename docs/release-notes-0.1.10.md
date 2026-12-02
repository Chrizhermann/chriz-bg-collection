# Chriz Easy BG 0.1.10

App **0.1.10** bundles collection **0.1.7**. Chris's Recommended includes **481 default
components across 71 install runs and 57 mods**. See the
[package acceptance record](package-acceptance-0.1.10-2026-12-02.md) for release verification.

## Highlights

- **Leveled Spell Audio & Rest Buff-Expiry Coalescing (`Chriz BG Modpack v0.2.0-alpha.27`,
  component `703`, default ON, EEex).** Tames clipping and repetitive spell audio across BG:EE,
  SoD, BG2:EE, and EET without touching Spell Revisions `.SPL` resources: silences the
  continuous *Grease*, *Web*, and *Entangle* area loops, limits *Grease* and *Web* creature
  sounds to initial entry, levels 18 loud spell and expiry sounds (with clean `-18 dB` / `-12 dB`
  peak-limited `.wav` replacements), and uses EEex (`M_CBMSND.lua` + `CBMSND.db`) to coalesce
  simultaneous same-resref sound bursts and buff-expiry cascades on rest or area travel into a
  single clean sound.
- **In-game Save & Debug ZIP exporter (from PR #187).** Adds an in-game Save & Debug UI
  module and launcher integration to export saves and diagnostic logs cleanly into one ZIP bundle.
- **Carries everything from `0.1.9`** (`Dragonspear UI++` EET 2.7 startup bridge `640`, `Classic
  Grouped Weapon Proficiencies` `702`, `Merchant Vigilance, Store Stealing & Fence Economy`
  `701`, and `BG Rebalance v0.8.14` insect-swarm aura immunity `303`).

## Known issues

- Static release-intake and collection checks passed for `v0.2.0-alpha.27` component `703` across
  all shipped assets and CI fixtures (`BG:EE`, `BG2:EE`, and `IWD:EE` pattern checks plus
  `chriz-bg-magic` offline WeiDU tests). A full combined 71-run EET installation and end-to-end
  live playthrough remain separate.
- The setup carries a Tauri updater signature. Windows may show an unknown-publisher warning
  because the setup has no Windows Authenticode signature.

## Installing and updating

- For a first-time setup, download
  [Chriz.Easy.BG_0.1.10_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.10/Chriz.Easy.BG_0.1.10_x64-setup.exe)
  from the [v0.1.10 release page](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.10).
  Run the setup and choose **New installation**.
- To update the app, choose **Updates -> Update CEBG app**. For collection **0.1.7**, choose
  **New installation** to build a separate installation for your next playthrough.
- For help, see the [troubleshooting and backup guide](troubleshooting.md).

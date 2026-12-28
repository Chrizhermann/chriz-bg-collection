# Chriz Easy BG 0.1.31

**Bundled collection:** `0.1.27` (unchanged from `0.1.30`)  
**Recommended setup:** `501` default components across `75` install runs and `59` mods  
**Installer build:** Windows x64 NSIS setup with in-app updater feed (`alpha` channel)

## Highlights

- **Saved mod choices — Export, Import & 1-click Copy (inside Customize):**
  - Keeps the main install screen and launcher hero uncluttered; everything lives under **Customize -> Saved mod choices** (plus **Export mod choices…** inside the collapsed **Installed mods** drawer on existing installations).
  - **1-click Copy from installed game:** When starting a new installation on the same PC, copy every toggle, typed setting, and manual-mod pause directly from an existing installation (single-click button for one install, dropdown selector when you have multiple).
  - **Portable JSON Export & Import (`chriz-mod-choices` v1):** Save your customized setup to a clean JSON file with zero local paths or personal data, and load it on another PC or before a fresh reinstall. Also accepts an installation's existing `install-receipt.json` as a fallback.
  - **Cross-version safe:** Records the recipe defaults active at export time so future collection updates keep every option you explicitly changed (resolving conflicts against shifted defaults) while letting untouched options adopt new recommended defaults. Removed or changed options are listed cleanly inside collapsible compatibility notes.
- **Carries everything from [`0.1.30`](release-notes-0.1.30.md)** (*BG Rebalance v0.8.22* Run Modes & Certificate UI fix and *Chriz BG Modpack v0.2.0-alpha.39* Banked XP readout on Character Record).

## Installing and updating

- On app **0.1.0–0.1.30**, choose **Updates -> Update CEBG app**. Existing games and saves remain untouched.
- For a first-time setup, download and run
  [Chriz.Easy.BG_0.1.31_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.31/Chriz.Easy.BG_0.1.31_x64-setup.exe)
  from the [v0.1.31 release page](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.31).
- The setup carries a Tauri updater signature. Windows may show an unknown-publisher warning because the setup has no Windows Authenticode signature.

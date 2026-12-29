# Chriz Easy BG 0.1.33

**Bundled collection:** `0.1.28` (unchanged from `0.1.32`)  
**Recommended setup:** `501` default components across `75` install runs and `59` mods  
**Installer build:** Windows x64 NSIS setup with in-app updater feed (`alpha` channel)

## Highlights

- **Save & Debug ZIP export & saved-game listing fix on Windows (`chriz-easy-bg #1`):**
  - Fixes a Windows path-normalization bug where the isolated save folder's ownership marker (`.chriz-managed-install.json`, recorded with forward-slash verbatim paths `//?/...`) failed to match the installation's canonical Windows root (`\\?\...`), causing saved-game listing and **Save & Debug ZIP** export (both from the launcher and via the in-game debug hotkey) to reject valid managed installations with *"saved-game folder belongs to a different installation"*.
  - Genuine ownership mismatches (a save folder owned by another installation) continue to be refused as before.
- **Carries everything from [`0.1.32`](release-notes-0.1.32.md)** (*BuffBot `v1.18.1`*, *Saved mod choices* export/import/1-click copy, *BG Rebalance v0.8.22*, *Chriz BG Modpack v0.2.0-alpha.39*, Unified Run Modes, and *Chriz Item Randomiser v1.1.2*).

## Installing and updating

- On app **0.1.0–0.1.32**, choose **Updates -> Update CEBG app**. Existing games and saves remain untouched.
- For a first-time setup, download and run
  [Chriz.Easy.BG_0.1.33_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.33/Chriz.Easy.BG_0.1.33_x64-setup.exe)
  from the [v0.1.33 release page](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.33).
- The setup carries a Tauri updater signature. Windows may show an unknown-publisher warning because the setup has no Windows Authenticode signature.

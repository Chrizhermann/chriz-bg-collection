# Chriz Easy IWD 0.1.46

**Bundled collection:** `0.1.52` (unchanged from `0.1.45`, hotpatch base `iwd-0.1.52`)  
**Recommended setup:** `160` default components across `39` install runs and `38` mods (**18 recruitable companions**)  
**Installer build:** Windows x64 NSIS setup with in-app updater feed (`updates` channel)

## Highlights

- **Save & Debug ZIP export & saved-game listing fix on Windows:**
  - Fixes a Windows path-normalization bug where the isolated save folder's ownership marker (`.chriz-managed-install.json`, recorded with forward-slash verbatim paths `//?/...`) failed to match the installation's canonical Windows root (`\\?\...`), causing saved-game listing and **Save & Debug ZIP** export (both from the launcher and via the in-game debug hotkey) to reject valid managed installations with *"saved-game folder belongs to a different installation"*.
  - Genuine ownership mismatches (a save folder owned by another installation) continue to be refused as before.
- **Carries everything from [`0.1.45`](release-notes-iwd-0.1.45.md)** (*BuffBot `v1.18.1`*, *Saved mod choices* export/import/1-click copy, *BG Rebalance v0.8.22*, and *Chriz BG Modpack v0.2.0-alpha.39*).

## Installing and updating

- On app **0.1.7–0.1.45**, choose **Updates -> Update Chriz Easy IWD app**. Existing games and saves remain untouched.
- On **0.1.1–0.1.6** or for a first-time setup, download and run
  [Chriz.Easy.IWD_0.1.46_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.46/Chriz.Easy.IWD_0.1.46_x64-setup.exe)
  from the [v0.1.46 release page](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.46).
- The setup carries a Tauri updater signature. Windows may show an unknown-publisher warning because the setup has no Windows Authenticode signature.

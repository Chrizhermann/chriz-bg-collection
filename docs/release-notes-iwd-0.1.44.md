# Chriz Easy IWD 0.1.44

**Bundled collection:** `0.1.51` (unchanged from `0.1.43`, hotpatch base `iwd-0.1.51`)  
**Recommended setup:** `160` default components across `39` install runs and `38` mods (**18 recruitable companions**)  
**Installer build:** Windows x64 NSIS setup with in-app updater feed (`updates` channel)

## Highlights

- **Saved mod choices — Export, Import & 1-click Copy (inside Customize):**
  - Keeps the main install screen and launcher hero uncluttered; everything lives under **Customize -> Saved mod choices** (plus **Export mod choices…** inside the collapsed **Installed mods** drawer on existing installations).
  - **1-click Copy from installed game:** Copy every toggle, typed setting, and manual-mod pause directly from an existing installation when starting a fresh setup on the same PC.
  - **Portable JSON Export & Import (`chriz-mod-choices` v1):** Save your customized choices to a clean JSON file with zero local paths or personal data, and load it on another PC or before a reinstall. Also accepts an installation's existing `install-receipt.json` as a fallback.
  - **Cross-version safe:** Untouched options adopt newer collection defaults while every explicit change you made is preserved, with collapsible compatibility notes for any removed or changed option.
- **Carries everything from [`0.1.43`](release-notes-iwd-0.1.43.md)** (*BG Rebalance v0.8.22* & *Chriz BG Modpack v0.2.0-alpha.39* synchronized pins).

## Installing and updating

- On app **0.1.7–0.1.43**, choose **Updates -> Update Chriz Easy IWD app**. Existing games and saves remain untouched.
- On **0.1.1–0.1.6** or for a first-time setup, download and run
  [Chriz.Easy.IWD_0.1.44_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.44/Chriz.Easy.IWD_0.1.44_x64-setup.exe)
  from the [v0.1.44 release page](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.44).
- The setup carries a Tauri updater signature. Windows may show an unknown-publisher warning because the setup has no Windows Authenticode signature.

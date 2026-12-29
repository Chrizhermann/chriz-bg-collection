# Chriz Easy IWD 0.1.45

**Bundled collection:** `0.1.52` (supersedes `0.1.51`, hotpatch base `iwd-0.1.52`)  
**Recommended setup:** `160` default components across `39` install runs and `38` mods (**18 recruitable companions**)  
**Installer build:** Windows x64 NSIS setup with in-app updater feed (`updates` channel)

## Highlights

- **BuffBot `v1.18.1` (was `v1.18.0`):**
  - Discovers CRE-baked innate abilities and spells stored directly in a character's memorized spell list without a matching "known spell" entry, keeps them visible even at `0` remaining uses, and adds a castable quick-button fallback.
  - Unchanged component selections (`[1, 0]`), defaults, and `v10` save schema. Existing Chriz Easy IWD installations can also update BuffBot directly via **Updates -> Update BuffBot** without reinstalling.
- **Carries everything from [`0.1.44`](release-notes-iwd-0.1.44.md)** (*Saved mod choices* export/import/1-click copy, *BG Rebalance v0.8.22*, and *Chriz BG Modpack v0.2.0-alpha.39*).

## Installing and updating

- On app **0.1.7–0.1.44**, choose **Updates -> Update Chriz Easy IWD app**. Existing games and saves remain untouched (to update BuffBot inside an existing game without reinstalling, choose **Updates -> Update BuffBot**).
- On **0.1.1–0.1.6** or for a first-time setup, download and run
  [Chriz.Easy.IWD_0.1.45_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.45/Chriz.Easy.IWD_0.1.45_x64-setup.exe)
  from the [v0.1.45 release page](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.45).
- The setup carries a Tauri updater signature. Windows may show an unknown-publisher warning because the setup has no Windows Authenticode signature.

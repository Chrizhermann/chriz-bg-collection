# Chriz Easy BG 0.1.32

**Bundled collection:** `0.1.28` (supersedes `0.1.27`)  
**Recommended setup:** `501` default components across `75` install runs and `59` mods  
**Installer build:** Windows x64 NSIS setup with in-app updater feed (`alpha` channel)

## Highlights

- **BuffBot `v1.18.1` (was `v1.18.0`):**
  - Discovers CRE-baked innate abilities and spells stored directly in a character's memorized spell list without a matching "known spell" entry (such as Dusk NPC's *Infused Valor* and *Heroic Defense*, as well as many modded/SoD companions).
  - Keeps memorized-only abilities visible in BuffBot even after all daily charges are spent (`count = 0`) and adds a castable quick-button fallback, with unchanged components (`[1, 0]`), defaults, and `v10` save schema.
  - Existing Chriz Easy BG installations can also update BuffBot directly in-app via **Updates -> Update BuffBot** without reinstalling.
- **Carries everything from [`0.1.31`](release-notes-0.1.31.md)** (*Saved mod choices* export/import/1-click copy, *BG Rebalance v0.8.22*, *Chriz BG Modpack v0.2.0-alpha.39*, Unified Run Modes, and *Chriz Item Randomiser v1.1.2*).

## Installing and updating

- On app **0.1.0–0.1.31**, choose **Updates -> Update CEBG app**. Existing games and saves remain untouched (to update BuffBot inside an existing game without reinstalling, choose **Updates -> Update BuffBot**).
- For a first-time setup, download and run
  [Chriz.Easy.BG_0.1.32_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.32/Chriz.Easy.BG_0.1.32_x64-setup.exe)
  from the [v0.1.32 release page](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.32).
- The setup carries a Tauri updater signature. Windows may show an unknown-publisher warning because the setup has no Windows Authenticode signature.

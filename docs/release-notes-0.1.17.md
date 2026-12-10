# Chriz Easy BG 0.1.17

App **0.1.17** bundles collection **0.1.14**. Chris's Recommended includes **490 default
components across 72 install runs and 58 mods**. See the
[package acceptance record](package-acceptance-0.1.17-2026-12-10.md) for release verification.

## Highlights

- **Classic Enhanced Edition UI themes, game-matched HUD button, and 3-slice search bar (`BuffBot v1.17.0`):**
  - **Classic EE themes (`BG1`, `SoD`, `BG2`, light & dark):** Adds stone, leather, and bronze UI themes matching the classic Enhanced Edition panels, auto-matches the initial palette to the active game, and exposes all 6 color-scheme choices cleanly in `EEex Options` across all 9 supported languages.
  - **Multi-game `54×54` actionbar button & 3-slice search bar:** Matches `BFBOTAB.BAM` to each game's native HUD frame (BG2:EE leather/gold, BG1:EE blue-slate/silver, SoD basalt/bronze, IWD:EE ice-slate) and replaces single-slice search input art with a 3-slice `BFBSEAR.BAM` so window resizing and DPI scaling never stretch the magnifying glass.
- **Carries everything from `0.1.16`** (`Chriz BG Modpack v0.2.0-alpha.31` engraved `STORE_CHOOSER` HUD & wide `GUIERR6` Caught modal, `SoD Remix v0.6.18` companion continuity & Boareskyr Bridge lockdown, `0.1.15` high-FPS pacing fixes + component `705` frame throttle, zero idle background scans, `EEex_Options` tab-switch crash fix, and multiplayer guest BuffBot preset persistence).

## Known issues

- Verified across BuffBot offline & `BuffBot-Dev` quiet-lab UI checks (`BfBot.Test.RunAll()` 30/30 phases + `6` theme/search checks), `chriz-bg-collection` unit/integration suites (`cargo test`, Python tooling tests, `own_mod_pins.py check --release`), and CI packaging. A full combined 72-run EET installation and third-party custom-UI tests (`Lefreut` / `Infinity UI++` / `Dragonspear UI++`) remain separate.
- The setup carries a Tauri updater signature. Windows may show an unknown-publisher warning because the setup has no Windows Authenticode signature.

## Installing and updating

- For a first-time setup, download
  [Chriz.Easy.BG_0.1.17_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.17/Chriz.Easy.BG_0.1.17_x64-setup.exe)
  from the [v0.1.17 release page](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.17).
  Run the setup and choose **New installation**.
- To update the app, choose **Updates -> Update CEBG app**. Existing games and saves remain untouched (already installed games with BuffBot can also update BuffBot directly via **Updates -> BuffBot**).
- For help, see the [troubleshooting and backup guide](troubleshooting.md).

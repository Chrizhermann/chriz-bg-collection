# Chriz Easy BG 0.1.19

App **0.1.19** bundles collection **0.1.15**. Chris's Recommended includes **491 default
components across 72 install runs and 58 mods**. See the
[package acceptance record](package-acceptance-0.1.19-2026-12-11.md) for release verification.

## Highlights

- **Stale & read-only installation removal fixes:**
  - Entries in **My installs** whose folders were manually deleted or incomplete now remove cleanly (`Forget` / `Unlist`) even when another entry or newer installation uses the same folder path, without touching active game files or saves.
  - Deleting an installation now removes folders marked read-only by Windows or OneDrive without failing.
- **Carries everything from `0.1.18` & `0.1.17`** (`Chriz BG Modpack v0.2.0-alpha.32` component `706` Purist Default UI `Ctrl+F` search bars across Inventory, Containers/Bags & Shops, `BuffBot v1.17.1` multiplayer unassigned-caster read-only lock, `BuffBot v1.17.0` Classic Enhanced Edition UI themes, game-matched `54×54` HUD actionbar button, 3-slice search bar, `Chriz BG Modpack v0.2.0-alpha.31` engraved `STORE_CHOOSER` HUD & wide `GUIERR6` Caught modal, `SoD Remix v0.6.18`, high-FPS pacing fixes, and `EEex_Options` crash fix).

## Known issues

- Verified across `chriz-bg-collection` unit/integration suites (`cargo test`, Python tooling tests, `own_mod_pins.py check --release`), 6 new removal regression tests, and CI packaging. Live two-machine TCP multiplayer gameplay, a full combined 72-run EET installation, and third-party custom-UI tests (`Lefreut` / `Infinity UI++` / `Dragonspear UI++`) remain separate.
- The setup carries a Tauri updater signature. Windows may show an unknown-publisher warning because the setup has no Windows Authenticode signature.

## Installing and updating

- For a first-time setup, download
  [Chriz.Easy.BG_0.1.19_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.19/Chriz.Easy.BG_0.1.19_x64-setup.exe)
  from the [v0.1.19 release page](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.19).
  Run the setup and choose **New installation**.
- To update the app, choose **Updates -> Update CEBG app**. Existing games and saves remain untouched (already installed games with BuffBot can also update BuffBot directly via **Updates -> BuffBot**).
- For help, see the [troubleshooting and backup guide](troubleshooting.md).

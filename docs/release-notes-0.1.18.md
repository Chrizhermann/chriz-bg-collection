# Chriz Easy BG 0.1.18

App **0.1.18** bundles collection **0.1.15**. Chris's Recommended includes **491 default
components across 72 install runs and 58 mods**. See the
[package acceptance record](package-acceptance-0.1.18-2026-12-11.md) for release verification.

## Highlights

- **Purist Default UI search bars (`Chriz BG Modpack v0.2.0-alpha.32`, component `706`):**
  - Adds native dark carved-stone search bars (`Ctrl+F` and icon toggles) cleanly into default `INVENTORY`, `ITEM_DESCRIPTION` (open bags/containers), and `STORE_BUYSELL` with live gold matched-slot borders, companion portrait hit badges, closed holding-container badges, and non-destructive store item-list filtering (requires EEex; skips custom UIs).
- **Multiplayer unassigned-caster read-only lock (`BuffBot v1.17.1`):**
  - Locks party characters, summons, and clones not assigned to the local player read-only as casters in multiplayer (dimmed tab tooltip and 9-language read-only notice, no `UDAux` edits on remote slots, auto-select of the first locally controlled character on open, and live refresh if Character Arbitration changes), while keeping all party members selectable as buff recipients and eliminating false `caster_not_controlled` warnings when guests load a host save.
- **Carries everything from `0.1.17`** (`BuffBot v1.17.0` Classic Enhanced Edition UI themes, game-matched `54×54` HUD actionbar button, and unstretched 3-slice search bar, `0.1.16` engraved `STORE_CHOOSER` HUD, wide `GUIERR6` Caught modal & `SoD Remix v0.6.18`, and `0.1.15` high-FPS pacing fixes + component `705`).

## Known issues

- Verified across BuffBot offline & `BuffBot-Dev` quiet-lab UI checks (`BfBot.Test.RunAll()` 30/30 phases including `[7] MP unassigned-caster UI & plan read-only lock`, `23/23` Multiplayer checks), `chriz-bg-collection` unit/integration suites (`cargo test`, Python tooling tests, `own_mod_pins.py check --release`), and CI packaging. Live two-machine TCP multiplayer gameplay, a full combined 72-run EET installation, and third-party custom-UI tests (`Lefreut` / `Infinity UI++` / `Dragonspear UI++`) remain separate.
- The setup carries a Tauri updater signature. Windows may show an unknown-publisher warning because the setup has no Windows Authenticode signature.

## Installing and updating

- For a first-time setup, download
  [Chriz.Easy.BG_0.1.18_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.18/Chriz.Easy.BG_0.1.18_x64-setup.exe)
  from the [v0.1.18 release page](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.18).
  Run the setup and choose **New installation**.
- To update the app, choose **Updates -> Update CEBG app**. Existing games and saves remain untouched (already installed games with BuffBot can also update BuffBot directly via **Updates -> BuffBot**).
- For help, see the [troubleshooting and backup guide](troubleshooting.md).

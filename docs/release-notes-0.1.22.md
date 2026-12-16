# Chriz Easy BG 0.1.22

App **0.1.22** bundles collection **0.1.18**. Chris's Recommended includes **492 default
components across 72 install runs and 58 mods**. See the
[package acceptance record](package-acceptance-0.1.22-2026-12-16.md) for release verification.

## Highlights

- **In-game Quality of Life (EEex Options -> Quality of Life):**
  - **Live in-game toggle menu (`M_CBMQOL.lua` v1.0.0):** Toggle quality-of-life conveniences directly in **Options -> EEex -> Quality of Life** at any time — saved in `Baldur.lua`, taking effect immediately without reinstalling or restarting.
  - **Out-of-Combat Movement Speed (`Off` / `+50%` / `+100%` / `+150%`, default `Off`):** Uses live EEex combat detection so the speed bonus drops immediately on enemy contact, stacks cleanly with Haste/Slow/Free Action without writing permanent timed effects onto characters, and optionally extends to familiars and summons (*Affect Familiars & Summons*, default `On`).
  - **Out-of-Combat Casting Speed (`Off` / `On`, default `Off`):** Grants instant casting and zero aura delay strictly outside combat and restores original aura/casting modifiers the moment combat starts or the toggle is switched off.
  - **Fast Trap Detection (`On` by default):** Toggles the ~1-second (15-tick) trap detection interval live without reinstalling (15 ticks when enabled, vanilla 100 ticks when disabled).
  - **Unpaused Inventory (`Off` / `In Combat Only` / `Always`, default `Off`):** Controls whether opening the inventory leaves the game world unpaused in combat or at all times.
  - **One-click patch for existing installations & automatic on new installs:** Existing installations can add or remove the in-game Quality of Life module at any time via **Updates -> In-game Quality of Life** without touching saves or WeiDU install order. Every new installation includes it automatically.
- **Cleaner Tweaks Anthology selection (`0.1.18`):**
  - Removes the legacy install-time Tweaks Anthology movement/casting speed choices (`3340–3347`) from new installations so there is no overlap or conflict with the live in-game EEex Quality of Life tab.
- **Carries everything from `0.1.21`, `0.1.20` & `0.1.19`** (`BG Rebalance v0.8.18` Challenge Mode combat exit locks & dungeon pursuit `372`, `BuffBot v1.18.0` Auto-Pause: Spell Cast suppression during buff runs, `BG Rebalance` `304` AoE/Scorcher ranged on-hit rider isolation & reworked tactical `3d6` *Arrows of Detonation* `371`, and `Chriz BG Modpack v0.2.0-alpha.32` `706` Purist Default UI `Ctrl+F` search bars).

## Known issues

- Verified across `chriz-bg-collection` unit/integration suites (`cargo test`, `clippy`, frontend tests, Python tooling tests, `own_mod_pins.py check --release`), live `BuffBot-Dev` BG2:EE quiet-lab UI and combat tests (all 5 QoL toggles, live enemy spawn/despawn speed drop & recovery, Free Action compatibility, casting speed, trap period toggle, unpaused inventory modes), and clean signed Windows packaging. Live two-machine TCP multiplayer gameplay, a full combined 72-run EET installation, and third-party custom-UI tests remain separate.
- The setup carries a Tauri updater signature. Windows may show an unknown-publisher warning because the setup has no Windows Authenticode signature.

## Installing and updating

- For a first-time setup, download
  [Chriz.Easy.BG_0.1.22_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.22/Chriz.Easy.BG_0.1.22_x64-setup.exe)
  from the [v0.1.22 release page](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.22).
  Run the setup and choose **New installation**.
- To update the app, choose **Updates -> Update CEBG app**. Existing games and saves remain untouched — once updated, open **Updates -> In-game Quality of Life** to patch the new EEex Quality of Life tab onto any existing installation in one click.
- For help, see the [troubleshooting and backup guide](troubleshooting.md).

# Chriz Easy BG 0.1.21

App **0.1.21** bundles collection **0.1.17**. Chris's Recommended includes **492 default
components across 72 install runs and 58 mods**. See the
[package acceptance record](package-acceptance-0.1.21-2026-12-15.md) for release verification.

## Highlights

- **BG Rebalance v0.8.18 — Challenge Mode: Combat Exit Locks & Curated Dungeon Pursuit (`372`, Optional, EEex):**
  - **Available both as a standalone optional toggle and as a member of the Challenge Mode group** (requires EEex; no separate BGSE dependency). Synchronizes live with the Challenge Mode master toggle (`370`) and yields automatically when BGSE owns an encounter lock.
  - **Boss Arenas (BG1, SoD, BG2 & ToB):** Seals travel triggers and scripted boss portals while hostile enemies remain active, preserving pre-existing locked/scripted transitions and throttling repeated blocked-exit messages.
  - **Core Dungeons:** Holds area exits for one combat round (6 seconds) after real enemy contact without locking unexplored wings.
  - **Open Exits & No Combat Reset:** One-round offensive action bind plus a live impact-pruned hostile projectile gate stops door-hopping spell/projectile cheese without ever resetting an ongoing encounter on accidental exit clicks.
  - **Curated Dungeon Pursuit:** Enables native enemy transition pursuit in curated dungeons while keeping peaceful hubs and neutral city exteriors protected (optional `DungeonPursuit` purity toggle).
- **BuffBot v1.18.0 — Auto-Pause: Spell Cast suppression during buff runs:**
  - Temporarily suppresses only the engine's *Auto-Pause: Spell Cast* option while a BuffBot run is active so queued casts execute unattended without spacebar presses while enemy-sighted, trap, injury, and per-character auto-pauses remain intact, restoring the player's setting automatically on finish, stop, timeout, or next-load recovery. Existing installations can also update BuffBot directly via **Updates -> BuffBot**.
- **Carries everything from `0.1.20`, `0.1.19` & `0.1.18`** (`BG Rebalance` `304` AoE/Scorcher ranged on-hit rider isolation & reworked tactical `3d6` *Arrows of Detonation* `371`, stale & read-only installation removal fixes, `Chriz BG Modpack v0.2.0-alpha.32` `706` Purist Default UI `Ctrl+F` search bars, and `BuffBot v1.17.1` multiplayer unassigned-caster lock).

## Known issues

- Verified across `chriz-bg-collection` unit/integration suites (`cargo test`, `clippy`, frontend tests, Python tooling tests, `own_mod_pins.py check --release`), live `BuffBot-Dev` quiet-lab combat tests (`8/8 PASS`) for component `372`, and clean signed Windows packaging. Live two-machine TCP multiplayer gameplay, a full combined 72-run EET installation, and third-party custom-UI tests remain separate.
- The setup carries a Tauri updater signature. Windows may show an unknown-publisher warning because the setup has no Windows Authenticode signature.

## Installing and updating

- For a first-time setup, download
  [Chriz.Easy.BG_0.1.21_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.21/Chriz.Easy.BG_0.1.21_x64-setup.exe)
  from the [v0.1.21 release page](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.21).
  Run the setup and choose **New installation**.
- To update the app, choose **Updates -> Update CEBG app**. Existing games and saves remain untouched (already installed games with BuffBot can also update BuffBot directly via **Updates -> BuffBot**).
- For help, see the [troubleshooting and backup guide](troubleshooting.md).

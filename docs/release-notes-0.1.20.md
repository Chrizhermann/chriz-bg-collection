# Chriz Easy BG 0.1.20

App **0.1.20** bundles collection **0.1.16**. Chris's Recommended includes **492 default
components across 72 install runs and 58 mods**. See the
[package acceptance record](package-acceptance-0.1.20-2026-12-12.md) for release verification.

## Highlights

- **BG Rebalance v0.8.17 — AoE & Scorcher ranged on-hit rider fix (`304`) & tactical 3d6 Arrows of Detonation (`371`):**
  - **Component `304` (Default, no EEex required):** Routes AoE and Scorcher ranged projectiles (*Arrows of Detonation*, Jan's *Frag Grenades* and *Scorcher Ammunition*, *Flasher Launcher*, and *Fire Bullets*) through single-target delivery and an isolated `op146` blast subspell so shooter on-hit effects (such as Assassin *Poison Weapon* or bow riders) apply only to the primary target instead of broadcasting to every enemy caught in the blast.
  - **Component `371` (Default, Challenge Mode):** Replaces the full removal of *Arrows of Detonation* (`AROW06`) with non-magical tactical blast arrows that detonate only on a real attack hit (`12-ft` radius, `3d6` fire damage, Save vs. Breath for half, Spell Power `3` blocked by *Minor Globe*), while keeping both *Arrows of Detonation* and *Arrows of Dispelling* scarce across curated shops, dungeon chests, enemy archers, and rare `RNDMAGIC` drops.
- **Carries everything from `0.1.19`, `0.1.18` & `0.1.17`** (stale & read-only installation removal fixes, `Chriz BG Modpack v0.2.0-alpha.32` component `706` Purist Default UI `Ctrl+F` search bars, `BuffBot v1.17.1` multiplayer unassigned-caster read-only lock, `BuffBot v1.17.0` Classic EE themes, high-FPS pacing fixes, and `EEex_Options` crash fix).

## Known issues

- Verified across `chriz-bg-collection` unit/integration suites (`cargo test`, Python tooling tests, `own_mod_pins.py check --release`), live `BuffBot-Dev` quiet-lab combat tests (`5/5 PASS`) for components `304` & `371`, and CI packaging. Live two-machine TCP multiplayer gameplay, a full combined 72-run EET installation, and third-party custom-UI tests remain separate.
- The setup carries a Tauri updater signature. Windows may show an unknown-publisher warning because the setup has no Windows Authenticode signature.

## Installing and updating

- For a first-time setup, download
  [Chriz.Easy.BG_0.1.20_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.20/Chriz.Easy.BG_0.1.20_x64-setup.exe)
  from the [v0.1.20 release page](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.20).
  Run the setup and choose **New installation**.
- To update the app, choose **Updates -> Update CEBG app**. Existing games and saves remain untouched (already installed games with BuffBot can also update BuffBot directly via **Updates -> BuffBot**).
- For help, see the [troubleshooting and backup guide](troubleshooting.md).

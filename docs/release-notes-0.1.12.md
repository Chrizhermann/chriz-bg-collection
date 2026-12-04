# Chriz Easy BG 0.1.12

App **0.1.12** bundles collection **0.1.9**. Chris's Recommended includes **483 default
components across 72 install runs and 58 mods**. See the
[package acceptance record](package-acceptance-0.1.12-2026-12-04.md) for release verification.

## Highlights

- **Long-Session Crash & Instant-Death Fix (`Chriz Object Pool v0.1.0`, component `0`, default ON,
  EEex):** Eliminates the Infinity Engine Enhanced Edition **32,768th-game-object bug** where long
  uninterrupted no-reload play sessions suddenly end with protagonist instant game-over, lost
  selection circles, or engine crashes:
  - Preserves Beamdog's `0..1,999` fireball/temporal recycling untouched.
  - Clamps `curId` at `32,767`, recycles freed `CGameObjectArray` slots through a 32,768-entry FIFO
    queue with a 2,048-slot quarantine, enforces per-slot generation safety and globally unique live
    tags across `2,000..32,766`, and preserves 512-tag contiguous multiplayer area-load runs.
  - Pure runtime Lua hook (`override/M_CZOP.lua`, zero `.db` files) with zero savegame changes.
- **Carries everything from `0.1.11`** (`Combat & Targeting Quality of Life` `704`, `Leveled Spell
  Audio & Rest Buff-Expiry Coalescing` `703`, in-game Save & Debug ZIP exporter, `Dragonspear UI++`
  EET 2.7 startup bridge `640`, `Classic Grouped Weapon Proficiencies` `702`, `Merchant Vigilance,
  Store Stealing & Fence Economy` `701`, and `BG Rebalance v0.8.14` insect-swarm aura immunity
  `303`).

## Known issues

- Standalone `v0.1.0` passed 142 offline verification checks (x64 machine-code emulation across
  BG:EE/BG2:EE/IWD:EE `2.7.3.0` and `2.6.6.0`, Lua 5.2 + LuaJIT 2.1, WeiDU 249) and a live
  `BG2:EE 2.7.3.0 + EEex v1.3.1` quiet-lab run (`107,826` allocations, `3` full tag-ring wraps,
  concurrent temporal VFX, and `LoadReset` save reload). A full combined 72-run EET installation
  and end-to-end campaign playthrough remain separate.
- The setup carries a Tauri updater signature. Windows may show an unknown-publisher warning
  because the setup has no Windows Authenticode signature.

## Installing and updating

- For a first-time setup, download
  [Chriz.Easy.BG_0.1.12_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.12/Chriz.Easy.BG_0.1.12_x64-setup.exe)
  from the [v0.1.12 release page](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.12).
  Run the setup and choose **New installation**.
- To update the app, choose **Updates -> Update CEBG app**. For collection **0.1.9**, choose
  **New installation** to build a separate installation for your next playthrough.
- For help, see the [troubleshooting and backup guide](troubleshooting.md).

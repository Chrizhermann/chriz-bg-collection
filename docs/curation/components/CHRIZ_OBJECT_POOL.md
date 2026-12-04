# CHRIZ_OBJECT_POOL — components

Listed at **v0.1.0** (tag commit `6daa555`, reviewed 2026-12-04). Not installed in the August 2026
reference snapshot; added on by default in both Chriz Easy BG and Chriz Easy IWD (Christopher,
2026-12-04).
1 entry, 0 reference-installed. ✓ = installed in the reference. Subgroup = choose one.

| # | Component | Group | Subgroup | ✓ | Decision |
|---|---|---|---|---|---|
| 0 | Recycle game object IDs and slots across long sessions (EEex) | Fixes |  |  | default |

## UI and dependency behavior

- Component `0` eliminates the Infinity Engine Enhanced Edition 32,768th-game-object bug (sudden
  instant game-overs, lost selection circles, and crashes in long uninterrupted sessions without
  reloading) via pure EEex Lua (`override/M_CZOP.lua`, zero `.db` files, compatible with Lua 5.2
  and LuaJIT 2.1 on EEex v1.2.0 and v1.3.1 across BG:EE, SoD, BG2:EE, EET, and IWD:EE on 2.7.3.0
  and 2.6.6.0).
- Preserves Beamdog's `0..1,999` temporal recycling (`FIREBALL` / `NONE`) untouched, clamps
  `curId` at `32,767`, recycles freed slots through a 32,768-entry FIFO ring with a 2,048-slot
  quarantine, tracks per-slot generation tags with live uniqueness across `2,000..32,766`, and
  preserves 512-tag contiguous multiplayer area-load runs. Saves remain completely untouched and
  the mod can be installed or removed at any time.
- Needs EEex (`override/M___EEex.lua`, component `1`) at install time; without it the component
  installs as a logged no-op. In Chriz Easy BG it runs in `post-eet-end` directly after Chriz
  Multiplayer Fix; in Chriz Easy IWD directly after Chriz BG Modpack in `main`.
- In Chriz Easy BG it is a default component of its own. In Chriz Easy IWD the component always
  comes with the default mod, and existing Chriz Easy IWD installations receive it through the
  hotpatch `chriz-object-pool-0.1.0`.

## Release and acceptance follow-up

- Collection intake on 2026-12-04 verified the published `v0.1.0` asset via anonymous download,
  `chriz-bg-author artifact inspect` / `artifact verify`, and `check_native_component_order.py`
  (`manifest/evidence/release-intake-20261204-chriz-object-pool-chriz-easy-bg-chriz-easy-iwd.toml`).
- Standalone verification passed 142 offline tests (x64 emulation across all five `2.7.3.0`/
  `2.6.6.0` EXEs, Lua 5.2/LuaJIT, and WeiDU 249) plus a live `BG2:EE 2.7.3.0 + EEex v1.3.1`
  quiet-lab stress run (`107,826` allocations / `107,700` deletions / `3` tag-ring wraps /
  concurrent temporal effects / `LoadReset` save reload). Combined full-collection installs and
  campaign playthrough remain tracked under collection acceptance.

# Chriz Easy IWD 0.1.26

App **0.1.26** bundles collection **0.1.33** (hotpatch base `iwd-0.1.33`). Chris's Recommended
includes **156 default components across 38 install runs and 37 mods**, with **18 recruitable
companions**. See the [package acceptance record](package-acceptance-iwd-0.1.26-2026-12-04.md) for
release verification.

## Highlights

- **Long-Session Crash & Instant-Death Fix (`Chriz Object Pool v0.1.0`, component `0`, default ON,
  EEex, plus one-click hotpatch `chriz-object-pool-0.1.0` for `0.1.1`–`0.1.25`):** Eliminates the
  Infinity Engine Enhanced Edition **32,768th-game-object bug** where long uninterrupted no-reload
  sessions suddenly end in instant game-over, lost selection circles, or crashes:
  - Keeps Beamdog's `0..1,999` fireball/temporal recycling intact, clamps `curId` at `32,767`,
    recycles freed `CGameObjectArray` slots through a 32,768-entry quarantined FIFO ring and a
    generation-safe live-unique `2,000..32,766` ID tag ring, and preserves 512-tag contiguous
    multiplayer area-load runs.
  - Pure runtime Lua hook (`override/M_CZOP.lua`, zero `.db` files) with zero savegame impact;
    existing Chriz Easy IWD games can apply it immediately without reinstalling.
- Carries everything from `0.1.20`–`0.1.25` (`Combat & Targeting Quality of Life` `704`,
  `Leveled Spell Audio & Rest Buff-Expiry Coalescing` `703`, in-game Save & Debug ZIP exporter,
  `Classic Grouped Weapon Proficiencies` `702`, `Chriz IWD Encounters v0.3.6` with hotpatch `426`,
  `BG Rebalance v0.8.14` insect-swarm aura immunity `303`, and `Chriz IWD Party AI v0.1.0`).

## Testing and verification

- Built from clean detached `origin/main` after PR merge, verified with zero test-only binary
  markers, passed Tauri Minisign verification and loopback NSIS updater download checks.

## Installing and updating

- On app **0.1.7–0.1.25**, choose **Updates -> Update Chriz Easy IWD app**, then apply the new
  **Long-session crash & instant-death fix** hotpatch under **Updates**. Existing games and saves
  stay untouched.
- On **0.1.1–0.1.6** or for a first-time setup, download and run
  [Chriz.Easy.IWD_0.1.26_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.26/Chriz.Easy.IWD_0.1.26_x64-setup.exe)
  from the [v0.1.26 release page](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.26).

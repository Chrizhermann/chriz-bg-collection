# RANDOMISER (Chriz Item Randomiser) — components

Replaced Wisp's Item Randomiser **v8.1.1** (26 WeiDU-time components) with **Chriz Item
Randomiser (CIR) v1.1.4** (`cir-v1.1.4-windows.zip`, commit `834628d`, TP2 `cir/cir.tp2`).
6 entries, 4 installed by default (`10300` disabled while SCS `8040` is selected; `10100`
excluded in favor of `10200`). Subgroup = choose one.

## New Game and existing installations

CIR 1.1.4 fixes a crash before character creation when loading companion equipment. Close the game, open **Updates**, select the installation and apply **Chriz Item Randomiser**. Keep the current save and shuffle. No reinstall is needed. [Verified archive](../../../manifest/evidence/release-intake-20270102-item-randomiser-chriz-easy-bg.toml).

## Recognising unidentified items

Randomised enemy drops, chests and ground items start unidentified. Merchants sell identified goods. Bags preserve identification per item. Plain pictures distinguish item types without giving away a curse. Modpack component `630` extends the same display outside randomised campaigns. See the [Windows package checks](../../../manifest/evidence/release-intake-20270101-item-randomiser-chriz-easy-bg.toml).

## UI/dependency notes

- Component `0` installs the EEex/LuaJIT campaign runtime in `post-eet-end` immediately before
  `buffbot-bg2` (`manifest`) or `klatu-armor-thieving-bg2` → `buffbot-bg2` (`curated-full-current`)
  with zero interactive prompts. After WeiDU finishes, the installer launches
  `cir/cir-configurator.exe` headlessly (`CIR_NO_BROWSER=1`) and applies the recommended
  extended preset (`cebg-default`) automatically — leaving cursed-item disguises off when
  Chriz BG Modpack component `630` is installed.
- `mod:randomiser` and components `9000`, `10200`, `10210`, `10300` form the default-ON
  `item-randomiser` Main Choice (`[[feature_groups]]`).
- The launcher home screen exposes **Configure Item Randomiser** (`cir\cir-configurator.exe`)
  so players can inspect or customize presets and pools for their next new game without
  affecting existing saves.
- Component `10300` remains a default choice, but is unavailable while SCS component `8040`
  is selected: **Already provided by SCS component 8040 (Improved random spawns).**

| # | Component | Group | Subgroup | ✓ | Decision |
|---|---|---|---|---|---|
| 0 | Chriz Item Randomiser: randomises items anew for each new adventure (requires EEex with LuaJIT) |  |  | ✓ | mandatory |
| 9000 | Cespenar can forge SoA items |  |  | ✓ | default |
| 10100 | All scrolls from all stores |  | Remove Protection from Undead scrolls from stores |  | |
| 10200 | All scrolls from 9 out of 10 stores |  | Remove Protection from Undead scrolls from stores | ✓ | default |
| 10210 | Duergar merchants |  |  | ✓ | default |
| 10300 | Prevent Watcher's Keep statues from disappearing |  |  | ✓ | default |

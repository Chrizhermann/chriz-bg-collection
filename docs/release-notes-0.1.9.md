# Chriz Easy BG 0.1.9

App **0.1.9** bundles collection **0.1.6**. Chris's Recommended includes **480 default
components across 71 install runs and 57 mods**. See the
[package acceptance record](package-acceptance-0.1.9-2026-12-02.md) for release verification.

## Highlights

- **Dragonspear UI++ EET 2.7 startup fix (`Chriz BG Modpack v0.2.0-alpha.26`, component `640`).**
  Upgrades the mandatory 2.7 legacy UI translation shim (`cbm_legacy_ui_strings.tpa`) to a two-way
  `getUiString` <-> `_G.t` bridge so Dragonspear UI++ `22.01.3` lazy-loads `UIStrings` cleanly
  when opening the main menu.
- **Classic Grouped Weapon Proficiencies (`Chriz BG Modpack v0.2.0-alpha.25`, component `702`,
  default ON, pure WeiDU without EEex dependency).** Consolidates weapon proficiencies into
  9 classic weapon groups (*Large Swords*, *Curved Blades*, *Small Swords*, *Blunt Weapons*,
  *Spiked Weapons*, *Axes*, *Polearms*, *Bows*, and *Missile Weapons*) while leaving all 4
  fighting styles unchanged and dynamically remapping installed items, creatures, companions,
  kits, and UI text.
- **Merchant Vigilance, Store Stealing & Fence Economy (`Chriz BG Modpack v0.2.0-alpha.24`,
  component `701`, default ON, EEex).** Replaces exploitable shop stealing with four store
  security tiers, S-curve `Pick Pockets` checks against value and bulk (relieved by Bags of
  Holding), four visible vigilance stages with persistent ledgers, no-reload-safe fines and
  bans, stack-laundering protection, and underworld fences (`-20%` commission; toggleable in
  `EEex Options -> Store & Fence`).
- **Fire Shield, Salamander & Elemental Transformation insect-swarm immunity (`BG Rebalance
  v0.8.14`, component `303`, default ON).** Protects creatures and shapeshifted characters
  shrouded in any Fire Shield, Frost Shield, Aura of Flaming Death, or Salamander/Elemental aura
  against *Summon Insects*, *Insect Plague*, *Creeping Doom*, and dragon insect swarms, and
  immediately disperses active insect swarms on shield activation.

## Known issues

- Static release-intake and collection checks passed for all pinned components (`702` and `701`
  passed quiet-lab checks on `BG2:EE 2.7.3.0`; `alpha.26` component `640` passed offline Lua 5.1 /
  LuaJIT 2.1 checks against Dragonspear UI++ `22.01.3` in its source repository). A full
  combined 71-run EET installation and end-to-end live playthrough remain separate.
- The setup carries a Tauri updater signature. Windows may show an unknown-publisher warning
  because the setup has no Windows Authenticode signature.

## Installing and updating

- For a first-time setup, download
  [Chriz.Easy.BG_0.1.9_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.9/Chriz.Easy.BG_0.1.9_x64-setup.exe)
  from the [v0.1.9 release page](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.9).
  Run the setup and choose **New installation**.
- To update the app, choose **Updates -> Update CEBG app**. For collection **0.1.6**, choose
  **New installation** to build a separate installation for your next playthrough.
- For help, see the [troubleshooting and backup guide](troubleshooting.md).

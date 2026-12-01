# Chriz Easy IWD 0.1.22

App **0.1.22** bundles collection **0.1.29** (hotpatch base `iwd-0.1.29`). Chris's Recommended
includes **153 default components across 37 install runs and 36 mods**, with **18 recruitable
companions**.

## Highlights

- **Classic Grouped Weapon Proficiencies (`Chriz BG Modpack v0.2.0-alpha.25`, component `702`,
  default, pure WeiDU).**
  Restores classic 9-group weapon proficiencies across Icewind Dale while leaving all four fighting
  styles unchanged (*Two-Handed Weapon Style*, *Sword and Shield Style*, *Single-Weapon Style*,
  *Two-Weapon Style*). Dynamically remaps installed items, creatures, companion join levels, CLAB
  kits, scripts, and UI text after every item and kit mod in the recipe:
  - *Large Swords* (Bastard Sword, Long Sword, Two-Handed Sword)
  - *Curved Blades* (Katana, Scimitar / Wakizashi / Ninjato)
  - *Small Swords* (Short Sword, Dagger)
  - *Blunt Weapons* (War Hammer, Mace, Quarterstaff, Club)
  - *Spiked Weapons* (Flail / Morning Star)
  - *Axes* (Axe)
  - *Polearms* (Spear, Halberd)
  - *Bows* (Longbow, Shortbow)
  - *Missile Weapons* (Crossbow, Dart, Sling)
  - Class and kit equipment restrictions on individual weapons still apply. Works out of the box
    without EEex alongside mandatory `470` (RAW spell-scroll learning), default `690` (Fast
    Traps), default `701` (Merchant Vigilance, Store Stealing & Fence Economy), optional Challenge
    Mode `696` (combat Quick Loot disable), and optional mutually exclusive unpaused-inventory
    modes `699`/`700`.
- **Includes everything from 0.1.19–0.1.21:** Upper Dorn's Deep Drow first-bridge remix and
  3-layer caster-cluster balance (`Chriz IWD Encounters v0.3.6`, `420`/`426`/`500`), Fire/Frost
  Shield & Salamander insect-swarm immunity (`BG Rebalance v0.8.14`, `303`), calibrated Chapter 2
  Yxunomei sanctum overhaul (`Chriz IWD Encounters v0.3.5`, `310`/`315`), and Merchant Vigilance,
  Store Stealing & Fence Economy (`Chriz BG Modpack`, `701`).

## Testing and limits

- Component `702` (`cbm_grouped_proficiencies`) passed live quiet-lab verification on both
  `BG2:EE 2.7.3.0` and `IWD:EE 2.7.3.0`, WeiDU 249 parse/install/uninstall suites, and Ubuntu CI.
  Full combined-collection installation and full Icewind Dale campaign playtesting remain ahead.

## Installing and updating

- On app **0.1.7–0.1.21**, choose **Updates → Update Chriz Easy IWD app** to upgrade to **0.1.22**
  (note: grouped weapon proficiencies `702` require a fresh new installation and a new game).
- On **0.1.1–0.1.6** or for a first-time setup, download and run
  [Chriz.Easy.IWD_0.1.22_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.22/Chriz.Easy.IWD_0.1.22_x64-setup.exe)
  from the [v0.1.22 release page](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.22).

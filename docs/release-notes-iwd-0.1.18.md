# Chriz Easy IWD 0.1.18

App **0.1.18** bundles collection **0.1.24** (hotpatch base `iwd-0.1.24`). Chris's Recommended
includes **150 default components across 37 install runs and 36 mods**, with **18 recruitable
companions**. See the [package acceptance record](package-acceptance-iwd-0.1.18-2026-11-29.md)
for release verification.

## Highlights

- **BG-style Advanced AI & repaired player scripts (`Chriz IWD Party AI v0.1.0`, component `0`).**
  Enabled by default (no EEex required). Restores Baldur's Gate-style Advanced AI
  (`BDDEFAI.BCS` with in-game Customize Script toggles) and fixes player scripts so idle AI actions
  no longer interrupt manual player orders or Shamanic Dance.
- **Fast Traps, optional combat Quick Loot lock, and unpaused-inventory modes
  (`Chriz BG Modpack v0.2.0-alpha.23`).**
  Enables **Fast Traps** (~1 s Find Traps checks, component **690**) by default with EEex alongside
  RAW spell-scroll learning (`470`), adds optional Challenge Mode **Disable Quick Loot during
  combat** (`696`), and keeps mutually exclusive optional unpaused-inventory modes (`699` always /
  `700` in combat only, added in `v0.2.0-alpha.22`).
- **BG Rebalance `v0.8.13` and BG Radar Overlay `3.0.3.1` compatibility.** Pins `BG Rebalance`
  at `v0.8.13` across both installers alongside Round Clock (`361`), and recognizes BG Radar
  Overlay `3.0.3.1` native `BG2Radar.asi` files cleanly in runtime file exclusions.

## Testing and limits

- Chriz IWD Party AI `v0.1.0` and Chriz BG Modpack `v0.2.0-alpha.23` (`690`, `696`, `699`/`700`)
  passed offline compilation/script checks in their source repositories and static recipe-pin and
  install-order checks in `chriz-bg-collection`.
- A full combined app-driven 37-run WeiDU installation and full IWD campaign playthrough remain
  pending for collection 0.1.24.

## Installing and updating

- On app **0.1.7–0.1.17**, choose **Updates → Update Chriz Easy IWD app**. Existing games stay
  unchanged.
- On **0.1.1–0.1.6** or for a first-time setup, download and run
  [Chriz.Easy.IWD_0.1.18_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.18/Chriz.Easy.IWD_0.1.18_x64-setup.exe)
  from the [v0.1.18 release page](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.18).
- Choose **New installation** in app **0.1.18** for the full collection **0.1.24** stack.

Tested with Icewind Dale: Enhanced Edition 2.7.3.0 on 64-bit Windows 10 or 11 (about 8 GB of
free space); other usable Windows copies install as Less tested.

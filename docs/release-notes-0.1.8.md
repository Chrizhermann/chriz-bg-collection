# Chriz Easy BG 0.1.8

App **0.1.8** bundles collection **0.1.5**. Chris's Recommended includes **477 default
components across 71 install runs and 57 mods**. See the
[package acceptance record](package-acceptance-0.1.8-2026-11-29.md) for release verification.

## Highlights

- **Ducal Palace Coronation hostility and Confusion fix (`BG Rebalance v0.8.13`).** Adds
  component **102** (enabled by default when Sword Coast Stratagems modifies Sarevok's
  coronation) so Greater Doppelgangers keep their intended hostility cleanly without
  breaking coronation script progression.
- **Fast Traps, Rasaad's BG1 ambush guard, Rules-as-Written spell learning, and quality-of-life
  updates (`Chriz BG Modpack v0.2.0-alpha.23`).**
  - **Defaults enabled:** Keep Rasaad's BG1 ambush in BG1 quest areas (`136`), Rules-as-Written
    ±15% specialist spell-learning restriction (`470`, EEex), Fast Traps ~1 s interval (`690`,
    EEex), BG1 early-party XP boost up to 16,000 XP (`695`, EEex), instant Watcher's Keep
    teleporters (`697`), and clearing lingering room hazards when leaving a room (`698`, EEex).
  - **New optional Customize choices:** Challenge Mode campaign-return lock (`680`) and combat
    Quick Loot block (`696`), plus mutually exclusive unpaused-inventory modes (`699` always /
    `700` combat only).
- **Berserker Enrage consecutive-use immunity marker fix (`The Artisan's Kitpack v4.81a-dev.85928f9-chriz.8`).**
  Fixes the consecutive-use immunity marker (`C0BER#I1`) on Berserker Enrage.
- **Multiplayer lobby crash fix & single/multiplayer save copy (`Chriz Multiplayer Fix v0.1.0`).**
  With EEex, eliminates the random crash after leaving Beamdog's multiplayer lobby (`0`) and adds a
  Load-screen **Copy** button to copy saves between single player and multiplayer (`1`, both enabled
  by default).
- **BG Radar Overlay `3.0.3.1` compatibility.** Recognizes native `BG2Radar.asi` injection, backup
  files, and EEex UI scripts cleanly during update and verification checks.

## Known issues

- Static release-intake and collection checks passed for the new components and mod pins; a full
  combined 71-run EET installation and end-to-end live playthrough remain pending for collection
  0.1.5. (Modpack `695` passed a BG:EE 2.7.3.0 quiet-lab check; `rebalance:102`, `modpack:136`,
  `modpack:690`, and `artisanskitpack` `C0BER#I1` passed offline/WeiDU checks in their source
  repositories.)
- The setup carries a Tauri updater signature. Windows may show an unknown-publisher
  warning because the setup has no Windows Authenticode signature.

## Installing and updating

- For a first-time setup, download
  [Chriz.Easy.BG_0.1.8_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.8/Chriz.Easy.BG_0.1.8_x64-setup.exe)
  from the [v0.1.8 release page](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.8).
  Run the setup and choose **New installation**.
- To update the app, choose **Updates → Update CEBG app**. For collection **0.1.5**, choose
  **New installation** to build a separate installation for your next playthrough.
- For help, see the [troubleshooting and backup guide](troubleshooting.md).

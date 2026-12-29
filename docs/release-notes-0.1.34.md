# Chriz Easy BG 0.1.34

Collection **0.1.29** replaces 0.1.28. The recommended setup still installs 501 components across 75 runs and 59 mods.

## Choose your run once

- **New Game** and **Import** open *Choose Your Run* on the default EET, SoD-style and LeUI start screens. In Infinity UI++, use New Game, New solo game or Import in the single-player submenu. Dragonspear UI++ opens the picker directly from the main menu.
- Fixed an error when Infinity UI++ first opens on EET and a voice list sorting error when importing a character.
- Pick Gold, Silver, or Custom. When you finish creating your character, the game uses that difficulty automatically. Multiplayer hosts can also choose their run when starting a new game.
- Backing out, loading a save, continuing a game, or creating a character file clears an unfinished choice.

The start-screen fixes come with [BG Rebalance v0.8.23](https://github.com/Chrizhermann/chriz-bg-rebalance/releases/tag/v0.8.23) in new installations.

## Item Randomiser setup

Chriz Easy BG now recognizes the default settings written by Chriz Item Randomiser 1.1.2. This fixes an installation error that could stop setup even after the randomiser successfully prepared a new game.

## BuffBot can use scrolls and wands

- [BuffBot v1.19.0](https://github.com/Chrizhermann/bg-eeex-buffbot/releases/tag/v1.19.0) can cast buffs from identified scrolls and wands in quick slots or backpacks. It shows remaining uses and never writes a scroll to your spellbook.
- You can choose familiars and summons as recipients, even if they cannot cast spells. BuffBot remembers targets across reloads and skips them when unavailable.

## Installing and updating

- On versions 0.1.0 through 0.1.33, choose **Updates → Update CEBG app**. Updating the app leaves existing games and saves untouched.
- For a first installation, download the [Windows x64 setup](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.34/Chriz.Easy.BG_0.1.34_x64-setup.exe) from the [0.1.34 release](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.34).
- The Tauri updater verifies the setup signature. Windows may show an unknown-publisher warning because the setup has no Authenticode signature.

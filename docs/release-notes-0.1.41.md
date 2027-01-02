# Chriz Easy BG 0.1.41

Collection **0.1.36** replaces 0.1.35. The recommended setup keeps the same 501 components across 75 runs and 59 mods.

## New Game crash before character creation

[Chriz Item Randomiser 1.1.4](https://github.com/Chrizhermann/chriz-item-randomiser/releases/tag/v1.1.4) fixes a crash when the game loads companion equipment before opening character creation. This affects multiple interfaces. Your current shuffle, item identification rules and saved games stay the same.

## Character creation in Infinity UI++

[Chriz BG Modpack alpha.44](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.44) fixes a script error when you first open **Gender & Appearance**. The portrait list now loads before the game uses your selection. You can go back and choose a different portrait.

## Already playing

1. Close the game and update the launcher. This step leaves your game unchanged.
2. In **Updates**, select your installation. If you use the randomiser, check **Chriz Item Randomiser** and choose **Update Chriz Item Randomiser**. This fixes the crash.
3. If you also use Infinity UI++ with Modpack component 705, check **Character creation in Infinity UI++** and apply that update for the portrait fix.

The updates are independent. You can continue your save without a new run or reinstall. **Undo** restores the previous scripts in reverse order.

## Installing and updating

- On versions 0.1.0 through 0.1.40, choose **Updates → Update CEBG app**. Updating the launcher leaves games and saves untouched. Choose the game updates separately.
- For a first installation, download the [Windows x64 setup](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.41/Chriz.Easy.BG_0.1.41_x64-setup.exe) from the [0.1.41 release](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.41).
- The Tauri updater verifies the setup signature. Windows may show an unknown-publisher warning because the setup has no Authenticode signature.

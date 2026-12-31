# Chriz Easy BG 0.1.36

Collection **0.1.31** replaces 0.1.30. The recommended setup still installs 501 components across 75 runs and 59 mods.

## Dual Class confirmation fix

- [Chriz BG Modpack v0.2.0-alpha.40](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.40) fixes a bug in Campaign XP Banking (`650`/`652`) where clicking **Dual Class** and confirming **Yes** closed the prompt without opening the Dual Class screen.
- Campaign XP Banking now reads legacy proficiency slots through EEex's native `:get(i)` accessor so Dual Class opens character creation normally, keeps active and banked XP intact, and completes cleanly on both new and existing saves.

## Installing and updating

- On versions 0.1.0 through 0.1.35, choose **Updates → Update CEBG app**. Updating the app leaves existing games and saves untouched.
- For a first installation, download the [Windows x64 setup](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.36/Chriz.Easy.BG_0.1.36_x64-setup.exe) from the [0.1.36 release](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.36).
- The Tauri updater verifies the setup signature. Windows may show an unknown-publisher warning because the setup has no Authenticode signature.

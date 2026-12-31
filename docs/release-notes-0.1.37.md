# Chriz Easy BG 0.1.37

Collection **0.1.32** replaces 0.1.31. The recommended setup still installs 501 components across 75 runs and 59 mods.

## Installing a new campaign

- [EET import](https://github.com/Chrizhermann/chriz-easy-bg/issues/3) now uses a private setup folder for both EET Core and EET_end. Setup no longer needs to create the shared Trilogy settings folder in Documents. If your install stopped there, update the app and use **Try again**.
- [SoD Remix v0.6.22](https://github.com/Chrizhermann/chriz-sod-rebalance/releases/tag/v0.6.22) adds Simplified Chinese in the standalone installer. Easy BG still installs the English version.

## External drives and diagnostics

- To delete an installation in a folder directly on an external drive, connect the drive first. If the drive is offline, **Remove from list** removes the entry only. It leaves the files and save profile in place.
- The diagnostics ZIP now defaults to a location outside the installation. Choose Downloads or another folder outside the campaign. If saving fails, the app explains the error.

## Installing and updating

- On versions 0.1.0 through 0.1.36, choose **Updates → Update CEBG app**. Updating the app leaves existing games and saves untouched.
- For a first installation, download the [Windows x64 setup](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.37/Chriz.Easy.BG_0.1.37_x64-setup.exe) from the [0.1.37 release](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.37).
- The Tauri updater verifies the setup signature. Windows may show an unknown-publisher warning because the setup has no Authenticode signature.

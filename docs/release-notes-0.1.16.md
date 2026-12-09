# Chriz Easy BG 0.1.16

App **0.1.16** bundles collection **0.1.13**. Chris's Recommended includes **490 default
components across 72 install runs and 58 mods**. See the
[package acceptance record](package-acceptance-0.1.16-2026-12-10.md) for release verification.

## Highlights

- **Native Store & Fence HUD and wide caught dialog (`Chriz BG Modpack v0.2.0-alpha.31`, component `701`):**
  - **Engraved `STORE_CHOOSER` HUD on default UI:** Replaces the plain grey store badge with an engraved `CZSTL_TierBadge` above `DONE` and a 2-line `CZSTL_StatusWell` placed cleanly to the right of the four store/temple/inn mode buttons so multi-service temple shops never overlap. Custom UIs (`Lefreut UI`, `Infinity UI++`, `Dragonspear UI++`) with different `STORE_CHOOSER` geometry skip the extra HUD safely while keeping the full stealing mechanics active (community UI feedback welcome).
  - **Wide native `GUIERR6` caught modal (`CZSTL_CAUGHT`):** Replaces the narrow popup with the full-width `GUIERR6` window, twin fine/refusal buttons, a single `Step Back` fallback on minor slips, full `Gold` / `Reputation` copy without shorthand, stack counts stripped from item names, and `UpdateBuySellPanel()` run immediately before opening the modal so stolen stock disappears cleanly.
- **SoD Remix: carried companion continuity & Boareskyr Bridge lockdown (`SoD Remix v0.6.18`):** Keeps carried BG1/SoD companions intact across SoD areas and camps (blocking duplicate spawns and guarding `BDPFAUG`/`BDTROLL2`), restores Bridgefort Wardstone re-entry (`BDCUT24`) and Spellstone Khalid routing (`KHALIJ`/`BDKHALIJ`), locks `BD2000` exits and resting during the post-Siege-Break bridge demolition assault with an active quest journal entry until victory, and guarantees unbreakable `GameOver` handling when the collapse timer expires.
- **Carries everything from `0.1.15`** (`BuffBot v1.16.4` + `BG Rebalance v0.8.16` + `Chriz BG Modpack v0.2.0-alpha.30` FPS pacing fixes, mandatory `EEex + Infinity UI++` component `705` frame throttle, zero idle background scans, `EEex_Options` tab-switch crash fix, and multiplayer guest BuffBot preset persistence).

## Known issues

- Verified across mod suites (`297` `unittest` + `30` `pytest` checks), WeiDU `249.00` archive/synthetic installs, and `6/6` live `BG2:EE 2.7.3.0` + `EEex v1.3.1` quiet-lab Store & Fence UI passes (`BuffBot-Dev`). A full combined 72-run EET installation and third-party custom-UI tests (`Lefreut` / `Infinity UI++` / `Dragonspear UI++`) remain separate.
- The setup carries a Tauri updater signature. Windows may show an unknown-publisher warning because the setup has no Windows Authenticode signature.

## Installing and updating

- For a first-time setup, download
  [Chriz.Easy.BG_0.1.16_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.16/Chriz.Easy.BG_0.1.16_x64-setup.exe)
  from the [v0.1.16 release page](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.16).
  Run the setup and choose **New installation**.
- To update the app, choose **Updates -> Update CEBG app**. Existing games and saves remain untouched (already installed games with BuffBot can also update BuffBot directly via **Updates -> BuffBot**).
- For help, see the [troubleshooting and backup guide](troubleshooting.md).

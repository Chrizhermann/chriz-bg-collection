# Package Acceptance — Chriz Easy IWD 0.1.37 (Collection 0.1.44)

- **Date (UTC):** 2026-12-16
- **Source commit:** [`7c97491c6e34dd1d46dbf749c24314790b237002`](https://github.com/Chrizhermann/chriz-bg-collection/commit/7c97491c6e34dd1d46dbf749c24314790b237002) ([PR #222](https://github.com/Chrizhermann/chriz-bg-collection/pull/222))
- **Modpack source sync:** [`Chrizhermann/chriz-bg-modpack` PR #41](https://github.com/Chrizhermann/chriz-bg-modpack/pull/41) (`65cfc18`, component `708` `cbm_quality_of_life_options` on `main`; pinned release stays at `v0.2.0-alpha.32` until component `707` is ready)
- **Distribution release:** [`Chrizhermann/chriz-easy-iwd` `v0.1.37`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.37) (`Latest`)
- **Updater channel:** [`updates/latest.json`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json) (`updates` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #154](https://github.com/Chrizhermann/twitch-setup-chriz/pull/154) (`94b77a47104dc2117b30d3b3a5e06e9f5ebf8767`, `https://bg.chrizfader.org/iwd`)
- **README sync:** [`3300893`](https://github.com/Chrizhermann/chriz-easy-iwd/commit/3300893)

## Scope

- Synchronized release bundling **collection `0.1.44`** (`158 default components across 38 install runs and 37 mods`, **18 recruitable companions** in **Chris's Recommended**; hotpatch base `iwd-0.1.44` content SHA-256 `8a93f7c20a883d7af45e852e137a1232bbc744312c218ea9f5bd1f0a1a668fd1`):
  - **In-game Quality of Life (`M_CBMQOL.lua` v1.0.0, `Options -> EEex -> Quality of Life`):** Adds a live per-profile **Quality of Life** tab inside EEex Options saved in `Baldur.lua` (Out-of-Combat Movement Speed `Off/+50%/+100%/+150%` default `Off`, Out-of-Combat Casting Speed `Off/On` default `Off`, Affect Familiars & Summons default `On`, Fast Trap Detection default `On` live `15↔100` tick toggle coexisting cleanly with legacy `M_CZFT.lua`, Unpaused Inventory `Off/In Combat Only/Always` default `Off`). Automatically installed on every new installation and available as an additive one-click patch/removal for existing installations via **Updates -> In-game Quality of Life**.
  - **Cleaner Tweaks Anthology selection (`0.1.44`):** Retires legacy install-time Tweaks Anthology out-of-combat movement/casting speed choices (`3340–3347`) from new installations so there is no overlap or conflict with the live EEex Quality of Life tab.
- Carries everything from [`0.1.36`](release-notes-iwd-0.1.36.md). See [release notes](release-notes-iwd-0.1.37.md).

## Pre-Release Verification & Purity

- **Repository & CI checks (`7c97491c`):**
  - GitHub Actions `Windows x64 checks and unsigned package` passed (`49821926234` / `49821909431`) and `Same newest release of our mods in every installer` passed (`49821927974` / `49821909739`); local `python -I tools/own_mod_pins.py check --release` -> `OK: no installer is out of step`.
  - Frontend IWD mode (`iwd-flavor` `27/27`, `ingame-qol` `3/3`, IWD Vite build), `chriz-bg-app` IWD flavor (`TAURI_CONFIG=tauri.iwd.conf.json`) tests & `clippy -D warnings`, `chriz-bg-engine` (`hotpatch::catalog` `7/7`, `production_recipe_iwd` `27/27`), Python suite (`566/566`, `5` skipped), `generate-third-party-notices.py --check`, and live quiet-lab testing on **IWD:EE `2.7.3.0` + EEex `v1.3.1`** (`IWD-MP-Lab-20261122`: title-screen & in-world UI screenshots, defaults, legacy `M_CZFT.lua` coexistence, walking speed `9 -> 18` + live `GOBLIN` enemy drop `18 -> 9`, OOC casting preserving gear bonus `2 -> 10 -> 2`, Fast Traps `15↔100`, Unpaused Inventory `0/1/2`, zero audio leak) all passed.
- **Clean release build (`7c97491c`, detached `origin/main` with `tauri.iwd.conf.json` after `cargo clean` on Seoul `ChrisDesktopY70`, `rustc 1.97.1`, `node v24.13.0`):**
  - `CARGO_TREE_PURITY=OK` (`cargo tree -p chriz-bg-app -e normal,build,features --target x86_64-pc-windows-msvc --locked` contains none of `test-documents`, `test-hooks`, `test-application-data`).
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ASCII=0 UTF16LE=0` in both `chriz-easy-iwd.exe` (`29,166,592` bytes) and `Chriz Easy IWD_0.1.37_x64-setup.exe` (`7,266,159` bytes).
  - Signed with `%LOCALAPPDATA%\Chriz Easy IWD Developer\signing\chriz-easy-iwd-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key` (`TAURI_CONFIG=tauri.iwd.conf.json`): `1 passed` (`0.10s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`TAURI_CONFIG=tauri.iwd.conf.json`, `0.1.36` -> `0.1.37`): `1 passed` (`0.43s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against unexcluded temporary copy of `Chriz.Easy.IWD_0.1.37_x64-setup.exe`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 6 release assets and `updates/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched byte-for-byte against `SHA256SUMS`:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.IWD_0.1.37_x64-setup.exe` | 7,266,159 | `4218d10e299dbdb2dd27845ed2cc7081fe708dd8424bd43a65e117505ebfc871` |
| `Chriz.Easy.IWD_0.1.37_x64-setup.exe.sig` | 428 | `006c2730066d4c02dee3762ac715c5b8b3a3f6979c85eb3348883c8714cde530` |
| `latest.json` (`v0.1.37` & `updates`) | 1,305 | `21c327076b03834619d29acd3b155ed5c9f81a002c4c8a3b5d203e4ec79a51c5` |
| `SHA256SUMS` | 449 | `99fcc214cddc6f38bddc0e921b7934988b488dfced1639a332e68638adfb9845` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 909,907 | `246c0c8de00366fbc1fab39b99fad9ed2dab8a2f7fcb1fc94278293ba6b59c16` |

Temporary build and staging directories on Seoul (`target/` included) were deleted after verification.

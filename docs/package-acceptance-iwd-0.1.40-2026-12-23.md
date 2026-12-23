# Package Acceptance — Chriz Easy IWD 0.1.40 (Collection 0.1.48)

- **Date (UTC):** 2026-12-23
- **Source commit:** [`e3e889e5`](https://github.com/Chrizhermann/chriz-bg-collection/commit/e3e889e5) ([PR #234](https://github.com/Chrizhermann/chriz-bg-collection/pull/234))
- **Upstream mod releases:** [`Chrizhermann/chriz-bg-rebalance` `v0.8.19`](https://github.com/Chrizhermann/chriz-bg-rebalance/releases/tag/v0.8.19) (`43eb805`, PR #34) & [`Chrizhermann/chriz-summon-formations` `v0.1.0`](https://github.com/Chrizhermann/chriz-summon-formations/releases/tag/v0.1.0) (`73ad4ab`, pinned via [PR #231](https://github.com/Chrizhermann/chriz-bg-collection/pull/231) `27f0cdb1`)
- **Distribution release:** [`Chrizhermann/chriz-easy-iwd` `v0.1.40`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.40) (`Latest`)
- **Updater channel:** [`updates/latest.json`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json) (`updates` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #157](https://github.com/Chrizhermann/twitch-setup-chriz/pull/157) (`1f8d3696d797f8ada9a802b1178be7c5baa58dbb`, `https://bg.chrizfader.org/iwd`)
- **README sync:** [`505caa6`](https://github.com/Chrizhermann/chriz-easy-iwd/commit/505caa6f397eaebca59a56e9c5dda4a5402b1816)

## Scope

- Synchronized release bundling **collection `0.1.48`** (`160 default components across 39 install runs and 38 mods`, **18 recruitable companions** in **Chris's Recommended**; hotpatch base `iwd-0.1.48` content SHA-256 `6c461bcdf529441ac6d793f845484978e14fd444c9e06dff83b4a8ec9883cf72`):
  - **Smart Summon Formations (`chriz-summon-formations` `v0.1.0`, Default, requires EEex — carried from unpublished `0.1.47`):** UI-independent Vanguard & Protective Ring summon formation engine, familiar/clone rear protection, role-based sorting, 6-slot movement unclamp, 1-key mode cycle (`Left Alt+S`), and optional experimental Find Traps auto-pause toggle.
  - **BG Rebalance `v0.8.19` (Synchronized Pin):** Keeps both installers aligned on `v0.8.19` (fixing BG-only Wand Rebalance `225` bugs) while leaving Chriz Easy IWD's selected BG Rebalance components (`303`, `304`, and `361`) and defaults unchanged.
- Carries everything from [`0.1.39`](release-notes-iwd-0.1.39.md). See [release notes](release-notes-iwd-0.1.40.md).

## Pre-Release Verification & Purity

- **Repository & CI checks (`e3e889e5`):**
  - GitHub Actions `Windows x64 checks and unsigned package` passed (`51356541662` / `51356554568`) and `Same newest release of our mods in every installer` passed (`51356541370` / `51356554675`); local `own_mod_pins.py check --release` -> `OK: no installer is out of step`.
  - Frontend `npm.cmd run check` (`47` files, `580` tests, `vite build --mode iwd`), IWD flavor `cargo test --locked -p chriz-bg-app`, `chriz-bg-engine` (`production_recipe_iwd`, `hotpatch::catalog`), `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, and Python verification (`585/585 OK (skipped=1)`) passed.
- **Clean release build (`e3e889e5`, detached `origin/main` with `tauri.iwd.conf.json` after `cargo clean`):**
  - `CARGO_TREE_CLEAN` (`cargo tree -p chriz-bg-app -e normal,build,features --target x86_64-pc-windows-msvc --locked` contains none of `test-documents`, `test-hooks`, `test-application-data`).
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ASCII=0 UTF16LE=0` in `chriz-easy-iwd.exe` (`29,167,104` bytes) and `Chriz Easy IWD_0.1.40_x64-setup.exe` (`7,264,773` bytes).
  - Signed with `%LOCALAPPDATA%\Chriz Easy IWD Developer\signing\chriz-easy-iwd-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key` (`TAURI_CONFIG=tauri.iwd.conf.json`): `1 passed` (`0.08s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`TAURI_CONFIG=tauri.iwd.conf.json`, `0.1.39` -> `0.1.40`): `1 passed` (`0.40s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against temporary copies of both `chriz-easy-iwd.exe` and `Chriz Easy IWD_0.1.40_x64-setup.exe`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 6 release assets and `updates/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched byte-for-byte against `SHA256SUMS`:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.IWD_0.1.40_x64-setup.exe` | 7,264,773 | `82d94cde4dd954e74d2c60b1237c82027c62e57fc595b9e9a2296567144f9c30` |
| `Chriz.Easy.IWD_0.1.40_x64-setup.exe.sig` | 428 | `8d662cda1c0923115bc1ea551645f1247ecb0f1eacd575f73d4181e5e4229ed2` |
| `latest.json` (`v0.1.40` & `updates`) | 1,066 | `afd318f0a0196a75b55deefec8e36ca0503e90b257145f5cf944d5dcc03a6415` |
| `SHA256SUMS` | 449 | `a6db5ad75e6f395dd7e5ed05f5d91ae0239d0bdd61424af0868a7a2c0fa81b1f` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 909,907 | `bcd3f610d1fd8e437a4acacefdf4c9d6f26a4aa333a7addddd1546858e179b21` |

Temporary build and staging directories (`target/` included) were deleted after verification.

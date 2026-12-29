# Package Acceptance — Chriz Easy IWD 0.1.46 (Collection 0.1.52)

- **Date (UTC):** 2026-12-29
- **Source commit:** [`b806d96d`](https://github.com/Chrizhermann/chriz-bg-collection/commit/b806d96d2fcd6ceefe1719966ae5d5a8fe2b4b3d) ([PR #253](https://github.com/Chrizhermann/chriz-bg-collection/pull/253): [`b31a9178`](https://github.com/Chrizhermann/chriz-bg-collection/commit/b31a91782e57e1ff5f637bae4e60cbd9c0bc8c52) + [`1ad652a5`](https://github.com/Chrizhermann/chriz-bg-collection/commit/1ad652a5))
- **Distribution release:** [`Chrizhermann/chriz-easy-iwd` `v0.1.46`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.46) (`Latest`)
- **Updater channel:** [`updates/latest.json`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json) (`updates` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #165](https://github.com/Chrizhermann/twitch-setup-chriz/pull/165) (`0269bae698a08bf3fabf879cf6b1c2760daf6f8c`, `https://bg.chrizfader.org/iwd`)
- **README sync:** [`75d37a0`](https://github.com/Chrizhermann/chriz-easy-iwd/commit/75d37a0f50b3a9391ede9c5efe0bd7c1fa039d08)

## Scope

- App-only bugfix release bundling unchanged **collection `0.1.52`** (`160 default components across 39 install runs and 38 mods`, **18 recruitable companions** in **Chris's Recommended**; hotpatch base `iwd-0.1.52`):
  - **Windows save-debug path normalization (`engine/src/reparse.rs`):** Unifies `/` to `\` before stripping the verbatim `\\?\` / `\\?\UNC\` prefix in `normalized_key()` so `same_normalized_windows_path()` matches `.chriz-managed-install.json` (`//?/...`) against canonical Windows managed roots (`\\?\...`). Restores saved-game listing and **Save & Debug ZIP** export while continuing to reject genuine foreign-owner profiles.
- Carries everything from [`0.1.45`](release-notes-iwd-0.1.45.md). See [release notes](release-notes-iwd-0.1.46.md).

## Pre-Release Verification & Purity

- **Repository & CI checks (`b806d96d` / PR #253):**
  - GitHub Actions `Own mod pins` (`52563996194`, `52564005601`) and `Windows source checks` (`52563996243`, `52564006313`) all passed; local `own_mod_pins.py check --release` -> `17/17` newest, `0` holds (`OK: no installer is out of step.`).
  - Frontend IWD checks (`36/36`) & `vite build --mode iwd`, IWD `clippy -D warnings`, Rust workspace tests (`1,714/1,714`), and Python `tools/tests` (`609/609 OK`, `skipped=3`) all passed.
- **Clean release build (`b806d96d`, detached `origin/main` with `tauri.iwd.conf.json`):**
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ascii=0 utf16le=0` in `chriz-easy-iwd.exe` (`29,710,336` bytes) and `Chriz.Easy.IWD_0.1.46_x64-setup.exe` (`7,351,825` bytes).
  - Signed with `%LOCALAPPDATA%\Chriz Easy IWD Developer\signing\chriz-easy-iwd-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key` (`TAURI_CONFIG=tauri.iwd.conf.json`): `1 passed` (`0.09s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`TAURI_CONFIG=tauri.iwd.conf.json`, `0.1.45` -> `0.1.46`): `1 passed` (`0.41s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against non-excluded temporary copies of both `chriz-easy-iwd.exe` and `Chriz.Easy.IWD_0.1.46_x64-setup.exe`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 6 release assets and `updates/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched byte-for-byte against `SHA256SUMS`:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.IWD_0.1.46_x64-setup.exe` | 7,351,825 | `04977668700b5b37531e826e128755ae37b8c86f8b47e58de0ea6db3d6e5a8ee` |
| `Chriz.Easy.IWD_0.1.46_x64-setup.exe.sig` | 428 | `41c8274a93c57549b532f8bb459bca9bc6a4834c2dba277058155738d26e203a` |
| `latest.json` (`v0.1.46` & `updates`) | 972 | `c8843ac69bcdb6fecc21579ca6416c550e84a5036f2ff20bd914d31fe0834721` |
| `SHA256SUMS` | 449 | published alongside the 5 hashed assets |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 909,907 | `59e374a5cada76257387549105aed1bd10e0327d6c9b54fd17e98489751892fc` |

Temporary build, staging, and worktree directories (`target/` included) were deleted after verification.

# Package Acceptance — Chriz Easy BG 0.1.33 (Collection 0.1.28)

- **Date (UTC):** 2026-12-29
- **Source commit:** [`b806d96d`](https://github.com/Chrizhermann/chriz-bg-collection/commit/b806d96d2fcd6ceefe1719966ae5d5a8fe2b4b3d) ([PR #253](https://github.com/Chrizhermann/chriz-bg-collection/pull/253): [`b31a9178`](https://github.com/Chrizhermann/chriz-bg-collection/commit/b31a91782e57e1ff5f637bae4e60cbd9c0bc8c52) + [`1ad652a5`](https://github.com/Chrizhermann/chriz-bg-collection/commit/1ad652a5))
- **Distribution release:** [`Chrizhermann/chriz-easy-bg` `v0.1.33`](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.33) (`Latest`)
- **Updater channel:** [`alpha/latest.json`](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) (`alpha` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #165](https://github.com/Chrizhermann/twitch-setup-chriz/pull/165) (`0269bae698a08bf3fabf879cf6b1c2760daf6f8c`, `https://bg.chrizfader.org/collection`)
- **README sync:** [`098e036`](https://github.com/Chrizhermann/chriz-easy-bg/commit/098e03658188367e7bd89ccaf63d26df07aba38d)

## Scope

- App-only bugfix release bundling unchanged **collection `0.1.28`** (`501 default components across 75 install runs and 59 mods` in **Chris's Recommended**), fixing [`Chrizhermann/chriz-easy-bg#1`](https://github.com/Chrizhermann/chriz-easy-bg/issues/1):
  - **Windows save-debug path normalization (`engine/src/reparse.rs`):** Unifies `/` to `\` before stripping the verbatim `\\?\` / `\\?\UNC\` prefix in `normalized_key()` so `same_normalized_windows_path()` matches `.chriz-managed-install.json` (`//?/...` recorded by `stage::identity_path()`) against canonical Windows managed roots (`\\?\...`). Restores saved-game listing and **Save & Debug ZIP** export (launcher and in-game hotkey) while continuing to reject genuine foreign-owner profiles.
  - Added unit tests (`reparse::tests::normalized_windows_path_matches_forward_slash_verbatim_identity_paths`) and an end-to-end integration test (`engine/tests/save_debug.rs` using real `reserve_save_identity`).
- Carries everything from [`0.1.32`](release-notes-0.1.32.md). See [release notes](release-notes-0.1.33.md).

## Pre-Release Verification & Purity

- **Repository & CI checks (`b806d96d` / PR #253):**
  - GitHub Actions `Own mod pins` (`52563996194`, `52564005601`) and `Windows source checks` (`52563996243`, `52564006313`) all passed; local `own_mod_pins.py check --release` -> `17/17` newest, `0` holds (`OK: no installer is out of step.`).
  - Frontend BG (`590/590`, `axe-core` `0` violations) & IWD (`36/36`), Rust workspace tests (`1,714/1,714` across 81 suites) + `cargo fmt` + `clippy -D warnings` (BG + IWD), Python `tools/tests` (`609/609 OK`, `skipped=3`), and `THIRD_PARTY_NOTICES.md` verification all passed.
- **Clean release build (`b806d96d`, detached `origin/main`):**
  - `cargo tree -p chriz-bg-app -e normal,build,features --target x86_64-pc-windows-msvc --locked` contains none of `test-documents`, `test-hooks`, `test-application-data`.
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ascii=0 utf16le=0` in `chriz-bg-app.exe` (`29,758,976` bytes) and `Chriz.Easy.BG_0.1.33_x64-setup.exe` (`7,438,198` bytes).
  - Signed with `%LOCALAPPDATA%\Chriz Easy BG Developer\signing\cebg-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key`: `1 passed` (`0.09s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`0.1.32` -> `0.1.33`): `1 passed` (`0.42s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against non-excluded temporary copies of both `chriz-bg-app.exe` and `Chriz.Easy.BG_0.1.33_x64-setup.exe`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 7 release assets and `alpha/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched byte-for-byte against `SHA256SUMS`:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.BG_0.1.33_x64-setup.exe` | 7,438,198 | `1b0405cf3cff460016479cd4d44befb06d236bc1abdf9408d86f6d067f022339` |
| `Chriz.Easy.BG_0.1.33_x64-setup.exe.sig` | 428 | `f90ccd27b62341abee765351e5ebf01e99860eda2ae4cd775e189dc7514594b5` |
| `latest.json` (`v0.1.33` & `alpha`) | 969 | `67fd0bf717f8acf122c78470d822952667e39d6de76083c5f8ba07e83f3e448d` |
| `SHA256SUMS` | 538 | published alongside the 6 hashed assets |
| `component-inventory.json` | 80,377 | `9b74cba40ca2766fe885d30ad038f8b65556e01cb3f82cdfba20111b8cdb3928` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 909,907 | `59e374a5cada76257387549105aed1bd10e0327d6c9b54fd17e98489751892fc` |

Temporary build, staging, and worktree directories (`target/` included) were deleted after verification.

# Package Acceptance — Chriz Easy IWD 0.1.36 (Collection 0.1.43)

- **Date (UTC):** 2026-12-15
- **Source commit:** [`0e1acd4c58be3b070a9e7b2f0bbc97da52277951`](https://github.com/Chrizhermann/chriz-bg-collection/commit/0e1acd4c58be3b070a9e7b2f0bbc97da52277951) ([PR #219](https://github.com/Chrizhermann/chriz-bg-collection/pull/219) `6cd7888c` + `0be7b9d5`, [PR #220](https://github.com/Chrizhermann/chriz-bg-collection/pull/220) `49ceb754` + `be89062a` + `70173ac2`)
- **Distribution release:** [`Chrizhermann/chriz-easy-iwd` `v0.1.36`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.36) (`Latest`)
- **Updater channel:** [`updates/latest.json`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json) (`updates` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #153](https://github.com/Chrizhermann/twitch-setup-chriz/pull/153) (`ca87329e3c33aaa09b265079cbe8a4d9f9899b96`, `https://bg.chrizfader.org/iwd`)
- **README sync:** [`1af9cd70`](https://github.com/Chrizhermann/chriz-easy-iwd/commit/1af9cd7057b27c4680eda84e8f79d4db9190bce8)

## Scope

- Synchronized release bundling **collection `0.1.43`** (`158 default components across 38 install runs and 37 mods`, **18 recruitable companions** in **Chris's Recommended**; hotpatch base `iwd-0.1.43` content SHA-256 `806cf6c9cbe109e650a7fbbb45a2a360d9126664ea7f446f1b7f124856588f54`), pinning **`BuffBot` `v1.18.0`** and synchronizing **`BG Rebalance` `v0.8.18`**:
  - **`BuffBot` `v1.18.0`:** Temporarily suppresses only *Auto-Pause: Spell Cast* during active buff runs while preserving all other auto-pauses and restoring the player's setting automatically on completion, stop, timeout, or next-load recovery.
  - **`BG Rebalance` `v0.8.18` (pin sync):** Keeps both installers on the newest release while leaving IWD components unchanged (`303`, `304`, `361`; component `372` targets BG2/EET only).
- Carries everything from [`0.1.35`](release-notes-iwd-0.1.35.md). See [release notes](release-notes-iwd-0.1.36.md).

## Pre-Release Verification & Purity

- **Repository & CI checks (`0e1acd4c`):**
  - `Own mod pins` passed on `main` (`49554594900`, `21s`) and locally (`python -I tools/own_mod_pins.py check --release` -> `OK: no installer is out of step`).
  - Frontend IWD mode (`36/36`), `chriz-bg-app` IWD flavor (`TAURI_CONFIG=tauri.iwd.conf.json`) tests & `clippy -D warnings`, `chriz-bg-engine` (`hotpatch::catalog` `7/7`, `production_recipe_iwd` `27/27`, `pin_list` `1/1`), Python suite (`566/566`, `1` skipped), and `generate-third-party-notices.py --check` all passed locally; GitHub Actions `Windows source checks` (`49554595118`) triggered on `main`.
- **Clean release build (`0e1acd4c`, detached `origin/main` with `tauri.iwd.conf.json` after `cargo clean`):**
  - `CARGO_TREE_PURITY=OK` (`cargo tree -p chriz-bg-app -e normal,build,features --target x86_64-pc-windows-msvc --locked` contains none of `test-documents`, `test-hooks`, `test-application-data`).
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ASCII=0 UTF16LE=0` in both `chriz-easy-iwd.exe` and `Chriz Easy IWD_0.1.36_x64-setup.exe`.
  - Signed with `%LOCALAPPDATA%\Chriz Easy IWD Developer\signing\chriz-easy-iwd-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key` (`TAURI_CONFIG=tauri.iwd.conf.json`): `1 passed` (`0.46s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`TAURI_CONFIG=tauri.iwd.conf.json`, `0.1.35` -> `0.1.36`): `1 passed` (`0.40s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against unexcluded temporary copy of `Chriz.Easy.IWD_0.1.36_x64-setup.exe`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 6 release assets and `updates/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched byte-for-byte against `SHA256SUMS`:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.IWD_0.1.36_x64-setup.exe` | 7,247,542 | `b450f3c5b8b5b1f29b92a9b58695e05bec9f95dc6799fea4f55018a6c90fcaf9` |
| `Chriz.Easy.IWD_0.1.36_x64-setup.exe.sig` | 428 | `8b42fb0fd302c3555db22c2433c2c47047191f2a2e2c54f813c3b82daa16c650` |
| `latest.json` (`v0.1.36` & `updates`) | 989 | `66c22041cb1c78cde91934da6e1a071ccde74cd58ae947261abe5cf9991393dc` |
| `SHA256SUMS` | 449 | — |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 892,416 | `c1aa45c531ebf59ca4fc7d47415ea5869df02dd5d53d944995ef531c4a1e8a45` |

Worktree `target/` directory was deleted after verification.

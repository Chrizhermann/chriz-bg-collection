# Package Acceptance — Chriz Easy IWD 0.1.34 (Collection 0.1.41)

- **Date (UTC):** 2026-12-11
- **Source commit:** [`60489e63cb55767874258b4e3866c5425c6df135`](https://github.com/Chrizhermann/chriz-bg-collection/commit/60489e63cb55767874258b4e3866c5425c6df135) ([PR #212](https://github.com/Chrizhermann/chriz-bg-collection/pull/212) `dbbdd869` + `0134dfba`)
- **Distribution release:** [`Chrizhermann/chriz-easy-iwd` `v0.1.34`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.34) (`Latest`)
- **Updater channel:** [`updates/latest.json`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json) (`updates` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #147](https://github.com/Chrizhermann/twitch-setup-chriz/pull/147) (`ac85b57d5b9cd5cdcde2ce1a1dec6e268d90fe62`, `https://bg.chrizfader.org/iwd`)
- **README sync:** [`236a246c`](https://github.com/Chrizhermann/chriz-easy-iwd/commit/236a246cd51d4aa6f383ab2882129f77c295c03d)

## Scope

- App-only bugfix release bundling **collection `0.1.41`** (`157 default components across 38 install runs and 37 mods`, **18 recruitable companions** in **Chris's Recommended**; hotpatch base `iwd-0.1.41` content SHA-256 `e24f07667dc079190841c01dcac779d645340eb4d96a293afc4da4c56da19e2f`).
- **Stale & read-only installation removal fixes (`engine/src/removal.rs`, `engine/src/held_folder.rs`):**
  - Checks `fs::symlink_metadata(root)` before ancestor and overlap checks so manually deleted folders return `RemovalAction::Forget` and non-plain/linked/broken-ancestor paths return `RemovalAction::Unlist`, restricts overlap checks to `RemovalAction::Delete` (allowing missing nested paths and proven same-folder removal when a ghost entry shares the folder), and protects `unused_profile` when claimed by another registered install.
  - Clears `FILE_ATTRIBUTE_READONLY` during `remove_tree` (`remove_even_if_read_only`) and subdirectory teardown (`ignore_read_only = true`), covered by 6 new regression tests.
- Carries everything from [`0.1.33`](release-notes-iwd-0.1.33.md) (`Chriz BG Modpack v0.2.0-alpha.32` component `706` Purist Default UI `Ctrl+F` search bars, `BuffBot v1.17.1` multiplayer unassigned-caster read-only lock). See [release notes](release-notes-iwd-0.1.34.md).

## Pre-Release CI & Purity Verification

- **GitHub Actions (PR #212):**
  - `Same newest release of our mods in every installer` passed on both triggers (`48786152727` `9s`, `48786158051` `19s`).
  - `Windows x64 checks and unsigned package` passed on both triggers (`48786157830` `31m53s`, `48786152717` `37m13s`).
- **Clean release build (`60489e63`, detached `origin/main` with `tauri.iwd.conf.json`):**
  - `CARGO_TREE_PURITY=OK` (`cargo tree -p chriz-bg-app -e normal,build,features --target x86_64-pc-windows-msvc --locked` contains none of `test-documents`, `test-hooks`, `test-application-data`).
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ASCII=0 UTF16LE=0` in both `chriz-easy-iwd.exe` and `Chriz Easy IWD_0.1.34_x64-setup.exe`.
  - Signed with `%LOCALAPPDATA%\Chriz Easy IWD Developer\signing\chriz-easy-iwd-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key` (`TAURI_CONFIG=tauri.iwd.conf.json`): `1 passed` (`0.10s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`TAURI_CONFIG=tauri.iwd.conf.json`, `0.1.33` -> `0.1.34`): `1 passed` (`0.44s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against unexcluded temporary copy of `Chriz.Easy.IWD_0.1.34_x64-setup.exe`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 6 release assets and `updates/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and the 5 hashed files in `SHA256SUMS` matched byte-for-byte:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.IWD_0.1.34_x64-setup.exe` | 7,249,155 | `91d2a5a698bea1bd82927e79fe9610a0df72109a084b47aa1f6f283f84797c31` |
| `Chriz.Easy.IWD_0.1.34_x64-setup.exe.sig` | 428 | `358cabfcda5dfcca7012ab497ec516967a22a4da4bb62f3a24d5f89192eb6b98` |
| `latest.json` (`v0.1.34` & `updates`) | 1,052 | `ed93ef64294bf97c412d91ba668c51e5a01cc97dd3e295e7db55ab8933aacb74` |
| `SHA256SUMS` | 449 | — |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 892,416 | `4c443352224322b8754f807af0a050d376a3c523363de03557d04c5092fad791` |

Worktree `target/` directory was deleted after verification.

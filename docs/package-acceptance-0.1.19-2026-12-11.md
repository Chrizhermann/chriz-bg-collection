# Package Acceptance — Chriz Easy BG 0.1.19 (Collection 0.1.15)

- **Date (UTC):** 2026-12-11
- **Source commit:** [`60489e63cb55767874258b4e3866c5425c6df135`](https://github.com/Chrizhermann/chriz-bg-collection/commit/60489e63cb55767874258b4e3866c5425c6df135) ([PR #212](https://github.com/Chrizhermann/chriz-bg-collection/pull/212) `dbbdd869` + `0134dfba`)
- **Distribution release:** [`Chrizhermann/chriz-easy-bg` `v0.1.19`](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.19) (`Latest`)
- **Updater channel:** [`alpha/latest.json`](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) (`alpha` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #147](https://github.com/Chrizhermann/twitch-setup-chriz/pull/147) (`ac85b57d5b9cd5cdcde2ce1a1dec6e268d90fe62`, `https://bg.chrizfader.org/collection`)
- **README sync:** [`dde845ed`](https://github.com/Chrizhermann/chriz-easy-bg/commit/dde845eda5cef7def1e32d3f0f93a688c37507c6)

## Scope

- App-only bugfix release bundling **collection `0.1.15`** (`491 default components across 72 install runs and 58 mods` in **Chris's Recommended**).
- **Stale & read-only installation removal fixes (`engine/src/removal.rs`, `engine/src/held_folder.rs`):**
  - Checks `fs::symlink_metadata(root)` before ancestor and overlap checks so manually deleted folders return `RemovalAction::Forget` and non-plain/linked/broken-ancestor paths return `RemovalAction::Unlist`, restricts overlap checks to `RemovalAction::Delete` (allowing missing nested paths and proven same-folder removal when a ghost entry shares the folder), and protects `unused_profile` when claimed by another registered install.
  - Clears `FILE_ATTRIBUTE_READONLY` during `remove_tree` (`remove_even_if_read_only`) and subdirectory teardown (`ignore_read_only = true`), covered by 6 new regression tests.
- Carries everything from [`0.1.18`](release-notes-0.1.18.md) (`Chriz BG Modpack v0.2.0-alpha.32` component `706` Purist Default UI `Ctrl+F` search bars, `BuffBot v1.17.1` multiplayer unassigned-caster read-only lock). See [release notes](release-notes-0.1.19.md).

## Pre-Release CI & Purity Verification

- **GitHub Actions (PR #212):**
  - `Same newest release of our mods in every installer` passed on both triggers (`48786152727` `9s`, `48786158051` `19s`).
  - `Windows x64 checks and unsigned package` passed on both triggers (`48786157830` `31m53s`, `48786152717` `37m13s`).
- **Clean release build (`60489e63`, detached `origin/main`):**
  - `CARGO_TREE_PURITY=OK` (`cargo tree -p chriz-bg-app -e normal,build,features --target x86_64-pc-windows-msvc --locked` contains none of `test-documents`, `test-hooks`, `test-application-data`).
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ASCII=0 UTF16LE=0` in `chriz-bg-app.exe` and `Chriz Easy BG_0.1.19_x64-setup.exe`.
  - Signed with `%LOCALAPPDATA%\Chriz Easy BG Developer\signing\cebg-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key`: `1 passed` (`0.10s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`0.1.18` -> `0.1.19`): `1 passed` (`0.42s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against unexcluded temporary copy of `Chriz.Easy.BG_0.1.19_x64-setup.exe`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 7 release assets and `alpha/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and the 6 hashed files in `SHA256SUMS` matched byte-for-byte:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.BG_0.1.19_x64-setup.exe` | 7,335,264 | `03acfcc3cf705bbb0f24e748fd9a4e42284b75a652d19e8967e800d5b89d31f1` |
| `Chriz.Easy.BG_0.1.19_x64-setup.exe.sig` | 428 | `6bbd6b62c5e3861da931d2a8d5b353ee75bb05a9a35835987566f38137b3c124` |
| `latest.json` (`v0.1.19` & `alpha`) | 1,047 | `67ac27196219a0615e798bfe16f4112e875a27f0bc07133b61a1e429034ac961` |
| `SHA256SUMS` | 538 | — |
| `component-inventory.json` | 77,844 | `5cb8bcb33b685f0ec39c6282100563f2d975dee9d324e09b9ccf18a8ef11fd61` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 892,416 | `4c443352224322b8754f807af0a050d376a3c523363de03557d04c5092fad791` |

Worktree `target/` directory was deleted after verification.

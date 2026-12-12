# Package Acceptance — Chriz Easy IWD 0.1.35 (Collection 0.1.42)

- **Date (UTC):** 2026-12-12
- **Source commit:** [`a839dd070820357ee5235b61706074bc826fca58`](https://github.com/Chrizhermann/chriz-bg-collection/commit/a839dd070820357ee5235b61706074bc826fca58) ([PR #216](https://github.com/Chrizhermann/chriz-bg-collection/pull/216) `b4655d21` + `fc6a377e`)
- **Distribution release:** [`Chrizhermann/chriz-easy-iwd` `v0.1.35`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.35) (`Latest`)
- **Updater channel:** [`updates/latest.json`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json) (`updates` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #149](https://github.com/Chrizhermann/twitch-setup-chriz/pull/149) (`525b57819ada6d5d4a45d266d6e8c2f695e66bed`, `https://bg.chrizfader.org/iwd`)
- **README sync:** [`e6aa6714`](https://github.com/Chrizhermann/chriz-easy-iwd/commit/e6aa671441aa86d6aae00117b5f0beaf2280d9bb)

## Scope

- Synchronized release bundling **collection `0.1.42`** (`158 default components across 38 install runs and 37 mods`, **18 recruitable companions** in **Chris's Recommended**; hotpatch base `iwd-0.1.42` content SHA-256 `3edd055f818db00badee0bafb06bf28fc0c12428ac8651c2cc02db8b883a0ce0`), pinning **`BG Rebalance` `v0.8.17`**:
  - **Component `304` (new default non-EEex component right after `303`):** Isolates AoE and Scorcher ranged on-hit riders via `op146` subspell indirection so shooter on-hit effects stay restricted to the primary target instead of spreading across splash areas.
- Carries everything from [`0.1.34`](release-notes-iwd-0.1.34.md). See [release notes](release-notes-iwd-0.1.35.md).

## Pre-Release CI & Purity Verification

- **GitHub Actions (PR #216):**
  - `Own mod pins` passed on both triggers (`48825193684`, `48825180648`, `16s`).
  - `Windows source checks` passed on both triggers (`48825193672` `23m06s`, `48825180530` `29m46s`).
- **Clean release build (`a839dd07`, detached `origin/main` with `tauri.iwd.conf.json`):**
  - `CARGO_TREE_PURITY=OK` (`cargo tree -p chriz-bg-app -e normal,build,features --target x86_64-pc-windows-msvc --locked` contains none of `test-documents`, `test-hooks`, `test-application-data`).
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ASCII=0 UTF16LE=0` in both `chriz-easy-iwd.exe` and `Chriz Easy IWD_0.1.35_x64-setup.exe`.
  - Signed with `%LOCALAPPDATA%\Chriz Easy IWD Developer\signing\chriz-easy-iwd-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key` (`TAURI_CONFIG=tauri.iwd.conf.json`): `1 passed` (`0.09s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`TAURI_CONFIG=tauri.iwd.conf.json`, `0.1.34` -> `0.1.35`): `1 passed` (`0.42s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against unexcluded temporary copy of `Chriz.Easy.IWD_0.1.35_x64-setup.exe`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 6 release assets and `updates/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched byte-for-byte against `SHA256SUMS`:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.IWD_0.1.35_x64-setup.exe` | 7,247,767 | `6e115c98e90e3acc403d975a267314f2e9f8313df5561c47ca7a1b690b9e8bf4` |
| `Chriz.Easy.IWD_0.1.35_x64-setup.exe.sig` | 428 | `e53cbaaed5f06f960a2bd494c2822bc9b4335d1ec3b4a054c16cdcdecd3fcb94` |
| `latest.json` (`v0.1.35` & `updates`) | 950 | `4bffcad787af58cb42d803f94034161042db784f2275d0721b353a6ce8a65c2b` |
| `SHA256SUMS` | 449 | — |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 909,907 | `24c1de30ed2cf9529082097d28304c53e3c57720032b1a5fbafbef0161d06e84` |

Worktree `target/` directory was deleted after verification.

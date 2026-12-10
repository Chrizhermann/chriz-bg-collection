# Package Acceptance — Chriz Easy IWD 0.1.32 (Collection 0.1.39)

- **Date (UTC):** 2026-12-10
- **Source commit:** [`41b41b3c86ed8e923f5b625f2d89a545e0314b36`](https://github.com/Chrizhermann/chriz-bg-collection/commit/41b41b3c86ed8e923f5b625f2d89a545e0314b36) ([PR #209](https://github.com/Chrizhermann/chriz-bg-collection/pull/209) `45d6095`, plus BuffBot v1.17.0 pin [PR #208](https://github.com/Chrizhermann/chriz-bg-collection/pull/208) `0b58df07` / static commit `e5d45a769ca967c9efe88650fbf1fe4e50444920`)
- **Standalone mod release:**
  - [`Chrizhermann/bg-eeex-buffbot` `v1.17.0`](https://github.com/Chrizhermann/bg-eeex-buffbot/releases/tag/v1.17.0) (`0897bffd2951c40f377af1319fa1bb956c4153c4`, `6,159,062` bytes, SHA-256 `3ad22d097cb08983ac34b3b8c94f2f3e686563fb0fb74db439865660e46484ac`)
- **Distribution release:** [`Chrizhermann/chriz-easy-iwd` `v0.1.32`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.32) (`Latest`)
- **Updater channel:** [`updates/latest.json`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json) (`updates` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #145](https://github.com/Chrizhermann/twitch-setup-chriz/pull/145) (`bg.chrizfader.org/iwd`)
- **README sync:** [`e01e6088`](https://github.com/Chrizhermann/chriz-easy-iwd/commit/e01e60889453f139db821da47cbfe7d99cb3f8cb)

## Scope

- Bundles **collection `0.1.39`** (`156 default components across 38 install runs and 37 mods`, **18 recruitable companions** in **Chris's Recommended**; hotpatch base `iwd-0.1.39` content SHA-256 `bf5bea64ac0052a7d4499800a60f9a94e83f61501a66ba63fcfb7485622a2bc8`).
- Pins **`BuffBot v1.17.0`**: adds Classic Enhanced Edition themes (`vbg2`, `vbg1`, `vsod`, light and dark variants), auto-matches initial theme, localizes the 6-option `EEex Options` color-scheme radio across 9 languages (`@783`–`@785`), updates `BFBOTAB.BAM` to match IWD:EE's ice-slate HUD frame (`54×54`), and replaces single-slice search input art with a 3-slice `BFBSEAR.BAM` so window resizing never stretches the magnifying glass. See [release notes](release-notes-iwd-0.1.32.md).

## Pre-Release CI & Purity Verification

- **GitHub Actions (PR #209):**
  - `Same newest release of our mods in every installer` passed on both triggers (`48542142414` `14s`, `48542154352` `14s`).
  - `Windows x64 checks and unsigned package` passed on both triggers (`48542142384` `35m51s`, `48542154226` `36m30s`).
- **Clean release build (`41b41b3c`, detached `origin/main` with `tauri.iwd.conf.json`):**
  - `recipes/iwd-current` (`public-alpha`): `0 finding(s)`.
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ASCII=0 UTF16LE=0` in both `chriz-easy-iwd.exe` and `Chriz Easy IWD_0.1.32_x64-setup.exe`.
  - Signed with `%LOCALAPPDATA%\Chriz Easy IWD Developer\signing\chriz-easy-iwd-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key` (`TAURI_CONFIG=tauri.iwd.conf.json`): `1 passed` (`0.14s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`TAURI_CONFIG=tauri.iwd.conf.json`, `0.1.31` -> `0.1.32`): `1 passed` (`0.46s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against staged `Chriz Easy IWD_0.1.32_x64-setup.exe`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 6 release assets and `updates/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and the 5 hashed files in `SHA256SUMS` matched byte-for-byte:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.IWD_0.1.32_x64-setup.exe` | 7,243,153 | `7893f864cecfe8e829d383a16d5a12026b0d3825aa83db6e0b5d1f4c9579f7ac` |
| `Chriz.Easy.IWD_0.1.32_x64-setup.exe.sig` | 428 | `45f0b73a84ab675742a10971330e619976813662335cbcc431cf665c39fbcf4c5` |
| `latest.json` (`v0.1.32` & `updates`) | 971 | `e2ca5979367784551eadfb1eca790714f961f56c9eab10e570cb5c5021d761eb` |
| `SHA256SUMS` | 449 | — |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 892,416 | `371154910b938a71d8d6a6523faf4480395b4c394466bf1015c6ea2e42f9c6ff` |

Worktree `target/` directory was deleted after verification.

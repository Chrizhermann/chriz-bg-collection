# Package Acceptance — Chriz Easy BG 0.1.17 (Collection 0.1.14)

- **Date (UTC):** 2026-12-10
- **Source commit:** [`41b41b3c86ed8e923f5b625f2d89a545e0314b36`](https://github.com/Chrizhermann/chriz-bg-collection/commit/41b41b3c86ed8e923f5b625f2d89a545e0314b36) ([PR #209](https://github.com/Chrizhermann/chriz-bg-collection/pull/209) `45d6095`, plus BuffBot v1.17.0 pin [PR #208](https://github.com/Chrizhermann/chriz-bg-collection/pull/208) `0b58df07` / static commit `e5d45a769ca967c9efe88650fbf1fe4e50444920`)
- **Standalone mod release:**
  - [`Chrizhermann/bg-eeex-buffbot` `v1.17.0`](https://github.com/Chrizhermann/bg-eeex-buffbot/releases/tag/v1.17.0) (`0897bffd2951c40f377af1319fa1bb956c4153c4`, `6,159,062` bytes, SHA-256 `3ad22d097cb08983ac34b3b8c94f2f3e686563fb0fb74db439865660e46484ac`)
- **Distribution release:** [`Chrizhermann/chriz-easy-bg` `v0.1.17`](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.17) (`Latest`)
- **Updater channel:** [`alpha/latest.json`](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) (`alpha` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #144](https://github.com/Chrizhermann/twitch-setup-chriz/pull/144) (BuffBot v1.17.0) + [PR #145](https://github.com/Chrizhermann/twitch-setup-chriz/pull/145) (`Chriz Easy BG 0.1.17`, `bg.chrizfader.org`)
- **README sync:** [`cfaf4947`](https://github.com/Chrizhermann/chriz-easy-bg/commit/cfaf49479110d552c4073e706b706855794e0c5a)

## Scope

- Bundles **collection `0.1.14`** (`490 default components across 72 install runs and 58 mods` in **Chris's Recommended**).
- Pins **`BuffBot v1.17.0`**: adds Classic Enhanced Edition themes (`vbg2`, `vbg1`, `vsod`, light and dark variants), auto-matches initial theme to the running game, localizes the 6-option `EEex Options` color-scheme radio across 9 languages (`@783`–`@785`), updates `BFBOTAB.BAM` to a multi-game `54×54` HUD button matching BG2:EE, BG1:EE, SoD, and IWD:EE actionbars, and replaces single-slice search input art with a 3-slice `BFBSEAR.BAM` so window resizing never stretches the magnifying glass. See [release notes](release-notes-0.1.17.md).

## Pre-Release CI, Live Lab & Purity Verification

- **Live Quiet-Lab & Offline Verification (`bg-eeex-buffbot` `v1.17.0`, `BG2:EE 2.7.3.0` + `EEex v1.3.1`, `BuffBot-Dev`):**
  - Targeted offline suite (`207 passed`), deployed via `tools/deploy.sh`, and `BfBot.Test.RunAll()` (`30/30` phases passed, `guard tripped=False audio_peak=0.0 left_in_job=[]`).
- **GitHub Actions (PR #209):**
  - `Same newest release of our mods in every installer` passed on both triggers (`48542142414` `14s`, `48542154352` `14s`).
  - `Windows x64 checks and unsigned package` passed on both triggers (`48542142384` `35m51s`, `48542154226` `36m30s`).
- **Clean release build (`41b41b3c`, detached `origin/main`):**
  - `CARGO_TREE_PURITY=OK` (`cargo tree -p chriz-bg-app -e normal,build,features --target x86_64-pc-windows-msvc --locked` contains none of `test-documents`, `test-hooks`, `test-application-data`).
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ASCII=0 UTF16LE=0` in `chriz-bg-app.exe` and `Chriz Easy BG_0.1.17_x64-setup.exe`.
  - Signed with `%LOCALAPPDATA%\Chriz Easy BG Developer\signing\cebg-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key`: `1 passed` (`0.53s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`0.1.16` -> `0.1.17`): `1 passed` (`0.45s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against staged `Chriz Easy BG_0.1.17_x64-setup.exe`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 7 release assets and `alpha/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and the 6 hashed files in `SHA256SUMS` matched byte-for-byte:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.BG_0.1.17_x64-setup.exe` | 7,327,430 | `7b53a2b90c14b36a16b53aa37b183d5801c92b5705a9cc116a79e6b867780089` |
| `Chriz.Easy.BG_0.1.17_x64-setup.exe.sig` | 428 | `b0bd7187e8f6e3282a9f869b81a7d801e4ea268fe046a6fb837ef7ee86950484` |
| `latest.json` (`v0.1.17` & `alpha`) | 1,004 | `24fe895f466ad035807fe5c7cb28f47baf48840d32645fcbc05375a38a2ee43e` |
| `SHA256SUMS` | 538 | — |
| `component-inventory.json` | 77,668 | `820a4c9f3c6ddd8186e09815a3e547c217526159984b5b9631c9b31bfde953db` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 892,416 | `371154910b938a71d8d6a6523faf4480395b4c394466bf1015c6ea2e42f9c6ff` |

Worktree `target/` directory was deleted after verification.

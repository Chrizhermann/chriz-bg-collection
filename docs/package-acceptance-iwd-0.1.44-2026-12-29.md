# Package Acceptance — Chriz Easy IWD 0.1.44 (Collection 0.1.51)

- **Date (UTC):** 2026-12-29
- **Source commit:** [`fa62b542`](https://github.com/Chrizhermann/chriz-bg-collection/commit/fa62b542d4ee0db848e3f34c8b2bfeae04a6e096) ([PR #248](https://github.com/Chrizhermann/chriz-bg-collection/pull/248): [`ec5290c5`](https://github.com/Chrizhermann/chriz-bg-collection/commit/ec5290c5))
- **Distribution release:** [`Chrizhermann/chriz-easy-iwd` `v0.1.44`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.44) (`Latest`)
- **Updater channel:** [`updates/latest.json`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json) (`updates` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #163](https://github.com/Chrizhermann/twitch-setup-chriz/pull/163) (`0d6fc22c3cc3a8eace876ff89f5351f1f97f08c8`, `https://bg.chrizfader.org/iwd`)
- **README sync:** [`01a9f13`](https://github.com/Chrizhermann/chriz-easy-iwd/commit/01a9f1326425f7bf44dcc917035d20b226b91742)

## Scope

- App-only release bundling unchanged **collection `0.1.51`** (`160 default components across 39 install runs and 38 mods`, **18 recruitable companions** in **Chris's Recommended**; hotpatch base `iwd-0.1.51` unchanged):
  - **Saved mod choices — Export, Import & 1-click Copy:** Keeps the main install screen and launcher hero uncluttered; adds **Customize -> Saved mod choices** (`Copy from “<Name>”` / selector + `Copy from installed game`, `Import choices…`, `Export choices…`) and **Export mod choices…** inside the collapsed **Installed mods** drawer on existing installations.
  - **Flavor-isolated portable format (`chriz-mod-choices` v1):** Zero local paths/usernames, flavor-neutral copy (zero BG leakage), `defaultsAtExport` snapshot so untouched options adopt newer collection defaults while explicit user changes are preserved, `install-receipt.json` fallback import, and retroactive reading from existing `.chriz` session ledgers.
- Carries everything from [`0.1.43`](release-notes-iwd-0.1.43.md). See [release notes](release-notes-iwd-0.1.44.md).

## Pre-Release Verification & Purity

- **Repository & CI checks (`fa62b542` / PR #248):**
  - GitHub Actions `Own mod pins` (`52409954902`, `52409947933`) and `Windows source checks` (`52409954958`, `52409947917`) all passed; local `own_mod_pins.py check --release` -> `17/17` newest, `0` holds (`OK: no installer is out of step.`).
  - Frontend IWD checks (`41/41`, incl. `iwd-flavor`, `iwd-index-html`, `hotpatch`, `mod-choices`) & `vite build --mode iwd`, IWD `clippy -D warnings`, Rust workspace tests, and Python `tools/tests` (`605/605 OK`, `skipped=3`) all passed.
- **Clean release build (`fa62b542`, detached `origin/main` with `tauri.iwd.conf.json`):**
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ascii=0 utf16le=0` in `chriz-easy-iwd.exe` (`29,710,848` bytes) and `Chriz.Easy.IWD_0.1.44_x64-setup.exe` (`7,354,137` bytes).
  - Signed with `%LOCALAPPDATA%\Chriz Easy IWD Developer\signing\chriz-easy-iwd-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key` (`TAURI_CONFIG=tauri.iwd.conf.json`): `1 passed` (`0.46s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`TAURI_CONFIG=tauri.iwd.conf.json`, `0.1.43` -> `0.1.44`): `1 passed` (`0.41s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against both `chriz-easy-iwd.exe` and `Chriz.Easy.IWD_0.1.44_x64-setup.exe`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 6 release assets and `updates/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched byte-for-byte against `SHA256SUMS`:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.IWD_0.1.44_x64-setup.exe` | 7,354,137 | `fe987e0b96d7ab9a41ba5766bd174cbc644d697f16b6deca9b749d32aafceb47` |
| `Chriz.Easy.IWD_0.1.44_x64-setup.exe.sig` | 428 | `326de89343864e7b48b876e8483b48cb490b0311d873fddae8c3fa2c62c12dae` |
| `latest.json` (`v0.1.44` & `updates`) | 948 | `c0d64073da347acb51a710b58e65e1352b7bbd28ade02e1b477fb992a282853e` |
| `SHA256SUMS` | 449 | published alongside the 5 hashed assets |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 909,907 | `690d7d0182876065f6bea728dad10778e5d412ecc9d6ebcae2fc9bdb78e39a5b` |

Temporary build, staging, and worktree directories (`target/` included) were deleted after verification.

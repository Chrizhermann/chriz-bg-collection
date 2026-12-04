# Package Acceptance — Chriz Easy IWD 0.1.26 (Collection 0.1.33)

- **Date (UTC):** 2026-12-04
- **Source commit:** [`8d5dc10b45a10fb02fd3665bcbc276f507f2a396`](https://github.com/Chrizhermann/chriz-bg-collection/commit/8d5dc10b45a10fb02fd3665bcbc276f507f2a396) ([PR #193](https://github.com/Chrizhermann/chriz-bg-collection/pull/193) on `main`: Commit 1 `915862400214ae931eaa4fb2c4db6fe7287ad8d0` + Commit 2 `c90fa4d573d4fe652bbd144e6a7b8a644563da9d`)
- **Distribution release:** [`Chrizhermann/chriz-easy-iwd` `v0.1.26`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.26) (`Latest`)
- **Updater channel:** [`updates/latest.json`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json) (`updates` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #134](https://github.com/Chrizhermann/twitch-setup-chriz/pull/134) (`bg.chrizfader.org/iwd`, `/qol`)
- **README sync:** [`e60ab42`](https://github.com/Chrizhermann/chriz-easy-iwd/commit/e60ab4201d651619f72534a8d3a6ec7671bf149a)

## Scope

- Bundles **collection `0.1.33`** (`156 default components across 38 install runs and 37 mods`, **18 recruitable companions** in **Chris's Recommended**).
- Pins **`chriz-object-pool` `v0.1.0`** ([release](https://github.com/Chrizhermann/chriz-object-pool/releases/tag/v0.1.0), tag commit `6daa555b642016aee19d319bc26bde4765880fba`, archive SHA-256 `3a4cfc269c22ea194cc75962fa42091daec969e1944befdf7d825622380dba8c`) — mandatory with `mod:chriz-object-pool` (directly after `chriz-bg-modpack-main` and before `eeexremote-main`, requiring `EEex` core) — plus **one-click hotpatch `chriz-object-pool-0.1.0`** (`hotpatches/iwd/catalog.toml` base `iwd-0.1.33`, content SHA-256 `6c659a8322f5638c5d010349756b9c5bfbf33e13a14f4e80a89fc69799e37b69`) for existing `0.1.1`–`0.1.25` installations.
- See [release notes](release-notes-iwd-0.1.26.md).

## Pre-Release CI & Purity Verification

- **GitHub Actions (PR #193):**
  - `Windows x64 checks and unsigned package` passed (`push` run `47344667640`, `pull_request` run `47344693423`).
  - `Same newest release of our mods in every installer` passed on both triggers (`push` run `47344667700`, `pull_request` run `47344693497`).
- **Clean release build (`8d5dc10b`, detached `origin/main` with `tauri.iwd.conf.json`):**
  - `CARGO_TREE_PURITY=OK` (no `test-documents`, `test-hooks`, or `test-application-data` in release dependency tree).
  - Test-marker scan: `0` ASCII / `0` UTF-16LE matches in both `chriz-easy-iwd.exe` and `Chriz Easy IWD_0.1.26_x64-setup.exe`.
  - Signed with `%LOCALAPPDATA%\Chriz Easy IWD Developer\signing\chriz-easy-iwd-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key` (`TAURI_CONFIG=tauri.iwd.conf.json`): `1 passed` (`0.09s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`TAURI_CONFIG=tauri.iwd.conf.json`, `0.1.25` -> `0.1.26`): `1 passed` (`0.41s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against clean `%TEMP%` copy; `AMProductVersion: 4.18.26100.4`, `AMEngineVersion: 1.1.26100.4`, `AntispywareSignatureVersion: 1.463.601.0`, real-time + behavior monitoring enabled): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 6 release assets and `updates/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched `SHA256SUMS` byte-for-byte:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.IWD_0.1.26_x64-setup.exe` | 7,241,246 | `8b92c89acdbc7a42298c43d20c6a7c08576984dc3c3f3fc93b1066bf594b51b7` |
| `Chriz.Easy.IWD_0.1.26_x64-setup.exe.sig` | 428 | `44ad62a851c47c530320e8e524e54c4ef509213fb1c7e9a1bcd4939b37228d92` |
| `latest.json` (`v0.1.26` & `updates`) | 975 | `f5e61d8fa9204cc3b21b803ad21a8cb19f14649482456dfb90b4c30e8d566d72` |
| `SHA256SUMS` | 449 | `49476450031ec1361f31a55113f8852f8ac1ea24180bb6bb3c6b0236d2c7b3ff` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 909,907 | `9d555e62b5ad49c88452614c30beb3da278ba7c3302533c036fea63be599f834` |

# Package Acceptance — Chriz Easy IWD 0.1.28 (Collection 0.1.35)

- **Date (UTC):** 2026-12-05
- **Source commit:** [`50f8bb985a3c565a4205bcbaae7e983299b2aa83`](https://github.com/Chrizhermann/chriz-bg-collection/commit/50f8bb985a3c565a4205bcbaae7e983299b2aa83) ([PR #196](https://github.com/Chrizhermann/chriz-bg-collection/pull/196) on `main`: Commit 1 `987f577302fa861920e8300586502d9cab5ba9d4` + Commit 2 `04539effc34405995e5e3fe733d13db0bcd5d352`)
- **Standalone mod release:** [`Chrizhermann/chriz-iwd-encounters` `v0.3.7`](https://github.com/Chrizhermann/chriz-iwd-encounters/releases/tag/v0.3.7) ([PR #12](https://github.com/Chrizhermann/chriz-iwd-encounters/pull/12), tag commit `7231d8098a0810f2b7f2d58009012367ee5fa111`, `809,470` bytes, SHA-256 `2e39afbb7248bfbb28a2714f2cee0f160c365b5fa19cb6782c556ad608f0c521`)
- **Distribution release:** [`Chrizhermann/chriz-easy-iwd` `v0.1.28`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.28) (`Latest`)
- **Updater channel:** [`updates/latest.json`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json) (`updates` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #136](https://github.com/Chrizhermann/twitch-setup-chriz/pull/136) (`bg.chrizfader.org/iwd`, `/iwd-encounters`)
- **README sync:** [`14eecf6`](https://github.com/Chrizhermann/chriz-easy-iwd/commit/14eecf607c2159d1d83940292a5787c0da9c3b32)

## Scope

- Bundles **collection `0.1.35`** (`156 default components across 38 install runs and 37 mods`, **18 recruitable companions** in **Chris's Recommended**; hotpatch base `iwd-0.1.35` content SHA-256 `a1525e4151a1da2dc9cdddae331c6693000897fecf052856ebb65e8c239eec20`).
- Pins **`chriz-iwd-encounters` `v0.3.7`** (replacing `chriz-iwd-encounters-0.3.6`) in component `120` and adds one-click current-save hotpatch **`chriz-iwd-encounters-0.3.7-hold-spells`** (component `125`) in `hotpatches/iwd/catalog.toml` for existing `0.1.1`–`0.1.27` installations, repairing EE Fixpack Beta 2's save-gated `op324 GENERAL != 0` immunity bug on *Hold Person* (`SPPR208`, `SPWI306`, `SPPR989`), *Hold Animal* (`SPPR305`), and `SPWM122`.
- Carries the `BG Rebalance v0.8.15` archive sync merged in collection `0.1.34` (`PR #195`).
- See [release notes](release-notes-iwd-0.1.28.md).

## Pre-Release CI & Purity Verification

- **GitHub Actions (PR #196):**
  - `Windows x64 checks and unsigned package` (`push` run `47475633295` on `04539eff`) passed (`33m7s`).
  - `Same newest release of our mods in every installer` passed on both triggers (`push` run `47475633286`, `pull_request` run `47524740143`).
- **Clean release build (`50f8bb98`, detached `origin/main` with `tauri.iwd.conf.json`):**
  - `CARGO_TREE_PURITY=OK` (no `test-documents`, `test-hooks`, or `test-application-data` in release dependency tree).
  - Test-marker scan: `0` ASCII / `0` UTF-16LE matches in both `chriz-easy-iwd.exe` and `Chriz Easy IWD_0.1.28_x64-setup.exe`.
  - Signed with `%LOCALAPPDATA%\Chriz Easy IWD Developer\signing\chriz-easy-iwd-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key` (`TAURI_CONFIG=tauri.iwd.conf.json`): `1 passed` (`0.12s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`TAURI_CONFIG=tauri.iwd.conf.json`, `0.1.26` -> `0.1.28`): `1 passed` (`0.43s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against clean `%TEMP%` copy; `AMProductVersion: 4.18.26100.4`, `AMEngineVersion: 1.1.26100.4`, `AntispywareSignatureVersion: 1.463.608.0`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 6 release assets and `updates/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched `SHA256SUMS` byte-for-byte:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.IWD_0.1.28_x64-setup.exe` | 7,245,518 | `af895aaa60c90020ded454b4eb467316a4afd9ddfa63e3ab343747aadeeed628` |
| `Chriz.Easy.IWD_0.1.28_x64-setup.exe.sig` | 428 | `2d08bacb835a9d9731fb5048335a35414753930ef546f05b4a7433228b74f8de` |
| `latest.json` (`v0.1.28` & `updates`) | 1,020 | `39672c0735632480251772184b5860a036713b82a5f43cd372d454b4a0e304a6` |
| `SHA256SUMS` | 449 | `baccdc254e17dd9cd115a9daea1eb89cd91f82f1bc5642b0802b46fc047824c4` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 909,907 | `6b27183eee52de6715f49f43630a20552306a0f59e4eab798beee99df4461fdf` |

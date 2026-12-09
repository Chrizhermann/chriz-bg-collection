# Package Acceptance — Chriz Easy IWD 0.1.30 (Collection 0.1.37)

- **Date (UTC):** 2026-12-09
- **Source commit:** [`17e43db5376f0c8186fd2c0f2e4427d3c00bacbe`](https://github.com/Chrizhermann/chriz-bg-collection/commit/17e43db5376f0c8186fd2c0f2e4427d3c00bacbe) ([PR #203](https://github.com/Chrizhermann/chriz-bg-collection/pull/203) on `main`: Commit 1 `264b40029dbfabda2799fec573f1ab2e234c08ed` + Commit 2 `bbbc3eb`)
- **Standalone mod releases:**
  - [`Chrizhermann/bg-eeex-buffbot` `v1.16.4`](https://github.com/Chrizhermann/bg-eeex-buffbot/releases/tag/v1.16.4) ([PR #120](https://github.com/Chrizhermann/bg-eeex-buffbot/pull/120), `e0afe567`, `5,800,357` bytes, SHA-256 `1ba81374e3f7f33d2e209a32fea0d8a5489cb9f61180d8ee5feb267c4cf455a8`)
  - [`Chrizhermann/chriz-bg-rebalance` `v0.8.16`](https://github.com/Chrizhermann/chriz-bg-rebalance/releases/tag/v0.8.16) ([PR #31](https://github.com/Chrizhermann/chriz-bg-rebalance/pull/31), `96bcd3df`, `1,872,489` bytes, SHA-256 `62b7b7aeed973dd2159a5cc01b950e5308f7ff99dee99ac25d6bd7b1dba8343a`)
  - [`Chrizhermann/chriz-bg-modpack` `v0.2.0-alpha.30`](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.30) ([PR #38](https://github.com/Chrizhermann/chriz-bg-modpack/pull/38), `5c7cdd87`, `10,244,775` bytes, SHA-256 `253cb5e064177443bb49cc3a64c2a6c1b0c9de9c3e74161120afbe6349e6a2bb`)
- **Distribution release:** [`Chrizhermann/chriz-easy-iwd` `v0.1.30`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.30) (`Latest`)
- **Updater channel:** [`updates/latest.json`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json) (`updates` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #140](https://github.com/Chrizhermann/twitch-setup-chriz/pull/140) (`5b7d0818`, `bg.chrizfader.org/iwd`)
- **README sync:** [`e11bb3cf`](https://github.com/Chrizhermann/chriz-easy-iwd/commit/e11bb3cff6192882dc049a95aca4bd3501959a11)

## Scope

- Bundles **collection `0.1.37`** (`156 default components across 38 install runs and 37 mods`, **18 recruitable companions** in **Chris's Recommended**; hotpatch base `iwd-0.1.37` content SHA-256 `c293c0b6d2f35d5b3fd48ae043f3959f7a148bec47008420aad606f9ff27ee9f`).
- Pins **`BuffBot v1.16.4`**, **`BG Rebalance v0.8.16`**, and **`Chriz BG Modpack v0.2.0-alpha.30`** across both installers, wires optional **`705`** (`cbm_infinity_ui_frame_throttle`) when `eeex` + `infinity-ui` Core Component `0` are selected, guards `CZSTL.lua` `_IsStoreScreenActive()`, eliminates idle Quick Loot `15 Hz` scans, preserves tab translations, gates BuffBot's global `BeforeListRenderingItem_Enabled` hook cleanly, and ignores `buffbot_mp_guest.lua` as runtime state in `hotpatches/iwd/catalog.toml`. See [release notes](release-notes-iwd-0.1.30.md).

## Pre-Release CI & Purity Verification

- **GitHub Actions (PR #203):**
  - `Windows source checks` passed on both triggers (`push` run `48201986698` `30m0s`, `pull_request` run `48201995364` `36m18s`).
  - `Own mod pins` passed on both triggers (`push` run `48201986730` `21s`, `pull_request` run `48201995287` `17s`).
- **Clean release build (`17e43db5`, detached `origin/main` with `tauri.iwd.conf.json`):**
  - `recipes/iwd-current` (`public-alpha`): `0 finding(s)`.
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ASCII=0 UTF16LE=0` in both `chriz-easy-iwd.exe` and `Chriz Easy IWD_0.1.30_x64-setup.exe`.
  - Signed with `%LOCALAPPDATA%\Chriz Easy IWD Developer\signing\chriz-easy-iwd-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key` (`TAURI_CONFIG=tauri.iwd.conf.json`): `1 passed` (`0.10s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`TAURI_CONFIG=tauri.iwd.conf.json`, `0.1.29` -> `0.1.30`): `1 passed` (`0.41s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against clean `%TEMP%\defender-scan-iwd-20261209` copy; `AMProductVersion: 4.18.26100.4`, `AMEngineVersion: 1.1.26110.6`, `AntispywareSignatureVersion: 1.465.8.0`, RealTime + BehaviorMonitor `True`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 6 release assets and `updates/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched `SHA256SUMS` byte-for-byte:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.IWD_0.1.30_x64-setup.exe` | 7,243,663 | `d31a33ad95b4ed67575fb7b9352b3e8c4ea21d4ad75a7ae96f93cb451f04d861` |
| `Chriz.Easy.IWD_0.1.30_x64-setup.exe.sig` | 428 | `e31c97254a81c878acf746cfa7da0634720308a45628885c662e1ac668d2e9f3` |
| `latest.json` (`v0.1.30` & `updates`) | 1,017 | `b41775ef7f33bea36bd7fa92950e6ca6d7081b58abe374e396ff75b03ac43dc3` |
| `SHA256SUMS` | 449 | `0d148afe059a4a53f7107760e02cd633fcd5c9d98c0e6a3caf7af453ddbcc444` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 892,416 | `93b4b007e5bc4925a32837a40003bdf7355c6c0384ae91f352b92d5b86de669c` |

Worktree `target/` directory was deleted after verification (`TARGET_EXISTS=False`).

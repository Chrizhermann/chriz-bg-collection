# Package Acceptance — Chriz Easy IWD 0.1.31 (Collection 0.1.38)

- **Date (UTC):** 2026-12-10
- **Source commit:** [`eb0a87913917d82ea334fe6eedb48c28b3fac162`](https://github.com/Chrizhermann/chriz-bg-collection/commit/eb0a87913917d82ea334fe6eedb48c28b3fac162) ([PR #206](https://github.com/Chrizhermann/chriz-bg-collection/pull/206) on `main`: Commit 1 `3bc382a85cf0a609839e87a13f665f52a5e23352` + Commit 2 `1d49702` + `409343d`)
- **Standalone mod release:**
  - [`Chrizhermann/chriz-bg-modpack` `v0.2.0-alpha.31`](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.31) ([PR #39](https://github.com/Chrizhermann/chriz-bg-modpack/pull/39), `8dee3f43`, `10,247,004` bytes, SHA-256 `daea527fca230da02aa2b9089fe549aa8df4a541790800e5164c0e2372cd414c`)
- **Distribution release:** [`Chrizhermann/chriz-easy-iwd` `v0.1.31`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.31) (`Latest`)
- **Updater channel:** [`updates/latest.json`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json) (`updates` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #143](https://github.com/Chrizhermann/twitch-setup-chriz/pull/143) (`bg.chrizfader.org/iwd`)
- **README sync:** [`8375b8cb`](https://github.com/Chrizhermann/chriz-easy-iwd/commit/8375b8cb90844400c7cfd9d55a87ce4642e8757c)

## Scope

- Bundles **collection `0.1.38`** (`156 default components across 38 install runs and 37 mods`, **18 recruitable companions** in **Chris's Recommended**; hotpatch base `iwd-0.1.38` content SHA-256 `ba4bda8e5e345b08ca92585a1edf6db26c60399e45b23b7e01a91f58e00193fa`).
- Pins **`Chriz BG Modpack v0.2.0-alpha.31`**: upgrades component `701` (`Store & Fence` UI) with engraved `CZSTL_TierBadge` + 2-line `CZSTL_StatusWell` on default `STORE_CHOOSER` (custom UIs skipped safely while keeping mechanics active) and wide native `GUIERR6` `CZSTL_CAUGHT` modal with full `Gold`/`Reputation` copy and `UpdateBuySellPanel()` flush before push. See [release notes](release-notes-iwd-0.1.31.md).

## Pre-Release CI & Purity Verification

- **GitHub Actions (PR #206):**
  - `Same newest release of our mods in every installer` passed on both triggers (`48342006434` `20s`, `48342028604` `17s`).
  - `Windows x64 checks and unsigned package` passed on both triggers (`48342006604` `29m7s`, `48342028687` `32m59s`).
- **Clean release build (`eb0a8791`, detached `origin/main` with `tauri.iwd.conf.json`):**
  - `recipes/iwd-current` (`public-alpha`): `0 finding(s)`.
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ASCII=0 UTF16LE=0` in both `chriz-easy-iwd.exe` and `Chriz Easy IWD_0.1.31_x64-setup.exe`.
  - Signed with `%LOCALAPPDATA%\Chriz Easy IWD Developer\signing\chriz-easy-iwd-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key` (`TAURI_CONFIG=tauri.iwd.conf.json`): `1 passed` (`0.09s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`TAURI_CONFIG=tauri.iwd.conf.json`, `0.1.30` -> `0.1.31`): `1 passed` (`0.41s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against clean `%TEMP%\defender-scan-iwd-20261210` copy): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 6 release assets and `updates/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and the 5 hashed files in `SHA256SUMS` matched byte-for-byte:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.IWD_0.1.31_x64-setup.exe` | 7,243,222 | `9c0e2bcc6bf3c986fab1ab2cad5ef426bb1e69206436876f6a18b76374661f9d` |
| `Chriz.Easy.IWD_0.1.31_x64-setup.exe.sig` | 428 | `6e9bcb197c3c22fec20a189142a79f1f62d9dc818087f247f60e61b8669f8fe5` |
| `latest.json` (`v0.1.31` & `updates`) | 1,081 | `d052ccce03151b768a58553980c2eccd4b7561f377351ed5eebf5a5711ed7912` |
| `SHA256SUMS` | 449 | — |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 892,416 | `12f1d1a7bba0671bff65baeeb8860986b051849c2ac6f83207871cc3f8b097ae` |

Worktree `target/` directory was deleted after verification (`TARGET_EXISTS=False`).

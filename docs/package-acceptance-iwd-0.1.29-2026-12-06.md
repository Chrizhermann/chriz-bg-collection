# Package Acceptance — Chriz Easy IWD 0.1.29 (Collection 0.1.36)

- **Date (UTC):** 2026-12-06
- **Source commit:** [`bc1e4e5c483c927b78180b84e708e9affdb5cb99`](https://github.com/Chrizhermann/chriz-bg-collection/commit/bc1e4e5c483c927b78180b84e708e9affdb5cb99) ([PR #199](https://github.com/Chrizhermann/chriz-bg-collection/pull/199) on `main`: Commit 1 `42d3f19e9b5fc06da215e41fcd71d1792504f242` + Commit 2 `cde3e4c`)
- **Standalone mod release:** [`Chrizhermann/chriz-bg-modpack` `v0.2.0-alpha.29`](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.29) ([PR #37](https://github.com/Chrizhermann/chriz-bg-modpack/pull/37), `363eafced28f4b5c13331b909fcbee17805e251e`, `10,236,096` bytes, SHA-256 `b69a0c64bd462d1ad13d4749b9588ac9d97544b9569f99dacc0fcc2a736e1622`)
- **Distribution release:** [`Chrizhermann/chriz-easy-iwd` `v0.1.29`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.29) (`Latest`)
- **Updater channel:** [`updates/latest.json`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json) (`updates` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #138](https://github.com/Chrizhermann/twitch-setup-chriz/pull/138) (`bg.chrizfader.org/iwd`)
- **README sync:** [`d9aee3b2`](https://github.com/Chrizhermann/chriz-easy-iwd/commit/d9aee3b23f106fd6e9af90d9ee57eb92ff02a313)

## Scope

- Bundles **collection `0.1.36`** (`156 default components across 38 install runs and 37 mods`, **18 recruitable companions** in **Chris's Recommended**; hotpatch base `iwd-0.1.36` content SHA-256 `a0b030327a5d40658d8a3207d4fe5fc3fdad319fa7689914a068e7b45777fa8f`).
- Pins **`Chriz BG Modpack v0.2.0-alpha.29`** (`tp2_sha256` `c3458b9838800ca4c4435abf7b3564c0a2c3541ff5dc94dfb6b7e96f7d5ece57`) across both installers so own-mod pins match identically; all IWD:EE components and existing installations stay unchanged. See [release notes](release-notes-iwd-0.1.29.md).

## Pre-Release CI & Purity Verification

- **GitHub Actions (PR #199):**
  - `Windows source checks` passed on both triggers (`push` run `47578249951` `35m24s`, `pull_request` run `47578264326` `36m54s`).
  - `Own mod pins` passed on both triggers (`push` run `47578249871` `13s`, `pull_request` run `47578264356` `12s`).
- **Clean release build (`bc1e4e5c`, detached `origin/main` with `tauri.iwd.conf.json`):**
  - `CARGO_TREE_PURITY=OK` (`cargo tree -p chriz-bg-app -e normal,build,features --target x86_64-pc-windows-msvc --locked`).
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ASCII=0 UTF16LE=0` in both `chriz-easy-iwd.exe` and `Chriz Easy IWD_0.1.29_x64-setup.exe`.
  - Signed with `%LOCALAPPDATA%\Chriz Easy IWD Developer\signing\chriz-easy-iwd-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key` (`TAURI_CONFIG=tauri.iwd.conf.json`): `1 passed` (`0.09s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`TAURI_CONFIG=tauri.iwd.conf.json`, `0.1.28` -> `0.1.29`): `1 passed` (`0.44s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against clean `%TEMP%\defender-scan-20261206` copy; `AMProductVersion: 4.18.26100.4`, `AMEngineVersion: 1.1.26100.4`, `AntispywareSignatureVersion: 1.463.622.0`, RealTime + BehaviorMonitor `True`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 6 release assets and `updates/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched `SHA256SUMS` byte-for-byte:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.IWD_0.1.29_x64-setup.exe` | 7,237,144 | `b24a0ea4c173e6d7a93b091d1f7e3dc739133317bf70ee7b72c3b67437f6e4fd` |
| `Chriz.Easy.IWD_0.1.29_x64-setup.exe.sig` | 428 | `1c4f0fd3d810586fe37cdc2ccaaa703ac86bef89d5c34ba43fecad721b94b606` |
| `latest.json` (`v0.1.29` & `updates`) | 918 | `eaa26733455df1fb57fdce20c97f71b61edf619d5e8a4b9dfab278c929a10baa` |
| `SHA256SUMS` | 449 | `166eb3f706298b81d9dcbad474df5b6ff32d0992112176bab591c4c27d7e44d5` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 909,907 | `e9f2c8a327fb60b5ccc267396a6081f8fb783854d81900e751f9c7b09ae2cbec` |

Worktree `target/` directory was deleted after verification (`TARGET_EXISTS=False`).

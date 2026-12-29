# Package Acceptance — Chriz Easy IWD 0.1.43 (Collection 0.1.51)

- **Date (UTC):** 2026-12-29
- **Source commit:** [`bb3b3d95`](https://github.com/Chrizhermann/chriz-bg-collection/commit/bb3b3d9557b44fe965607705ed8e1a06c9d6147e) ([PR #247](https://github.com/Chrizhermann/chriz-bg-collection/pull/247): [`8b581fb6`](https://github.com/Chrizhermann/chriz-bg-collection/commit/8b581fb6) + [`4e1c8aa4`](https://github.com/Chrizhermann/chriz-bg-collection/commit/4e1c8aa4))
- **Upstream mod releases:** [`Chrizhermann/chriz-bg-rebalance` `v0.8.22`](https://github.com/Chrizhermann/chriz-bg-rebalance/releases/tag/v0.8.22) (`6c4df52`) & [`Chrizhermann/chriz-bg-modpack` `v0.2.0-alpha.39`](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.39) (`996e4f8`)
- **Distribution release:** [`Chrizhermann/chriz-easy-iwd` `v0.1.43`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.43) (`Latest`)
- **Updater channel:** [`updates/latest.json`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json) (`updates` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #162](https://github.com/Chrizhermann/twitch-setup-chriz/pull/162) (`c404cd359d6bbcd785cac845e91a557316bd0769`, `https://bg.chrizfader.org/iwd`)
- **README sync:** [`9a399ae`](https://github.com/Chrizhermann/chriz-easy-iwd/commit/9a399ae7f27c115a424e09927ad0998ff5bd92f2)

## Scope

- Synchronized release bundling **collection `0.1.51`** (`160 default components across 39 install runs and 38 mods`, **18 recruitable companions** in **Chris's Recommended**; hotpatch base `iwd-0.1.51` content SHA-256 `fa5496604c4d65eb6c4b1795f8ccb9f0f61abff9816fafb10530853f64e9b666`):
  - **BG Rebalance `v0.8.22` (Synchronized Pin):** Keeps *Chriz Easy IWD* aligned with the newest release; component selections, order, and defaults (`303`, `304`, and `361`) remain unchanged.
  - **Chriz BG Modpack `v0.2.0-alpha.39` (Synchronized Pin):** Keeps *Chriz Easy IWD* aligned with the newest release; component selections, order, and defaults remain unchanged (`696` and `710` stay optional and off).
  - **Hotpatch base `iwd-0.1.51`:** Registered in `hotpatches/iwd/catalog.toml` so future hotpatches recognize `0.1.43` installations.
- Carries everything from [`0.1.42`](release-notes-iwd-0.1.42.md). See [release notes](release-notes-iwd-0.1.43.md).

## Pre-Release Verification & Purity

- **Repository & CI checks (`bb3b3d95`):**
  - GitHub Actions `Same newest release of our mods in every installer` passed (`52404957893` / `52404952112`) and `Windows x64 checks and unsigned package` passed (`52404957998` / `52404952102`); local `own_mod_pins.py check --release` -> `17/17` newest, `0` holds (`OK: no installer is out of step.`).
  - IWD flavor `clippy -D warnings`, Rust recipe/hotpatch/updates/iwd_bridge/pin_list/feature_groups tests, frontend IWD checks (`36/36`), Python suite (`605/605 OK`, `skipped=3`), and `THIRD_PARTY_NOTICES.md --check` all passed.
- **Clean release build (`bb3b3d95`, detached `origin/main` with `tauri.iwd.conf.json`):**
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ascii=0 utf16le=0` in `chriz-easy-iwd.exe` (`29,316,608` bytes) and `Chriz.Easy.IWD_0.1.43_x64-setup.exe` (`7,287,805` bytes).
  - Signed with `%LOCALAPPDATA%\Chriz Easy IWD Developer\signing\chriz-easy-iwd-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key` (`TAURI_CONFIG=tauri.iwd.conf.json`): `1 passed` (`0.10s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`TAURI_CONFIG=tauri.iwd.conf.json`, `0.1.42` -> `0.1.43`): `1 passed` (`0.41s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against both `chriz-easy-iwd.exe` and `Chriz.Easy.IWD_0.1.43_x64-setup.exe`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 6 release assets and `updates/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched byte-for-byte against `SHA256SUMS`:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.IWD_0.1.43_x64-setup.exe` | 7,287,805 | `0c031fec798ceb2df72c5127717a0e8f918bb66eed7191326683f5a2922fd737` |
| `Chriz.Easy.IWD_0.1.43_x64-setup.exe.sig` | 428 | `94cc2deb2beeb2d86f742eb7a2a110aa1e37dfdc01cfe9734eac75fd8cc24d7d` |
| `latest.json` (`v0.1.43` & `updates`) | 926 | `69074410c822da74d741ad610a08b12ef574cae65ee8c3277198093ada60d669` |
| `SHA256SUMS` | — | published alongside the 5 hashed assets |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 892,416 | `d70339b429ee4884b1434cc49711a6826d73f52b0ec316d89ff7ece2329ad57d` |

Temporary build, staging, and worktree directories (`target/` included) were deleted after verification.

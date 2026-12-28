# Package Acceptance — Chriz Easy IWD 0.1.42 (Collection 0.1.50)

- **Date (UTC):** 2026-12-29
- **Source commit:** [`db212ebf`](https://github.com/Chrizhermann/chriz-bg-collection/commit/db212ebf56a9e70ca9591c3ad1d4322850f92738) ([PR #245](https://github.com/Chrizhermann/chriz-bg-collection/pull/245): [`e85a8b9b`](https://github.com/Chrizhermann/chriz-bg-collection/commit/e85a8b9b) + [`4048f0f4`](https://github.com/Chrizhermann/chriz-bg-collection/commit/4048f0f4))
- **Upstream mod releases:** [`Chrizhermann/chriz-bg-rebalance` `v0.8.21`](https://github.com/Chrizhermann/chriz-bg-rebalance/releases/tag/v0.8.21) (`26e93f2`) & [`Chrizhermann/chriz-bg-modpack` `v0.2.0-alpha.38`](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.38) (`7fa7889`)
- **Distribution release:** [`Chrizhermann/chriz-easy-iwd` `v0.1.42`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.42) (`Latest`)
- **Updater channel:** [`updates/latest.json`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json) (`updates` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #161](https://github.com/Chrizhermann/twitch-setup-chriz/pull/161) (`0d4aeb90927c8475db0e02137f212069bca9a4db`, `https://bg.chrizfader.org/iwd`)
- **README sync:** [`d7170a3`](https://github.com/Chrizhermann/chriz-easy-iwd/commit/d7170a3a8d3835a7fe1414b55817d7aff03336fd)

## Scope

- Synchronized release bundling **collection `0.1.50`** (`160 default components across 39 install runs and 38 mods`, **18 recruitable companions** in **Chris's Recommended**; hotpatch base `iwd-0.1.50` content SHA-256 `ca23106aa8f00888d4561bdc25f12ff686470f97065afa56a8180bb829550f23`):
  - **BG Rebalance `v0.8.21` (Synchronized Pin):** Keeps *Chriz Easy IWD* aligned with the newest release; component selections, order, and defaults (`303`, `304`, and `361`) remain unchanged.
  - **Chriz BG Modpack `v0.2.0-alpha.38` (Synchronized Pin):** Keeps *Chriz Easy IWD* aligned with the newest release; component selections, order, and defaults remain unchanged (`696` and `710` stay optional and off).
  - **Hotpatch base `iwd-0.1.50`:** Registered in `hotpatches/iwd/catalog.toml` so future hotpatches recognize `0.1.42` installations.
- Carries everything from [`0.1.41`](release-notes-iwd-0.1.41.md). See [release notes](release-notes-iwd-0.1.42.md).

## Pre-Release Verification & Purity

- **Repository & CI checks (`db212ebf`):**
  - GitHub Actions `Same newest release of our mods in every installer` passed (`52364571703` / `52364581140`) and `Windows x64 checks and unsigned package` passed (`52364571645` / `52364581079`); local `own_mod_pins.py check --release` -> `17/17` newest, `0` holds (`OK: no installer is out of step.`).
  - IWD flavor `cargo test --locked -p chriz-bg-app` + `clippy -D warnings`, `chriz-bg-engine` (`production_recipe_iwd`, `hotpatch`), frontend IWD checks (`3/3` files, `36/36` tests, `vite build --mode iwd`), Python suite (`605/605 OK`, `skipped=3`), and `THIRD_PARTY_NOTICES.md --check` all passed.
- **Clean release build (`db212ebf`, detached `origin/main` with `tauri.iwd.conf.json`):**
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ascii=0 utf16le=0` in `chriz-easy-iwd.exe` (`29,317,120` bytes) and `Chriz Easy IWD_0.1.42_x64-setup.exe` (`7,291,142` bytes).
  - Signed with `%LOCALAPPDATA%\Chriz Easy IWD Developer\signing\chriz-easy-iwd-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key` (`TAURI_CONFIG=tauri.iwd.conf.json`): `1 passed` (`0.09s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`TAURI_CONFIG=tauri.iwd.conf.json`, `0.1.41` -> `0.1.42`): `1 passed` (`0.41s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against both `chriz-easy-iwd.exe` and `Chriz Easy IWD_0.1.42_x64-setup.exe`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 6 release assets and `updates/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched byte-for-byte against `SHA256SUMS`:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.IWD_0.1.42_x64-setup.exe` | 7,291,142 | `9150a82916e3e4a43c942bbdd440c4d352bf2ca027b1b3275d385d935934f3e3` |
| `Chriz.Easy.IWD_0.1.42_x64-setup.exe.sig` | 428 | `c7d4ef8b39920f1838ab6f7285fb19d969e8c9220afe22af18b33ed2b8fb510c` |
| `latest.json` (`v0.1.42` & `updates`) | 1,000 | `8b82fe9fa3b900280934156d6d061cbabfa650002492c23b27bdd6cb6b7b52e3` |
| `SHA256SUMS` | — | published alongside the 5 hashed assets |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 892,416 | `299cf599ed3ad5fe50bb27e6b3a667b4926df377b4a74dd0775a758811edab97` |

Temporary build, staging, and worktree directories (`target/` included) were deleted after verification.

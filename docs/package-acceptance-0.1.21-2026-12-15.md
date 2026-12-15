# Package Acceptance — Chriz Easy BG 0.1.21 (Collection 0.1.17)

- **Date (UTC):** 2026-12-15
- **Source commit:** [`0e1acd4c58be3b070a9e7b2f0bbc97da52277951`](https://github.com/Chrizhermann/chriz-bg-collection/commit/0e1acd4c58be3b070a9e7b2f0bbc97da52277951) ([PR #219](https://github.com/Chrizhermann/chriz-bg-collection/pull/219) `6cd7888c` + `0be7b9d5`, [PR #220](https://github.com/Chrizhermann/chriz-bg-collection/pull/220) `49ceb754` + `be89062a` + `70173ac2`)
- **Distribution release:** [`Chrizhermann/chriz-easy-bg` `v0.1.21`](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.21) (`Latest`)
- **Updater channel:** [`alpha/latest.json`](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) (`alpha` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #153](https://github.com/Chrizhermann/twitch-setup-chriz/pull/153) (`ca87329e3c33aaa09b265079cbe8a4d9f9899b96`, `https://bg.chrizfader.org/collection`)
- **README sync:** [`d0c66f74`](https://github.com/Chrizhermann/chriz-easy-bg/commit/d0c66f744ba8507d20ff720e693df13ba39e4c70)

## Scope

- Synchronized release bundling **collection `0.1.17`** (`492 default components across 72 install runs and 58 mods` in **Chris's Recommended**), pinning **`BG Rebalance` `v0.8.18`** and **`BuffBot` `v1.18.0`**:
  - **`BG Rebalance` `v0.8.18` (Component `372` optional EEex standalone + Challenge Mode group member, live `370` sync):** Rule #24 anti-combat-fleeing & door-cheese protection — seals verified BG1/SoD/BG2/ToB boss arenas (including Type-1 script portals such as Watcher's Keep and Odamaron) until `0` hostiles remain, holds core dungeon exits for 1 combat round during active contact without unseen-wing softlocks, binds open exits for 1 round after offensive actions or until incoming hostile projectiles impact (zero combat reset), and enables curated native `0x200` dungeon pursuit while keeping peaceful hubs and neutral towns protected.
  - **`BuffBot` `v1.18.0`:** Temporarily suppresses only *Auto-Pause: Spell Cast* (option `31`, panel `10`) during active buff runs while keeping all other auto-pauses intact and restoring the player's setting on completion, stop, watchdog timeout, reset, or next-load recovery.
- Carries everything from [`0.1.20`](release-notes-0.1.20.md). See [release notes](release-notes-0.1.21.md).

## Pre-Release Verification & Purity

- **Repository & CI checks (`0e1acd4c`):**
  - `Own mod pins` passed on `main` (`49554594900`, `21s`) and locally (`python -I tools/own_mod_pins.py check --release` -> `OK: no installer is out of step`).
  - Frontend `npm run check` (`577/577` tests + TypeScript + Vite), IWD mode (`36/36`), `chriz-bg-app` BG & IWD tests (`command_contract` `65/65`, `iwd_bridge` `14/14`, `package_config` `7/7`, `save_debug_bridge` `2/2`, `uninstall_application_data` `3/3`, `updater_download_acceptance` `2/2`), `clippy --all-targets -- -D warnings`, `cargo fmt --check`, `chriz-bg-engine` suites (`hotpatch::catalog` `7/7`, `feature_groups` `32/32`, `production_recipe_iwd` `27/27`, `production_recipe_tail`, `updates` `30/30`, `pin_list` `1/1`), Python suite (`566/566`, `1` skipped), and `generate-third-party-notices.py --check` all passed locally; GitHub Actions `Windows source checks` (`49554595118`) triggered on `main`.
- **Clean release build (`0e1acd4c`, detached `origin/main` after `cargo clean`):**
  - `CARGO_TREE_PURITY=OK` (`cargo tree -p chriz-bg-app -e normal,build,features --target x86_64-pc-windows-msvc --locked` contains none of `test-documents`, `test-hooks`, `test-application-data`).
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ASCII=0 UTF16LE=0` in `chriz-bg-app.exe` and `Chriz Easy BG_0.1.21_x64-setup.exe`.
  - Signed with `%LOCALAPPDATA%\Chriz Easy BG Developer\signing\cebg-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key`: `1 passed` (`0.09s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`0.1.20` -> `0.1.21`): `1 passed` (`0.40s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against unexcluded temporary copy of `Chriz.Easy.BG_0.1.21_x64-setup.exe`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 7 release assets and `alpha/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched byte-for-byte against `SHA256SUMS`:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.BG_0.1.21_x64-setup.exe` | 7,334,444 | `7b561f833507cf695514d27b97c3f581f87d54ed27bb118e54a6a7f19d7aad74` |
| `Chriz.Easy.BG_0.1.21_x64-setup.exe.sig` | 428 | `9f6a96f9c998d57443c0a3d99ffc0e2d698dee62adbe08903131c1db2651fe2e` |
| `latest.json` (`v0.1.21` & `alpha`) | 1,120 | `15d9572f805edd1d7fe1dff26477e168ba3a6fba99cfa07f3cd9850cacc74472` |
| `SHA256SUMS` | 538 | — |
| `component-inventory.json` | 78,047 | `8a0ec1704a37240955993a9d3eb14de520f86906b171c2f69f0e2cb27e22b6fa` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 892,416 | `c1aa45c531ebf59ca4fc7d47415ea5869df02dd5d53d944995ef531c4a1e8a45` |

Worktree `target/` directory was deleted after verification.

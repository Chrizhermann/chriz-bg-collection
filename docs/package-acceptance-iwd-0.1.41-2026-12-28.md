# Package Acceptance — Chriz Easy IWD 0.1.41 (Collection 0.1.49)

- **Date (UTC):** 2026-12-28
- **Source commit:** [`98acce01`](https://github.com/Chrizhermann/chriz-bg-collection/commit/98acce01ce566d01082994e42f3fa593c0aed863) ([PR #238](https://github.com/Chrizhermann/chriz-bg-collection/pull/238))
- **Upstream mod releases:** [`Chrizhermann/chriz-iwd-party-dialog` `v0.2.0`](https://github.com/Chrizhermann/chriz-iwd-party-dialog/releases/tag/v0.2.0) (`239fb7d`, PR #1), [`Chrizhermann/chriz-bg-rebalance` `v0.8.20`](https://github.com/Chrizhermann/chriz-bg-rebalance/releases/tag/v0.8.20) (`803e5f5`, PR #36), & [`Chrizhermann/chriz-bg-modpack` `v0.2.0-alpha.37`](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.37) (`724f0f8`, PR #47)
- **Distribution release:** [`Chrizhermann/chriz-easy-iwd` `v0.1.41`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.41) (`Latest`)
- **Updater channel:** [`updates/latest.json`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json) (`updates` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #158](https://github.com/Chrizhermann/twitch-setup-chriz/pull/158) (`f8519ce59c276ebd3df3b300586e347c86aa279a`, `https://bg.chrizfader.org/iwd`)
- **README sync:** [`ced6bc0`](https://github.com/Chrizhermann/chriz-easy-iwd/commit/ced6bc0a7989a34d564bee3b053d73e6479eb5bb)

## Scope

- Synchronized release bundling **collection `0.1.49`** (`160 default components across 39 install runs and 38 mods`, **18 recruitable companions** in **Chris's Recommended**; hotpatch base `iwd-0.1.49` content SHA-256 `a6ae9fe13bf9cf4310e824a0ac11b2f8a74e89e92c64fa5347d7bc3a7aeabc92`):
  - **Live EEex Toggle for Party-Wide Dialogue Checks (`Chriz IWD Party Dialog v0.2.0`):** Adds an in-game **Party-Wide Class, Kit & Race Dialogue Checks** toggle (default **On**, persisted in `Baldur.lua`, EN / DE) taking effect starting with the next dialogue.
  - **Live EEex Toggle for Personal Round Clock (`BG Rebalance v0.8.20`, Component `361`):** Adds a live **Personal Round Clock Across Time Jumps** toggle merged together with *Party Dialogue* and *Summon Formations* into a compact single-column **Chriz QoL** tab under **Options -> EEex Options** with zero horizontal clipping.
  - **Chriz BG Modpack `v0.2.0-alpha.37` (Synchronized Pin):** Keeps Chriz Easy IWD aligned with the newest Modpack release (`696`, `701`, and `710` live Challenge Mode companion sync) while leaving Chriz Easy IWD component selections and defaults unchanged.
- Carries everything from [`0.1.40`](release-notes-iwd-0.1.40.md). See [release notes](release-notes-iwd-0.1.41.md).

## Pre-Release Verification & Purity

- **Repository & CI checks (`98acce01`):**
  - GitHub Actions `Windows x64 checks and unsigned package` passed (`52149958098` / `52149962592`) and `Same newest release of our mods in every installer` passed (`52149958095` / `52149962596`); local `own_mod_pins.py check --base origin/main --release` -> `OK: no installer is out of step`.
  - Frontend `npm.cmd run check` (`47` files, `580` tests) + IWD frontend tests (`3` files, `36` tests, `vite build --mode iwd`), IWD flavor `cargo test --locked -p chriz-bg-app` & Clippy, `chriz-bg-engine` (`production_recipe_iwd`, `hotpatch::catalog`), `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, Python suite (`591/591 OK (skipped=3)`), offline mod suites (`Chriz IWD Party Dialog` `163/163`, `BG Rebalance` `1,040 passed`, `Modpack` `517 passed`), and live quiet-lab acceptance on **IWD:EE `2.7.3.0` + EEex `v1.3.1`** (`IWD_LIVE_ACCEPTANCE=PASS`, all 3 *Chriz QoL* modules `M_CIPDLG`/`CBRRC`/`M_CZSF` active and cleanly stacked in one vertical column without clipping, live ON/OFF toggling persisted to `Baldur.lua`, clean `0x00000000` exit) passed.
- **Clean release build (`98acce01`, detached `origin/main` with `tauri.iwd.conf.json` after `cargo clean`):**
  - `IWD_CARGO_TREE_CLEAN` (`cargo tree -p chriz-bg-app -e normal,build,features --target x86_64-pc-windows-msvc --locked` contains none of `test-documents`, `test-hooks`, `test-application-data`).
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ASCII=0 UTF16LE=0` in `chriz-easy-iwd.exe` (`29,166,592` bytes) and `Chriz Easy IWD_0.1.41_x64-setup.exe` (`7,269,245` bytes).
  - Signed with `%LOCALAPPDATA%\Chriz Easy IWD Developer\signing\chriz-easy-iwd-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key` (`TAURI_CONFIG=tauri.iwd.conf.json`): `1 passed` (`0.09s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`TAURI_CONFIG=tauri.iwd.conf.json`, `0.1.40` -> `0.1.41`): `1 passed` (`0.42s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against temporary copies of both `chriz-easy-iwd.exe` and `Chriz Easy IWD_0.1.41_x64-setup.exe`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 6 release assets and `updates/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched byte-for-byte against `SHA256SUMS`:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.IWD_0.1.41_x64-setup.exe` | 7,269,245 | `360ab2757cc27c5ad75d626ba8b3a9c722761c3b5240a211febf52857aa5d5a9` |
| `Chriz.Easy.IWD_0.1.41_x64-setup.exe.sig` | 428 | `90380e67604b079ec679356f6f38c5ef2a66f70cc68b845162f5262d95a427f8` |
| `latest.json` (`v0.1.41` & `updates`) | 1,170 | `108a7c53c16c97805f9a4bb345e1bcf7a03495e15ecd65c7ee064c48abfb119b` |
| `SHA256SUMS` | 449 | `7abf9893cbe0499a1479be862f26c403d22bb3e31c1c1c918b1e862e3c3a7ada` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 909,907 | `dfdd91408ea7563192d3225b2af065f2755c5fa87be5d0a98c5deccba61106f3` |

Temporary build and staging directories (`target/` included) were deleted after verification.

# Package Acceptance — Chriz Easy BG 0.1.30 (Collection 0.1.27)

- **Date (UTC):** 2026-12-29
- **Source commit:** [`bb3b3d95`](https://github.com/Chrizhermann/chriz-bg-collection/commit/bb3b3d9557b44fe965607705ed8e1a06c9d6147e) ([PR #247](https://github.com/Chrizhermann/chriz-bg-collection/pull/247): [`8b581fb6`](https://github.com/Chrizhermann/chriz-bg-collection/commit/8b581fb6) + [`4e1c8aa4`](https://github.com/Chrizhermann/chriz-bg-collection/commit/4e1c8aa4))
- **Upstream mod releases:** [`Chrizhermann/chriz-bg-rebalance` `v0.8.22`](https://github.com/Chrizhermann/chriz-bg-rebalance/releases/tag/v0.8.22) (`6c4df52`) & [`Chrizhermann/chriz-bg-modpack` `v0.2.0-alpha.39`](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.39) (`996e4f8`)
- **Distribution release:** [`Chrizhermann/chriz-easy-bg` `v0.1.30`](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.30) (`Latest`)
- **Updater channel:** [`alpha/latest.json`](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) (`alpha` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #162](https://github.com/Chrizhermann/twitch-setup-chriz/pull/162) (`c404cd359d6bbcd785cac845e91a557316bd0769`, `https://bg.chrizfader.org/collection`, `https://bg.chrizfader.org/randomiser`, `https://bg.chrizfader.org/roadmap`)
- **README sync:** [`4b7e1b2`](https://github.com/Chrizhermann/chriz-easy-bg/commit/4b7e1b2cd88979040aa07f8006816c354a8fab39)

## Scope

- Release bundling **collection `0.1.27`** (supersedes `0.1.26`, `501 default components across 75 install runs and 59 mods` in **Chris's Recommended**):
  - **Run Modes & Certificate Modal UI Hotfix (`BG Rebalance v0.8.22`):** Rebuilds *Choose Your Run* (`CBRRUN_MENU`) and *Custom Run* (`CBRRUN_CUSTOM_MENU`) on BG2:EE's native `GUICREDT` (`1024×768`) stone frame with beveled `rectangle 0` cards, exact native button sizes (`GUIOSTCL` `300×44`, `GUIOSTUL` `232×44`, `GUIOSTUR` `238×44`), and native `ROUNDBUT` checkboxes (`frames 0/2`); rebuilds `CBRCRT_MENU` with an opaque dark panel (`fill 14 16 22 244`), `rectangle 4` outer border, inner `rectangle 0` frame, `GUIOSTCL` (`300×44`) Close button, and nil-safe body rendering; replaces unsupported `·` (`U+00B7`) middle-dots with ASCII `|`; and pops `CBRRUN_MENU` behind *Custom Run* (restored via *Back*) so background text never bleeds through.
  - **Banked XP Display on Character Record (`Chriz BG Modpack v0.2.0-alpha.39`):** Fixes startup ordering for Campaign XP Banking (`650`/`652`) Character Record attachment and `nil` scrollbar handle detection on EEex `v1.3.1`; adds compact `Banked XP` readout on the **Information** tab plus full cap and Challenge Mode pause explanation on the **Class** tab, alongside **LeUI**, **Infinity UI++**, and **Dragonspear UI++** adapters.
- Carries everything from [`0.1.29`](release-notes-0.1.29.md). See [release notes](release-notes-0.1.30.md).

## Pre-Release Verification & Purity

- **Repository & CI checks (`bb3b3d95`):**
  - GitHub Actions `Same newest release of our mods in every installer` passed (`52404957893` / `52404952112`) and `Windows x64 checks and unsigned package` passed (`52404957998` / `52404952102`); local `own_mod_pins.py check --release` -> `17/17` newest, `0` holds (`OK: no installer is out of step.`).
  - `cargo fmt --all -- --check`, `clippy -D warnings` (BG + IWD), Rust recipe/hotpatch/updates/iwd_bridge/pin_list/feature_groups tests, frontend BG (`585/585`) & IWD (`36/36`) checks, `THIRD_PARTY_NOTICES.md --check`, and Python `tools/tests` (`605/605 OK`, `skipped=3`) all passed.
- **Quiet Lab visual audit (`BG Rebalance v0.8.22` `#370`):**
  - Installed `#370` into isolated Quiet Lab (`BuffBot-Dev`), verified all 5 fresh `1920×1080` screens (`01`–`05`, zero clipping, zero overflow, zero missing-glyph boxes, zero bleed-through on *Custom Run*, `BACK_CHECK: mainOn=1 custOn=nil ironman=1`, `audio_peak = 0.0`, exit `0x00000000`), and restored baseline cleanly.
- **Clean release build (`bb3b3d95`, detached `origin/main`):**
  - `CARGO_TREE_CLEAN` (`cargo tree -p chriz-bg-app -e normal,build,features --target x86_64-pc-windows-msvc --locked` contains none of `test-documents`, `test-hooks`, `test-application-data`).
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ascii=0 utf16le=0` in `chriz-bg-app.exe` (`29,436,928` bytes) and `Chriz.Easy.BG_0.1.30_x64-setup.exe` (`7,383,917` bytes).
  - Signed with `%LOCALAPPDATA%\Chriz Easy BG Developer\signing\cebg-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key`: `1 passed` (`0.10s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`0.1.29` -> `0.1.30`): `1 passed` (`0.41s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against both `chriz-bg-app.exe` and `Chriz.Easy.BG_0.1.30_x64-setup.exe`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 7 release assets and `alpha/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched byte-for-byte against `SHA256SUMS`:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.BG_0.1.30_x64-setup.exe` | 7,383,917 | `5bd4c0623f4536d3e1c23ff9ccd0212e4c4edc2ed4af027efc5fbf98ee77ed04` |
| `Chriz.Easy.BG_0.1.30_x64-setup.exe.sig` | 428 | `df9d47df653c16e565d64ae7ca73df08d0a41e1c85ea238d7e2c2a01e0c64a08` |
| `latest.json` (`v0.1.30` & `alpha`) | 1,058 | `cc806e33dbafb0d86e05c8b507737f42fd45578a68e3c53d22eb61930618b731` |
| `SHA256SUMS` | — | published alongside the 6 hashed assets |
| `component-inventory.json` | 80,377 | `3e8a591421fab692319ee79f9b3c4e18d53a89235b64a0bda765f6dc69b008f1` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 892,416 | `d70339b429ee4884b1434cc49711a6826d73f52b0ec316d89ff7ece2329ad57d` |

Temporary build, staging, and worktree directories (`target/` included) were deleted after verification.

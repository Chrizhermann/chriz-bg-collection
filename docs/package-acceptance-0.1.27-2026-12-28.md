# Package Acceptance — Chriz Easy BG 0.1.27 (Collection 0.1.24)

- **Date (UTC):** 2026-12-28
- **Source commit:** [`33144359`](https://github.com/Chrizhermann/chriz-bg-collection/commit/331443590db45f9cf6f56cad2536e8fcafe1ef42) ([PR #241](https://github.com/Chrizhermann/chriz-bg-collection/pull/241))
- **Upstream mod release:** [`Chrizhermann/chriz-sod-rebalance` `v0.6.19`](https://github.com/Chrizhermann/chriz-sod-rebalance/releases/tag/v0.6.19) (`a8b165f`, [PR #43](https://github.com/Chrizhermann/chriz-sod-rebalance/pull/43))
- **Distribution release:** [`Chrizhermann/chriz-easy-bg` `v0.1.27`](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.27) (`Latest`)
- **Updater channel:** [`alpha/latest.json`](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) (`alpha` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #159](https://github.com/Chrizhermann/twitch-setup-chriz/pull/159) (`17447be32b7fe4cfd990fb4a8151f5549954695d`, `https://bg.chrizfader.org/collection` & `https://bg.chrizfader.org/sod-remix`)
- **README sync:** [`c3f3f25`](https://github.com/Chrizhermann/chriz-easy-bg/commit/c3f3f2576f5b074059107d8923ec429d67a1a18c)

## Scope

- Release bundling **collection `0.1.24`** (`495 default components across 73 install runs and 59 mods` in **Chris's Recommended**; Chriz Easy IWD does not ship SoD Remix and stays on `0.1.41` / `0.1.49`):
  - **SoD Remix `v0.6.19` — Direct Ducal Palace (`BD0103`) Opening & Silent Lump-Sum XP (`140`/`145`/`150`/`175`/`180`):** Replaces the old `BD0120` Korlasz dungeon bounce and repeated XP audio chimes with a direct, silent start in the Ducal Palace across both BG1 -> SoD transitions and standalone SoD starts while keeping standalone Shadows of Amn starts intact.
  - **Post-War-Council Korlasz Cellar Jailbreak (`170`/`177`):** Gates Korlasz's basement fight (`BD0116`) behind the Ducal War Council (`CSR_COUNCIL_DONE`) with explicit journal guidance so players can recruit companions first.
  - **BG1-Consistent Branwen (`198`):** Leaves Branwen absent in SoD if she was never freed from petrification in BG1.
  - **Engine-Native Pre-SoD 3-Choice Skip Menu (`910`):** Replaces the palace bedroom dialog with an engine-native modal menu (`CSR_SKIP_MENU`) offering *Play Siege of Dragonspear*, *Skip to BG2 (Keep current XP)*, and *Skip to BG2 (+250,000 XP)* (with an optional Challenge Mode purity notice).
- Carries everything from [`0.1.26`](release-notes-0.1.26.md). See [release notes](release-notes-0.1.27.md).

## Pre-Release Verification & Purity

- **Repository & CI checks (`33144359`):**
  - GitHub Actions `Windows x64 checks and unsigned package` passed (`52171922697` / `52171926949`) and `Same newest release of our mods in every installer` passed (`52171922997` / `52171926904`); local `own_mod_pins.py check --base origin/main --release` -> `OK: no installer is out of step`.
  - Frontend `npm.cmd run check` (`47` files, `vite build`), Python suite (`595/595 OK (skipped=3)`), `THIRD_PARTY_NOTICES.md` `--check`, `cargo fmt --all -- --check`, `cargo test --locked --workspace --no-fail-fast`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, and upstream SoD Remix `v0.6.19` verification (`598` offline checks, WeiDU 249 `--parse-check`, and `5/5` live EET `2.7.3.0` + EEex `v1.3.1` + LeUI-SoD quiet-lab scenarios with `0.0` audio peak and `0x00000000` exits) all passed.
- **Clean release build (`33144359`, detached `origin/main` after `cargo clean`):**
  - `CARGO_TREE_CLEAN` (`cargo tree -p chriz-bg-app -e normal,build,features --target x86_64-pc-windows-msvc --locked` contains none of `test-documents`, `test-hooks`, `test-application-data`).
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ASCII=0 UTF16LE=0` in `chriz-bg-app.exe` (`29,318,144` bytes) and `Chriz Easy BG_0.1.27_x64-setup.exe` (`7,367,915` bytes).
  - Signed with `%LOCALAPPDATA%\Chriz Easy BG Developer\signing\cebg-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key`: `1 passed` (`0.09s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`0.1.26` -> `0.1.27`): `1 passed` (`0.43s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against temporary copies of both `chriz-bg-app.exe` and `Chriz Easy BG_0.1.27_x64-setup.exe`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 7 release assets and `alpha/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched byte-for-byte against `SHA256SUMS`:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.BG_0.1.27_x64-setup.exe` | 7,367,915 | `86ec426f22a75cf2c027a271423398f182f5eed9387cee50978e64c38bdf721d` |
| `Chriz.Easy.BG_0.1.27_x64-setup.exe.sig` | 428 | `6f1aed26c75d9ad45bebdee1081569aa60c38da5154cb2911e2b8048112ee426` |
| `latest.json` (`v0.1.27` & `alpha`) | 1,090 | `11dd7af615016e40d11af73b600484273154e7fac888c14ab98dda415825c15c` |
| `SHA256SUMS` | 538 | `44e43c82c3002f1480a7a98f71a154a6ea5035eb01c7e8e5efdf5ecdc36070a9` |
| `component-inventory.json` | 78,769 | `f7bed45bd754c4ae03ecbfad8280d33e4f4936d1cdd84295c0cc6742bd078e19` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 892,416 | `94087becfb783b7f5545b19bc3dcab70477636d5eef801a90424c60574045f25` |

Temporary build and staging directories (`target/` included) were deleted after verification.

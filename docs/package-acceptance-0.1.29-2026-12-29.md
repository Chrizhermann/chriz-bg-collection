# Package Acceptance — Chriz Easy BG 0.1.29 (Collection 0.1.26)

- **Date (UTC):** 2026-12-29
- **Source commit:** [`db212ebf`](https://github.com/Chrizhermann/chriz-bg-collection/commit/db212ebf56a9e70ca9591c3ad1d4322850f92738) ([PR #245](https://github.com/Chrizhermann/chriz-bg-collection/pull/245): [`e85a8b9b`](https://github.com/Chrizhermann/chriz-bg-collection/commit/e85a8b9b) + [`4048f0f4`](https://github.com/Chrizhermann/chriz-bg-collection/commit/4048f0f4))
- **Upstream mod releases:** [`Chrizhermann/chriz-sod-rebalance` `v0.6.20`](https://github.com/Chrizhermann/chriz-sod-rebalance/releases/tag/v0.6.20) (`b85c610`), [`Chrizhermann/chriz-bg-rebalance` `v0.8.21`](https://github.com/Chrizhermann/chriz-bg-rebalance/releases/tag/v0.8.21) (`26e93f2`), & [`Chrizhermann/chriz-bg-modpack` `v0.2.0-alpha.38`](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.38) (`7fa7889`)
- **Distribution release:** [`Chrizhermann/chriz-easy-bg` `v0.1.29`](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.29) (`Latest`)
- **Updater channel:** [`alpha/latest.json`](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) (`alpha` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #161](https://github.com/Chrizhermann/twitch-setup-chriz/pull/161) (`0d4aeb90927c8475db0e02137f212069bca9a4db`, `https://bg.chrizfader.org/collection`, `https://bg.chrizfader.org/randomiser`, `https://bg.chrizfader.org/roadmap`)
- **README sync:** [`541bb34`](https://github.com/Chrizhermann/chriz-easy-bg/commit/541bb34e007ce1e90a979bfc81428e7c033020b4)

## Scope

- Release bundling **collection `0.1.26`** (supersedes `0.1.25`, `501 default components across 75 install runs and 59 mods` in **Chris's Recommended**):
  - **Unified Run Modes (*Gold / Silver / Custom*), Ironman Backups & Run Certificates:** All 11 Challenge Mode members (`sod 257`, `reb 110/301/370/372`, `modpack 235/650/652/680/696/710`) ship default-ON, dormant-safe, and live-toggleable under EEex (`CBRCHM`) so **Gold (*Chriz Challenge*)**, **Silver (*Adventurer's Run*)**, and **Custom Run** switch cleanly at New Game without reinstalling.
  - **Upstream releases:** `SoD Remix v0.6.20` (live-toggleable `257`), `BG Rebalance v0.8.21` (live-toggleable `110/301/331/370/372`, crash-safe Ironman backup journal `CBRIRN.lua`, New Game *Choose Your Run* & Run Certificates `CBRRUN.lua`; live-toggleable `331` stays selected without static `330` override), and `Chriz BG Modpack v0.2.0-alpha.38` (live-toggleable `235/652/680`).
  - **Official-default CIR receipt & conflict fix:** Installer setup writes `randomiser-campaigns/cebg-official-default.json` atomically (`engine/src/cir_setup.rs`), `engine/src/recipe_view.rs` preserves explicit mutually exclusive `651` selections when toggling `challenge-mode` on, and Tweaks Anthology `2760` stays optional outside `challenge-mode`.
- Carries everything from [`0.1.28`](release-notes-0.1.28.md). See [release notes](release-notes-0.1.29.md).

## Pre-Release Verification & Purity

- **Repository & CI checks (`db212ebf`):**
  - GitHub Actions `Same newest release of our mods in every installer` passed (`52364571703` / `52364581140`) and `Windows x64 checks and unsigned package` passed (`52364571645` / `52364581079`); local `own_mod_pins.py check --release` -> `17/17` newest, `0` holds (`OK: no installer is out of step.`).
  - `cargo fmt --all -- --check`, `cargo test --locked --workspace` (incl. `command_contract` & `updates` 39/39 & `release_validate` 20/20 & `hotpatch`), `cargo clippy --locked --workspace --all-targets -- -D warnings`, IWD flavor `cargo test` + `clippy -D warnings`, frontend BG (`585/585`) & IWD (`36/36`) checks/builds, `THIRD_PARTY_NOTICES.md --check`, and Python `unittest` (`605/605 OK`, `skipped=3`) all passed.
- **Clean release build (`db212ebf`, detached `origin/main`):**
  - `CARGO_TREE_CLEAN` (`cargo tree -p chriz-bg-app -e normal,build,features --target x86_64-pc-windows-msvc --locked` contains none of `test-documents`, `test-hooks`, `test-application-data`).
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ascii=0 utf16le=0` in `chriz-bg-app.exe` (`29,436,928` bytes) and `Chriz Easy BG_0.1.29_x64-setup.exe` (`7,378,482` bytes).
  - Signed with `%LOCALAPPDATA%\Chriz Easy BG Developer\signing\cebg-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key`: `1 passed` (`0.10s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`0.1.28` -> `0.1.29`): `1 passed` (`0.41s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against both `chriz-bg-app.exe` and `Chriz Easy BG_0.1.29_x64-setup.exe`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 7 release assets and `alpha/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched byte-for-byte against `SHA256SUMS`:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.BG_0.1.29_x64-setup.exe` | 7,378,482 | `16f3a73aea902b4b6b21a477a4930c83b80d456ce7b06a1d97c5f5d28387f4fc` |
| `Chriz.Easy.BG_0.1.29_x64-setup.exe.sig` | 428 | `3952901e114a8aced3b1282b67e29c3b29e9edcc77257d0956a55587c04454a0` |
| `latest.json` (`v0.1.29` & `alpha`) | 1,136 | `721833a7b2f3daad15de560385bf718f5c3b2093286214c654075920834ed8ad` |
| `SHA256SUMS` | — | published alongside the 6 hashed assets |
| `component-inventory.json` | 80,377 | `cce078085d98316bd69d17e392a542bc5123164e4fb5e0f9293c3cb97d9b3722` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 892,416 | `299cf599ed3ad5fe50bb27e6b3a667b4926df377b4a74dd0775a758811edab97` |

Temporary build, staging, and worktree directories (`target/` included) were deleted after verification.

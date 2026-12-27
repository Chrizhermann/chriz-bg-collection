# Package Acceptance — Chriz Easy BG 0.1.28 (Collection 0.1.25)

- **Date (UTC):** 2026-12-28
- **Source commit:** [`50eb6e2e`](https://github.com/Chrizhermann/chriz-bg-collection/commit/50eb6e2eff3920baed3fe1f86980d886c0f71b88) ([PR #239](https://github.com/Chrizhermann/chriz-bg-collection/pull/239): [`eab5c0e4`](https://github.com/Chrizhermann/chriz-bg-collection/commit/eab5c0e4) + [`796e190b`](https://github.com/Chrizhermann/chriz-bg-collection/commit/796e190b))
- **Upstream mod release:** [`Chrizhermann/chriz-item-randomiser` `v1.1.2`](https://github.com/Chrizhermann/chriz-item-randomiser/releases/tag/v1.1.2)
- **Distribution release:** [`Chrizhermann/chriz-easy-bg` `v0.1.28`](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.28) (`Latest`, `publishedAt: 2026-12-27T22:48:57Z`)
- **Updater channel:** [`alpha/latest.json`](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) (`alpha` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #160](https://github.com/Chrizhermann/twitch-setup-chriz/pull/160) (`7e6113c7fd9ce415a6058d46594519f2abc9e99f`, `https://bg.chrizfader.org/collection`, `https://bg.chrizfader.org/randomiser`, `https://bg.chrizfader.org/roadmap`)
- **README sync:** [`adf1f91`](https://github.com/Chrizhermann/chriz-easy-bg/commit/adf1f91188f53a137218846a7734ae90f2c56e10)

## Scope

- Release bundling **collection `0.1.25`** (supersedes `0.1.24`, `490 default components across 73 install runs and 59 mods` in **Chris's Recommended**; Chriz Easy IWD does not ship Item Randomiser and stays on `0.1.41` / `0.1.49`):
  - **Chriz Item Randomiser `v1.1.2` (Package 1 integration):** Replaces legacy Item Randomiser `v8.1.1` with `cir/cir.tp2` in `post-eet-end` (`[0, 9000, 10200, 10210]` by default under recommended SCS `8040`; `10300` stays available when SCS `8040` is off; legacy toggles `500`, `510`, `530`, `540`, `560`, and `570` removed).
  - **Automatic headless default setup & launcher button:** Runs `cir_setup` headlessly at install completion (disabling cursed-item disguises when Modpack `630` *Hide Unidentified Item Appearance* is active), and exposes **Configure Item Randomiser** (`cir\cir-configurator.exe`) on the launcher home screen.
  - **Own-mod pin alignment:** Removes the `item-randomiser` hold in `manifest/own-mods.toml` (`17/17` own mods on newest releases, `0` holds).
  - Follow-up design for **Packages 2 & 3** (in-game run modes and run certificates) is documented in [`docs/plans/2026-12-28-run-modes-randomiser-and-certificates.md`](plans/2026-12-28-run-modes-randomiser-and-certificates.md).
- Carries everything from [`0.1.27`](release-notes-0.1.27.md). See [release notes](release-notes-0.1.28.md).

## Pre-Release Verification & Purity

- **Independent cross-agent review (Codex Astra 6.3, `max` effort):**
  - Review + re-review caught and drove fixes for Modpack `630` root TP2 matching, `flail_heads` availability gating, positive CIR component-0 evidence, pre-spawn and post-apply symlink/junction checks on `game_root` / `override` / `cir` / `randomiser-campaigns` / `next.lua`, launcher lock serialization (`runtime_lock` + `target_locks`), end-to-end `cir_setup` HTTP/write/stdout/stderr/shutdown bounds & revision verification, unavailable `Decision::Default` group restore (`10300`), and released-recipe semantic diff coverage (`16` subjects).
- **Repository & CI checks (`796e190b` / `50eb6e2e`):**
  - GitHub Actions `Own mod pins` (`Same newest release of our mods in every installer`) passed (`52178540390` / `52178534604`) and `Windows source checks` (`Windows x64 checks and unsigned package`) passed (`52178540411` / `52178534565`); local `own_mod_pins.py --release` -> `17/17` newest, `0` holds.
  - `cargo fmt --check`, `git diff --check`, `cargo test --locked --workspace`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, IWD `cargo test` + `clippy -D warnings`, frontend `npm.cmd run check` (`47/47` files, `585/585` tests, build green) + IWD (`3/3` files, `36/36` tests, build green), `THIRD_PARTY_NOTICES.md --check`, and Python `unittest` (`600/600 OK`, `skipped=3`) all passed.
- **Quiet Lab live verification (`cebg-cir-pkg1-quiet-lab-20261228.json`):**
  - Headless `cir_setup` applied `eet-original` (`revision 0511284ab08e350d3ecbe66e85c9e8804983736e6c59f0bfcd9932492895b63f`) in `38.12s` with `0` orphan processes and persisted `cebg-default`.
  - Two consecutive fresh BG1 New Games launched cleanly with `flpr_state == 2` (`BG2600`), distinct seeds (`615618902` vs. `587735464`), `max_job_audio_peak == 0.0`, and `0x00000000` exits.
- **Clean release build (`50eb6e2e`, detached `origin/main` after deleting `target/`):**
  - `CARGO_TREE_CLEAN` (`cargo tree -p chriz-bg-app -e normal,build,features --target x86_64-pc-windows-msvc --locked` contains none of `test-documents`, `test-hooks`, `test-application-data`).
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ascii=0 utf16le=0` in `chriz-bg-app.exe` (`29,417,984` bytes) and `Chriz Easy BG_0.1.28_x64-setup.exe` (`7,377,865` bytes).
  - Signed with `%LOCALAPPDATA%\Chriz Easy BG Developer\signing\cebg-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key`: `1 passed`.
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`0.1.27` -> `0.1.28`): `1 passed` (`0.45s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against both `chriz-bg-app.exe` and `Chriz Easy BG_0.1.28_x64-setup.exe`): `found no threats` (`0` threats).

## Published Assets (Anonymous Verification)

All 7 release assets and `alpha/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched byte-for-byte against `SHA256SUMS`:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.BG_0.1.28_x64-setup.exe` | 7,377,865 | `c7941cf5708dabf4acfd9c3981e806851ced348529fe9a453bb755c7915cb54f` |
| `Chriz.Easy.BG_0.1.28_x64-setup.exe.sig` | 428 | `994e82f397ed5dcdd0d3c2897385a43545b7dfea8959d88ee25d38fd97ae42cb` |
| `latest.json` (`v0.1.28` & `alpha`) | 1,240 | `95193ebd12151a4d00f448320d18ed88c922a5607a0d194daf821630796fb113` |
| `SHA256SUMS` | 538 | `9c7c1217ab9c65b8778fe00ecf94664aedcf3773607e7785d3c876234afb8d2c` |
| `component-inventory.json` | 78,206 | `8d85fb21ee1a8b0e1d1630867d621322d29a855ffa7a6477400049cd1d972562` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 892,416 | `b5b22b353e1f565d6629f2af8b816b673185527dc45ad73cb5d0c5392dee27a0` |

Temporary build, staging, review, and worktree directories (`target/` included) were deleted after verification.

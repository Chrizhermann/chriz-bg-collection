# Package Acceptance — Chriz Easy BG 0.1.31 (Collection 0.1.27)

- **Date (UTC):** 2026-12-29
- **Source commit:** [`fa62b542`](https://github.com/Chrizhermann/chriz-bg-collection/commit/fa62b542d4ee0db848e3f34c8b2bfeae04a6e096) ([PR #248](https://github.com/Chrizhermann/chriz-bg-collection/pull/248): [`ec5290c5`](https://github.com/Chrizhermann/chriz-bg-collection/commit/ec5290c5))
- **Distribution release:** [`Chrizhermann/chriz-easy-bg` `v0.1.31`](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.31) (`Latest`)
- **Updater channel:** [`alpha/latest.json`](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) (`alpha` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #163](https://github.com/Chrizhermann/twitch-setup-chriz/pull/163) (`0d6fc22c3cc3a8eace876ff89f5351f1f97f08c8`, `https://bg.chrizfader.org/collection`)
- **README sync:** [`ceb342a`](https://github.com/Chrizhermann/chriz-easy-bg/commit/ceb342aa6111996076fb2be1b1f3b36a58cf93e7)

## Scope

- App-only release bundling unchanged **collection `0.1.27`** (`501 default components across 75 install runs and 59 mods` in **Chris's Recommended**):
  - **Saved mod choices — Export, Import & 1-click Copy:** Keeps the main install screen and launcher hero uncluttered; adds **Customize -> Saved mod choices** (`Copy from “<Name>”` / selector + `Copy from installed game`, `Import choices…`, `Export choices…`) and **Export mod choices…** inside the collapsed **Installed mods** drawer on existing installations.
  - **Portable cross-version format (`chriz-mod-choices` v1):** Zero local paths/usernames, `defaultsAtExport` snapshot so untouched options adopt newer collection defaults while explicit user changes are preserved (resolving conflicts against shifted defaults), `install-receipt.json` fallback import, and retroactive reading from existing `.chriz` session ledgers.
- Carries everything from [`0.1.30`](release-notes-0.1.30.md). See [release notes](release-notes-0.1.31.md).

## Pre-Release Verification & Purity

- **Repository & CI checks (`fa62b542` / PR #248):**
  - GitHub Actions `Own mod pins` (`52409954902`, `52409947933`) and `Windows source checks` (`52409954958`, `52409947917`) all passed; local `own_mod_pins.py check --release` -> `17/17` newest, `0` holds (`OK: no installer is out of step.`).
  - Frontend BG (`590/590`, incl. `mod-choices.test.ts` & `axe-core` `0` violations) & IWD (`41/41`), Rust workspace tests + `cargo fmt` + `clippy -D warnings` (BG + IWD), Python `tools/tests` (`605/605 OK`, `skipped=3`), and `THIRD_PARTY_NOTICES.md` regeneration all passed.
- **Clean release build (`fa62b542`, detached `origin/main`):**
  - `cargo tree -p chriz-bg-app -e normal,build,features --target x86_64-pc-windows-msvc --locked` contains none of `test-documents`, `test-hooks`, `test-application-data`.
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ascii=0 utf16le=0` in `chriz-bg-app.exe` (`29,758,464` bytes) and `Chriz.Easy.BG_0.1.31_x64-setup.exe` (`7,437,249` bytes).
  - Signed with `%LOCALAPPDATA%\Chriz Easy BG Developer\signing\cebg-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key`: `1 passed` (`0.46s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`0.1.30` -> `0.1.31`): `1 passed` (`0.41s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against both `chriz-bg-app.exe` and `Chriz.Easy.BG_0.1.31_x64-setup.exe`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 7 release assets and `alpha/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched byte-for-byte against `SHA256SUMS`:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.BG_0.1.31_x64-setup.exe` | 7,437,249 | `0dde483637b01fe8ce5895283bc4a50c82211b9bcff15ef9e17892a623679e6c` |
| `Chriz.Easy.BG_0.1.31_x64-setup.exe.sig` | 428 | `f1544f9987b6f43f63535b2078cb972ca3ecfc7237919bd734ae0447d11c71fb` |
| `latest.json` (`v0.1.31` & `alpha`) | 945 | `d825f0e287b8547b0d71e69bb291c917cf9413f6540d32c18dedbffe02938ab9` |
| `SHA256SUMS` | 538 | published alongside the 6 hashed assets |
| `component-inventory.json` | 80,377 | `e67ae6cf972bc41cdf1a660826cc593a841417d50dd743b77ef5a6e2cdeba03f` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 909,907 | `690d7d0182876065f6bea728dad10778e5d412ecc9d6ebcae2fc9bdb78e39a5b` |

Temporary build, staging, and worktree directories (`target/` included) were deleted after verification.

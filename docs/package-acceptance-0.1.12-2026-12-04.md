# Package Acceptance — Chriz Easy BG 0.1.12 (Collection 0.1.9)

- **Date (UTC):** 2026-12-04
- **Source commit:** [`8d5dc10b45a10fb02fd3665bcbc276f507f2a396`](https://github.com/Chrizhermann/chriz-bg-collection/commit/8d5dc10b45a10fb02fd3665bcbc276f507f2a396) ([PR #193](https://github.com/Chrizhermann/chriz-bg-collection/pull/193) on `main`: Commit 1 `915862400214ae931eaa4fb2c4db6fe7287ad8d0` + Commit 2 `c90fa4d573d4fe652bbd144e6a7b8a644563da9d`)
- **Distribution release:** [`Chrizhermann/chriz-easy-bg` `v0.1.12`](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.12) (`Latest`)
- **Updater channel:** [`alpha/latest.json`](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) (`alpha` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #134](https://github.com/Chrizhermann/twitch-setup-chriz/pull/134) (`bg.chrizfader.org/qol`, `/collection`, `/randomiser`, `/roadmap`)
- **README sync:** [`1260d1c`](https://github.com/Chrizhermann/chriz-easy-bg/commit/1260d1cee10426e5d5f5f79b35acedb760b47f34)

## Scope

- Bundles **collection `0.1.9`** (`483 default components across 72 install runs and 58 mods` in **Chris's Recommended**).
- Pins **`chriz-object-pool` `v0.1.0`** ([release](https://github.com/Chrizhermann/chriz-object-pool/releases/tag/v0.1.0), tag commit `6daa555b642016aee19d319bc26bde4765880fba`, archive SHA-256 `3a4cfc269c22ea194cc75962fa42091daec969e1944befdf7d825622380dba8c`), component `0` **default ON** (`post-eet-end` directly after `chriz-multiplayer-fix-bg2` and before `eeexremote-bg2`, requiring `EEex` core), eliminating the Infinity Engine 32,768th-game-object session exhaustion bug in long uninterrupted campaigns via pure EEex LuaJIT runtime hooks (`override/M_CZOP.lua`).
- Updates `item-randomiser` hold in `manifest/own-mods.toml` to `v1.0.9` (`decided = "2026-12-04"`).
- See [release notes](release-notes-0.1.12.md).

## Pre-Release CI & Purity Verification

- **GitHub Actions (PR #193):**
  - `Windows x64 checks and unsigned package` passed (`push` run `47344667640`, `pull_request` run `47344693423`).
  - `Same newest release of our mods in every installer` passed on both triggers (`push` run `47344667700`, `pull_request` run `47344693497`) cleanly enforcing `own_mod_pins.py check --release`.
- **Clean release build (`8d5dc10b`, detached `origin/main`):**
  - `CARGO_TREE_PURITY=OK` (no `test-documents`, `test-hooks`, or `test-application-data` in release dependency tree).
  - Test-marker scan: `0` ASCII / `0` UTF-16LE matches in both `chriz-bg-app.exe` and `Chriz Easy BG_0.1.12_x64-setup.exe`.
  - Signed with `%LOCALAPPDATA%\Chriz Easy BG Developer\signing\cebg-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key`: `1 passed` (`0.09s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`0.1.11` -> `0.1.12`): `1 passed` (`0.41s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against clean `%TEMP%` copy; `AMProductVersion: 4.18.26100.4`, `AMEngineVersion: 1.1.26100.4`, `AntispywareSignatureVersion: 1.463.601.0`, real-time + behavior monitoring enabled): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 7 release assets and `alpha/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched `SHA256SUMS` byte-for-byte:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.BG_0.1.12_x64-setup.exe` | 7,327,659 | `c8c5fe260179796e926a8341a70da26e41ff7d1e49c81656e5e75e695efa3281` |
| `Chriz.Easy.BG_0.1.12_x64-setup.exe.sig` | 428 | `fd1fd854d58a94c7cdbda86d7786147fa4a341f98855038973ceaff320b54ebd` |
| `latest.json` (`v0.1.12` & `alpha`) | 924 | `8c266d9869c7bb44063c53717b687900fbe4c56d9d556a1e099b9bda52b1d24f` |
| `SHA256SUMS` | 538 | `1f6676f7d19f01ec393b6198ca8e427ad0608202c35547e09e1879b11ff12835` |
| `component-inventory.json` | 76,156 | `86b18ea41d2fd18fd044c1ac561b8f9ef5be76b5d45c154315c144d5115c704d` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 909,907 | `9d555e62b5ad49c88452614c30beb3da278ba7c3302533c036fea63be599f834` |

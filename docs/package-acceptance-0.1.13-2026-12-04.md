# Package Acceptance — Chriz Easy BG 0.1.13 (Collection 0.1.10)

- **Date (UTC):** 2026-12-05 (completed 2026-12-05T21:38Z / 2026-12-06 KST)
- **Source commit:** [`05aa513303408910a61159d74a22d40fb77c5627`](https://github.com/Chrizhermann/chriz-bg-collection/commit/05aa513303408910a61159d74a22d40fb77c5627) ([PR #195](https://github.com/Chrizhermann/chriz-bg-collection/pull/195) on `main`: Commit 1 `ce8e21a4` + Commit 2 `e1ad7b32`)
- **Distribution release:** [`Chrizhermann/chriz-easy-bg` `v0.1.13`](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.13) (`Latest`)
- **Updater channel:** [`alpha/latest.json`](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) (`alpha` prerelease updated)
- **README sync:** [`c12f1aea`](https://github.com/Chrizhermann/chriz-easy-bg/commit/c12f1aea8cec3d1919616c063908d8870c6a3548)

## Scope

- Bundles **collection `0.1.10`** (**490 default components across 72 install runs and 58 mods** in **Chris's Recommended**).
- Pins **`BG Rebalance v0.8.15`** (`4d3ff11`, archive SHA-256 `b4fa56036b56fd1ebabfdf7e44ee47e77296c26cba2c58861988bbf0bb1d6bb9`):
  - **Default ON (`221`, `225`–`229`, `371`):** closes remaining *Improved Haste* item/Wish doubling loops (`221`), rebalances wands to real cast times and finite `1–5` non-recharging charges (`225`), reworks magic protection potions & removes *Protection from Magic* (`SCRL07`) in Phase 1 (`226`), applies 3-stage Hit Dice scaling & scarcity to *Protection from Undead* (`227`), rebalances Slayer/Ravager with raw-HP burn and *Essence Burnout* (`228`), adds Phase-1 cast-speed/damage/charge/scarcity caps on grenade potions and instant blast rings/amulets (`229`), and removes *Arrows of Detonation* while making *Arrows of Dispelling* scarce (`371`).
  - **Optional Challenge Mode Member (`370`, `requires = ["feature:eeex:mandatory-components"]`):** adds `Options -> EEex Options -> Challenge Mode` with run-purity tracking (`CBR_CHM_PURE`), trap/Skull Trap/*Wish*/*Time Stop* limits, in-combat party reform lock, and Ascension Balthazar persuasion gating.
- Carries forward everything from `0.1.12` (*Chriz Object Pool `v0.1.0`*). See [release notes](release-notes-0.1.13.md).

## Pre-Release CI & Purity Verification

- **GitHub Actions (PR #195):**
  - `Windows x64 checks and unsigned package` passed (`push` run `47377797753`, `pull_request` run `47377808074`).
  - `Same newest release of our mods in every installer` passed on both triggers (`push` run `47377797693`, `pull_request` run `47377808112`) cleanly enforcing `own_mod_pins.py check --release` at merge time.
- **Clean release build (`05aa5133`, detached `HEAD`):**
  - `CARGO_TREE_PURITY=OK` (no `test-documents`, `test-hooks`, `test-application-data`, or `creator-guards` in release dependency tree).
  - `TEST_MARKER_SCAN=0_ASCII_0_UTF16LE` (`0` ASCII / `0` UTF-16LE matches in both `chriz-bg-app.exe` and `Chriz Easy BG_0.1.13_x64-setup.exe`).
  - Signed with `%LOCALAPPDATA%\Chriz Easy BG Developer\signing\cebg-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key`: `1 passed` (`0.10s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`0.1.12` -> `0.1.13`): `1 passed` (`0.40s`).
  - **Windows Defender offline scan** (`MpCmdRun.exe -Scan -ScanType 3` against clean `%TEMP%\cebg-defender-scan-0113`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 7 release assets and `alpha/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched `SHA256SUMS` byte-for-byte:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.BG_0.1.13_x64-setup.exe` | 7,325,050 | `7027c71bf0ad2dd68e07bd559a101e1db801c0813033ae896cf1e3ec6c2d1beb` |
| `Chriz.Easy.BG_0.1.13_x64-setup.exe.sig` | 428 | `507bcd8345c0739cdf1f3489379fe28d80917a4fe934e470d54169234cf4f2a6` |
| `latest.json` (`v0.1.13` & `alpha`) | 1,145 | `4518c8c204e0fec6f2375b97a5c4d5fd83b9b3e9da065608c398ab44b40d403d` |
| `SHA256SUMS` | 538 | `ba122f82a0e02db35c8136c5541c93a6941ce6c0ff22f49dd2e09463915b21f8` |
| `component-inventory.json` | 77,668 | `fbf449eb1378de662c5fad1aed369a86a71b77184f5df11b9c1e886a5d9321b1` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 892,416 | `83203165d42dccee30c40ef575b6d1775ce6f7087a4a8ad1bc436b335d9fca5c` |

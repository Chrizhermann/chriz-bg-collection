# Package Acceptance — Chriz Easy BG 0.1.10 (Collection 0.1.7)

- **Date (UTC):** 2026-12-01 (2026-12-02 KST)
- **Source commit:** [`e80f8cec2767b24bbe3338a50a43202a18c06c91`](https://github.com/Chrizhermann/chriz-bg-collection/commit/e80f8cec2767b24bbe3338a50a43202a18c06c91) ([PR #188](https://github.com/Chrizhermann/chriz-bg-collection/pull/188) on `main`)
- **Distribution release:** [`Chrizhermann/chriz-easy-bg` `v0.1.10`](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.10) (`Latest`)
- **Updater channel:** [`alpha/latest.json`](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) (`alpha` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #131](https://github.com/Chrizhermann/twitch-setup-chriz/pull/131) (`bg.chrizfader.org/collection`)
- **README sync:** [`9d3f701`](https://github.com/Chrizhermann/chriz-easy-bg/commit/9d3f7018960720800a4a4e75b4052c1ba17a77ca)

## Scope

- Bundles **collection `0.1.7`** (**481 default components across 71 install runs and 57 mods**).
- Pins **`chriz-bg-modpack v0.2.0-alpha.27`** (commit `2ae8c615f5e4e67d0e6f1bc3284c1f386d96063b`, archive SHA-256 `5c24b11631c434b941434eefde4635238b68c850b88ef94e8ce0fe81178eaca4`) and enables component `703` (*Leveled Spell Audio & Rest Buff-Expiry Coalescing*) by default alongside the in-game Save & Debug ZIP exporter (from PR #187).
- See [release notes](release-notes-0.1.10.md).

## Pre-Release CI & Purity Verification

- **GitHub Actions (PR #188):**
  - `check-pins` (`46761717776`), `Check recipe & website facts` (`46761709853`), `CI` (`46761717792`), and `Windows Release Dry Run (Both Flavors)` (`46761709837`) all passed.
- **Clean release build (`e80f8cec`, detached `origin/main`):**
  - `CARGO_TREE_PURITY=OK`.
  - Test-marker scan: `0` ASCII / `0` UTF-16LE matches in `Chriz.Easy.BG_0.1.10_x64-setup.exe` and `chriz-bg-app.exe`.
  - `built_update_signature_matches_the_bundled_public_key`: `1 passed` (`0.10s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis`: `1 passed` (`0.42s`).
  - **Windows Defender offline scan** (`MpCmdRun.exe -Scan -ScanType 3` against clean `%TEMP%` copy): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 6 hashed files in `SHA256SUMS` plus `SHA256SUMS` and `alpha/latest.json` were downloaded anonymously (`Invoke-WebRequest -UseBasicParsing`, credentials cleared) and verified byte-for-byte against `SHA256SUMS`:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.BG_0.1.10_x64-setup.exe` | 7,325,376 | `1424140d20cdbeee162847720eafa4a29193c24656f8b0e3ba42c7f8711ca255` |
| `Chriz.Easy.BG_0.1.10_x64-setup.exe.sig` | 428 | `86d6128fa4b9d1ca015a4a96967f92cb848a718a8190930602430c12d01f72b0` |
| `component-inventory.json` | 75,458 | `a0b41c6fdd9e688b2f164fe004029673fa6c6bf17c3fa85a2da2deedc50dfeba` |
| `latest.json` (`v0.1.10` & `alpha`) | 949 | `1133440b6e39505479a66a14515ddd37927ade692a1bf0786dc298c32f756d33` |
| `SHA256SUMS` | 538 | `231193fa384a32a2675c6f4cffa77ca7eed38dc61494a33fdefe309074c7397f` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 892,416 | `fda72f53e0b3ef10619a08156c609ebb34bad086b3ea824a511636363699c96d` |

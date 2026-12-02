# Package Acceptance — Chriz Easy IWD 0.1.24 (Collection 0.1.31)

- **Date (UTC):** 2026-12-01 (2026-12-02 KST)
- **Source commit:** [`e80f8cec2767b24bbe3338a50a43202a18c06c91`](https://github.com/Chrizhermann/chriz-bg-collection/commit/e80f8cec2767b24bbe3338a50a43202a18c06c91) ([PR #188](https://github.com/Chrizhermann/chriz-bg-collection/pull/188) on `main`)
- **Distribution release:** [`Chrizhermann/chriz-easy-iwd` `v0.1.24`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.24) (`Latest`)
- **Updater channel:** [`updates/latest.json`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json) (`updates` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #131](https://github.com/Chrizhermann/twitch-setup-chriz/pull/131) (`bg.chrizfader.org/iwd`)
- **README sync:** [`f1f3836`](https://github.com/Chrizhermann/chriz-easy-iwd/commit/f1f3836eb216c2630a6f1c0eea7232102bc0ba8e)

## Scope

- Bundles **collection `0.1.31`** and hotpatch base `iwd-0.1.31` (`content_sha256` `49a094ceea738103ac32504364dad1e26233a88fec927292602c69d30451bc5a`, **154 default components across 37 install runs and 36 mods**, **18 recruitable companions**).
- Pins **`chriz-bg-modpack v0.2.0-alpha.27`** (commit `2ae8c615f5e4e67d0e6f1bc3284c1f386d96063b`, archive SHA-256 `5c24b11631c434b941434eefde4635238b68c850b88ef94e8ce0fe81178eaca4`) and enables component `703` (*Leveled Spell Audio & Rest Buff-Expiry Coalescing*) by default alongside the in-game Save & Debug ZIP exporter (from PR #187).
- See [release notes](release-notes-iwd-0.1.24.md).

## Pre-Release CI & Purity Verification

- **GitHub Actions (PR #188):**
  - `check-pins` (`46761717776`), `Check recipe & website facts` (`46761709853`), `CI` (`46761717792`), and `Windows Release Dry Run (Both Flavors)` (`46761709837`) all passed.
- **Clean release build (`e80f8cec`, detached `origin/main`):**
  - `IWD_CARGO_TREE_PURITY=OK`.
  - `NO_TEST_HOOK_STRINGS_OK_IWD=True`: `0` ASCII / `0` UTF-16LE matches in `Chriz Easy IWD_0.1.24_x64-setup.exe` and `chriz-easy-iwd.exe`.
  - `built_update_signature_matches_the_bundled_public_key`: `1 passed` (`0.10s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis`: `1 passed` (`0.43s`).
  - **Windows Defender offline scan** (`MpCmdRun.exe -Scan -ScanType 3` against clean `%TEMP%` copy): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 5 hashed files in `SHA256SUMS` plus `SHA256SUMS` and `updates/latest.json` were downloaded anonymously (`Invoke-WebRequest -UseBasicParsing`, credentials cleared) and verified byte-for-byte against `SHA256SUMS`:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.IWD_0.1.24_x64-setup.exe` | 7,243,127 | `a7f762cc0988e759cc8c32d697f0701d0e36d84480d8eb50118f30574260dece` |
| `Chriz.Easy.IWD_0.1.24_x64-setup.exe.sig` | 428 | `3bdf93c2c517cfd19ee1ff287ef171d18064bc2b5bc62d4c638fe518f35b659a` |
| `latest.json` (`v0.1.24` & `updates`) | 913 | `2cafe31ba91add029b35e6a393c4f7a4fc40a2f3fd9cfa28b06c16aae92d126e` |
| `SHA256SUMS` | 449 | `163f9d8ae58d8c27240d8c8c51671094890572df49853217d5eec7af2a90f48f` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 892,416 | `fda72f53e0b3ef10619a08156c609ebb34bad086b3ea824a511636363699c96d` |

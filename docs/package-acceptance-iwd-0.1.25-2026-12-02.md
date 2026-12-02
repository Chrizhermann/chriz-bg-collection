# Package Acceptance — Chriz Easy IWD 0.1.25 (Collection 0.1.32)

- **Date (UTC):** 2026-12-02 (2026-12-02 KST)
- **Source commit:** [`c4ee6140a2143472c97aa77eb5c473085b335b38`](https://github.com/Chrizhermann/chriz-bg-collection/commit/c4ee6140a2143472c97aa77eb5c473085b335b38) ([PR #191](https://github.com/Chrizhermann/chriz-bg-collection/pull/191) on `main`, closing [Issue #190](https://github.com/Chrizhermann/chriz-bg-collection/issues/190))
- **Distribution release:** [`Chrizhermann/chriz-easy-iwd` `v0.1.25`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.25) (`Latest`)
- **Updater channel:** [`updates/latest.json`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json) (`updates` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #132](https://github.com/Chrizhermann/twitch-setup-chriz/pull/132) (`bg.chrizfader.org/iwd`)
- **README sync:** [`997ce4c`](https://github.com/Chrizhermann/chriz-easy-iwd/commit/997ce4c75e553b8030f71d43bc10fc188ad24200)

## Scope

- Bundles **collection `0.1.32`** and hotpatch base `iwd-0.1.32` (`content_sha256` `e57421479dfb8b2ac6f1175e3a4def77fc5b2345ddbd7f526b0c0619af927f42`, **155 default components across 37 install runs and 36 mods**, **18 recruitable companions**).
- Pins **`chriz-bg-modpack v0.2.0-alpha.28`** (commit `174f0719b247536d3fff72bded049671bed22925`, archive SHA-256 `0cc91338439773328d649846309f1332104d857ecb9e4291f6a1de78bb28cdc8`) and enables component `704` (*Combat & Targeting Quality of Life*, default ON, EEex; verified live in quiet `IWD:EE 2.7.3.0 + EEex v1.3.1` lab testing).
- See [release notes](release-notes-iwd-0.1.25.md).

## Pre-Release CI & Purity Verification

- **GitHub Actions (PR #191):**
  - `Own mod pins` (`46853947993` push, `46853964933` pull_request) and `Windows source checks` (`46853947980` push, `46853964830` pull_request) all passed.
- **Clean release build (`c4ee6140`, detached `origin/main`):**
  - `IWD_CARGO_TREE_PURITY=OK` (zero test features or test-only crates in `--edges normal`).
  - `IWD_TEST_MARKER_SCAN_BOTH=0_ASCII_0_UTF16LE` (`0` ASCII / `0` UTF-16LE matches in `Chriz Easy IWD_0.1.25_x64-setup.exe` and `chriz-easy-iwd.exe`).
  - `built_update_signature_matches_the_bundled_public_key`: `1 passed` (`0.10s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis`: `1 passed` (`0.45s`, `0.1.24` -> `0.1.25`).
  - **Windows Defender offline scan** (`MpCmdRun.exe -Scan -ScanType 3` against clean `%TEMP%` copy): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 5 hashed files in `SHA256SUMS` plus `SHA256SUMS` and `updates/latest.json` were downloaded anonymously (`curl.exe -fsSL`, credentials omitted) and verified byte-for-byte against `SHA256SUMS`:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.IWD_0.1.25_x64-setup.exe` | 7,242,256 | `8c12f58688664650b1452c5fa9ddd60a8be5dca72773399d51b3a8746b15ace7` |
| `Chriz.Easy.IWD_0.1.25_x64-setup.exe.sig` | 428 | `0d967dc82a2ca2c3e7748dd4f7225a0e59530b9b3bc3e9628f4beacdb9bd4f7d` |
| `latest.json` (`v0.1.25` & `updates`) | 1,046 | `66ee668fea43e02d11e3be1679ae2c38111095effabad17957a06858fc87885a` |
| `SHA256SUMS` | 449 | `56e461e74b9532c285d6297b5a99ed1484753cc1475cea1f6df185ff8dacb6fe` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 892,416 | `568317d5850520f1d17978268d0c7aa51ab22e72d4b8957857d2a23777f3e4ff` |

# Package Acceptance — Chriz Easy BG 0.1.11 (Collection 0.1.8)

- **Date (UTC):** 2026-12-02 (2026-12-02 KST)
- **Source commit:** [`c4ee6140a2143472c97aa77eb5c473085b335b38`](https://github.com/Chrizhermann/chriz-bg-collection/commit/c4ee6140a2143472c97aa77eb5c473085b335b38) ([PR #191](https://github.com/Chrizhermann/chriz-bg-collection/pull/191) on `main`, closing [Issue #190](https://github.com/Chrizhermann/chriz-bg-collection/issues/190))
- **Distribution release:** [`Chrizhermann/chriz-easy-bg` `v0.1.11`](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.11) (`Latest`)
- **Updater channel:** [`alpha/latest.json`](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) (`alpha` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #132](https://github.com/Chrizhermann/twitch-setup-chriz/pull/132) (`bg.chrizfader.org/collection`)
- **README sync:** [`aee8585`](https://github.com/Chrizhermann/chriz-easy-bg/commit/aee8585ed5bf707a3cc0d882ad096d30726d7d52)

## Scope

- Bundles **collection `0.1.8`** (**482 default components across 71 install runs and 57 mods**).
- Pins **`chriz-bg-modpack v0.2.0-alpha.28`** (commit `174f0719b247536d3fff72bded049671bed22925`, archive SHA-256 `0cc91338439773328d649846309f1332104d857ecb9e4291f6a1de78bb28cdc8`) and enables component `704` (*Combat & Targeting Quality of Life*, default ON, EEex) for ranged and summoned weapon depletion safety, cancelled item windup round refunds, and true `4:3` isometric cone geometry.
- See [release notes](release-notes-0.1.11.md).

## Pre-Release CI & Purity Verification

- **GitHub Actions (PR #191):**
  - `Own mod pins` (`46853947993` push, `46853964933` pull_request) and `Windows source checks` (`46853947980` push, `46853964830` pull_request) all passed.
- **Clean release build (`c4ee6140`, detached `origin/main`):**
  - `CARGO_TREE_PURITY=OK` (zero test features or test-only crates in `--edges normal`).
  - `TEST_MARKER_SCAN=0_ASCII_0_UTF16LE` (`0` ASCII / `0` UTF-16LE matches in `Chriz Easy BG_0.1.11_x64-setup.exe` and `chriz-bg-app.exe`).
  - `built_update_signature_matches_the_bundled_public_key`: `1 passed` (`0.10s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis`: `1 passed` (`0.45s`, `0.1.10` -> `0.1.11`).
  - **Windows Defender offline scan** (`MpCmdRun.exe -Scan -ScanType 3` against clean `%TEMP%` copy): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 6 hashed files in `SHA256SUMS` plus `SHA256SUMS` and `alpha/latest.json` were downloaded anonymously (`curl.exe -fsSL`, credentials omitted) and verified byte-for-byte against `SHA256SUMS`:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.BG_0.1.11_x64-setup.exe` | 7,322,974 | `efb4c15243bc6030b60d077acbb55fc0064e6e4ad525b41812a6bea9d0a5f24b` |
| `Chriz.Easy.BG_0.1.11_x64-setup.exe.sig` | 428 | `7f651a3cf5f971f4a8ed4d6657ff8922bcbf7517deeb1e61ceccfe930e98fa36` |
| `component-inventory.json` | 75,718 | `ad544fa848742eab61f84b555a003994498ddad9ca987a5944988b0a4147a61a` |
| `latest.json` (`v0.1.11` & `alpha`) | 1,049 | `003f1d4863b77b8739aacc60446b6be8e386943035b189de46376b2cd8e7363f` |
| `SHA256SUMS` | 538 | `4d4350ce37c8a185e60c354e4abc73e90a50c9ed1a33f1f10222508cff3a1201` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 892,416 | `568317d5850520f1d17978268d0c7aa51ab22e72d4b8957857d2a23777f3e4ff` |

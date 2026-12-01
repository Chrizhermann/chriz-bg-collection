# Package Acceptance — Chriz Easy BG 0.1.9 (Collection 0.1.6)

- **Date (UTC):** 2026-12-01 (2026-12-02 KST)
- **Source commit:** [`23f7ca797cc19a980312970fad2141d29fef9364`](https://github.com/Chrizhermann/chriz-bg-collection/commit/23f7ca797cc19a980312970fad2141d29fef9364) ([PR #185](https://github.com/Chrizhermann/chriz-bg-collection/pull/185) on `main`: `f5573a23` + `ddfbd174` + `daae4e72`)
- **Distribution release:** [`Chrizhermann/chriz-easy-bg` `v0.1.9`](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.9) (`Latest`)
- **Updater channel:** [`alpha/latest.json`](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) (`alpha` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #130](https://github.com/Chrizhermann/twitch-setup-chriz/pull/130) (`bg.chrizfader.org/collection`)
- **README sync:** [`b020b6c`](https://github.com/Chrizhermann/chriz-easy-bg/commit/b020b6c4d18ad23a86dc2e4d27f46ac5e9ff2900)

## Scope

- Bundles **collection `0.1.6`** (`480 default components across 71 install runs and 57 mods` in **Chris's Recommended**).
- Pins **`chriz-bg-modpack v0.2.0-alpha.26`** (commit `b667a5278f7788c7119646bd221a09bc6c510027`, archive SHA-256 `c18033e5d09522c98179b774c359abebbfae1194ee16a2c7e9b0fc587dfdc684`) with the upgraded two-way `getUiString` <-> `_G.t` shim in component `640` fixing **Dragonspear UI++ `22.01.3`** EET `2.7.3.0` startup.
- Ships **Classic Grouped Weapon Proficiencies** (`702`, default ON, pure WeiDU), **Merchant Vigilance, Store Stealing & Fence Economy** (`701`, default ON, EEex), and **BG Rebalance `v0.8.14`** insect-swarm aura immunity (`303`, default ON).
- See [release notes](release-notes-0.1.9.md).

## Pre-Release CI & Purity Verification

- **GitHub Actions (PR #185):**
  - `Windows x64 checks and unsigned package` passed (`push` run `46694853229`, `pull_request` run `46694874748`).
  - `Same newest release of our mods in every installer` passed on both triggers and cleanly enforced `own_mod_pins.py check --release`.
- **Clean release build (`23f7ca79`, detached `origin/main`):**
  - `CARGO_TREE_PURITY=OK` (no `dev-dependencies` in release dependency tree).
  - Test-marker scan: `0` ASCII / `0` UTF-16LE matches in `Chriz Easy BG_0.1.9_x64-setup.exe`.
  - Minisign signing key (`cebg-updater.key`, key ID `ED83D2CF9EBBBCD9`) restored from Codex MSIX `LocalCache` to canonical `%LOCALAPPDATA%\Chriz Easy BG Developer\signing\` and backed up in personal Vaultwarden.
  - `built_update_signature_matches_the_bundled_public_key`: `1 passed` (`0.10s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis`: `1 passed` (`0.44s`, loopback NSIS download + Minisign verification).
  - **Windows Defender offline scan** (`MpCmdRun.exe -Scan -ScanType 3` against clean `%TEMP%` copy, engine `1.1.26100.4`, product `4.18.26100.4`, antispyware signatures `1.463.556.0`, real-time + behavior monitoring enabled): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 7 release assets and `alpha/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched `SHA256SUMS` byte-for-byte:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.BG_0.1.9_x64-setup.exe` | 7,244,040 | `fa4625ef883b77540132bff8d0d9ee35a2ad6b8bc8e37c3f9204ea1a371371b3` |
| `Chriz.Easy.BG_0.1.9_x64-setup.exe.sig` | 424 | `22981f5fbdc71c0c8e19468542961cae6515c0100f2a9edb3815e4a9bf387649` |
| `latest.json` (`v0.1.9` & `alpha`) | 978 | `79f669e3ae78a2709fdc774933549596f77503d0b88bb4492d2c580d835f11ae` |
| `SHA256SUMS` | 536 | `9c38ae9f7ee6a4f22abcdaf526f1cbc71e6bb4985b9f1ea516369a5630aae17e` |
| `component-inventory.json` | 75,242 | `44a6b68e3e22e41f4d33b02bf4f32fad624b746aa25bf7fdfd4dcaa102918802` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 892,416 | `8061a4135a19702edc7cda177e3c9018bb452da663fff44ca5e0c7a6d1c8afbc` |

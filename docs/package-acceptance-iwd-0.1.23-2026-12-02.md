# Package Acceptance — Chriz Easy IWD 0.1.23 (Collection 0.1.30)

- **Date (UTC):** 2026-12-01 (2026-12-02 KST)
- **Source commit:** [`23f7ca797cc19a980312970fad2141d29fef9364`](https://github.com/Chrizhermann/chriz-bg-collection/commit/23f7ca797cc19a980312970fad2141d29fef9364) ([PR #185](https://github.com/Chrizhermann/chriz-bg-collection/pull/185) on `main`: `f5573a23` + `ddfbd174` + `daae4e72`)
- **Distribution release:** [`Chrizhermann/chriz-easy-iwd` `v0.1.23`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.23) (`Latest`)
- **Updater channel:** [`updates/latest.json`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json) (`updates` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #130](https://github.com/Chrizhermann/twitch-setup-chriz/pull/130) (`bg.chrizfader.org/iwd`)
- **README sync:** [`2dabf18`](https://github.com/Chrizhermann/chriz-easy-iwd/commit/2dabf182df90f596b69656020c14530e0218b706)

## Scope

- Bundles **collection `0.1.30`** and hotpatch base `iwd-0.1.30` (`content_sha256` `12b99225b79a856dd5e3e5d8e3f495fc78a2c5444545b9a2c228be24768c711b`, **153 default components across 37 install runs and 36 mods**, **18 recruitable companions**).
- Pins **`chriz-bg-modpack v0.2.0-alpha.26`** (commit `b667a5278f7788c7119646bd221a09bc6c510027`, archive SHA-256 `c18033e5d09522c98179b774c359abebbfae1194ee16a2c7e9b0fc587dfdc684`), keeping both installers pinned on the latest modpack release with all IWD component selections and install order unchanged.
- See [release notes](release-notes-iwd-0.1.23.md).

## Pre-Release CI & Purity Verification

- **GitHub Actions (PR #185):**
  - `Windows x64 checks and unsigned package` passed (`push` run `46694853229`, `pull_request` run `46694874748`).
  - `Same newest release of our mods in every installer` passed and verified `own_mod_pins.py check --release`.
- **Clean release build (`23f7ca79`, detached `origin/main`):**
  - `CARGO_TREE_PURITY=OK`.
  - Test-marker scan: `0` ASCII / `0` UTF-16LE matches in `Chriz Easy IWD_0.1.23_x64-setup.exe` and `chriz-easy-iwd.exe`.
  - Minisign signing key (`chriz-easy-iwd-updater.key`) restored from Claude MSIX `LocalCache` to canonical `%LOCALAPPDATA%\Chriz Easy IWD Developer\signing\`.
  - `built_update_signature_matches_the_bundled_public_key`: `1 passed` (`0.09s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis`: `1 passed` (`0.43s`).
  - **Windows Defender offline scan** (`MpCmdRun.exe -Scan -ScanType 3` against clean `%TEMP%` copy, engine `1.1.26100.4`, product `4.18.26100.4`, antispyware signatures `1.463.556.0`, real-time + behavior monitoring enabled): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 6 release assets and `updates/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched `SHA256SUMS` byte-for-byte:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.IWD_0.1.23_x64-setup.exe` | 7,155,618 | `8efd677446d8dbef6f6f2d974ef0f78029f91ee4f8073cf62a67bb5d287c18e3` |
| `Chriz.Easy.IWD_0.1.23_x64-setup.exe.sig` | 428 | `44f2c0abfdad5cc30074e73d038aaf429126eeb3ff38c4e9aa459358efa71fca` |
| `latest.json` (`v0.1.23` & `updates`) | 991 | `f5b4042fe2a7880a8eaf6b891549931c7fce363fe99ea6bf2c42147731756a29` |
| `SHA256SUMS` | 449 | `4297e899c0184e02733ff0ea17c8e3b1c3c72704bab091f5d5c0b49259622ccb` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 892,416 | `8061a4135a19702edc7cda177e3c9018bb452da663fff44ca5e0c7a6d1c8afbc` |

# Package Acceptance — Chriz Easy IWD 0.1.33 (Collection 0.1.41)

- **Date (UTC):** 2026-12-11
- **Source commit:** [`3ff2acc48fd74ef557756b964d596e599dc71c15`](https://github.com/Chrizhermann/chriz-bg-collection/commit/3ff2acc48fd74ef557756b964d596e599dc71c15) ([PR #213](https://github.com/Chrizhermann/chriz-bg-collection/pull/213) `7e4f1d6` + `000c1655`, building on Modpack v0.2.0-alpha.32 pin [PR #211](https://github.com/Chrizhermann/chriz-bg-collection/pull/211) `6f081789`)
- **Standalone mod releases:**
  - [`Chrizhermann/bg-eeex-buffbot` `v1.17.1`](https://github.com/Chrizhermann/bg-eeex-buffbot/releases/tag/v1.17.1) (`062c8381051478979a3f3d722b58b63d8e04ef9a`, `6,164,372` bytes, SHA-256 `e3266f46b940bd03b61d086af51301914ba98b5b5c086bc05f4c72bf9ca80c29`, TP2 SHA-256 `a9b2e0baaa12b64af5483022296a3117729e7bebda4f2e1cabfc84d31ccb9137`)
  - [`Chrizhermann/chriz-bg-modpack` `v0.2.0-alpha.32`](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.32) (`fa8aaa68cabf9ac109dc0e15a27865fbb8728cdc`, `10,271,247` bytes, SHA-256 `dfa2a69df8a4c4d804bff6f74142d551b246f9e7ea2de397e0aa3940ec292039`)
- **Distribution release:** [`Chrizhermann/chriz-easy-iwd` `v0.1.33`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.33) (`Latest`)
- **Updater channel:** [`updates/latest.json`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json) (`updates` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #146](https://github.com/Chrizhermann/twitch-setup-chriz/pull/146) (`5aeb5dbac661a7a820e2f50ffa8101f94ace00fa`, `https://bg.chrizfader.org/iwd`)
- **README sync:** [`811ff3f4`](https://github.com/Chrizhermann/chriz-easy-iwd/commit/811ff3f4d0752472ec52733fb424d762db450d43)

## Scope

- Bundles **collection `0.1.41`** (`157 default components across 38 install runs and 37 mods`, **18 recruitable companions** in **Chris's Recommended**; hotpatch base `iwd-0.1.41` content SHA-256 `e24f07667dc079190841c01dcac779d645340eb4d96a293afc4da4c56da19e2f`).
- Pins **`BuffBot v1.17.1`**: locks party characters, summons, and clones not assigned to the local player read-only as casters in multiplayer (dimmed tab tooltip and 9-language read-only notice, no `UDAux` edits on remote slots, auto-select of the first locally controlled character on open, and live refresh if Character Arbitration changes), while keeping all party members selectable as buff recipients and eliminating false `caster_not_controlled` warnings when guests load a host save.
- Ships **`Chriz BG Modpack v0.2.0-alpha.32`** component `706` (`Default UI: Purist Inventory, Container/Bag & Shop Search` with `Ctrl+F` toggle, dark carved-stone search bars, live gold matched-slot borders, companion portrait hit badges, closed holding-container badges, and Store/Bag filtering on default UIs; requires EEex, skips custom UIs). See [release notes](release-notes-iwd-0.1.33.md).

## Pre-Release CI & Purity Verification

- **GitHub Actions (PR #213):**
  - `Same newest release of our mods in every installer` passed on both triggers (`48775924870` `19s`, `48775932408` `14s`).
  - `Windows x64 checks and unsigned package` passed on both triggers (`48775924793` `37m4s`, `48775932456` `24m55s`).
- **Clean release build (`3ff2acc4`, detached `origin/main` with `tauri.iwd.conf.json`):**
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ASCII=0 UTF16LE=0` in both `chriz-easy-iwd.exe` and `Chriz Easy IWD_0.1.33_x64-setup.exe`.
  - Signed with `%LOCALAPPDATA%\Chriz Easy IWD Developer\signing\chriz-easy-iwd-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key` (`TAURI_CONFIG=tauri.iwd.conf.json`): `1 passed` (`0.09s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`TAURI_CONFIG=tauri.iwd.conf.json`, `0.1.32` -> `0.1.33`): `1 passed` (`0.42s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against unexcluded temporary copy of `Chriz Easy IWD_0.1.33_x64-setup.exe`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 6 release assets and `updates/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and the 5 hashed files in `SHA256SUMS` matched byte-for-byte:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.IWD_0.1.33_x64-setup.exe` | 7,244,250 | `38b8c997a32d70597fc0b09cfb287d23e49c043f6b906865b7a8f131099400ac` |
| `Chriz.Easy.IWD_0.1.33_x64-setup.exe.sig` | 428 | `773b8c3b8ee71bcf67516927e9be3e7d59f0def099e13f9fd764dffdd4b7408c` |
| `latest.json` (`v0.1.33` & `updates`) | 977 | `702da6e7e8e58f86e14e7ce225767659229f407852491e5b8dbab61f0041fc60` |
| `SHA256SUMS` | 449 | — |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 892,416 | `d65489896cc539f2c514a9e905875449641172c0f74018214557418b1778d031` |

Worktree `target/` directory was deleted after verification.

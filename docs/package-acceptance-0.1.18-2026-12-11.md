# Package Acceptance — Chriz Easy BG 0.1.18 (Collection 0.1.15)

- **Date (UTC):** 2026-12-11
- **Source commit:** [`3ff2acc48fd74ef557756b964d596e599dc71c15`](https://github.com/Chrizhermann/chriz-bg-collection/commit/3ff2acc48fd74ef557756b964d596e599dc71c15) ([PR #213](https://github.com/Chrizhermann/chriz-bg-collection/pull/213) `7e4f1d6` + `000c1655`, building on Modpack v0.2.0-alpha.32 pin [PR #211](https://github.com/Chrizhermann/chriz-bg-collection/pull/211) `6f081789`)
- **Standalone mod releases:**
  - [`Chrizhermann/bg-eeex-buffbot` `v1.17.1`](https://github.com/Chrizhermann/bg-eeex-buffbot/releases/tag/v1.17.1) (`062c8381051478979a3f3d722b58b63d8e04ef9a`, `6,164,372` bytes, SHA-256 `e3266f46b940bd03b61d086af51301914ba98b5b5c086bc05f4c72bf9ca80c29`, TP2 SHA-256 `a9b2e0baaa12b64af5483022296a3117729e7bebda4f2e1cabfc84d31ccb9137`)
  - [`Chrizhermann/chriz-bg-modpack` `v0.2.0-alpha.32`](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.32) (`fa8aaa68cabf9ac109dc0e15a27865fbb8728cdc`, `10,271,247` bytes, SHA-256 `dfa2a69df8a4c4d804bff6f74142d551b246f9e7ea2de397e0aa3940ec292039`)
- **Distribution release:** [`Chrizhermann/chriz-easy-bg` `v0.1.18`](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.18) (`Latest`)
- **Updater channel:** [`alpha/latest.json`](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) (`alpha` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #146](https://github.com/Chrizhermann/twitch-setup-chriz/pull/146) (`5aeb5dbac661a7a820e2f50ffa8101f94ace00fa`, live at `https://bg.chrizfader.org`)
- **README sync:** [`1dc74a42`](https://github.com/Chrizhermann/chriz-easy-bg/commit/1dc74a42dd94b3f26ec1e3731b518d8c934364aa)

## Scope

- Bundles **collection `0.1.15`** (`491 default components across 72 install runs and 58 mods` in **Chris's Recommended**).
- Pins **`BuffBot v1.17.1`**: locks party characters, summons, and clones not assigned to the local player read-only as casters in multiplayer (dimmed tab tooltip and 9-language read-only notice, no `UDAux` edits on remote slots, auto-select of the first locally controlled character on open, and live refresh if Character Arbitration changes), while keeping all party members selectable as buff recipients and eliminating false `caster_not_controlled` warnings when guests load a host save.
- Ships **`Chriz BG Modpack v0.2.0-alpha.32`** component `706` (`Default UI: Purist Inventory, Container/Bag & Shop Search` with `Ctrl+F` toggle, dark carved-stone search bars, live gold matched-slot borders, companion portrait hit badges, closed holding-container badges, and Store/Bag filtering on default UIs; requires EEex, skips custom UIs). See [release notes](release-notes-0.1.18.md).

## Pre-Release CI, Live Lab & Purity Verification

- **Offline & Live Quiet-Lab Verification (`bg-eeex-buffbot` `v1.17.1`, `BG2:EE 2.7.3.0` + `EEex v1.3.1`, `BuffBot-Dev`):**
  - Full offline suite: `2193 passed, 6 warnings`.
  - Deployed via `tools/deploy.sh`, and `tools/lab_ingame_tests.py` (`BfBot.Test.RunAll()`): `30/30` phases passed (including `Multiplayer: 23 pass, 0 fail, 0 warn`), `guard tripped=False audio_peak=0.0 left_in_job=[]`.
- **GitHub Actions (PR #213):**
  - `Same newest release of our mods in every installer` passed on both triggers (`48775924870` `19s`, `48775932408` `14s`).
  - `Windows x64 checks and unsigned package` passed on both triggers (`48775924793` `37m4s`, `48775932456` `24m55s`).
- **Clean release build (`3ff2acc4`, detached `origin/main`):**
  - `CARGO_TREE_PURITY=OK` (`cargo tree -p chriz-bg-app -e normal,build,features --target x86_64-pc-windows-msvc --locked` contains none of `test-documents`, `test-hooks`, `test-application-data`).
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ASCII=0 UTF16LE=0` in `chriz-bg-app.exe` and `Chriz Easy BG_0.1.18_x64-setup.exe`.
  - Signed with `%LOCALAPPDATA%\Chriz Easy BG Developer\signing\cebg-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key`: `1 passed` (`0.09s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`0.1.17` -> `0.1.18`): `1 passed` (`0.43s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against unexcluded temporary copy of `Chriz Easy BG_0.1.18_x64-setup.exe`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 7 release assets and `alpha/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and the 6 hashed files in `SHA256SUMS` matched byte-for-byte:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.BG_0.1.18_x64-setup.exe` | 7,329,791 | `ea4d07dc515bd6d4e33d01d108acaa5eb1e9c30e89cc92127e7667c9a4aae3ce` |
| `Chriz.Easy.BG_0.1.18_x64-setup.exe.sig` | 428 | `2da0da8903c2897519b5fbe95811777da90a54aa4d268c2cd86230ff183d4af1` |
| `latest.json` (`v0.1.18` & `alpha`) | 972 | `b7c138fee6b5f7522c68eb020734121c1b12648f7dc5138f7f63415100ad7d57` |
| `SHA256SUMS` | 538 | — |
| `component-inventory.json` | 77,844 | `77a8dc7abacbd5aaf71b939a2e328d3a4833877a2527f950412abe76f2f9530f` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 892,416 | `d65489896cc539f2c514a9e905875449641172c0f74018214557418b1778d031` |

Worktree `target/` directory was deleted after verification.

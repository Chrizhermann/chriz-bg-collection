# Package Acceptance — Chriz Easy BG 0.1.14 (Collection 0.1.11)

- **Date (UTC):** 2026-12-06
- **Source commit:** [`bc1e4e5c483c927b78180b84e708e9affdb5cb99`](https://github.com/Chrizhermann/chriz-bg-collection/commit/bc1e4e5c483c927b78180b84e708e9affdb5cb99) ([PR #199](https://github.com/Chrizhermann/chriz-bg-collection/pull/199) on `main`: Commit 1 `42d3f19e9b5fc06da215e41fcd71d1792504f242` + Commit 2 `cde3e4c`)
- **Standalone mod release:** [`Chrizhermann/chriz-bg-modpack` `v0.2.0-alpha.29`](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.29) ([PR #37](https://github.com/Chrizhermann/chriz-bg-modpack/pull/37), `363eafced28f4b5c13331b909fcbee17805e251e`, `10,236,096` bytes, SHA-256 `b69a0c64bd462d1ad13d4749b9588ac9d97544b9569f99dacc0fcc2a736e1622`; standalone `bank_runtime.lua` hotfix `61,027` bytes, SHA-256 `48d7fd6f803fedec67e3d5ead1d0379fcd74f13bb1b8776750f77ee75629d8fb`)
- **Distribution release:** [`Chrizhermann/chriz-easy-bg` `v0.1.14`](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.14) (`Latest`)
- **Updater channel:** [`alpha/latest.json`](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) (`alpha` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #138](https://github.com/Chrizhermann/twitch-setup-chriz/pull/138) (`bg.chrizfader.org`)
- **README sync:** [`0125023b`](https://github.com/Chrizhermann/chriz-easy-bg/commit/0125023b62571a8868bb95a529dd46d6d6282ba5)

## Scope

- Bundles **collection `0.1.11`** (`490 default components across 72 install runs and 58 mods` in **Chris's Recommended**).
- Pins **`Chriz BG Modpack v0.2.0-alpha.29`** (`tp2_sha256` `c3458b9838800ca4c4435abf7b3564c0a2c3541ff5dc94dfb6b7e96f7d5ece57`), fixing Candlekeep Prologue (`CHAPTER == 0`) `.CHR` export/import reconciliation in Campaign XP Banking (`650`/`652`) and automatically healing affected saves on load so Level-Up stops locking permanently.
- Updates `manifest/own-mods.toml` (`item-randomiser` hold refreshed to `v1.1.0`, `2026-12-06`). Existing installations and running playthroughs remain untouched. See [release notes](release-notes-0.1.14.md).

## Pre-Release CI & Purity Verification

- **GitHub Actions (PR #199):**
  - `Windows source checks` passed on both triggers (`push` run `47578249951` `35m24s`, `pull_request` run `47578264326` `36m54s`).
  - `Own mod pins` passed on both triggers (`push` run `47578249871` `13s`, `pull_request` run `47578264356` `12s`).
- **Clean release build (`bc1e4e5c`, detached `origin/main`):**
  - `CARGO_TREE_PURITY=OK` (`cargo tree -p chriz-bg-app -e normal,build,features --target x86_64-pc-windows-msvc --locked`).
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ASCII=0 UTF16LE=0` in `Chriz Easy BG_0.1.14_x64-setup.exe`.
  - Signed with `%LOCALAPPDATA%\Chriz Easy BG Developer\signing\cebg-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key`: `1 passed` (`0.09s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`0.1.13` -> `0.1.14`): `1 passed` (`0.42s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against clean `%TEMP%\defender-scan-20261206` copy; `AMProductVersion: 4.18.26100.4`, `AMEngineVersion: 1.1.26100.4`, `AntispywareSignatureVersion: 1.463.622.0`, RealTime + BehaviorMonitor `True`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 7 release assets and `alpha/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched `SHA256SUMS` byte-for-byte:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.BG_0.1.14_x64-setup.exe` | 7,332,105 | `8bdd1c6b5d35d6cf0ba318f7416ab3e95f6c7b6ba865558f9e7281e377efd05b` |
| `Chriz.Easy.BG_0.1.14_x64-setup.exe.sig` | 428 | `9743285733c5e4d33808b36d4b057a7099ceca0da94430b1f5f6e427262ff0ac` |
| `latest.json` (`v0.1.14` & `alpha`) | 1,004 | `5f1f42f5178926a71bfe912d1c326e8cc7ea7f6b007b3302be8c858317e2b51b` |
| `SHA256SUMS` | 538 | `2600acc744c08e81d8f7cacdec0f0d92c65a0ee3890ec522b05402939362a723` |
| `component-inventory.json` | 77,668 | `b0c92c2906d9db4cbfa5256b24ec0a8b5caa900492a13e9723b27aca89ea3148` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 909,907 | `e9f2c8a327fb60b5ccc267396a6081f8fb783854d81900e751f9c7b09ae2cbec` |

Worktree `target/` directory was deleted after verification (`TARGET_EXISTS=False`).

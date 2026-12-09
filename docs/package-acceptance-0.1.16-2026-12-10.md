# Package Acceptance — Chriz Easy BG 0.1.16 (Collection 0.1.13)

- **Date (UTC):** 2026-12-10
- **Source commit:** [`eb0a87913917d82ea334fe6eedb48c28b3fac162`](https://github.com/Chrizhermann/chriz-bg-collection/commit/eb0a87913917d82ea334fe6eedb48c28b3fac162) ([PR #206](https://github.com/Chrizhermann/chriz-bg-collection/pull/206) on `main`: Commit 1 `3bc382a85cf0a609839e87a13f665f52a5e23352` + Commit 2 `1d49702` + `409343d`)
- **Standalone mod releases covered:**
  - [`Chrizhermann/chriz-bg-modpack` `v0.2.0-alpha.31`](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.31) ([PR #39](https://github.com/Chrizhermann/chriz-bg-modpack/pull/39), `8dee3f43`, `10,247,004` bytes, SHA-256 `daea527fca230da02aa2b9089fe549aa8df4a541790800e5164c0e2372cd414c`)
  - [`Chrizhermann/chriz-sod-rebalance` `v0.6.18`](https://github.com/Chrizhermann/chriz-sod-rebalance/releases/tag/v0.6.18) (pinned in [PR #205](https://github.com/Chrizhermann/chriz-bg-collection/pull/205), `3,096,463` bytes, SHA-256 `e97639ba2540a8bd82b64a15366eb0a266d5c933f55468507ddb46e81c3b8e22`)
- **Distribution release:** [`Chrizhermann/chriz-easy-bg` `v0.1.16`](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.16) (`Latest`)
- **Updater channel:** [`alpha/latest.json`](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) (`alpha` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #143](https://github.com/Chrizhermann/twitch-setup-chriz/pull/143) (`bg.chrizfader.org`)
- **README sync:** [`ff49529d`](https://github.com/Chrizhermann/chriz-easy-bg/commit/ff49529deccc8ddc568a7cb83104c7dcc5eebc74)

## Scope

- Bundles **collection `0.1.13`** (`490 default components across 72 install runs and 58 mods` in **Chris's Recommended**).
- Upgrades **Chriz BG Modpack component `701`** (`Store & Fence` UI in `v0.2.0-alpha.31`): replaces the plain grey `STORE_CHOOSER` badge on the default UI with an engraved `CZSTL_TierBadge` above `DONE` and a 2-line `CZSTL_StatusWell` positioned strictly right of the four store/temple/inn mode buttons (skipping custom UIs like `Lefreut`, `Infinity UI++`, and `Dragonspear UI++` safely while keeping stealing mechanics intact), and replaces `CZSTL_CAUGHT` with the wide native `GUIERR6` window, full `Gold` / `Reputation` copy, stripped stack suffixes, and `UpdateBuySellPanel()` flush before push.
- Bundles **SoD Remix `v0.6.18`** (carried BG1/SoD companion continuity + Boareskyr Bridge demolition assault exit/rest lockdown and `GameOver` collapse timer). See [release notes](release-notes-0.1.16.md).

## Pre-Release CI, Live Lab & Purity Verification

- **Live Quiet-Lab Store UI Verification (`BG2:EE 2.7.3.0` + `EEex v1.3.1`, `BuffBot-Dev`):**
  - `6/6` live E2E passes (`SHOP01` engraved HUD + status transitions, minor catch + `Step Back`, major catch + `Pay 100 Gold`, refuse + reopen `BANNED` + `OnPayStoreBanFineClick()`, `ROGER` fence, `GARLENA` multi-button temple layout), `new_crashes=[]`, plus Modpack suite (`297` `unittest` OK / `53` skipped CI-fixture tests, `30` `pytest` OK, deterministic archive checks + `39` release tests).
- **GitHub Actions (PR #206):**
  - `Same newest release of our mods in every installer` passed on both triggers (`48342006434` `20s`, `48342028604` `17s`).
  - `Windows x64 checks and unsigned package` passed on both triggers (`48342006604` `29m7s`, `48342028687` `32m59s`).
- **Clean release build (`eb0a8791`, detached `origin/main`):**
  - `CARGO_TREE_PURITY=OK` (`cargo tree -p chriz-bg-app -e normal,build,features --target x86_64-pc-windows-msvc --locked`).
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ASCII=0 UTF16LE=0` in `chriz-bg-app.exe` and `Chriz Easy BG_0.1.16_x64-setup.exe`.
  - Signed with `%LOCALAPPDATA%\Chriz Easy BG Developer\signing\cebg-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key`: `1 passed` (`0.10s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`0.1.15` -> `0.1.16`): `1 passed` (`0.42s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against clean `%TEMP%\defender-scan-bg-20261210` copy): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 7 release assets and `alpha/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and the 6 hashed files in `SHA256SUMS` matched byte-for-byte:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.BG_0.1.16_x64-setup.exe` | 7,325,197 | `70ba9c105645e18b358990af0d404af02b5b1f2e2d0924f1d858d0cea27426d2` |
| `Chriz.Easy.BG_0.1.16_x64-setup.exe.sig` | 428 | `4019b0a07b2b2befe52e66b50e0d1af24b6a26798b503c537a7e84cf521700ac` |
| `latest.json` (`v0.1.16` & `alpha`) | 1,154 | `26192a651884dd8de2c4573a0e2bc20f5995f7c7f6e1e9f94aacc7615705c1a8` |
| `SHA256SUMS` | 538 | — |
| `component-inventory.json` | 77,668 | `4c1dc3d859f127eb241544c52fc85ecf0524dc1dd8c760a0a95295d2b544f048` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 892,416 | `12f1d1a7bba0671bff65baeeb8860986b051849c2ac6f83207871cc3f8b097ae` |

Worktree `target/` directory was deleted after verification (`TARGET_EXISTS=False`).

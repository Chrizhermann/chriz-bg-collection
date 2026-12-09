# Package Acceptance — Chriz Easy BG 0.1.15 (Collection 0.1.12)

- **Date (UTC):** 2026-12-09
- **Source commit:** [`17e43db5376f0c8186fd2c0f2e4427d3c00bacbe`](https://github.com/Chrizhermann/chriz-bg-collection/commit/17e43db5376f0c8186fd2c0f2e4427d3c00bacbe) ([PR #203](https://github.com/Chrizhermann/chriz-bg-collection/pull/203) on `main`: Commit 1 `264b40029dbfabda2799fec573f1ab2e234c08ed` + Commit 2 `bbbc3eb`)
- **Standalone mod releases:**
  - [`Chrizhermann/bg-eeex-buffbot` `v1.16.4`](https://github.com/Chrizhermann/bg-eeex-buffbot/releases/tag/v1.16.4) ([PR #120](https://github.com/Chrizhermann/bg-eeex-buffbot/pull/120), `e0afe567`, `5,800,357` bytes, SHA-256 `1ba81374e3f7f33d2e209a32fea0d8a5489cb9f61180d8ee5feb267c4cf455a8`)
  - [`Chrizhermann/chriz-bg-rebalance` `v0.8.16`](https://github.com/Chrizhermann/chriz-bg-rebalance/releases/tag/v0.8.16) ([PR #31](https://github.com/Chrizhermann/chriz-bg-rebalance/pull/31), `96bcd3df`, `1,872,489` bytes, SHA-256 `62b7b7aeed973dd2159a5cc01b950e5308f7ff99dee99ac25d6bd7b1dba8343a`)
  - [`Chrizhermann/chriz-bg-modpack` `v0.2.0-alpha.30`](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.30) ([PR #38](https://github.com/Chrizhermann/chriz-bg-modpack/pull/38), `5c7cdd87`, `10,244,775` bytes, SHA-256 `253cb5e064177443bb49cc3a64c2a6c1b0c9de9c3e74161120afbe6349e6a2bb`)
  - Standalone outside installers: [`Chrizhermann/chriz-bg-kits` `v0.3.3`](https://github.com/Chrizhermann/chriz-bg-kits/releases/tag/v0.3.3) ([PR #1](https://github.com/Chrizhermann/chriz-bg-kits/pull/1), `2875f34`)
- **Distribution release:** [`Chrizhermann/chriz-easy-bg` `v0.1.15`](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.15) (`Latest`)
- **Updater channel:** [`alpha/latest.json`](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) (`alpha` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #140](https://github.com/Chrizhermann/twitch-setup-chriz/pull/140) (`5b7d0818`, `bg.chrizfader.org`)
- **README sync:** [`94eaab7a`](https://github.com/Chrizhermann/chriz-easy-bg/commit/94eaab7a3f43f519aafab6bb4f70b3eadc875ff7)

## Scope

- Bundles **collection `0.1.12`** (`490 default components across 72 install runs and 58 mods` in **Chris's Recommended**).
- Wires new **Chriz BG Modpack component `705`** (`cbm_infinity_ui_frame_throttle`, `decision = "mandatory"` when both EEex and Infinity UI++ Core Component `0` are selected; recorded under approved optional-UI omissions in `known-limitations.toml`).
- Eliminates idle background `15 Hz` enemy sight/BAF-parsing scans across Challenge Mode (`370`) and Quick Loot (`696`), throttles room-effects (`698`) and utility XP (`610`/`611`) idle paths, gates BuffBot's global `BeforeListRenderingItem_Enabled` hook to open `BUFFBOT_MAIN` only, fixes the `CZSTL_Tab` -> `CBRCHM_Tab` desktop crash (`_IsStoreScreenActive()` guard in `701`), preserves `Challenge Mode`, `Store & Fence`, and `BuffBot` translations across `L_en_US` reloads, and carries `BuffBot v1.16.4` (incl. `v1.16.3` MP guest preset persistence). See [release notes](release-notes-0.1.15.md).

## Pre-Release CI, Live Lab & Purity Verification

- **Live Quiet-Lab E2E & Menu Verification (`BG2:EE 2.7.3.0` + `EEex v1.3.1`, `BuffBot-Dev`):**
  - Title Screen & In-Game `EEex_Options`: walked all `7` option tabs + reproduced `CZSTL_Tab` -> `CBRCHM_Tab` switch with no store open -> `0` crashes (`max_job_audio_peak=0.0`, `new_crashes=[]`, visually verified screenshots).
  - `L_en_US` translation reload preserved `Challenge Mode`, `Store & Fence`, and `BuffBot` tab labels.
  - `BeforeListRenderingItem_Enabled` lifecycle: `False -> True -> False`.
  - 5.092s live idle telemetry (`153` frames, `30.05` FPS): `0` `chmIsInCombat`/`qlIsInCombat`/`countTypeStr`/`countType`/`evalCondStr` calls (`tripped=False`).
- **GitHub Actions (PR #203):**
  - `Windows source checks` passed on both triggers (`push` run `48201986698` `30m0s`, `pull_request` run `48201995364` `36m18s`).
  - `Own mod pins` passed on both triggers (`push` run `48201986730` `21s`, `pull_request` run `48201995287` `17s`).
- **Clean release build (`17e43db5`, detached `origin/main`):**
  - `CARGO_TREE_PURITY=OK` (`cargo tree -p chriz-bg-app -e normal,build,features --target x86_64-pc-windows-msvc --locked`).
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ASCII=0 UTF16LE=0`.
  - Signed with `%LOCALAPPDATA%\Chriz Easy BG Developer\signing\cebg-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key`: `1 passed` (`0.10s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`0.1.14` -> `0.1.15`): `1 passed` (`0.44s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against clean `%TEMP%\defender-scan-bg-20261209` copy; `AMProductVersion: 4.18.26100.4`, `AMEngineVersion: 1.1.26110.6`, `AntispywareSignatureVersion: 1.465.8.0`, RealTime + BehaviorMonitor `True`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 7 release assets and `alpha/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched `SHA256SUMS` byte-for-byte:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.BG_0.1.15_x64-setup.exe` | 7,333,341 | `2aeaa41bf87f8a242c3da843435150f31f2c1b251b0cd6e668662d3acf941a57` |
| `Chriz.Easy.BG_0.1.15_x64-setup.exe.sig` | 428 | `a759e33f87d557a0e1a214d4b4a9af7ba602093270e53686e9d92bba6c3f0fb0` |
| `latest.json` (`v0.1.15` & `alpha`) | 1,007 | `1583702f854d50b908b6c370e5d584d5e9fd4e2742dc1f736836742b01c88ffd` |
| `SHA256SUMS` | 538 | `b5dae5ce66a5b5de19c0dfd85838ed4f4f8945770e329643386fbd2e28e8da29` |
| `component-inventory.json` | 77,668 | `b07495d50ea074c821a72d8ef3e41c0cd784f162a9bf56f3fcb0f325fa91e3f3` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 892,416 | `93b4b007e5bc4925a32837a40003bdf7355c6c0384ae91f352b92d5b86de669c` |

Worktree `target/` directory was deleted after verification (`TARGET_EXISTS=False`).

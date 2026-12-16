# Package Acceptance — Chriz Easy BG 0.1.22 (Collection 0.1.18)

- **Date (UTC):** 2026-12-16
- **Source commit:** [`7c97491c6e34dd1d46dbf749c24314790b237002`](https://github.com/Chrizhermann/chriz-bg-collection/commit/7c97491c6e34dd1d46dbf749c24314790b237002) ([PR #222](https://github.com/Chrizhermann/chriz-bg-collection/pull/222))
- **Modpack source sync:** [`Chrizhermann/chriz-bg-modpack` PR #41](https://github.com/Chrizhermann/chriz-bg-modpack/pull/41) (`65cfc18`, component `708` `cbm_quality_of_life_options` on `main`; pinned release stays at `v0.2.0-alpha.32` until component `707` is ready)
- **Distribution release:** [`Chrizhermann/chriz-easy-bg` `v0.1.22`](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.22) (`Latest`)
- **Updater channel:** [`alpha/latest.json`](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) (`alpha` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #154](https://github.com/Chrizhermann/twitch-setup-chriz/pull/154) (`94b77a47104dc2117b30d3b3a5e06e9f5ebf8767`, `https://bg.chrizfader.org/collection`)
- **README sync:** [`40f8bf7`](https://github.com/Chrizhermann/chriz-easy-bg/commit/40f8bf7)

## Scope

- Synchronized release bundling **collection `0.1.18`** (`492 default components across 72 install runs and 58 mods` in **Chris's Recommended**):
  - **In-game Quality of Life (`M_CBMQOL.lua` v1.0.0, `Options -> EEex -> Quality of Life`):** Adds a live per-profile **Quality of Life** tab inside EEex Options saved in `Baldur.lua` (Out-of-Combat Movement Speed `Off/+50%/+100%/+150%` default `Off`, Out-of-Combat Casting Speed `Off/On` default `Off`, Affect Familiars & Summons default `On`, Fast Trap Detection default `On` live `15↔100` tick toggle, Unpaused Inventory `Off/In Combat Only/Always` default `Off`). Automatically installed on every new installation and available as an additive one-click patch/removal for existing installations via **Updates -> In-game Quality of Life**.
  - **Cleaner Tweaks Anthology selection (`0.1.18`):** Retires legacy install-time Tweaks Anthology out-of-combat movement/casting speed choices (`3340–3347`) from new installations so there is no overlap or conflict with the live EEex Quality of Life tab.
- Carries everything from [`0.1.21`](release-notes-0.1.21.md). See [release notes](release-notes-0.1.22.md).

## Pre-Release Verification & Purity

- **Repository & CI checks (`7c97491c`):**
  - GitHub Actions `Windows x64 checks and unsigned package` passed (`49821926234` / `49821909431`) and `Same newest release of our mods in every installer` passed (`49821927974` / `49821909739`); local `python -I tools/own_mod_pins.py check --release` -> `OK: no installer is out of step`.
  - Frontend `npm run check` (`580/580` tests incl. `ingame-qol` `3/3` and `iwd-flavor` `27/27`, TypeScript, BG & IWD Vite builds), Python suite (`566/566`, `5` skipped), `cargo fmt --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings` (BG & IWD), `generate-third-party-notices.py --check`, and live quiet-lab testing on **BG2:EE `2.7.3.0` + EEex `v1.3.1`** (`BuffBot-Dev`: UI strings, defaults, walking speed + Free Action + live `ORC01` enemy drop/recovery, OOC casting, Fast Traps `15↔100`, Unpaused Inventory `0/1/2`, zero audio leak) all passed.
- **Clean release build (`7c97491c`, detached `origin/main` after `cargo clean` on Seoul `ChrisDesktopY70`, `rustc 1.97.1`, `node v24.13.0`):**
  - `CARGO_TREE_PURITY=OK` (`cargo tree -p chriz-bg-app -e normal,build,features --target x86_64-pc-windows-msvc --locked` contains none of `test-documents`, `test-hooks`, `test-application-data`).
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ASCII=0 UTF16LE=0` in `chriz-bg-app.exe` (`29,318,656` bytes) and `Chriz Easy BG_0.1.22_x64-setup.exe` (`7,355,556` bytes).
  - Signed with `%LOCALAPPDATA%\Chriz Easy BG Developer\signing\cebg-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key`: `1 passed`.
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`0.1.21` -> `0.1.22`): `1 passed`.
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against unexcluded temporary copy of `Chriz.Easy.BG_0.1.22_x64-setup.exe`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 7 release assets and `alpha/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched byte-for-byte against `SHA256SUMS`:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.BG_0.1.22_x64-setup.exe` | 7,355,556 | `fa16b69f1147e9c860a66ea75737194e83c393db2bc75bddcf059786193af91f` |
| `Chriz.Easy.BG_0.1.22_x64-setup.exe.sig` | 428 | `ca0ad5a80a735db3395fd4c5cdf697443aab085fe4f538d53737a4bf1975d3f7` |
| `latest.json` (`v0.1.22` & `alpha`) | 1,302 | `01e223831638a4fb2229e1781d8ba2bfed8e4fd2a0c0bba267935a7d8af1ea84` |
| `SHA256SUMS` | 538 | `a0cb5a80eaf6b0bc22b3cd3077b46895c77747778d8014d22d1d98744dd4ad9e` |
| `component-inventory.json` | 78,047 | `f85863070f157f13cce5d82a3b5dba9a8233247ac599fb5c72a340c77d0c3638` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 909,907 | `246c0c8de00366fbc1fab39b99fad9ed2dab8a2f7fcb1fc94278293ba6b59c16` |

Temporary build and staging directories on Seoul (`target/` included) were deleted after verification.

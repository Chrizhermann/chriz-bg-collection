# Package Acceptance — Chriz Easy BG 0.1.26 (Collection 0.1.23)

- **Date (UTC):** 2026-12-28
- **Source commit:** [`98acce01`](https://github.com/Chrizhermann/chriz-bg-collection/commit/98acce01ce566d01082994e42f3fa593c0aed863) ([PR #238](https://github.com/Chrizhermann/chriz-bg-collection/pull/238))
- **Upstream mod releases:** [`Chrizhermann/chriz-bg-rebalance` `v0.8.20`](https://github.com/Chrizhermann/chriz-bg-rebalance/releases/tag/v0.8.20) (`803e5f5`, PR #36), [`Chrizhermann/chriz-bg-modpack` `v0.2.0-alpha.37`](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.37) (`724f0f8`, PR #47), [`Chrizhermann/chriz-iwd-party-dialog` `v0.2.0`](https://github.com/Chrizhermann/chriz-iwd-party-dialog/releases/tag/v0.2.0) (`239fb7d`, PR #1), & [`Chrizhermann/The-Artisan-s-Kitpack-Chriz-Balance-Patch` `v4.81a-dev.85928f9-chriz.9`](https://github.com/Chrizhermann/The-Artisan-s-Kitpack-Chriz-Balance-Patch/releases/tag/v4.81a-dev.85928f9-chriz.9) (`f2b1ded`, PR #23 & #24)
- **Distribution release:** [`Chrizhermann/chriz-easy-bg` `v0.1.26`](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.26) (`Latest`)
- **Updater channel:** [`alpha/latest.json`](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) (`alpha` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #158](https://github.com/Chrizhermann/twitch-setup-chriz/pull/158) (`f8519ce59c276ebd3df3b300586e347c86aa279a`, `https://bg.chrizfader.org/collection`)
- **README sync:** [`1162e3d`](https://github.com/Chrizhermann/chriz-easy-bg/commit/1162e3d1bafd7050bd8bc7d9cde471ade18e7cd3)

## Scope

- Synchronized release bundling **collection `0.1.23`** (`495 default components across 73 install runs and 59 mods` in **Chris's Recommended**):
  - **Expanded 15-Switch Live Challenge Mode Menu (`BG Rebalance v0.8.20` + `Chriz BG Modpack v0.2.0-alpha.37`):** Expands **Options -> EEex Options -> Challenge Mode** to 15 live switches by adding *Chapter XP Caps & XP Bank* (`650/652`, callback-lifetime-safe boolean flag), *Once-per-Spell Scribing XP* (`710`), *Store Vigilance & Fence Lock* (`701`), *Block Quick Loot in Combat* (`696`), and *Party Physical DR Cap* (`310`), adds a bilingual EN / DE purity confirmation modal (`CBRCHM_TAINT_CONFIRM`) before disabling any Core Purity rule on an active pure save (`Cancel` keeps the save pure), and wires live 2-way companion synchronization.
  - **Wave-1 Live EEex Gameplay & QoL Toggles (`BG Rebalance v0.8.20`):** Live toggles for *Party Physical DR Cap* (`310`, immediate pause-safe restore/re-cap across portraits `0..5`), *True Time Stop, Haste & Slow Clocks* (`360`, defers mid-Time-Stop changes until Time Stop ends), and *Personal Round Clock* (`361`, merged into a clean single-column **Chriz QoL** tab alongside *Summon Formations* without horizontal clipping).
  - **Artisan's Kitpack (`v4.81a-dev.85928f9-chriz.9`):** Fixes *Eldritch Knight* clone/image spellcasting in armour and restores the *Arcane Trickster* sorcerer backstab multiplier (`8004`: x2 at levels 1–9, x3 at 10–17, x4 from level 18 regardless of install order alongside the Mage/Thief kit).
- Carries everything from [`0.1.25`](release-notes-0.1.25.md). See [release notes](release-notes-0.1.26.md).

## Pre-Release Verification & Purity

- **Repository & CI checks (`98acce01`):**
  - GitHub Actions `Windows x64 checks and unsigned package` passed (`52149958098` / `52149962592`) and `Same newest release of our mods in every installer` passed (`52149958095` / `52149962596`); local `own_mod_pins.py check --base origin/main --release` -> `OK: no installer is out of step`.
  - Frontend `npm.cmd run check` (`47` files, `580` tests, `vite build`), Python suite (`591/591 OK (skipped=3)`), `THIRD_PARTY_NOTICES.md` `--check`, `cargo fmt --all -- --check`, `cargo test --locked --workspace --no-fail-fast`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, offline mod test suites (`BG Rebalance` `1,040 passed`, `Modpack` `517 passed` + `sync_campaign_xp.py --check`, `Artisan's Kitpack` `159 passed`), and live quiet-lab acceptance on **BG2:EE `2.7.3.0` + EEex `v1.3.1`** (`BG2_LIVE_ACCEPTANCE=PASS`, all 8 EEex runtime modules coexisting with zero errors, visual tab screenshots, pause-safe `90% <-> 100%` DR cap restore/re-cap, live 2-way companion sync, clean `0x00000000` exit) all passed.
- **Clean release build (`98acce01`, detached `origin/main` after `cargo clean`):**
  - `CARGO_TREE_CLEAN` (`cargo tree -p chriz-bg-app -e normal,build,features --target x86_64-pc-windows-msvc --locked` contains none of `test-documents`, `test-hooks`, `test-application-data`).
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ASCII=0 UTF16LE=0` in `chriz-bg-app.exe` (`29,318,656` bytes) and `Chriz Easy BG_0.1.26_x64-setup.exe` (`7,366,356` bytes).
  - Signed with `%LOCALAPPDATA%\Chriz Easy BG Developer\signing\cebg-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key`: `1 passed` (`0.09s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`0.1.25` -> `0.1.26`): `1 passed` (`0.43s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against temporary copies of both `chriz-bg-app.exe` and `Chriz Easy BG_0.1.26_x64-setup.exe`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 7 release assets and `alpha/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched byte-for-byte against `SHA256SUMS`:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.BG_0.1.26_x64-setup.exe` | 7,366,356 | `373acbe2e570bf7e296e8c0647496402a34666329f7ecaf8690551cbcc03171f` |
| `Chriz.Easy.BG_0.1.26_x64-setup.exe.sig` | 428 | `c3cdbcde8cfe90d1f69c73df5b3c14f5f0034c6bf10efc6ec0f4ea948e1bc64b` |
| `latest.json` (`v0.1.26` & `alpha`) | 1,246 | `d042d2a05ba682272ff97ab0023f76fdf3bf336786962add48cafdc80cb6b799` |
| `SHA256SUMS` | 538 | `39751d9918d38fcca7da6d6e7a1e6ac20f95f28ac614d9f029ab0a85ca2ee73d` |
| `component-inventory.json` | 78,769 | `302dcd0513f1d08f420ba9c65e7a8bfed6dbe99d737a1c875ab14f0497f09320` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 909,907 | `dfdd91408ea7563192d3225b2af065f2755c5fa87be5d0a98c5deccba61106f3` |

Temporary build and staging directories (`target/` included) were deleted after verification.

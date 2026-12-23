# Package Acceptance — Chriz Easy BG 0.1.25 (Collection 0.1.22)

- **Date (UTC):** 2026-12-23
- **Source commit:** [`e3e889e5`](https://github.com/Chrizhermann/chriz-bg-collection/commit/e3e889e5) ([PR #234](https://github.com/Chrizhermann/chriz-bg-collection/pull/234))
- **Upstream mod releases:** [`Chrizhermann/chriz-bg-rebalance` `v0.8.19`](https://github.com/Chrizhermann/chriz-bg-rebalance/releases/tag/v0.8.19) (`43eb805`, PR #34) & [`Chrizhermann/chriz-summon-formations` `v0.1.0`](https://github.com/Chrizhermann/chriz-summon-formations/releases/tag/v0.1.0) (`73ad4ab`, pinned via [PR #231](https://github.com/Chrizhermann/chriz-bg-collection/pull/231) `27f0cdb1`)
- **Distribution release:** [`Chrizhermann/chriz-easy-bg` `v0.1.25`](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.25) (`Latest`)
- **Updater channel:** [`alpha/latest.json`](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) (`alpha` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #157](https://github.com/Chrizhermann/twitch-setup-chriz/pull/157) (`1f8d3696d797f8ada9a802b1178be7c5baa58dbb`, `https://bg.chrizfader.org/collection`)
- **README sync:** [`0aba8e0`](https://github.com/Chrizhermann/chriz-easy-bg/commit/0aba8e0d0e55d255896dd082dbedb82a5b8d29e3)

## Scope

- Synchronized release bundling **collection `0.1.22`** (`495 default components across 73 install runs and 59 mods` in **Chris's Recommended**; standing `v1.x` Campaign Item Randomiser hold refreshed to `v1.1.2`):
  - **Wand Rebalance (`225`) double-cast & ability fixes (`chriz-bg-rebalance` `v0.8.19`):** Clears stale ITM ability projectiles (`+0x2A` -> `1` None) across all 16 `op146`/`op148`-converted combat wands to eliminate instant pre-cast double-projectiles; zeroes wrapper `power` and `resist_dispel` so *Spell Deflection* and *Spell Turning* interact strictly with the real cast spell; switches *Wand of Frost* (`WAND06`) to point-targeted `op148` -> `CBRWN06.SPL` (`CONECOLD`, Mirror Image bypass); resolves *Monster Summoning I–IV* dynamically via `SPELL.IDS`; fixes *Lesser Wand of Paralyzation* (`CBRWN04P.SPL`) humanoid targeting; wraps bespoke direct-effect wands (`WAND18`, `IRENBRCH`, `IRENPRCE`, `BDWAND01`, `OHNWAND1`) into real timed spells; and restores helper visuals & icons while preserving fixed per-wand caster levels (CL 5–9).
  - **Smart Summon Formations (`chriz-summon-formations` `v0.1.0`, Default, requires EEex — carried from unpublished `0.1.21`):** UI-independent Vanguard & Protective Ring summon formation engine, familiar/clone rear protection, role-based sorting, 6-slot movement unclamp, 1-key mode cycle (`Left Alt+S`), and optional experimental Find Traps auto-pause toggle.
- Carries everything from [`0.1.24`](release-notes-0.1.24.md). See [release notes](release-notes-0.1.25.md).

## Pre-Release Verification & Purity

- **Repository & CI checks (`e3e889e5`):**
  - GitHub Actions `Windows x64 checks and unsigned package` passed (`51356541662` / `51356554568`) and `Same newest release of our mods in every installer` passed (`51356541370` / `51356554675`); local `own_mod_pins.py check --release` -> `OK: no installer is out of step`.
  - Frontend `npm.cmd run check` (`47` files, `580` tests, `vite build`), Python suite (`585/585 OK (skipped=1)`), `cargo fmt --all -- --check`, `cargo test --locked --workspace`, IWD flavor `cargo test --locked -p chriz-bg-app`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, and live quiet-lab verification of `BG Rebalance v0.8.19` on **BG2:EE `2.7.3.0` + EEex `v1.3.1`** (`34/34` offline WeiDU/Lupa tests + live in-game verification across all wand archetypes, fixed CL 5 on Level-1 and Level-18 casters, Spell Deflection/Turning/Minor Globe, Frost cone damage, Lesser Paralyzation hold, Monster Summoning I, Flame Strike VFX, and bespoke direct-wand timing) all passed.
- **Clean release build (`e3e889e5`, detached `origin/main` after `cargo clean`):**
  - `CARGO_TREE_CLEAN` (`cargo tree -p chriz-bg-app -e normal,build,features --target x86_64-pc-windows-msvc --locked` contains none of `test-documents`, `test-hooks`, `test-application-data`).
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ASCII=0 UTF16LE=0` in `chriz-bg-app.exe` (`29,318,656` bytes) and `Chriz Easy BG_0.1.25_x64-setup.exe` (`7,370,009` bytes).
  - Signed with `%LOCALAPPDATA%\Chriz Easy BG Developer\signing\cebg-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key`: `1 passed` (`0.09s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`0.1.24` -> `0.1.25`): `1 passed` (`0.40s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against temporary copies of both `chriz-bg-app.exe` and `Chriz Easy BG_0.1.25_x64-setup.exe`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 7 release assets and `alpha/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched byte-for-byte against `SHA256SUMS`:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.BG_0.1.25_x64-setup.exe` | 7,370,009 | `1765503cf97834ae35f6980e2eb14d6fa0566da77f58f59cc8df5c1c81856ee3` |
| `Chriz.Easy.BG_0.1.25_x64-setup.exe.sig` | 428 | `dd1fde208079f0449ff23fd10eac95f1bffbf04cfe0e41140536a706f9cb781d` |
| `latest.json` (`v0.1.25` & `alpha`) | 1,089 | `31400c085960dfc85e25b2fd51f5bc4887be117b8c2d04a8d2d45346d93d6bba` |
| `SHA256SUMS` | 538 | `69860fc0b70a7a2722b9e6790677c894babe68ccd861f6b1179caa8d53c46662` |
| `component-inventory.json` | 78,769 | `405f8d02e0c093bda68b01cc6dc6b07959bd8f4c6bbe7052673d73158400fd32` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 909,907 | `bcd3f610d1fd8e437a4acacefdf4c9d6f26a4aa333a7addddd1546858e179b21` |

Temporary build and staging directories (`target/` included) were deleted after verification.

# Package Acceptance — Chriz Easy BG 0.1.24 (Collection 0.1.20)

- **Date (UTC):** 2026-12-20
- **Source commit:** [`80386c53`](https://github.com/Chrizhermann/chriz-bg-collection/commit/80386c53) ([PR #229](https://github.com/Chrizhermann/chriz-bg-collection/pull/229))
- **Modpack releases:** [`Chrizhermann/chriz-bg-modpack` `v0.2.0-alpha.35`](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.35) (`c1d8137`, PR #44) & [`v0.2.0-alpha.36`](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.36) (`6dcc985`, PR #45, pinned via [PR #227](https://github.com/Chrizhermann/chriz-bg-collection/pull/227) `f2682814`)
- **Distribution release:** [`Chrizhermann/chriz-easy-bg` `v0.1.24`](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.24) (`Latest`)
- **Updater channel:** [`alpha/latest.json`](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) (`alpha` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #155](https://github.com/Chrizhermann/twitch-setup-chriz/pull/155) (`5c03efe6d1178b82c8b9d629d9147b80ba922ab5`, `https://bg.chrizfader.org/{collection,challenge}`)
- **README sync:** [`17b3bcd`](https://github.com/Chrizhermann/chriz-easy-bg/commit/17b3bcdde866aa103d0219f2083cc0ab58d2bb27)

## Scope

- Synchronized release bundling **collection `0.1.20`** (`494 default components across 72 install runs and 58 mods` in **Chris's Recommended**):
  - **Once-per-spell scribing XP (`chriz-bg-modpack` component `710`, Optional Challenge Mode member, requires EEex):** Prevents a single character from earning spell-learning XP (`opcode 147`) more than once for the same spell (blocking learn → erase → re-learn loops and duplicate grants while persisting across saves, `LeaveParty()` / `JoinParty()`, and respawned `.CRE` copies sharing the same Death Variable). Re-learning spells into the spellbook still works, and other party members keep their own first-time XP.
  - **Store & Fence 6-tier immersive word readout (`701`):** Switches the default `STORE_CHOOSER` display to a 6-tier immersive word readout, adds the live `Show Exact Steal Numbers` toggle (`+Alert`) under `EEex Options -> Store & Fence`, and auto-hides steal badges for characters without active `Pick Pockets`.
  - **Container QoL (`709`, Default, requires EEex):** Adds `Store All`, party-wide Lore auto-identify, Spell/Scroll `Identify`, `Learnable` scroll tinting with direct arcane `Write Magic`, and out-of-combat potion/tome use inside party-owned bags.
  - **Safana: Bard - Abettor of Mask (`226`, Default in curated BG) & returning companion SoA join-XP fixes (`189`, `199`, `239`):** Converts joinable Safana templates to Bard / Abettor of Mask (requiring `mod:safana` and `Bardic Wonders 1004`), resets `BD_JOINXP` on SoA arrival, and discovers `SAFANA2.BCS` from SoA area scripts.
- Carries everything from [`0.1.22`](release-notes-0.1.22.md). See [release notes](release-notes-0.1.24.md).

## Pre-Release Verification & Purity

- **Repository & CI checks (`80386c53`):**
  - GitHub Actions `Windows x64 checks and unsigned package` passed (`50519042342` / `50519046333`) and `Same newest release of our mods in every installer` passed (`50519042362` / `50519046284`); local `own_mod_pins.py check --release` -> `OK: no installer is out of step`.
  - Frontend `npm.cmd run check` (`47` files, `580` tests, `vite build`), Python suite (incl. Commit 2 acceptance re-verify `40/40`), `cargo fmt --all -- --check`, `cargo test --locked --workspace`, IWD flavor `cargo test --locked -p chriz-bg-app`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, and live quiet-lab verification on **BG2:EE `2.7.3.0` + EEex `v1.3.1`** (2-phase cold-restart save/load, erase & re-learn, `LeaveParty()`/`JoinParty()`, respawned `EDWIN11` `.CRE` sharing DV `"Edwin"`, and distinct companion `nalia` first-time XP) all passed.
- **Clean release build (`80386c53`, detached `origin/main` after `cargo clean`):**
  - `CARGO_TREE_CLEAN` (`cargo tree -p chriz-bg-app -e normal,build,features --target x86_64-pc-windows-msvc --locked` contains none of `test-documents`, `test-hooks`, `test-application-data`).
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ASCII=0 UTF16LE=0` in `chriz-bg-app.exe` (`29,318,144` bytes) and `Chriz Easy BG_0.1.24_x64-setup.exe` (`7,367,172` bytes).
  - Signed with `%LOCALAPPDATA%\Chriz Easy BG Developer\signing\cebg-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key`: `1 passed` (`0.09s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`0.1.22` -> `0.1.24`): `1 passed` (`0.40s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against unexcluded temporary copies of both `chriz-bg-app.exe` and `Chriz Easy BG_0.1.24_x64-setup.exe`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 7 release assets and `alpha/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched byte-for-byte against `SHA256SUMS`:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.BG_0.1.24_x64-setup.exe` | 7,367,172 | `c104326032af3c159a93d9b92e4359d50cab1139318f84f34e412a9e3c089b10` |
| `Chriz.Easy.BG_0.1.24_x64-setup.exe.sig` | 428 | `32284c6f32b531fd1224fd0d5e91dcb2da58ee213caf5ee970d577b854980a2d` |
| `latest.json` (`v0.1.24` & `alpha`) | 1,105 | `92d0dfb80fe902dd4770f0a6772b76102ee618e7169b2d2dfc8a3ba1e531cf25` |
| `SHA256SUMS` | 538 | `9ba56fdaebc620f5db69ef099622ecc5af1516c11f89ff0d27f744680ce627d8` |
| `component-inventory.json` | 78,338 | `81eae41e7a5a4c7995678e4bf9e9d20ef91905cec08494d76c2808b577846040` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 892,416 | `9a023962aa022a7117f22f556cfd38746aa9faea05fa74ffa662ba947feb4d54` |

Temporary build and staging directories (`target/` included) were deleted after verification.

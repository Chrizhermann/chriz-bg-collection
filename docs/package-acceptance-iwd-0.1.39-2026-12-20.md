# Package Acceptance — Chriz Easy IWD 0.1.39 (Collection 0.1.46)

- **Date (UTC):** 2026-12-20
- **Source commit:** [`80386c53`](https://github.com/Chrizhermann/chriz-bg-collection/commit/80386c53) ([PR #229](https://github.com/Chrizhermann/chriz-bg-collection/pull/229))
- **Modpack releases:** [`Chrizhermann/chriz-bg-modpack` `v0.2.0-alpha.35`](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.35) (`c1d8137`, PR #44) & [`v0.2.0-alpha.36`](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.36) (`6dcc985`, PR #45, pinned via [PR #227](https://github.com/Chrizhermann/chriz-bg-collection/pull/227) `f2682814`)
- **Distribution release:** [`Chrizhermann/chriz-easy-iwd` `v0.1.39`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.39) (`Latest`)
- **Updater channel:** [`updates/latest.json`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json) (`updates` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #155](https://github.com/Chrizhermann/twitch-setup-chriz/pull/155) (`5c03efe6d1178b82c8b9d629d9147b80ba922ab5`, `https://bg.chrizfader.org/iwd`)
- **README sync:** [`f20936a`](https://github.com/Chrizhermann/chriz-easy-iwd/commit/f20936ad6f585aa649c9aac143339b7f8994b97e)

## Scope

- Synchronized release bundling **collection `0.1.46`** (`159 default components across 38 install runs and 37 mods`, **18 recruitable companions** in **Chris's Recommended**; hotpatch base `iwd-0.1.46` content SHA-256 `88aaaa75051f50f843e37511495f014d3bcc896f12ca7e8f38e77ccdf8175f7e`):
  - **Once-per-spell scribing XP (`chriz-bg-modpack` component `710`, Optional, off by default, requires EEex):** Prevents a single character from earning spell-learning XP (`opcode 147`) more than once for the same spell (blocking learn → erase → re-learn loops and duplicate grants while persisting across saves, `LeaveParty()` / `JoinParty()`, and respawned `.CRE` copies sharing the same Death Variable). Re-learning spells into the spellbook still works, and other party members keep their own first-time XP.
  - **Store & Fence 6-tier immersive word readout (`701`):** Switches the default `STORE_CHOOSER` display to a 6-tier immersive word readout, adds the live `Show Exact Steal Numbers` toggle (`+Alert`) under `EEex Options -> Store & Fence`, and auto-hides steal badges for characters without active `Pick Pockets`.
  - **Container QoL (`709`, Default, requires EEex):** Adds `Store All`, party-wide Lore auto-identify, Spell/Scroll `Identify`, `Learnable` scroll tinting with direct arcane `Write Magic`, and out-of-combat potion/tome use inside party-owned bags.
- Carries everything from [`0.1.37`](release-notes-iwd-0.1.37.md). See [release notes](release-notes-iwd-0.1.39.md).

## Pre-Release Verification & Purity

- **Repository & CI checks (`80386c53`):**
  - GitHub Actions `Windows x64 checks and unsigned package` passed (`50519042342` / `50519046333`) and `Same newest release of our mods in every installer` passed (`50519042362` / `50519046284`); local `own_mod_pins.py check --release` -> `OK: no installer is out of step`.
  - Frontend `npm.cmd run check` (`47` files, `580` tests, `vite build`), IWD flavor `cargo test --locked -p chriz-bg-app`, `chriz-bg-engine` (`production_recipe_iwd` `27/27`, `hotpatch::catalog` passed), `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, and Python verification passed.
- **Clean release build (`80386c53`, detached `origin/main` with `tauri.iwd.conf.json` after `cargo clean`):**
  - `CARGO_TREE_CLEAN` (`cargo tree -p chriz-bg-app -e normal,build,features --target x86_64-pc-windows-msvc --locked` contains none of `test-documents`, `test-hooks`, `test-application-data`).
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ASCII=0 UTF16LE=0` in `chriz-easy-iwd.exe` (`29,167,104` bytes) and `Chriz Easy IWD_0.1.39_x64-setup.exe` (`7,262,283` bytes).
  - Signed with `%LOCALAPPDATA%\Chriz Easy IWD Developer\signing\chriz-easy-iwd-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key` (`TAURI_CONFIG=tauri.iwd.conf.json`): `1 passed` (`0.09s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`TAURI_CONFIG=tauri.iwd.conf.json`, `0.1.37` -> `0.1.39`): `1 passed` (`0.41s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against unexcluded temporary copies of both `chriz-easy-iwd.exe` and `Chriz Easy IWD_0.1.39_x64-setup.exe`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 6 release assets and `updates/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched byte-for-byte against `SHA256SUMS`:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.IWD_0.1.39_x64-setup.exe` | 7,262,283 | `8e7d8082de37b5a6f7a8214e1878d7a2f748c664ea3f3267540724b20502bcee` |
| `Chriz.Easy.IWD_0.1.39_x64-setup.exe.sig` | 428 | `5ba7ac6fdbb1f480548dffaa9fbf8b67309d37c6ce2dd6d9c072d68719ffc14b` |
| `latest.json` (`v0.1.39` & `updates`) | 1,024 | `f58ee73a3ace1ba7e37ccf2c7be196b638df1aa574f99265d35a17f582834402` |
| `SHA256SUMS` | 449 | `fd13562f96ae855179abf8d0cfaf55e3b59dc30a90fba604d1fc2b231a2131a7` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 892,416 | `9a023962aa022a7117f22f556cfd38746aa9faea05fa74ffa662ba947feb4d54` |

Temporary build and staging directories (`target/` included) were deleted after verification.

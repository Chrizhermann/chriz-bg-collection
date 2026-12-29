# Package Acceptance — Chriz Easy BG 0.1.32 (Collection 0.1.28)

- **Date (UTC):** 2026-12-29
- **Source commit:** [`2b22296f`](https://github.com/Chrizhermann/chriz-bg-collection/commit/2b22296f1f009c0c27c965b2a918362f573432ab) ([PR #251](https://github.com/Chrizhermann/chriz-bg-collection/pull/251): [`ec4256db`](https://github.com/Chrizhermann/chriz-bg-collection/commit/ec4256db250f47990215cbd8c27f29336ecdd602) + [`a71f3efe`](https://github.com/Chrizhermann/chriz-bg-collection/commit/a71f3efe))
- **Distribution release:** [`Chrizhermann/chriz-easy-bg` `v0.1.32`](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.32) (`Latest`)
- **Updater channel:** [`alpha/latest.json`](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) (`alpha` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #164](https://github.com/Chrizhermann/twitch-setup-chriz/pull/164) (`56f912c3de7f98e56b9c9e7630d3e90527bcfc3b`, `https://bg.chrizfader.org/collection`, `https://bg.chrizfader.org/buffbot`)
- **README sync:** [`91d8704`](https://github.com/Chrizhermann/chriz-easy-bg/commit/91d8704b6bb18844090dc0be781b2e2f93aaf333)

## Scope

- Synchronized **BuffBot `v1.18.1`** pin (`Chrizhermann/bg-eeex-buffbot` [`v1.18.1`](https://github.com/Chrizhermann/bg-eeex-buffbot/releases/tag/v1.18.1), `782b6931`, `buffbot-v1.18.1.zip`, SHA-256 `f4c683335e6b0ef8faba46f1a7b35c663ecca596a1385fc6b70bc096a228619d`) bundling **collection `0.1.28`** (supersedes `0.1.27`, `501 default components across 75 install runs and 59 mods` in **Chris's Recommended**):
  - Discovers CRE-baked innate abilities and spells stored directly in `m_memorizedSpells*` without a matching `m_knownSpells*` entry (such as Dusk NPC's *Infused Valor* `P_SP1D` and *Heroic Defense* `P_SP2D`), retains them at `count = 0`, and adds a castable `GetQuickButtons` SPL fallback.
  - Components `[1, 0]`, run order, defaults, and `v10` save schema remain unchanged. Existing installations can update BuffBot in place via **Updates -> Update BuffBot**.
- Carries everything from [`0.1.31`](release-notes-0.1.31.md). See [release notes](release-notes-0.1.32.md).

## Pre-Release Verification & Purity

- **Repository & CI checks (`2b22296f` / PR #251):**
  - GitHub Actions `Own mod pins` (`52502927678`, `52502952293`) and `Windows source checks` (`52502927807`, `52502952231`) all passed; local `own_mod_pins.py check --release` -> `17/17` newest, `0` holds (`OK: no installer is out of step.`).
  - Frontend BG (`590/590`) & IWD (`41/41`), Rust workspace tests + `cargo fmt` + `clippy -D warnings` (BG + IWD), Python `tools/tests` (`609/609 OK`, `skipped=3`), `docs/pin-list-2.7.md`, and `THIRD_PARTY_NOTICES.md` verification all passed.
- **Clean release build (`2b22296f`, detached `origin/main`):**
  - `cargo tree -p chriz-bg-app -e normal,build,features --target x86_64-pc-windows-msvc --locked` contains none of `test-documents`, `test-hooks`, `test-application-data`.
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ascii=0 utf16le=0` in `chriz-bg-app.exe` (`29,758,464` bytes) and `Chriz.Easy.BG_0.1.32_x64-setup.exe` (`7,440,445` bytes).
  - Signed with `%LOCALAPPDATA%\Chriz Easy BG Developer\signing\cebg-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key`: `1 passed` (`0.09s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`0.1.31` -> `0.1.32`): `1 passed` (`0.41s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against non-excluded temporary copies of both `chriz-bg-app.exe` and `Chriz.Easy.BG_0.1.32_x64-setup.exe`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 7 release assets and `alpha/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched byte-for-byte against `SHA256SUMS`:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.BG_0.1.32_x64-setup.exe` | 7,440,445 | `a5b60ca88ef45da985da2d3dad7605f06adf0e1a1a99e50d5334af1843636658` |
| `Chriz.Easy.BG_0.1.32_x64-setup.exe.sig` | 428 | `dc60960dec9efc3165c027bffe0d6c22cff2ccc4ac0bfaba46b57f1526147605` |
| `latest.json` (`v0.1.32` & `alpha`) | 1,093 | `2346bb0e491e051f6befe83bb2b151308d35f9016c8dd085914e6db225df71de` |
| `SHA256SUMS` | 538 | published alongside the 6 hashed assets |
| `component-inventory.json` | 80,377 | `fcbf79d1d17a9064942edb3ed08f2efa583466b46a6068c5de90186dc90257d3` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 909,907 | `2b0578715a7aef29091c6660cf2f1c3fa4361d54f79ee853004c2c837412ade6` |

Temporary build, staging, and worktree directories (`target/` included) were deleted after verification.

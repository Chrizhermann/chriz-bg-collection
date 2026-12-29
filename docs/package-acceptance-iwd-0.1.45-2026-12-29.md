# Package Acceptance — Chriz Easy IWD 0.1.45 (Collection 0.1.52)

- **Date (UTC):** 2026-12-29
- **Source commit:** [`2b22296f`](https://github.com/Chrizhermann/chriz-bg-collection/commit/2b22296f1f009c0c27c965b2a918362f573432ab) ([PR #251](https://github.com/Chrizhermann/chriz-bg-collection/pull/251): [`ec4256db`](https://github.com/Chrizhermann/chriz-bg-collection/commit/ec4256db250f47990215cbd8c27f29336ecdd602) + [`a71f3efe`](https://github.com/Chrizhermann/chriz-bg-collection/commit/a71f3efe))
- **Distribution release:** [`Chrizhermann/chriz-easy-iwd` `v0.1.45`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.45) (`Latest`)
- **Updater channel:** [`updates/latest.json`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json) (`updates` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #164](https://github.com/Chrizhermann/twitch-setup-chriz/pull/164) (`56f912c3de7f98e56b9c9e7630d3e90527bcfc3b`, `https://bg.chrizfader.org/iwd`, `https://bg.chrizfader.org/buffbot`)
- **README sync:** [`5dc9fda`](https://github.com/Chrizhermann/chriz-easy-iwd/commit/5dc9fda0f3059f2c2ee9edf3a1701e2a7560350a)

## Scope

- Synchronized **BuffBot `v1.18.1`** pin (`Chrizhermann/bg-eeex-buffbot` [`v1.18.1`](https://github.com/Chrizhermann/bg-eeex-buffbot/releases/tag/v1.18.1), `782b6931`, `buffbot-v1.18.1.zip`, SHA-256 `f4c683335e6b0ef8faba46f1a7b35c663ecca596a1385fc6b70bc096a228619d`) bundling **collection `0.1.52`** (supersedes `0.1.51`, `160 default components across 39 install runs and 38 mods`, **18 recruitable companions** in **Chris's Recommended**; new hotpatch base `iwd-0.1.52`, content digest `69ad1ba46235ac83d149bf29039b982a65cafa6bff071f780cbb753b152ea852`):
  - Discovers CRE-baked innate abilities and spells stored directly in `m_memorizedSpells*` without a matching `m_knownSpells*` entry, retains them at `count = 0`, and adds a castable `GetQuickButtons` SPL fallback.
  - Components `[1, 0]`, run order, defaults, and `v10` save schema remain unchanged. Existing installations can update BuffBot in place via **Updates -> Update BuffBot**.
- Carries everything from [`0.1.44`](release-notes-iwd-0.1.44.md). See [release notes](release-notes-iwd-0.1.45.md).

## Pre-Release Verification & Purity

- **Repository & CI checks (`2b22296f` / PR #251):**
  - GitHub Actions `Own mod pins` (`52502927678`, `52502952293`) and `Windows source checks` (`52502927807`, `52502952231`) all passed; local `own_mod_pins.py check --release` -> `17/17` newest, `0` holds (`OK: no installer is out of step.`).
  - Frontend IWD checks (`41/41`) & `vite build --mode iwd`, IWD `clippy -D warnings`, Rust workspace tests, and Python `tools/tests` (`609/609 OK`, `skipped=3`) all passed.
- **Clean release build (`2b22296f`, detached `origin/main` with `tauri.iwd.conf.json`):**
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ascii=0 utf16le=0` in `chriz-easy-iwd.exe` (`29,710,848` bytes) and `Chriz.Easy.IWD_0.1.45_x64-setup.exe` (`7,355,401` bytes).
  - Signed with `%LOCALAPPDATA%\Chriz Easy IWD Developer\signing\chriz-easy-iwd-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key` (`TAURI_CONFIG=tauri.iwd.conf.json`): `1 passed` (`0.09s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`TAURI_CONFIG=tauri.iwd.conf.json`, `0.1.44` -> `0.1.45`): `1 passed` (`0.42s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against non-excluded temporary copies of both `chriz-easy-iwd.exe` and `Chriz.Easy.IWD_0.1.45_x64-setup.exe`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 6 release assets and `updates/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched byte-for-byte against `SHA256SUMS`:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.IWD_0.1.45_x64-setup.exe` | 7,355,401 | `bf3ce13daeaa7b79a8b583140caeb01d400f8632742f1a07b506e9d5b28717b3` |
| `Chriz.Easy.IWD_0.1.45_x64-setup.exe.sig` | 428 | `98ce8e2c5c450e1227e0fdc476c5e0430a287584afda569d2fa0341bed006b5c` |
| `latest.json` (`v0.1.45` & `updates`) | 1,046 | `533731920504be9819587afb6aecaecb0f1e02dd97741876f3dbfaf0d40144f2` |
| `SHA256SUMS` | 449 | published alongside the 5 hashed assets |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 909,907 | `2b0578715a7aef29091c6660cf2f1c3fa4361d54f79ee853004c2c837412ade6` |

Temporary build, staging, and worktree directories (`target/` included) were deleted after verification.

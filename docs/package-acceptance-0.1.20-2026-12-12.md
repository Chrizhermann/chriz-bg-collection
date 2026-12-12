# Package Acceptance — Chriz Easy BG 0.1.20 (Collection 0.1.16)

- **Date (UTC):** 2026-12-12
- **Source commit:** [`a839dd070820357ee5235b61706074bc826fca58`](https://github.com/Chrizhermann/chriz-bg-collection/commit/a839dd070820357ee5235b61706074bc826fca58) ([PR #216](https://github.com/Chrizhermann/chriz-bg-collection/pull/216) `b4655d21` + `fc6a377e`)
- **Distribution release:** [`Chrizhermann/chriz-easy-bg` `v0.1.20`](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.20) (`Latest`)
- **Updater channel:** [`alpha/latest.json`](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) (`alpha` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #149](https://github.com/Chrizhermann/twitch-setup-chriz/pull/149) (`525b57819ada6d5d4a45d266d6e8c2f695e66bed`, `https://bg.chrizfader.org/collection`)
- **README sync:** [`644de3bb`](https://github.com/Chrizhermann/chriz-easy-bg/commit/644de3bb04a1e207fca85a74d775e9a55603da23)

## Scope

- Synchronized release bundling **collection `0.1.16`** (`492 default components across 72 install runs and 58 mods` in **Chris's Recommended**), pinning **`BG Rebalance` `v0.8.17`**:
  - **Component `304` (new default non-EEex component right after `303`):** Isolates AoE and Scorcher ranged on-hit riders (`op146` subspell indirection) across vanilla/EE and Jan blast ammo (`FRAG01`/`SECRET03`, `FLAM01`/`SECRET04`) so shooter on-hit effects no longer spread across splash targets.
  - **Component `371` reworked (`Arrows of Detonation`, Option A):** Single-target non-magical arrow delivery triggering a 12-ft `3d6` Fire subspell only on a real hit (Save vs. Breath for half, Spell Power `3` blocked by *Minor Globe of Invulnerability*, keeping shooter on-hit riders such as Assassin *Poison Weapon* single-target), scarce at `400 gp` across limited stores, capped chests (`5`), elite archers (`1–2` droppable), and rare high-tier treasure.
- Carries everything from [`0.1.19`](release-notes-0.1.19.md). See [release notes](release-notes-0.1.20.md).

## Pre-Release CI & Purity Verification

- **GitHub Actions (PR #216):**
  - `Own mod pins` passed on both triggers (`48825193684`, `48825180648`, `16s`).
  - `Windows source checks` passed on both triggers (`48825193672` `23m06s`, `48825180530` `29m46s`).
- **Clean release build (`a839dd07`, detached `origin/main`):**
  - `CARGO_TREE_PURITY=OK` (`cargo tree -p chriz-bg-app -e normal,build,features --target x86_64-pc-windows-msvc --locked` contains none of `test-documents`, `test-hooks`, `test-application-data`).
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ASCII=0 UTF16LE=0` in `chriz-bg-app.exe` and `Chriz Easy BG_0.1.20_x64-setup.exe`.
  - Signed with `%LOCALAPPDATA%\Chriz Easy BG Developer\signing\cebg-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key`: `1 passed` (`0.09s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`0.1.19` -> `0.1.20`): `1 passed` (`0.41s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against unexcluded temporary copy of `Chriz.Easy.BG_0.1.20_x64-setup.exe`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 7 release assets and `alpha/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched byte-for-byte against `SHA256SUMS`:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.BG_0.1.20_x64-setup.exe` | 7,335,938 | `a7d828dd188a0fc4726b739d9985e38f8d89f3f9a050a14b700a8ca0bd1c1873` |
| `Chriz.Easy.BG_0.1.20_x64-setup.exe.sig` | 428 | `90d273b4b316e4d1a5ae9ba1b31134a23dd3ba969f5b825ffc14aca8b17478b9` |
| `latest.json` (`v0.1.20` & `alpha`) | 1,018 | `48fe11220a83d0d3df9d0e15e88ba3ff72e9086789947f0f5e963f76895a58c7` |
| `SHA256SUMS` | 538 | — |
| `component-inventory.json` | 78,047 | `4fd40429a10905ae55edc7286f594d5f4f3708affba8a9dd0956a6f0e895354d` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 909,907 | `24c1de30ed2cf9529082097d28304c53e3c57720032b1a5fbafbef0161d06e84` |

Worktree `target/` directory was deleted after verification.

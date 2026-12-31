# Package acceptance — Chriz Easy BG 0.1.36 (collection 0.1.31)

Verified on 2026-12-31 from detached `origin/main` at [b537bbdd](https://github.com/Chrizhermann/chriz-bg-collection/commit/b537bbdd588de528906a37aaaade777b12c6a2c5) after [PR #260](https://github.com/Chrizhermann/chriz-bg-collection/pull/260) (`8ca6a9a1` + `74d92011`). See the [release notes](release-notes-0.1.36.md).

- [Versioned release v0.1.36](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.36) is marked Latest. The [alpha feed](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) serves its exact `latest.json`.
- The [distribution README](https://github.com/Chrizhermann/chriz-easy-bg/commit/749fbe57ed04d2cbff46b4e1d674e9d8862c26cf) lists the new version and setup checksum.
- [Site PR #174](https://github.com/Chrizhermann/twitch-setup-chriz/pull/174) merged at [e5786170](https://github.com/Chrizhermann/twitch-setup-chriz/commit/e5786170e0cab6b05fc136777275cbfacfe54a68). All 188 site tests, the static build, and both CI jobs passed. The deployed [download page](https://bg.chrizfader.org/collection) and `site-content.json` were verified live after deployment with matching URL, size label, and SHA-256.

## Scope

The recommended BG installation keeps 501 components across 75 runs and 59 mods. [Chriz BG Modpack v0.2.0-alpha.40](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.40) (`789ecf3`) fixes the Campaign XP Banking (`650`/`652`) Dual Class preview abort by reading `m_baseStats.m_proficiencies` through EEex's `:get(i)` userdata accessor instead of Lua table indexing `[i]` (`dual_reward_receipts.lua`). The updated archive passed fresh download inspection, verification, and native component-order checks across all three shipped profiles. The release check found all 17 own mods current with zero holds.

## Checks before publication

- All four PR #260 source CI jobs passed: [Windows source checks 52877735006](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/52877735006/job/163698621502), [Windows source checks 52877743457](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/52877743457/job/163698647257), [Own mod pins 52877734980](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/52877734980/job/163698621790), [Own mod pins 52877743408](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/52877743408/job/163698647308).
- Local `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, full `chriz-bg-engine` and `chriz-bg-app` test suites (BG and IWD), Python suite (623 passed, 3 skipped), BG frontend (590/590), IWD frontend (36/36), and locked dependency notices (`THIRD_PARTY_NOTICES.md`) all passed.
- The release dependency graph excluded `test-documents`, `test-hooks`, and `test-application-data`. The `CHRIZ_BG_COLLECTION_TEST_` scan returned `ascii=0 utf16le=0` in extracted `chriz-bg-app.exe` (`29,811,200` bytes, SHA-256 `4f5f551515ec3c202919336f2712079a5a7192ede4b50822831724edd5f67de0`) and `Chriz.Easy.BG_0.1.36_x64-setup.exe`.
- Microsoft Defender custom scans (`MpCmdRun.exe -Scan -ScanType 3 -DisableRemediation`) found no threats in either executable (exit 0).
- Live quiet-lab Dual Class E2E verification on `EET 2.7.3.0 + EEex v1.3.1 + LuaJIT` with Modpack `650`/`652` passed end-to-end (`CBMBank_CaptureDualPreview` -> `CHARGEN_DUALCLASS` -> `CBMBank_PrepareDual` -> `CBMBank_CompleteDual`, clean exits).

## Signed updater

Both `built_update_signature_matches_the_bundled_public_key` and `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`0.1.35` -> `0.1.36`) passed for this setup.

## Anonymous downloads

All 7 versioned assets and the `alpha/latest.json` channel feed matched staged bytes and `SHA256SUMS` on anonymous download with `curl.exe -fsSL`.

| Asset | Bytes | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.BG_0.1.36_x64-setup.exe` | 7,453,660 | `0344f3981544dd1faa79c253d4b438482e555fc7d133873a2c87d73fc19b5925` |
| `Chriz.Easy.BG_0.1.36_x64-setup.exe.sig` | 428 | `431ab8e8afd82ad9c79a0573f199bdfb2c19bfe885a33924a09af7299e0a65a5` |
| `latest.json` | 1,154 | `085780107474dd0c040575f786f999a71280fc91a7a8286c3400b7a79a8c38fd` |
| `SHA256SUMS` | 538 | `bf5bf8646b70c91b12cfd7c39b4bc9211980430029251cdd751f33f43ece6bad` |
| `component-inventory.json` | 80,377 | `73d03fdbe52cd22ca125d57d277ea64e30d08c17ab1b94a6b4d41efb7b4aa5de` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 909,907 | `1c5fbc7740246e17213eb68a725b0a2e43d02ee430dcb99369b5452ca563daa6` |

## Own mod release check

`python -I tools/own_mod_pins.py check --release`: all 17 own mods `newest`, 0 holds, `OK: no installer is out of step.`

# Package acceptance — Chriz Easy IWD 0.1.48 (collection 0.1.54)

Verified on 2026-12-31 from detached `origin/main` at [b537bbdd](https://github.com/Chrizhermann/chriz-bg-collection/commit/b537bbdd588de528906a37aaaade777b12c6a2c5) after [PR #260](https://github.com/Chrizhermann/chriz-bg-collection/pull/260) (`8ca6a9a1` + `74d92011`). See the [release notes](release-notes-iwd-0.1.48.md).

- [Versioned release v0.1.48](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.48) is marked Latest. The [updates feed](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json) serves its exact `latest.json`.
- The [distribution README](https://github.com/Chrizhermann/chriz-easy-iwd/commit/48f1671719e252eca8c33edaddc5a6bb4511ec91) lists the new version and setup checksum.
- [Site PR #174](https://github.com/Chrizhermann/twitch-setup-chriz/pull/174) merged at [e5786170](https://github.com/Chrizhermann/twitch-setup-chriz/commit/e5786170e0cab6b05fc136777275cbfacfe54a68). All 188 site tests, the static build, and both CI jobs passed. The deployed [download page](https://bg.chrizfader.org/iwd) and `site-content.json` were verified live after deployment with matching URL, size label, and SHA-256.

## Scope

The recommended IWD installation keeps 160 components across 39 runs and 38 mods, with 18 recruitable companions, and registers hotpatch base `iwd-0.1.54` (`content_sha256 = "793c0edad6cb90f3fc21c1b2400da248391090b20f9a807cd0a30eb19cdb62ea"`). New installations download [Chriz BG Modpack v0.2.0-alpha.40](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.40) (`789ecf3`) in sync with Chriz Easy BG; its Campaign XP Banking Dual Class fix applies only to Baldur's Gate. All 17 own mods passed `own_mod_pins.py check --release` with zero holds.

## Checks before publication

- All four PR #260 source CI jobs passed: [Windows source checks 52877735006](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/52877735006/job/163698621502), [Windows source checks 52877743457](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/52877743457/job/163698647257), [Own mod pins 52877734980](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/52877734980/job/163698621790), [Own mod pins 52877743408](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/52877743408/job/163698647308).
- The release dependency graph excluded `test-documents`, `test-hooks`, and `test-application-data`. The `CHRIZ_BG_COLLECTION_TEST_` scan returned `ascii=0 utf16le=0` in extracted `chriz-easy-iwd.exe` (`29,758,976` bytes, SHA-256 `88a27c3343836e907e934af5ba29e4e5ee34227a21ffba305d72d40603018a77`) and `Chriz.Easy.IWD_0.1.48_x64-setup.exe`.
- Microsoft Defender custom scans (`MpCmdRun.exe -Scan -ScanType 3 -DisableRemediation`) found no threats in either executable (exit 0).

## Signed updater

Both `built_update_signature_matches_the_bundled_public_key` and `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`0.1.47` -> `0.1.48`) passed for this setup under `tauri.iwd.conf.json`.

## Anonymous downloads

All 6 versioned assets and the `updates/latest.json` channel feed matched staged bytes and `SHA256SUMS` on anonymous download with `curl.exe -fsSL`.

| Asset | Bytes | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.IWD_0.1.48_x64-setup.exe` | 7,365,382 | `690e6de34944dfec8ee77ebecbed9886ab3105dbfb9a4f26a83e6b18d1c65aaa` |
| `Chriz.Easy.IWD_0.1.48_x64-setup.exe.sig` | 428 | `8730beda5e790164f21fe1e3af2555619f037ad4ed58cdd12e73017d69b7fe8a` |
| `latest.json` | 1,143 | `6a519312ed671677e2ad4ac226bb83679b1986446ddaf8caf271b4d2315a4efc` |
| `SHA256SUMS` | 449 | `9da54ac94538edb61ebc122785dba5b59e72bb9f160389753f56ed85d24df2fe` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 909,907 | `1c5fbc7740246e17213eb68a725b0a2e43d02ee430dcb99369b5452ca563daa6` |

## Own mod release check

`python -I tools/own_mod_pins.py check --release`: all 17 own mods `newest`, 0 holds, `OK: no installer is out of step.`

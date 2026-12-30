# Package Acceptance — Chriz Easy BG 0.1.35 (Collection 0.1.30)

- **Date (UTC):** 2026-12-30
- **Source commit:** [`bf066175`](https://github.com/Chrizhermann/chriz-bg-collection/commit/bf066175b3c02b5dfb6baa6c81e1e22cb8ab1a56) ([PR #258](https://github.com/Chrizhermann/chriz-bg-collection/pull/258): [`04ddaa88`](https://github.com/Chrizhermann/chriz-bg-collection/commit/04ddaa886a141062494486bfc0cda53a344a57a3) + [`9a6e1b9e`](https://github.com/Chrizhermann/chriz-bg-collection/commit/9a6e1b9e))
- **Distribution release:** [`Chrizhermann/chriz-easy-bg` `v0.1.35`](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.35) (`Latest`)
- **Updater channel:** [`alpha/latest.json`](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) (`alpha` prerelease updated)
- **Website sync:** [`Chrizhermann/twitch-setup-chriz` PR #169](https://github.com/Chrizhermann/twitch-setup-chriz/pull/169) (`13116d4555057df910ca437991c924fe53bdecad`, `https://bg.chrizfader.org/collection` & `/sod-remix`)
- **README sync:** [`6e904cb`](https://github.com/Chrizhermann/chriz-easy-bg/commit/6e904cb388d35c258ad4251d733a27bbb1f999d0)

## Scope

- Pins [**SoD Remix `v0.6.21`**](https://github.com/Chrizhermann/chriz-sod-rebalance/releases/tag/v0.6.21) (`beadbd6`, `3,181,467` bytes, SHA-256 `d5446859082a85ad676e13fffcf3f20d4171b36f01f700d3a281cb37f1f82996`) in **Chriz Easy BG `0.1.35`** / **collection `0.1.30`** (supersedes `0.1.29`; unchanged `501` default components across `75` install runs and `59` mods in **Chris's Recommended**). Chriz Easy IWD does not ship SoD Remix and stays on `0.1.47` (`0.1.53`).
  - **Component `285` (Avernus Basalt Tower `BD4600`):** Removes the leftover iron elevator grate, four overhead chains, and 7 orphaned wall polygons with two contiguous 2D-padded DXT1 PVRZ pages (`B460090.PVRZ`, `B460091.PVRZ` + classic palette fallback), switches grate searchmap tiles to solid stone footsteps, places a glowing standing *Dimension Door* portal, 12-rune summoning ring, ether mist, and plinth rune, updates the map note to *"One-Way Portal to the Summit"*, and adds a spoiler-free pure-WeiDU one-way confirmation dialog (`CSR285PT.DLG`) accessible from both the center portal and plinth.
- Carries everything from [`0.1.34`](release-notes-0.1.34.md). See [release notes](release-notes-0.1.35.md).

## Pre-Release Verification & Purity

- **Repository & CI checks (`bf066175` / PR #258):**
  - GitHub Actions `Own mod pins` (`52654356299`, `52654363889`) and `Windows x64 checks and unsigned package` (`52654356336`, `52654363994`) all passed; local `own_mod_pins.py check --release` -> `17/17` newest, `0` holds (`OK: no installer is out of step.`).
  - Frontend BG (`590/590`, `axe-core` `0` violations) & IWD (`36/36`), Rust workspace tests (`feature_groups` `34/34`, `updates` `43/43`, `production_recipe_chriz` `9/9`, `pin_list` `1/1`) + `cargo fmt` + `clippy -D warnings` (BG + IWD), Python `tools/tests` (`test_dec30_sod_remix_0621_pin_recipe` + CI suite), and `THIRD_PARTY_NOTICES.md` verification all passed.
- **Clean release build (`bf066175`, detached `origin/main`):**
  - `cargo tree -p chriz-bg-app -e normal,build -f "{p} {f}" --target x86_64-pc-windows-msvc --locked` contains none of `test-documents`, `test-hooks`, `test-application-data`.
  - Test-marker scan (`CHRIZ_BG_COLLECTION_TEST_`): `ascii=0 utf16le=0` in `chriz-bg-app.exe` (`29,811,712` bytes) and `Chriz.Easy.BG_0.1.35_x64-setup.exe` (`7,456,099` bytes).
  - Signed with `%LOCALAPPDATA%\Chriz Easy BG Developer\signing\cebg-updater.key` (Minisign updater signature only; no Windows Authenticode signature).
  - `built_update_signature_matches_the_bundled_public_key`: `1 passed` (`0.09s`).
  - **Windows Defender custom scan** (`MpCmdRun.exe -Scan -ScanType 3` against non-excluded temporary copies of both `chriz-bg-app.exe` and `Chriz.Easy.BG_0.1.35_x64-setup.exe`): `found no threats.` (`exit 0`).

## Published Assets (Anonymous Verification)

All 7 release assets and `alpha/latest.json` were downloaded anonymously (`curl.exe -fsSL` with no credentials) and matched byte-for-byte against `SHA256SUMS`:

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.BG_0.1.35_x64-setup.exe` | 7,456,099 | `aa998e1535797c91aebb2f52f963310cc223e50825210b5f53ec28a022ce1929` |
| `Chriz.Easy.BG_0.1.35_x64-setup.exe.sig` | 428 | `08ed123e32df62737eacc76c66fc4e6bd36fb476a465fa5946daba0eaf1ec2ed` |
| `latest.json` (`v0.1.35` & `alpha`) | 927 | `e22c5e7b93f1a219fecb4e51a5b97d636a0278e5592967c928e7dd6f2adb3ad0` |
| `SHA256SUMS` | 538 | `f1a5f89ebc848c1751c1a7e16077d82850d2cf925cc5c9b0ebb2d728e55cbc65` |
| `component-inventory.json` | 80,377 | `d48fd6d49a04a6dc043e5f9702b4afa3603bced08f8368c31f01dc12b39be0fd` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 892,416 | `07f401fcb034d991d1668db52bb82df34e29a43add5a530d7427315bec243c05` |

Temporary build, staging, and worktree directories (`target/` included) were deleted after verification.

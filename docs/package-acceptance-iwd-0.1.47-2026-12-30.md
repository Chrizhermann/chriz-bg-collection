# Package acceptance — Chriz Easy IWD 0.1.47 (collection 0.1.53)

Verified on 2026-12-30 from detached `origin/main` at [3815bfbd](https://github.com/Chrizhermann/chriz-bg-collection/commit/3815bfbdbd1cb1f34e4f7dd81903afd4b408aa76) after [PR #255](https://github.com/Chrizhermann/chriz-bg-collection/pull/255). See the [release notes](release-notes-iwd-0.1.47.md).

- [Versioned release v0.1.47](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.47) was marked Latest. The [updates feed](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json) serves its exact `latest.json`.
- The [distribution README](https://github.com/Chrizhermann/chriz-easy-iwd/commit/7f4d9f99763a4f09983d7d9250bce150289a75f7) lists the new version and setup checksum.
- [Site PR #167](https://github.com/Chrizhermann/twitch-setup-chriz/pull/167) merged at [6773cb13](https://github.com/Chrizhermann/twitch-setup-chriz/commit/6773cb134485a85fb4a7da4dfe4c4716568964cf). The [download page](https://bg.chrizfader.org/iwd) was checked after deployment. Its setup URL, file size label and SHA-256 matched the release. All 184 site tests and the static build passed. Both [BG site check 52648307926](https://github.com/Chrizhermann/twitch-setup-chriz/actions/runs/52648307926/job/162927028464) and [BG site check 52648314376](https://github.com/Chrizhermann/twitch-setup-chriz/actions/runs/52648314376/job/162927050052) passed.

## Scope

The recommended IWD installation keeps 160 components across 39 runs and 38 mods, with 18 recruitable companions. The hotpatch base is `iwd-0.1.53`. IWD uses components 303, 304 and 361 from BG Rebalance v0.8.23. Its BG start-screen changes do not apply to Icewind Dale.

Both collections updated BuffBot to v1.19.0 for scrolls, wands and familiar targets. Both updated archives passed inspection, verification and native component-order checks for the manifest and both shipped recipes. The release check found all 17 own mods current with zero holds.

## Checks before publication

- All four source jobs passed on the final PR revision. [Windows source checks 52641050603](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/52641050603/job/162902697698), [Own mod pins 52641050608](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/52641050608/job/162902654765), [Windows source checks 52641055398](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/52641055398/job/162902720169), [Own mod pins 52641055423](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/52641055423/job/162902670879).
- Rust formatting and Clippy with warnings denied passed for the release sources. The workspace had 1,717 passes and 22 ignored tests across 81 test binaries and doc-test runs. The IWD app had 167 passes and 3 ignored tests across 9 runs. Both had zero failures.
- The Python suite passed 619/619 with the optional WeiDU fixtures, including the standalone Challenge Mode install and uninstall. Separately, nine Rust WeiDU integration tests and the pinned hotpatch apply and undo test passed. The BG frontend passed 590/590 and IWD passed 36/36. Both production frontends built. Locked dependency notices matched.
- The release graph excluded `test-documents`, `test-hooks` and `test-application-data`. The `CHRIZ_BG_COLLECTION_TEST_` scan returned `ascii=0 utf16le=0` in `chriz-easy-iwd.exe` (29,759,488 bytes) and `Chriz.Easy.IWD_0.1.47_x64-setup.exe`.
- Microsoft Defender custom scans (`MpCmdRun.exe -Scan -ScanType 3`) found no threats in either executable. Both scans returned 0.

## Signed updater

The setup carries a Minisign updater signature. It has no Windows Authenticode signature. Both `built_update_signature_matches_the_bundled_public_key` and `real_tauri_updater_downloads_and_verifies_the_signed_nsis` passed once for this product. The latter verified the download from 0.1.46 to 0.1.47 using a local test feed. These checks did not run an installer on a player's computer or install a full collection.

The game-engine start-screen checks covered Baldur’s Gate. This acceptance covers IWD packaging, recipe and updater behavior. No new IWD campaign was played.

## Anonymous downloads

All 6 versioned files matched the staged bytes on anonymous download with `curl.exe -fsSL`. The published `SHA256SUMS` covered the other 5 files. Its own digest below was measured separately. The channel feed was fetched independently after publication and matched the versioned feed byte for byte.

| Asset | Bytes | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.IWD_0.1.47_x64-setup.exe` | 7,366,441 | `b693a38159de2d5ab27ac83d56b94df03ce94cff045c44aef81ca6d429ee8c84` |
| `Chriz.Easy.IWD_0.1.47_x64-setup.exe.sig` | 428 | `9fa77f79c3fb11fef606715c2ea77b4b81fb87354e7346db087454fdc247e881` |
| `latest.json` | 1,024 | `0aa2559561c01250be125f70e73b482e25dde6f5960d4268e88e41425520f3e3` |
| `SHA256SUMS` | 449 | `18fded1c7b190f7f50997bfa5eb15e9c4412f4861f7d8b502e403336bb2bcbf8` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 892,416 | `1afb83200ab71d02daa3db4c59545ae4b3242c50bb281978a30a2b43abe62af3` |

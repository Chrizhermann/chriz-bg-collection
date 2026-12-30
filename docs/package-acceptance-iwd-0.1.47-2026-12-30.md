# Package acceptance — Chriz Easy IWD 0.1.47 (collection 0.1.53)

Verified on 2026-12-30 from detached `origin/main` at [3815bfbd](https://github.com/Chrizhermann/chriz-bg-collection/commit/3815bfbdbd1cb1f34e4f7dd81903afd4b408aa76) after [PR #255](https://github.com/Chrizhermann/chriz-bg-collection/pull/255). See the [release notes](release-notes-iwd-0.1.47.md).

- [Versioned release v0.1.47](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.47) was marked Latest. The [updates feed](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json) serves its exact `latest.json`.
- The [distribution README](https://github.com/Chrizhermann/chriz-easy-iwd/commit/7f4d9f99763a4f09983d7d9250bce150289a75f7) lists the new version and setup checksum.
- [Site PR #167](https://github.com/Chrizhermann/twitch-setup-chriz/pull/167) merged at [6773cb13](https://github.com/Chrizhermann/twitch-setup-chriz/commit/6773cb134485a85fb4a7da4dfe4c4716568964cf). The [download page](https://bg.chrizfader.org/iwd) was checked after deployment. Its setup URL, file size label and SHA-256 matched the release. All 184 site tests and the static build passed. Both [BG site check 52648307926](https://github.com/Chrizhermann/twitch-setup-chriz/actions/runs/52648307926/job/162927028464) and [BG site check 52648314376](https://github.com/Chrizhermann/twitch-setup-chriz/actions/runs/52648314376/job/162927050052) passed.

[Site PR #168](https://github.com/Chrizhermann/twitch-setup-chriz/pull/168) ([9958a6cd](https://github.com/Chrizhermann/twitch-setup-chriz/commit/9958a6cdfa0f89e0166077a526a58bb918b4fb57)) clarifies item use and companion targeting. All 185 site tests, the production build and both CI jobs passed. The deployed [BuffBot page](https://bg.chrizfader.org/buffbot) and both installer pages matched the tested content. Their download links and checksums matched the published packages.

## Scope

The recommended IWD installation keeps 160 components across 39 runs and 38 mods, with 18 recruitable companions. The hotpatch base is `iwd-0.1.53`. IWD uses components 303, 304 and 361 from BG Rebalance v0.8.23. Its BG start-screen changes do not apply to Icewind Dale.

[BuffBot v1.19.0](https://github.com/Chrizhermann/bg-eeex-buffbot/releases/tag/v1.19.0) casts buffs from identified scrolls and individual wand powers. Familiars and seventh party members marked as `EA = FAMILIAR` can receive buffs without knowing spells. Those with a usable buff spell or item can also cast from the Summons tab. Both updated archives passed inspection, verification and native component-order checks for the manifest and both shipped recipes. The release check found all 17 own mods current with zero holds.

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

## Independent verification of the published setup

The installer URL in the public feed returned HTTP 200 without credentials. A second download matched the versioned setup byte for byte. The feed signature matched the adjacent `.sig` file. The real Tauri updater accepted the signed download and rejected a copy with one byte changed. Defender found no threats in the downloaded setup or the extracted app. The extracted `chriz-easy-iwd.exe` had SHA-256 `f5de8a431697072e424961b52cb3182e5a07d0b34b5b682e34676b7f29670900`.

All 173 files in the IWD recipe and hotpatch resources matched the release source after line-ending normalization. The packaged BuffBot archive reference specifies 6,177,354 bytes and SHA-256 `058d86ac3cf58bc8cf0105e7a758fbba259ce607ccf7370673608610e5c096f0`. Its component order remains `1, 0`. The [pin](https://github.com/Chrizhermann/chriz-bg-collection/commit/bfffbd1436cfbe4f5e8f0b359fcaf6012144b1b8) and [static evidence](https://github.com/Chrizhermann/chriz-bg-collection/commit/dfbb5424453ef6de2c29fc1cc85a3f2997193fa2) are both ancestors of the release commit.

## Own mod release check

<details>
<summary>All 17 mods were current, with no holds</summary>

`python -I tools/own_mod_pins.py check --release`

```text
Our own mods (manifest/own-mods.toml); release check: every mod must be on its newest release or held

Read Chriz Easy BG: manifest, recipes/curated-full-current from this working tree
Read Chriz Easy IWD: recipes/iwd-current from this working tree

Mod                           Chriz Easy BG               Chriz Easy IWD      Newest                      State
BuffBot                       v1.19.0                     v1.19.0             v1.19.0                     newest
Chriz BG Modpack              v0.2.0-alpha.39             v0.2.0-alpha.39     v0.2.0-alpha.39             newest
BG Rebalance                  v0.8.23                     v0.8.23             v0.8.23                     newest
SoD Remix                     v0.6.20                     -                   v0.6.20                     newest
EEex Remote Console           v0.2.1 (3d9899076)          v0.2.1 (3d9899076)  v0.2.1                      newest
Voicepacks                    v1.2.0                      -                   v1.2.0                      newest
Chriz IWD Encounters          -                           v0.3.7              v0.3.7                      newest
Chriz Overhead Text           v0.1.0                      v0.1.0              v0.1.0                      newest
Chriz Multiplayer Fix         v0.1.0                      v0.1.0              v0.1.0                      newest
Chriz Object Pool             v0.1.0                      v0.1.0              v0.1.0                      newest
Chriz Summon Formations       v0.1.0                      v0.1.0              v0.1.0                      newest
Chriz IWD Party Dialog        -                           v0.2.0              v0.2.0                      newest
Chriz IWD Party AI            -                           v0.1.0              v0.1.0                      newest
Artisan's Kitpack (our fork)  v4.81a-dev.85928f9-chriz.9  -                   v4.81a-dev.85928f9-chriz.9  newest
Bardic Wonders (our fork)     v2.9c-balance.9             -                   v2.9c-balance.9             newest
Spell Revisions (our fork)    v4.21-chriz.7               -                   v4.21-chriz.7               newest
Item Randomiser (our fork)    v1.1.2                      -                   v1.1.2                      newest

OK: no installer is out of step.
```

</details>

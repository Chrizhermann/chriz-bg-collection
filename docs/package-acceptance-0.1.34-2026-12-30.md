# Package acceptance — Chriz Easy BG 0.1.34 (collection 0.1.29)

Verified on 2026-12-30 from detached `origin/main` at [3815bfbd](https://github.com/Chrizhermann/chriz-bg-collection/commit/3815bfbdbd1cb1f34e4f7dd81903afd4b408aa76) after [PR #255](https://github.com/Chrizhermann/chriz-bg-collection/pull/255). See the [release notes](release-notes-0.1.34.md).

- [Versioned release v0.1.34](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.34) was marked Latest. The [alpha feed](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) serves its exact `latest.json`.
- The [distribution README](https://github.com/Chrizhermann/chriz-easy-bg/commit/084475f24923fdda9b14a9c8f1e25d4771311a9d) lists the new version and setup checksum.
- [Site PR #167](https://github.com/Chrizhermann/twitch-setup-chriz/pull/167) merged at [6773cb13](https://github.com/Chrizhermann/twitch-setup-chriz/commit/6773cb134485a85fb4a7da4dfe4c4716568964cf). The [download page](https://bg.chrizfader.org/collection) was checked after deployment. Its setup URL, file size label and SHA-256 matched the release. All 184 site tests and the static build passed. Both [BG site check 52648307926](https://github.com/Chrizhermann/twitch-setup-chriz/actions/runs/52648307926/job/162927028464) and [BG site check 52648314376](https://github.com/Chrizhermann/twitch-setup-chriz/actions/runs/52648314376/job/162927050052) passed.

[Site PR #168](https://github.com/Chrizhermann/twitch-setup-chriz/pull/168) ([9958a6cd](https://github.com/Chrizhermann/twitch-setup-chriz/commit/9958a6cdfa0f89e0166077a526a58bb918b4fb57)) clarifies item use and companion targeting. All 185 site tests, the production build and both CI jobs passed. The deployed [BuffBot page](https://bg.chrizfader.org/buffbot) and both installer pages matched the tested content. Their download links and checksums matched the published packages.

## Scope

The recommended BG installation keeps 501 components across 75 runs and 59 mods. BG Rebalance v0.8.23 opens Choose Your Run at New Game and carries the difficulty through character creation. The installer recognizes the decimal-escaped revision written by Item Randomiser 1.1.2.

[BuffBot v1.19.0](https://github.com/Chrizhermann/bg-eeex-buffbot/releases/tag/v1.19.0) casts buffs from identified scrolls and individual wand powers. Familiars and seventh party members marked as `EA = FAMILIAR` can receive buffs without knowing spells. Those with a usable buff spell or item can also cast from the Summons tab. Both updated archives passed inspection, verification and native component-order checks for the manifest and both shipped recipes. The release check found all 17 own mods current with zero holds.

## Checks before publication

- All four source jobs passed on the final PR revision. [Windows source checks 52641050603](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/52641050603/job/162902697698), [Own mod pins 52641050608](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/52641050608/job/162902654765), [Windows source checks 52641055398](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/52641055398/job/162902720169), [Own mod pins 52641055423](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/52641055423/job/162902670879).
- Rust formatting and Clippy with warnings denied passed for the release sources. The workspace had 1,717 passes and 22 ignored tests across 81 test binaries and doc-test runs. The IWD app had 167 passes and 3 ignored tests across 9 runs. Both had zero failures.
- The Python suite passed 619/619 with the optional WeiDU fixtures, including the standalone Challenge Mode install and uninstall. Separately, nine Rust WeiDU integration tests and the pinned hotpatch apply and undo test passed. The BG frontend passed 590/590 and IWD passed 36/36. Both production frontends built. Locked dependency notices matched.
- The release graph excluded `test-documents`, `test-hooks` and `test-application-data`. The `CHRIZ_BG_COLLECTION_TEST_` scan returned `ascii=0 utf16le=0` in `chriz-bg-app.exe` (29,811,712 bytes) and `Chriz.Easy.BG_0.1.34_x64-setup.exe`.
- Microsoft Defender custom scans (`MpCmdRun.exe -Scan -ScanType 3`) found no threats in either executable. Both scans returned 0.

## Signed updater

The setup carries a Minisign updater signature. It has no Windows Authenticode signature. Both `built_update_signature_matches_the_bundled_public_key` and `real_tauri_updater_downloads_and_verifies_the_signed_nsis` passed once for this product. The latter verified the download from 0.1.33 to 0.1.34 using a local test feed. These checks did not run an installer on a player's computer or install a full collection.

In separate EET 2.7.3.0 Quiet Labs with EEex 1.3.1, two new games reached Candlekeep (`BG2600`) after import without a manual difficulty click. Gold Uncharted ran at Insane (option 4, active Gold profile, Item Randomiser state 2 with a committed seed). Silver Classic ran at Core (option 2, active Silver profile, state 0). A single LAN host reached the lobby. The default EET, LeUI, Infinity UI++ and Dragonspear UI++ start screens opened the picker. The four 1920×1080 menu captures passed visual review. All 21 guarded runs recorded zero peak audio and all 63 processes exited normally. The English loader logged its usual missing `dialogf.tlk` lookup. No game crash or Lua error occurred in the final runs.

## Anonymous downloads

All 7 versioned files matched the staged bytes on anonymous download with `curl.exe -fsSL`. The published `SHA256SUMS` covered the other 6 files. Its own digest below was measured separately. The channel feed was fetched independently after publication and matched the versioned feed byte for byte.

| Asset | Bytes | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.BG_0.1.34_x64-setup.exe` | 7,457,223 | `763e3779c5204a4cbf523b74eb61f4413bbeedec6db91cc1ff55032a2fb3fcad` |
| `Chriz.Easy.BG_0.1.34_x64-setup.exe.sig` | 428 | `4f5098d7eed5c3dc9bdf757158723446c1cf0736dcaa9b6bc7b1574eb873fb30` |
| `latest.json` | 1,176 | `452ac49b14fe158c8df9ed5366c923d458b675f42716b79f29e11a476f8f1d51` |
| `SHA256SUMS` | 538 | `607e32cd3f92dc0ccadd87008256dd233be43a0202d748b731258319e73cf83b` |
| `component-inventory.json` | 80,377 | `18d7aa0d0fc0910d0b575a0dd92d8caddd297a7090197ca07d73bf4b5edc50e7` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 892,416 | `1afb83200ab71d02daa3db4c59545ae4b3242c50bb281978a30a2b43abe62af3` |

## Independent verification of the published setup

The installer URL in the public feed returned HTTP 200 without credentials. A second download matched the versioned setup byte for byte. The feed signature matched the adjacent `.sig` file. The real Tauri updater accepted the signed download and rejected a copy with one byte changed. Defender found no threats in the downloaded setup or the extracted app. The extracted `chriz-bg-app.exe` had SHA-256 `cbc59839a1b55a1b021f65c1bad4cb8916185d420a72bb50cf6916e9b6abd184`.

All 605 files in the manifest, the curated recipe and the BG hotpatch catalog matched the release source after line-ending normalization. The packaged BuffBot archive reference specifies 6,177,354 bytes and SHA-256 `058d86ac3cf58bc8cf0105e7a758fbba259ce607ccf7370673608610e5c096f0`. Its component order remains `1, 0`. The [pin](https://github.com/Chrizhermann/chriz-bg-collection/commit/bfffbd1436cfbe4f5e8f0b359fcaf6012144b1b8) and [static evidence](https://github.com/Chrizhermann/chriz-bg-collection/commit/dfbb5424453ef6de2c29fc1cc85a3f2997193fa2) are both ancestors of the release commit.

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

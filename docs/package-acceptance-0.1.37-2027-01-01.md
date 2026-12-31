# Package acceptance for Chriz Easy BG 0.1.37 (collection 0.1.32)

Verified on 2027-01-01. Built from detached `origin/main` at [6eca9a07](https://github.com/Chrizhermann/chriz-bg-collection/commit/6eca9a07b86600c77d35326401645a70d3ccc461) after [PR #262](https://github.com/Chrizhermann/chriz-bg-collection/pull/262). See the [release notes](release-notes-0.1.37.md).

- The [versioned release](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.37) is Latest. The [alpha updater feed](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) serves its exact `latest.json`.
- The [distribution README](https://github.com/Chrizhermann/chriz-easy-bg/commit/61d5d300e68131f594aa8820351fd2af6d0492ec) lists the version and setup checksum.
- [Site PR #175](https://github.com/Chrizhermann/twitch-setup-chriz/pull/175) merged at [415ead8c](https://github.com/Chrizhermann/twitch-setup-chriz/commit/415ead8c724b5c5c2a75dee1bb6b079fba35b2d4). The site tests, build and CI passed. The live [download page](https://bg.chrizfader.org/collection) and site content were checked against the public setup URL, size label and SHA-256.

## Scope

[Easy BG #2](https://github.com/Chrizhermann/chriz-easy-bg/issues/2) covers removing a verified installation directly under a drive root. Removing the entry for an offline drive preserves its files and save profile. Both apps suggest a location outside the installation for diagnostics. See the [Windows checks](audits/2027-01-01-easy-bg-installer.md). No physical drive was disconnected and no full game installation or playthrough was performed for this release.

The installer gives EET Core and EET_end a private setup folder. [Easy BG #3](https://github.com/Chrizhermann/chriz-easy-bg/issues/3) includes a Documents error reproduced with WeiDU 249 on a synthetic game and a blocked destination. The reporter's exact filesystem condition remains unknown.

[SoD Remix v0.6.22](https://github.com/Chrizhermann/chriz-sod-rebalance/releases/tag/v0.6.22) adds Simplified Chinese to its standalone installer. The [contribution](https://github.com/Chrizhermann/chriz-sod-rebalance/pull/39) was integrated through [PR #47](https://github.com/Chrizhermann/chriz-sod-rebalance/pull/47) at `f2d2f0fe`. All three public assets matched the staged files. The 367-entry ZIP has 3,218,398 bytes and SHA-256 `7fe5bd1729d15dd0ae36c705e929c767c0554380b407dc7f13b43fdacaa95628`. [Fresh intake](../manifest/evidence/release-intake-20270101-chriz-sod-remix-chriz-easy-bg.toml) verified all 49 native declarations. Only the artifact ID changed in both BG plans. The recommended setup keeps English and installs 501 components across 75 runs and 59 mods. The generated component inventory matched every planned run and component. WeiDU parsed 434 entries per language in isolated tests. Chinese fonts and wrapping remain unverified in game.

## Verification

- Source checks passed on the release branch and pull request. [Own mods 164159827811](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53016787825/job/164159827811), [Windows 164159827461](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53016787689/job/164159827461), [Windows 164159715570](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53016754948/job/164159715570), [Own mods 164159715548](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53016754908/job/164159715548).
- The standard Rust runs passed 1,724 workspace tests and 167 IWD app tests. They excluded 22 and 3 opt-in cases respectively. The signed updater checks ran separately. Formatting, both Clippy checks, dependency notices, Python tests (626 passed, 3 skipped) and frontend tests (590 BG and 36 IWD) passed.
- The production graph excluded `test-hooks`, `test-documents` and `test-application-data`. Neither the setup nor the extracted `chriz-bg-app.exe` (29,793,792 bytes, SHA-256 `00be67654cfef973c31a9937923e4a92b5952a0cfa98b81a70a0c34b7a301681`) contained the test marker in ASCII or UTF-16LE. The packaged executable matched the Cargo binary after the single Tauri NSIS marker substitution from `BUNDLE_TYPE_VAR_UNK` to `BUNDLE_TYPE_VAR_NSS`. Microsoft Defender custom scans found no threats in either file.
- The Tauri public key check and real updater download verification passed for 0.1.36 to 0.1.37. The updater rejected modified setup bytes. The installer has no Windows Authenticode signature.

## Public downloads

All 7 anonymously downloaded files matched the staged bytes. Every entry in `SHA256SUMS` matched.

| Asset | Bytes | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.BG_0.1.37_x64-setup.exe` | 7,464,981 | `d1b7ac6e69a6ccb86d6e74ed7cd362447f79e15a06d8391cde7efd36728add36` |
| `Chriz.Easy.BG_0.1.37_x64-setup.exe.sig` | 428 | `0597192ff9c2b7629b6d4d5da701dbc00d43a05e7562fe0f34d20b03cef2af82` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `SHA256SUMS` | 538 | `3dcd5b138cbeb45c25159578d45693bd17b1b521840cd6aa251d3ce1db3bd230` |
| `THIRD_PARTY_NOTICES.md` | 892,443 | `5446a4e9a855df1a9358ffcf83ef1a67b93ed061a25d55c7770108b0fd539858` |
| `component-inventory.json` | 80,377 | `74173300ca2eec20604780d817f4164e1ba5656974033f69a4e3d873d8347099` |
| `latest.json` | 997 | `a01d4ec490d3fdd11d97eb400eb1ecb5c4c45285b6af348eb79ef62d5bd86cc3` |

## Own mod release check

All 17 own mods are current. No holds.

```text
Mod                           Chriz Easy BG               Chriz Easy IWD      Newest                      State
BuffBot                       v1.19.0                     v1.19.0             v1.19.0                     newest
Chriz BG Modpack              v0.2.0-alpha.40             v0.2.0-alpha.40     v0.2.0-alpha.40             newest
BG Rebalance                  v0.8.23                     v0.8.23             v0.8.23                     newest
SoD Remix                     v0.6.22                     -                   v0.6.22                     newest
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
```

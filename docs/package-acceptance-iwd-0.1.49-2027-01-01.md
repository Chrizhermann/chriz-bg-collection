# Package acceptance for Chriz Easy IWD 0.1.49 (collection 0.1.54)

Verified on 2027-01-01. Built from detached `origin/main` at [6eca9a07](https://github.com/Chrizhermann/chriz-bg-collection/commit/6eca9a07b86600c77d35326401645a70d3ccc461) after [PR #262](https://github.com/Chrizhermann/chriz-bg-collection/pull/262). See the [release notes](release-notes-iwd-0.1.49.md).

- The [versioned release](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.49) is Latest. The [updates updater feed](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json) serves its exact `latest.json`.
- The [distribution README](https://github.com/Chrizhermann/chriz-easy-iwd/commit/cd29d1987c39dbd9f76f1d2430c86dad358ae7aa) lists the version and setup checksum.
- [Site PR #175](https://github.com/Chrizhermann/twitch-setup-chriz/pull/175) merged at [415ead8c](https://github.com/Chrizhermann/twitch-setup-chriz/commit/415ead8c724b5c5c2a75dee1bb6b079fba35b2d4). The site tests, build and CI passed. The live [download page](https://bg.chrizfader.org/iwd) and site content were checked against the public setup URL, size label and SHA-256.

## Scope

[Easy BG #2](https://github.com/Chrizhermann/chriz-easy-bg/issues/2) covers removing a verified installation directly under a drive root. Removing the entry for an offline drive preserves its files and save profile. Both apps suggest a location outside the installation for diagnostics. See the [Windows checks](audits/2027-01-01-easy-bg-installer.md). No physical drive was disconnected and no full game installation or playthrough was performed for this release.

The recommended IWD plan is byte-for-byte identical to the previous plan. It includes 160 components across 39 runs and 38 mods, with 18 recruitable companions. The app update retains recipe 0.1.54 and hotpatch base `iwd-0.1.54`. EET and SoD Remix are exclusive to the BG stack.

## Verification

- Source checks passed on the release branch and pull request. [Own mods 164159827811](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53016787825/job/164159827811), [Windows 164159827461](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53016787689/job/164159827461), [Windows 164159715570](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53016754948/job/164159715570), [Own mods 164159715548](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53016754908/job/164159715548).
- The standard Rust runs passed 1,724 workspace tests and 167 IWD app tests. They excluded 22 and 3 opt-in cases respectively. The signed updater checks ran separately. Formatting, both Clippy checks, dependency notices, Python tests (626 passed, 3 skipped) and frontend tests (590 BG and 36 IWD) passed.
- The production graph excluded `test-hooks`, `test-documents` and `test-application-data`. Neither the setup nor the extracted `chriz-easy-iwd.exe` (29,745,664 bytes, SHA-256 `e6ae85330b6665425d763709075f588cb99c7edda22bcdf2e82ae5380c3772bd`) contained the test marker in ASCII or UTF-16LE. The packaged executable matched the Cargo binary after the single Tauri NSIS marker substitution from `BUNDLE_TYPE_VAR_UNK` to `BUNDLE_TYPE_VAR_NSS`. Microsoft Defender custom scans found no threats in either file.
- The Tauri public key check and real updater download verification passed for 0.1.48 to 0.1.49. The updater rejected modified setup bytes. The installer has no Windows Authenticode signature.

## Public downloads

All 6 anonymously downloaded files matched the staged bytes. Every entry in `SHA256SUMS` matched.

| Asset | Bytes | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.IWD_0.1.49_x64-setup.exe` | 7,376,709 | `a13b50da2149efe30257b3b537f4af7a60ad80f7548d3d856747ac6e4fb3f7dc` |
| `Chriz.Easy.IWD_0.1.49_x64-setup.exe.sig` | 428 | `633df8895389e716cf172d50f38f851881a32c4aa04012894d594e2e60c42201` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `SHA256SUMS` | 449 | `06206b0fd04b8ad3ee038282950d12f82768289a3ef7c04d5475e37380957da6` |
| `THIRD_PARTY_NOTICES.md` | 892,443 | `5446a4e9a855df1a9358ffcf83ef1a67b93ed061a25d55c7770108b0fd539858` |
| `latest.json` | 909 | `5abbc8aa57532402ac5bceed94e399a5f86985bc1f077cd88100c635177f2907` |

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

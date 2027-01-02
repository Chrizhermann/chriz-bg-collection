# Package acceptance for Chriz Easy IWD 0.1.53 (collection 0.1.58)

Built from `origin/main` at [1ba2ec4c](https://github.com/Chrizhermann/chriz-bg-collection/commit/1ba2ec4ca2d940e4344e8df859624c56915c50c1) after [PR #270](https://github.com/Chrizhermann/chriz-bg-collection/pull/270). Verified on 2027-01-02.

- The [versioned release](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.53) is Latest. The [updater feed](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json) matches its `latest.json` byte for byte.
- The distribution README at [db1bbdc4](https://github.com/Chrizhermann/chriz-easy-iwd/commit/db1bbdc4595547f3437acd8addf6151ebbb9e3d9) records the installer version and SHA-256.
- [Site PR #180](https://github.com/Chrizhermann/twitch-setup-chriz/pull/180) merged at [46de96c9](https://github.com/Chrizhermann/twitch-setup-chriz/commit/46de96c92dd8d37c02535f38b56ca402f15a7b37). The [download page](https://bg.chrizfader.org/iwd) lists the verified version, file, size and SHA-256. Published site content matched the build.

## Scope

The [paired intake](../manifest/evidence/release-intake-20270102-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd-alpha44.toml) covers [Chriz BG Modpack alpha.44](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.44) in both installers. Each recommended installation plan matches the previous release after substituting the updated archive identifiers.

Icewind Dale keeps 160 components in 39 runs across 38 mods and 18 recruitable companions. The default plan omits 705. Icewind Dale retains its own character creation flow, with no new game update offered. Existing saves require no action. The new hotpatch base is `iwd-0.1.58`. Coverage here is for the installer, recipe, package and updater. No IWD playtest was performed.

## Verification

- [Windows PR checks](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53263060918) and [Windows branch checks](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53263058140) passed, including both unsigned NSIS update installations. Both [PR](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53263060922) and [branch](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53263058039) pin checks passed.
- The production dependency graph and extracted binary passed the test switch checks. The extracted binary matched the Cargo output with the NSIS bundle marker taken into account. Microsoft Defender scanned the installer and application without reporting a threat.
- Tauri verified the signature with the bundled public key. The real updater downloaded and verified the Windows installer from a local test feed using 0.1.52 as the starting version. This tests the updater without installing over a player's copy.
- Anonymous downloads of all 6 assets matched the files used for publication. The table records public file sizes and hashes.

| Published file | Bytes | SHA-256 |
|---|---:|---|
| [Chriz.Easy.IWD_0.1.53_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.53/Chriz.Easy.IWD_0.1.53_x64-setup.exe) | 7,369,629 | `426f54c48a119e99a0e7b3ee0d98b1bbbb77a8f54b1130438298370e993efbb2` |
| [Chriz.Easy.IWD_0.1.53_x64-setup.exe.sig](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.53/Chriz.Easy.IWD_0.1.53_x64-setup.exe.sig) | 428 | `d93af30b50e467cc26111040c3807c441ef9e962420117817505f9fa587c377b` |
| [latest.json](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.53/latest.json) | 913 | `89c46e0d07b17f14de1c3a1c72f7f5eb43be55be7dd480e047aec0a1910e102d` |
| [LICENSE](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.53/LICENSE) | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| [SHA256SUMS](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.53/SHA256SUMS) | 449 | `35d3890eed885bc85cdf7900fb0f5e225713a2c8b7c9e87cc8ccbc69190c55a0` |
| [THIRD_PARTY_NOTICES.md](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.53/THIRD_PARTY_NOTICES.md) | 892,443 | `f722c1beae9c5289319278ae9a16479344f2fd2f16f3bf826456dfaf9588c3cf` |

## Own mod release check

```text
Our own mods (manifest/own-mods.toml); release check: every mod must be on its newest release or held

Read Chriz Easy BG: manifest, recipes/curated-full-current from this working tree
Read Chriz Easy IWD: recipes/iwd-current from this working tree

Mod                           Chriz Easy BG               Chriz Easy IWD      Newest                      State
BuffBot                       v1.19.0                     v1.19.0             v1.19.0                     newest
Chriz BG Modpack              v0.2.0-alpha.44             v0.2.0-alpha.44     v0.2.0-alpha.44             newest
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
Item Randomiser (our fork)    v1.1.4                      -                   v1.1.4                      newest

OK: no installer is out of step.
```

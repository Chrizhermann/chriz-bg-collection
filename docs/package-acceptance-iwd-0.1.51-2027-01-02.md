# Package acceptance for Chriz Easy IWD 0.1.51 (collection 0.1.56)

Built from `origin/main` at [1041d212](https://github.com/Chrizhermann/chriz-bg-collection/commit/1041d212210a5d24697acc456cfc83459d54d1e0) after [PR #265](https://github.com/Chrizhermann/chriz-bg-collection/pull/265). Verified on 2027-01-02.

- The [versioned release](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.51) is Latest. The [updater feed](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json) matches its `latest.json` byte for byte.
- The distribution README at [ba97a886](https://github.com/Chrizhermann/chriz-easy-iwd/commit/ba97a886c6ee9befa1fd669f5b1951e68016af08) records the setup version and checksum.
- [Site PR #177](https://github.com/Chrizhermann/twitch-setup-chriz/pull/177) merged at [9be1f12d](https://github.com/Chrizhermann/twitch-setup-chriz/commit/9be1f12dc99fbe88cc78c32cfa5fef3e43bebba6). The [live download](https://bg.chrizfader.org/iwd) names the verified version, setup, size and SHA-256. Published site content matched the production build.

## Scope

This release shares [Chriz BG Modpack alpha.42](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.42) with Easy BG. Icewind Dale keeps its existing loot rules and item artwork. It installs neither the item randomiser nor component 630. The default setup retains 160 components in 39 runs across 38 mods, including 18 recruitable companions. The [archive checks](../manifest/evidence/release-intake-20270101-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml) cover both installers. The new hotpatch base is `iwd-0.1.56`.

## Verification

- [Branch](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53177708647) and [pull request](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53177713487) Windows checks passed, including both unsigned package update installations. The [own mod checks](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53177713388) passed. The release check appears below.
- The production dependency graph excludes test features. The extracted executable matches the Cargo build allowing for the NSIS bundle marker. No collection test marker was found. The bundled recipe and new mod references match source. Microsoft Defender scanned both setup and extracted app.
- The Tauri updater verified the setup against the bundled key and downloaded the signed update from 0.1.50 to 0.1.51 in a local test. It also rejected a modified file. The setup has no Authenticode signature.
- Each published file was downloaded anonymously and matched the verified bytes. The checks do not cover a live in-app restart, multiplayer or a full game installation from this release.

## Public downloads

| Published file | Bytes | SHA-256 |
|---|---:|---|
| [Chriz.Easy.IWD_0.1.51_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.51/Chriz.Easy.IWD_0.1.51_x64-setup.exe) | 7,384,778 | `f54176a600b5cd2a20e25b99c9d4dec3bc683dcbeba1a33959b98e1d0444eeaa` |
| [Chriz.Easy.IWD_0.1.51_x64-setup.exe.sig](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.51/Chriz.Easy.IWD_0.1.51_x64-setup.exe.sig) | 428 | `5d78f76e36f4bbaf75e26618eeb86181263d2737285d5ec3fd33bf23abceaadc` |
| [latest.json](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.51/latest.json) | 914 | `fd43144134a96932d98fc1604ab9b977e06a7aa054debd51a7f5428784ebae1b` |
| [LICENSE](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.51/LICENSE) | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| [SHA256SUMS](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.51/SHA256SUMS) | 449 | `ec233b9f7b16d21fe9a3d483510ca6778dcca5bc3f515e5bc51fa3eb1049298b` |
| [THIRD_PARTY_NOTICES.md](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.51/THIRD_PARTY_NOTICES.md) | 892,443 | `eb30255e606a84d22767458de1ac06a9339163a49221031e3cee37190c7e6ebe` |

## Own mod release check

~~~text
Our own mods (manifest/own-mods.toml); release check: every mod must be on its newest release or held

Read Chriz Easy BG: manifest, recipes/curated-full-current from this working tree
Read Chriz Easy IWD: recipes/iwd-current from this working tree

Mod                           Chriz Easy BG               Chriz Easy IWD      Newest                      State
BuffBot                       v1.19.0                     v1.19.0             v1.19.0                     newest
Chriz BG Modpack              v0.2.0-alpha.42             v0.2.0-alpha.42     v0.2.0-alpha.42             newest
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
Item Randomiser (our fork)    v1.1.3                      -                   v1.1.3                      newest

OK: no installer is out of step.
~~~

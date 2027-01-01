# Package acceptance for Chriz Easy BG 0.1.39 (collection 0.1.34)

Built from `origin/main` at [1041d212](https://github.com/Chrizhermann/chriz-bg-collection/commit/1041d212210a5d24697acc456cfc83459d54d1e0) after [PR #265](https://github.com/Chrizhermann/chriz-bg-collection/pull/265). Verified on 2027-01-02.

- The [versioned release](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.39) is Latest. The [updater feed](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) matches its `latest.json` byte for byte.
- The distribution README at [bfb9839d](https://github.com/Chrizhermann/chriz-easy-bg/commit/bfb9839d9cfd79cbb1cea4c18adad8570df5ae38) records the setup version and checksum.
- [Site PR #177](https://github.com/Chrizhermann/twitch-setup-chriz/pull/177) merged at [9be1f12d](https://github.com/Chrizhermann/twitch-setup-chriz/commit/9be1f12dc99fbe88cc78c32cfa5fef3e43bebba6). The [live download](https://bg.chrizfader.org/collection) names the verified version, setup, size and SHA-256. Published site content matched the production build.

## Scope

[Chriz Item Randomiser 1.1.3](https://github.com/Chrizhermann/chriz-item-randomiser/releases/tag/v1.1.3) and [Chriz BG Modpack alpha.42](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.42) use an ordinary picture per item type. Randomised drops, ground loot and chest contents start unidentified. Merchants offer identified stock. Bags preserve the status of each item. The recommended setup retains 501 components in 75 runs across 59 mods.

The isolated BG2:EE 2.7.3.0 lab with EEex 1.3.1 covered drops, a chest, ground loot, a bag, item identification, save and reload, and 40 identified merchant entries including seven randomised rewards. Checks on BG:EE with Siege of Dragonspear and on two EET installations covered artwork resources. The released archives share the same display code. Under component 630 the lab set six potion instances to unknown and then to known. All six showed the same plain bottle while unknown and six distinct icons when known. See [randomiser intake](../manifest/evidence/release-intake-20270101-item-randomiser-chriz-easy-bg.toml) and [Modpack intake](../manifest/evidence/release-intake-20270101-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml).

The BG2:EE lab also installed CIR 1.1.2 and Modpack alpha.41 component 630 and loaded the same quicksave before and after the two released updates. An engine test driver used a controlled campaign and a local test receipt to run the actual downloads, update transactions and Undo. The two updates changed eight distinct Lua files. A second quicksave reloaded with the same shuffle and progress, including after Undo. All 773 campaign files were unchanged. The updater verifies the Modpack folder and the installer next to it. All 55 update tests passed.

Two manually added potions were outside this preset. Both became known on reload with the previous scripts and with the update. When explicitly unknown, they shared the same healing bottle artwork. The lab did not click through the packaged launcher.

## Verification

- [Branch](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53177708647) and [pull request](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53177713487) Windows checks passed, including both unsigned package update installations. The [own mod checks](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53177713388) passed. The release check appears below.
- The production dependency graph excludes test features. The extracted executable matches the Cargo build allowing for the NSIS bundle marker. No collection test marker was found. The bundled recipe and new mod references match source. Microsoft Defender scanned both setup and extracted app.
- The Tauri updater verified the setup against the bundled key and downloaded the signed update from 0.1.38 to 0.1.39 in a local test. It also rejected a modified file. The setup has no Authenticode signature.
- Each published file was downloaded anonymously and matched the verified bytes. The checks do not cover a live in-app restart, multiplayer or a full game installation from this release.

## Public downloads

| Published file | Bytes | SHA-256 |
|---|---:|---|
| [Chriz.Easy.BG_0.1.39_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.39/Chriz.Easy.BG_0.1.39_x64-setup.exe) | 7,471,310 | `93063c2d62014f3b24af1c424383e362662e0eeb9bd63da77824fd712cf762ee` |
| [Chriz.Easy.BG_0.1.39_x64-setup.exe.sig](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.39/Chriz.Easy.BG_0.1.39_x64-setup.exe.sig) | 428 | `002126e96aa681ca213948619870b2bc7480eb29a1b085f6114a933e599a8581` |
| [component-inventory.json](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.39/component-inventory.json) | 80,377 | `1da9e1efc8b821f9eb24cbbc9672d9d9aec0a86fdfa857f902fba86696dfa412` |
| [latest.json](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.39/latest.json) | 953 | `5f81de218ea582753d84b43f1880dc84b4a23c6a980000656df9221e7a093799` |
| [LICENSE](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.39/LICENSE) | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| [SHA256SUMS](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.39/SHA256SUMS) | 538 | `19f33d6069920de7486223ae5c737688a62dc0b35475aad4f6b000cb2df0e542` |
| [THIRD_PARTY_NOTICES.md](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.39/THIRD_PARTY_NOTICES.md) | 892,443 | `eb30255e606a84d22767458de1ac06a9339163a49221031e3cee37190c7e6ebe` |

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

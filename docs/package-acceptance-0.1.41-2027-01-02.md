# Package acceptance for Chriz Easy BG 0.1.41 (collection 0.1.36)

Built from `origin/main` at [1ba2ec4c](https://github.com/Chrizhermann/chriz-bg-collection/commit/1ba2ec4ca2d940e4344e8df859624c56915c50c1) after [PR #270](https://github.com/Chrizhermann/chriz-bg-collection/pull/270). Verified on 2027-01-02.

- The [versioned release](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.41) is Latest. The [updater feed](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) matches its `latest.json` byte for byte.
- The distribution README at [d83dd4ee](https://github.com/Chrizhermann/chriz-easy-bg/commit/d83dd4ee32ccbe58334bbdc71760616aacee501b) records the installer version and SHA-256.
- [Site PR #180](https://github.com/Chrizhermann/twitch-setup-chriz/pull/180) merged at [46de96c9](https://github.com/Chrizhermann/twitch-setup-chriz/commit/46de96c92dd8d37c02535f38b56ca402f15a7b37). The [download page](https://bg.chrizfader.org/collection) lists the verified version, file, size and SHA-256. Published site content matched the build.

## Scope

The [paired intake](../manifest/evidence/release-intake-20270102-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd-alpha44.toml) covers [Chriz BG Modpack alpha.44](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.44) in both installers. Each recommended installation plan matches the previous release after substituting the updated archive identifiers.

The recommended configuration keeps 501 components in 75 runs across 59 mods. Its public inventory matches every selected component. With Infinity UI++, all 11 Challenge Mode options, the randomiser and NTotSC enabled and Spell Revisions off, both recipes select the same 486 components in 73 runs. Only the Modpack and [Randomiser 1.1.4](https://github.com/Chrizhermann/chriz-item-randomiser/releases/tag/v1.1.4) packages change. See the [Windows archive and order checks](../manifest/evidence/release-intake-20270102-item-randomiser-chriz-easy-bg.toml).

For a game with Infinity UI++ and component 705, close the game and apply **Character creation in Infinity UI++** under **Updates**. You can keep your current save. The launcher replaces only `override/M_CBMUIP.lua`. The SoA party XP update remains independent. The [manual ZIP](https://github.com/Chrizhermann/chriz-bg-modpack/releases/download/v0.2.0-alpha.44/infinity-ui-portrait-update-v0.2.0-alpha.44.zip) contains that same script.

On engine 2.7.3.0 with EEex 1.3.1 and Infinity UI++ 1.28, the first Gender & Appearance open ran portrait acceptance while the list was still being built. The original script logged a Lua arithmetic error on `currentPortrait` in EET and standalone BG2. With the fix, both labs reached portrait selection and Race & Class. Returning and picking the other gender also worked. These trials used a staged copy of the interface.

## Full EET installations and updates

All three isolated 0.1.40 installations reproduced a native crash before character creation with Chriz Item Randomiser 1.1.3 on the BG1 New Game path with Gold Uncharted. One used the recommended profile, one used NTotSC without Spell Revisions and the third added Infinity UI++ 1.28 to that selection. The three dumps identified the same direct item identification branch while loading Eldoth's equipment. This is independent of the later portrait script error. The [Randomiser fix](https://github.com/Chrizhermann/chriz-item-randomiser/pull/52) leaves that branch intact.

- Both standard interface installs entered character creation with the two corrected scripts and the randomiser active. They covered portrait and race selection, character import, play in Candlekeep, saving and reloading.
- On the full Infinity UI++ installation the launcher update engine applied the released Randomiser 1.1.4 first. New Game reached character creation, and the old portrait error was still in the log. After applying the Modpack update too, both New Game and Generate Character reached Race & Class. Changing gender and choosing another portrait worked with no Lua traceback. An older BG1 save loaded, gained XP and saved again. Starting another new game in that process worked. After restart the new save retained its XP.
- On the installation without Spell Revisions, an earlier BG1 save made with staged 1.1.2 scripts kept the same shuffle seed after the managed Randomiser update, gaining XP, saving and reloading.
- The tests used the launcher engine through its managed update commands. They exercised the actual published downloads, a full game backup, save backups, rechecks and Undo in reverse order. The Randomiser update wrote seven scripts. Only `FLPRId.lua` and `FLPRSite.lua` differed in content from version 1.1.3. The [two-file manual ZIP](https://github.com/Chrizhermann/chriz-item-randomiser/releases/download/v1.1.4/cir-v1.1.4-new-game-fix.zip) contains the same two files. The portrait update changed one additional script. The original save, campaign files, WeiDU log and receipt stayed intact.

The three full installations began on the previous release. New installer payloads were checked separately. The tests did not install the signed launcher over a personal copy or use the reporter's computer.

## Verification

- [Windows PR checks](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53263060918) and [Windows branch checks](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53263058140) passed, including both unsigned NSIS update installations. Both [PR](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53263060922) and [branch](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53263058039) pin checks passed.
- The production dependency graph and extracted binary passed the test switch checks. The extracted binary matched the Cargo output with the NSIS bundle marker taken into account. Microsoft Defender scanned the installer and application without reporting a threat.
- Tauri verified the signature with the bundled public key. The real updater downloaded and verified the Windows installer from a local test feed using 0.1.40 as the starting version. This tests the updater without installing over a player's copy.
- Anonymous downloads of all 7 assets matched the files used for publication. The table records public file sizes and hashes.

| Published file | Bytes | SHA-256 |
|---|---:|---|
| [Chriz.Easy.BG_0.1.41_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.41/Chriz.Easy.BG_0.1.41_x64-setup.exe) | 7,453,673 | `81014cb7cc0bf1fee40a7c59de71b514fc3c624af799ea09e6ea8f9c44cf1596` |
| [Chriz.Easy.BG_0.1.41_x64-setup.exe.sig](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.41/Chriz.Easy.BG_0.1.41_x64-setup.exe.sig) | 428 | `8edbe6cdf25a048730d97831dbd9cfe862bce2f14a7cd4f0b0467282ea4b21aa` |
| [component-inventory.json](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.41/component-inventory.json) | 80,387 | `a93eedae8e5ade38702b361aa15b06b0f06277f91bf6ab1161af19bfcafac7fd` |
| [latest.json](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.41/latest.json) | 961 | `be9b9ecfcf1234498f504d0b5dfc0a84a5e0b509f47494f38d974148fa6ef523` |
| [LICENSE](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.41/LICENSE) | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| [SHA256SUMS](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.41/SHA256SUMS) | 538 | `9893a7ef04e2b2017fd5e9c8c756ecbc5752bc5b186c69498dbcc683112a680a` |
| [THIRD_PARTY_NOTICES.md](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.41/THIRD_PARTY_NOTICES.md) | 892,443 | `f722c1beae9c5289319278ae9a16479344f2fd2f16f3bf826456dfaf9588c3cf` |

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

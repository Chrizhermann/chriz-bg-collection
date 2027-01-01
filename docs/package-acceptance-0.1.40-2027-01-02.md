# Package acceptance for Chriz Easy BG 0.1.40 (collection 0.1.35)

Built from `origin/main` at [a87a0458](https://github.com/Chrizhermann/chriz-bg-collection/commit/a87a04584413d3ef315ada9c376f274c87e538b9) after [PR #268](https://github.com/Chrizhermann/chriz-bg-collection/pull/268). Verified on 2027-01-02.

- The [versioned release](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.40) is Latest. The [updater feed](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) matches its `latest.json` byte for byte.
- The distribution README at [007f992d](https://github.com/Chrizhermann/chriz-easy-bg/commit/007f992d6cc949e6e638d0bb2d263684ee8ae84c) records the installer and its SHA-256.
- [Site PR #178](https://github.com/Chrizhermann/twitch-setup-chriz/pull/178) merged at [93f5105d](https://github.com/Chrizhermann/twitch-setup-chriz/commit/93f5105d4cf3dadb1b5bc1376f432b2888a0f287). The [live page](https://bg.chrizfader.org/collection) lists the verified download.

## Scope

[Chriz BG Modpack alpha.43](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.43) retained all 69 declarations in the same order. The [intake](../manifest/evidence/release-intake-20270102-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd-alpha43.toml) verified a fresh public download and the declared archive for each profile. All recommended selections stayed identical. Only the Modpack archive changed in the installation plans.

The recommended setup still selects 501 components across 75 runs and 59 mods. The public inventory matched the full plan by mod, run and selected component. Component 695 extends the early party XP bonus to Shadows of Amn.

For a managed game with 695, close the game and select **SoA party XP** in **Updates**. Choose **Check for a SoA party XP update**, then **Update SoA party XP**. Only `override/M_CZXPBG.lua` changes. Existing XP stays in the save. Undo restores the previous script in reverse update order.

A disposable managed installation fixture with alpha.42 exercised the real download, backup, saved-game backup, apply, recheck and Undo. The one changed file had SHA-256 `44c0ee37377f69a049e98e77b0ab8e4ff13c38539373e877d27c375fd66d4f78`. The save and WeiDU log stayed identical and Undo restored the original bytes. Tests also covered an edited script, absent 695, a different installer with the same component number, and separate Undo for item pictures, XP and the randomiser.

The mod lab tested installation in synthetic BG:EE, EET and BG2:EE games with the release archive. Separate BG2:EE and EET 2.7.3.0 game labs used EEex 1.3.1. The EET test used the launcher fixture's script on a save created before the update and covered continued play, saving, restart, loading and restoration. BG1 kept its 16,000 XP limit. Siege of Dragonspear and Throne of Bhaal kept normal XP shares.

## Verification

- [Windows run 53204601984](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53204601984) and [Windows run 53204607102](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53204607102) passed, including both unsigned NSIS update installations. [Pin check 53204601895](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53204601895) and [Pin check 53204607163](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53204607163) passed.
- Local Python discovery completed 642 tests. The separate opt-in Artisan kit description pilot was skipped at class setup because its adapter and WeiDU paths were unset. A focused rerun confirmed that reason. This pilot does not exercise component 695.
- The production dependency graph and setup contained no test switches. The extracted `chriz-bg-app.exe` matched Cargo after the NSIS marker change. Its SHA-256 is `85a3d77f2b0fd78708eb11418a714aed842325cc3d2d0b2a5072313cf441551b`. Bundled recipe and hotpatch resources matched source. Defender scanned the setup and extracted executable.
- The Tauri updater validated the signature against the bundled key and downloaded the signed setup from 0.1.39 to 0.1.40 using the public feed and the previous version number in a test app. All downloaded bytes matched the staged setup. A separate local test rejected a modified file. The setup has no Authenticode signature.
- All published assets matched the staged bytes on anonymous download. This evidence excludes a packaged launcher click-through, a live in-app restart, multiplayer and a full fresh collection installation.

## Public downloads

| Published file | Bytes | SHA-256 |
|---|---:|---|
| [Chriz.Easy.BG_0.1.40_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.40/Chriz.Easy.BG_0.1.40_x64-setup.exe) | 7,446,961 | `4ff8d85f5db186f6369fe68552d3ffdaf2361dc4a486c669000e1a67158e3b3c` |
| [Chriz.Easy.BG_0.1.40_x64-setup.exe.sig](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.40/Chriz.Easy.BG_0.1.40_x64-setup.exe.sig) | 428 | `df7a5f98cadcc0cbe56ce7c9203a91277d4cff42a7d193a7b68d7640183ff02f` |
| [component-inventory.json](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.40/component-inventory.json) | 80,387 | `cbbaedb4abecea57d1424bd8b222096758fc34677fde41cc99b0969870631e24` |
| [latest.json](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.40/latest.json) | 1,000 | `00fc9ff5e62a445f1cea77afcb84fd3e3ea12a5755c4930b8809afeac9adf372` |
| [LICENSE](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.40/LICENSE) | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| [SHA256SUMS](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.40/SHA256SUMS) | 538 | `a66a4d830e81a4128ee070a9b1c5f9bfc0a31d4d79cc622ab32e35fc9a2c535b` |
| [THIRD_PARTY_NOTICES.md](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/v0.1.40/THIRD_PARTY_NOTICES.md) | 909,934 | `0f786e736f79483bab887cf833bbc5f436bfe93eec2677ddd5f257df183deb83` |

## Own mod release check

~~~text
Our own mods (manifest/own-mods.toml); release check: every mod must be on its newest release or held

Read Chriz Easy BG: manifest, recipes/curated-full-current from this working tree
Read Chriz Easy IWD: recipes/iwd-current from this working tree

Mod                           Chriz Easy BG               Chriz Easy IWD      Newest                      State
BuffBot                       v1.19.0                     v1.19.0             v1.19.0                     newest
Chriz BG Modpack              v0.2.0-alpha.43             v0.2.0-alpha.43     v0.2.0-alpha.43             newest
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

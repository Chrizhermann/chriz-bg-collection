# Package acceptance for Chriz Easy IWD 0.1.52 (collection 0.1.57)

Built from `origin/main` at [a87a0458](https://github.com/Chrizhermann/chriz-bg-collection/commit/a87a04584413d3ef315ada9c376f274c87e538b9) after [PR #268](https://github.com/Chrizhermann/chriz-bg-collection/pull/268). Verified on 2027-01-02.

- The [versioned release](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.52) is Latest. The [updater feed](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json) matches its `latest.json` byte for byte.
- The distribution README at [b1147eb7](https://github.com/Chrizhermann/chriz-easy-iwd/commit/b1147eb7493114ffc6bddd34f438ca711a17f0fc) records the installer and its SHA-256.
- [Site PR #178](https://github.com/Chrizhermann/twitch-setup-chriz/pull/178) merged at [93f5105d](https://github.com/Chrizhermann/twitch-setup-chriz/commit/93f5105d4cf3dadb1b5bc1376f432b2888a0f287). The [live page](https://bg.chrizfader.org/iwd) lists the verified download.

## Scope

[Chriz BG Modpack alpha.43](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.43) retained all 69 declarations in the same order. The [intake](../manifest/evidence/release-intake-20270102-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd-alpha43.toml) verified a fresh public download and the declared archive for each profile. All recommended selections stayed identical. Only the Modpack archive changed in the installation plans.

Icewind Dale does not install component 695 or offer the BG script update. The recommended setup still selects 160 components across 39 runs and 38 mods. Existing games keep their XP rules. The IWD hotpatch catalog includes base iwd-0.1.57.

## Verification

- [Windows run 53204601984](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53204601984) and [Windows run 53204607102](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53204607102) passed, including both unsigned NSIS update installations. [Pin check 53204601895](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53204601895) and [Pin check 53204607163](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53204607163) passed.
- Local Python discovery completed 642 tests. The separate opt-in Artisan kit description pilot was skipped at class setup because its adapter and WeiDU paths were unset. A focused rerun confirmed that reason. This pilot does not exercise component 695.
- The production dependency graph and setup contained no test switches. The extracted `chriz-easy-iwd.exe` matched Cargo after the NSIS marker change. Its SHA-256 is `3e35ebdd8db96e8cf9e2f34371e99dabdc22315cfdb9dfae80222ba04808b5b4`. Bundled recipe and hotpatch resources matched source. Defender scanned the setup and extracted executable.
- The Tauri updater validated the signature against the bundled key and downloaded the signed setup from 0.1.51 to 0.1.52 using the public feed and the previous version number in a test app. All downloaded bytes matched the staged setup. A separate local test rejected a modified file. The setup has no Authenticode signature.
- All published assets matched the staged bytes on anonymous download. This evidence excludes a packaged launcher click-through, a live in-app restart, multiplayer and a full fresh collection installation.

## Public downloads

| Published file | Bytes | SHA-256 |
|---|---:|---|
| [Chriz.Easy.IWD_0.1.52_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.52/Chriz.Easy.IWD_0.1.52_x64-setup.exe) | 7,359,518 | `3f35088392eaa97194e6e078909682ce41cd4e15d3a71b662ed9b98c04e245bd` |
| [Chriz.Easy.IWD_0.1.52_x64-setup.exe.sig](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.52/Chriz.Easy.IWD_0.1.52_x64-setup.exe.sig) | 428 | `1104334003b9d2ae3bceab3b0d0d13db9470ade89f812efc887ce27f1f1e5617` |
| [latest.json](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.52/latest.json) | 896 | `c92d6132b1644e82545d1cea3ea28b3b0d3b8ad5a0ad6d141de7c5f62b629d6d` |
| [LICENSE](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.52/LICENSE) | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| [SHA256SUMS](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.52/SHA256SUMS) | 449 | `5fdf0a0bd2f1dec2272b2d83e09b582506028fdc883656df317d27c99e21fac6` |
| [THIRD_PARTY_NOTICES.md](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.52/THIRD_PARTY_NOTICES.md) | 909,934 | `0f786e736f79483bab887cf833bbc5f436bfe93eec2677ddd5f257df183deb83` |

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

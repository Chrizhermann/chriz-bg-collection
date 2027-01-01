# Package acceptance for Chriz Easy BG 0.1.38 (collection 0.1.33)

Built on 2027-01-02 from [main at a9a2b7bf](https://github.com/Chrizhermann/chriz-bg-collection/commit/a9a2b7bf967927d59114131e7c4347642361e97b) after [PR #264](https://github.com/Chrizhermann/chriz-bg-collection/pull/264). The merged tree matched the tested PR. See the [release notes](release-notes-0.1.38.md).

- The [versioned release](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.38) is Latest. The [alpha updater feed](https://github.com/Chrizhermann/chriz-easy-bg/releases/download/alpha/latest.json) served the same bytes as the versioned feed.
- The [distribution README](https://github.com/Chrizhermann/chriz-easy-bg/commit/fd18eecc7019ab50e2413ddfed61faa41684afdb) lists the updated version and setup checksum.
- [Site PR #176](https://github.com/Chrizhermann/twitch-setup-chriz/pull/176) merged at [ce37faf9](https://github.com/Chrizhermann/twitch-setup-chriz/commit/ce37faf9c0908008daf204284590e6cbcbc6444b). The live [download page](https://bg.chrizfader.org/collection) was checked against the public installer.

## Scope

Campaign XP Caps uses the new dual-class level-up fix. The recommended BG plan still includes 501 components in 75 runs across 59 mods. The public component inventory matches the plan. The [Modpack release](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.41) describes the independent EET 2.7.3.0 lab tests and the separate update for existing games with alpha.40 and Campaign XP Caps. Updating the installer app alone leaves installed game files unchanged.

[Fresh intake](../manifest/evidence/release-intake-20270102-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml) verified Modpack v0.2.0-alpha.41 from `003d0456`. The ZIP has 10,360,772 bytes and SHA-256 `353e00dbc63145d832a48d674ee44e53bb795660af679335636028065994a30a`. All three recipes passed the native order check. All 69 declarations kept their numbers and names. Only the Modpack artifact ID changed in each recommended plan. The installer checks did not install a full game or play through a campaign.

## Verification

- The branch and PR passed all four checks, including workspace tests, frontend tests, Python, both Clippy checks, notices, unsigned NSIS packaging and bundled resource replacement. [Pins 164626753707](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53162737715/job/164626753707), [Pins 164626732836](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53162731369/job/164626732836), [Windows 164626752885](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53162737417/job/164626752885), [Windows 164626732728](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53162731365/job/164626732728).
- The PR run passed 1,725 workspace and 167 IWD Rust tests, with 22 and 3 opt-in tests excluded respectively. Frontend checks passed 590 BG and 36 IWD tests. Python reported 632 tests and seven skips. The unsigned CI update left exactly the 712 expected bundled entries for this product.
- Local checks covered both recipes, release differences, the pin list and the IWD hotpatch catalog. The standalone Challenge Mode test used pinned Rebalance 0.8.23 and Modpack alpha.41 because a local sibling checkout lacked the runtime. The package contract and WeiDU 249 install and uninstall on a synthetic fixture passed.
- The production dependency graph excluded test-hooks, test-documents and test-application-data. The setup and extracted `chriz-bg-app.exe` (29,793,792 bytes, SHA-256 `1caf4e8eab5a8ab00b512ce7ea19ed1a6bec2e1fdb282bcf4a82522ad0d2cf67`) had no test marker in ASCII or UTF-16LE. The executable matched the Cargo build after the single NSIS bundle marker substitution. Microsoft Defender reported no threats for either file.
- Tauri verified the setup using the bundled public key. The real updater downloaded and verified 0.1.37 to 0.1.38 over loopback and rejected changed bytes. The installer has no Windows Authenticode signature.

## Public downloads

All 7 assets were downloaded anonymously and matched the staged files. All entries in SHA256SUMS matched.

| Asset | Bytes | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.BG_0.1.38_x64-setup.exe` | 7,463,942 | `23c12a092e4dc48907ee04f66a2bf11b55ca3650002d53d11a692c361e7b9259` |
| `Chriz.Easy.BG_0.1.38_x64-setup.exe.sig` | 428 | `6e02061c7040c1a806aeeeae8df58dcc451879a5b8379857923c6bd7b855b00d` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `SHA256SUMS` | 538 | `e431e0a56b95eea6b0c9450d9f917448c3117a16607829b0ee605e9ce855ce4b` |
| `THIRD_PARTY_NOTICES.md` | 909,934 | `5ea193c32e59c6bdd18b009a280f680bf6d56cea3154b3f0e76466c588e9d8df` |
| `component-inventory.json` | 80,377 | `cc9c690cd0e19873ac4c6d84a29b250a76037764cc5d2f513151714b689f99ca` |
| `latest.json` | 993 | `7502ea43fe59f8aab3c583ed48b4a5d506aa526091a333e4a2fb3fa6501eb296` |

## Own mod release check

All 17 own mods were current. No holds.

```text
Our own mods (manifest/own-mods.toml); release check: every mod must be on its newest release or held

Read Chriz Easy BG: manifest, recipes/curated-full-current from this working tree
Read Chriz Easy IWD: recipes/iwd-current from this working tree

Mod                           Chriz Easy BG               Chriz Easy IWD      Newest                      State
BuffBot                       v1.19.0                     v1.19.0             v1.19.0                     newest
Chriz BG Modpack              v0.2.0-alpha.41             v0.2.0-alpha.41     v0.2.0-alpha.41             newest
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

OK: no installer is out of step.
```

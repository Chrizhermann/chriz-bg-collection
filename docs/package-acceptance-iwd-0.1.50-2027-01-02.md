# Package acceptance for Chriz Easy IWD 0.1.50 (collection 0.1.55)

Built on 2027-01-02 from [main at a9a2b7bf](https://github.com/Chrizhermann/chriz-bg-collection/commit/a9a2b7bf967927d59114131e7c4347642361e97b) after [PR #264](https://github.com/Chrizhermann/chriz-bg-collection/pull/264). The merged tree matched the tested PR. See the [release notes](release-notes-iwd-0.1.50.md).

- The [versioned release](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.50) is Latest. The [updates updater feed](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json) served the same bytes as the versioned feed.
- The [distribution README](https://github.com/Chrizhermann/chriz-easy-iwd/commit/d5cb4a4e52b14d4a0b393c555138ff98af564448) lists the updated version and setup checksum.
- [Site PR #176](https://github.com/Chrizhermann/twitch-setup-chriz/pull/176) merged at [ce37faf9](https://github.com/Chrizhermann/twitch-setup-chriz/commit/ce37faf9c0908008daf204284590e6cbcbc6444b). The live [download page](https://bg.chrizfader.org/iwd) was checked against the public installer.

## Scope

Icewind Dale takes the same Modpack archive. Its recipe excludes Campaign XP Caps (650, 651 and 652). The recommended setup keeps 160 components in 39 runs across 38 mods with 18 recruitable companions. Hotpatch base iwd-0.1.55 matches the new recipe. Existing games require no action.

[Fresh intake](../manifest/evidence/release-intake-20270102-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml) verified Modpack v0.2.0-alpha.41 from `003d0456`. The ZIP has 10,360,772 bytes and SHA-256 `353e00dbc63145d832a48d674ee44e53bb795660af679335636028065994a30a`. All three recipes passed the native order check. All 69 declarations kept their numbers and names. Only the Modpack artifact ID changed in each recommended plan. The installer checks did not install a full game or play through a campaign.

## Verification

- The branch and PR passed all four checks, including workspace tests, frontend tests, Python, both Clippy checks, notices, unsigned NSIS packaging and bundled resource replacement. [Pins 164626753707](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53162737715/job/164626753707), [Pins 164626732836](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53162731369/job/164626732836), [Windows 164626752885](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53162737417/job/164626752885), [Windows 164626732728](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/53162731365/job/164626732728).
- The PR run passed 1,725 workspace and 167 IWD Rust tests, with 22 and 3 opt-in tests excluded respectively. Frontend checks passed 590 BG and 36 IWD tests. Python reported 632 tests and seven skips. The unsigned CI update left exactly the 235 expected bundled entries for this product.
- Local checks covered both recipes, release differences, the pin list and the IWD hotpatch catalog. The standalone Challenge Mode test used pinned Rebalance 0.8.23 and Modpack alpha.41 because a local sibling checkout lacked the runtime. The package contract and WeiDU 249 install and uninstall on a synthetic fixture passed.
- The production dependency graph excluded test-hooks, test-documents and test-application-data. The setup and extracted `chriz-easy-iwd.exe` (29,745,664 bytes, SHA-256 `0575fd8d25f01bac620e0e04545560c25ba58884ef088627f21dc51013cdf8f7`) had no test marker in ASCII or UTF-16LE. The executable matched the Cargo build after the single NSIS bundle marker substitution. Microsoft Defender reported no threats for either file.
- Tauri verified the setup using the bundled public key. The real updater downloaded and verified 0.1.49 to 0.1.50 over loopback and rejected changed bytes. The installer has no Windows Authenticode signature.

## Public downloads

All 6 assets were downloaded anonymously and matched the staged files. All entries in SHA256SUMS matched.

| Asset | Bytes | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.IWD_0.1.50_x64-setup.exe` | 7,367,369 | `4577b765ced94372a409d45453af2c06a6d17ebaa008339f4bdfd8cb5e64193a` |
| `Chriz.Easy.IWD_0.1.50_x64-setup.exe.sig` | 428 | `00f9cad054b1cdec667a726e24ffac9a064903f14a9f1ca9aeacf0a32bc0763c` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `SHA256SUMS` | 449 | `2b1525e839aff37f5626d1220a0ae7d25be81e5094546c1ed24c56c97c4604b7` |
| `THIRD_PARTY_NOTICES.md` | 909,934 | `5ea193c32e59c6bdd18b009a280f680bf6d56cea3154b3f0e76466c588e9d8df` |
| `latest.json` | 933 | `47f014b295ff39a9b1462a20e1877fe7e36fe117584ddffd0dda54ba7095ff9e` |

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

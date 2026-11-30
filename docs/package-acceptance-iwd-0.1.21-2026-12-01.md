# Chriz Easy IWD 0.1.21 package acceptance

Status: source checks, final package verification, updater-signature acceptance, and the
Defender scan below passed. Version **0.1.21**, its update channel, the distribution README, and
[bg.chrizfader.org](https://bg.chrizfader.org/iwd) are public and verified.

## Source and scope

- **Build source:** `main` at `d76f23c5` (`Merge pull request #181`),
  merging [PR #181](https://github.com/Chrizhermann/chriz-bg-collection/pull/181)
  (`74fe882b` + `e657f104`).
- **App and recipe:** **0.1.21** and collection **0.1.28** (`supersedes = "0.1.27"`, hotpatch base
  `iwd-0.1.28`, SHA-256 `0c6cd4a4df73ca6f67a8bcdd7a16588858d6cffb594a6b5469fc7563645a91c8`),
  with **152 default components across 37 install runs and 36 mods**, and **18 recruitable
  companions**.
- **Changes since 0.1.20 (collection 0.1.27):**
  - **Chriz IWD Encounters v0.3.6** (`chriz-iwd-encounters-v0.3.6.zip`, `802,896` bytes, SHA-256
    `15f0fb3f1030f85b0d0f1ee8b27db9cd8a7fdde737c17dc62d1c71665910ed16`, `tp2_sha256`
    `d1023c09424b8ca59d626225bb0b65c1144ad0e38125f2e8cd3cc2f3b3e59e9b`):
    - Remixes Upper Dorn's Deep (`AR6002`) at the first bridge into a dedicated three-commander
      Drow ambush (*Drow Rift-Sorcerer*, *Priestess of Lolth*, *Drow House Blademaster*) while
      cleaning up side-corridor caster spam.
    - Rebalances placed and scripted `SHOUT` / `ATTACKED_BY` caster pileups across Dragon's Eye
      (`AR4003`–`AR4005`), Severed Hand (`AR5003`, `AR5202`, *Shadowed Elven Necromancer*),
      Marketh's Kraken Quarters (`AR8004`), and optional Heart of Winter (`AR9200`–`AR9400`,
      `AR9602`), while preserving `102.6%–115.0%` Chapter 1–6 XP parity against Vanilla.
  - **Hotpatch `chriz-iwd-encounters-0.3.6-caster-clusters` (`426`):** updates existing
    `0.1.15`–`0.1.20` (`iwd-0.1.16`..`iwd-0.1.27`) installations in place without shifting
    `dialog.tlk` entries (`230/230` install checks passed on live campaign verification).

## Automated source checks & package verification

- Local test & lint gates passed (`tools/own_mod_pins.py check --release`, `cargo fmt --all --check`,
  `cargo test -p chriz-bg-engine`, `cargo clippy -p chriz-bg-engine --all-targets -- -D warnings`,
  `cargo test -p chriz-bg-app --no-default-features --features iwd`,
  `cargo clippy -p chriz-bg-app --all-targets --no-default-features --features iwd -- -D warnings`,
  `python -m unittest discover -s tools/tests` `496 passed, 1 skipped`, `vitest` `36/36` files,
  and `vite build --mode iwd`), plus GitHub CI on PR #181.
- Built from detached `origin/main` (`d76f23c5`), verified zero `CHRIZ_BG_COLLECTION_TEST_*`
  strings in exe and setup, signed temporarily using the retrieved Bitwarden signing key
  (`TEMP_IWD_KEY_REMOVED=True` immediately after signing):
  - `built_update_signature_matches_the_bundled_public_key`: ok.
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`0.1.20` -> `0.1.21`): ok.
  - Microsoft Defender (`MpCmdRun.exe -Scan -ScanType 3` outside dev exclusion): found no threats
    (`DEFENDER_EXIT=0`).

## Published artifacts

- **Release:** [v0.1.21](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.21):
  - `Chriz.Easy.IWD_0.1.21_x64-setup.exe` (`7,158,260` bytes), SHA-256
    `9f2007e1455c42e9ba8ad3b4cebd4bc932c1406538af618e11e0e177e9c682e3`
  - `Chriz.Easy.IWD_0.1.21_x64-setup.exe.sig` (`428` bytes), SHA-256
    `531ee3e278ac6e6c5ee2b31c35b9afca7b6b27eeb1eeeca1c6bcaf02f5a305d8`
  - `latest.json` (`1,150` bytes, `pub_date` `2026-11-30T22:26:19Z`, `recipe_version` `0.1.28`),
    SHA-256 `ac0be40f82d9df06c8063740e791f1242249c74f2488a3d2ae14528d6b3c9f70`
  - `SHA256SUMS` (`449` bytes, SHA-256
    `163c03885c2743a0527ed9a6c6ecc77ffcbc7d03f75a7b94a01c17314dab75b6`),
    `LICENSE` (`1,097` bytes, SHA-256
    `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19`),
    `THIRD_PARTY_NOTICES.md` (`909,907` bytes, SHA-256
    `8e633cd93a91c6d80b57775367c9960f4b116686060fb29974996f900ec05779`) —
    all six assets downloaded anonymously (`curl.exe -fsSL`) and matched against `SHA256SUMS`.
- **Update channel:** [updates/latest.json](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json)
  verified serving `0.1.21` (`sha256:ac0be40f82d9df06c8063740e791f1242249c74f2488a3d2ae14528d6b3c9f70`).
- **Distribution README:** Updated on `Chrizhermann/chriz-easy-iwd` at commit
  [`9788733`](https://github.com/Chrizhermann/chriz-easy-iwd/commit/97887335ff470126329ef5aedfb9d95e53fa2bc5).
- **Website:** Synced on [bg.chrizfader.org](https://bg.chrizfader.org/iwd) via
  [PR #128](https://github.com/Chrizhermann/twitch-setup-chriz/pull/128) (`72d4bd9`).

## Not covered

- A full fresh 37-run app-driven WeiDU installation for collection 0.1.28 was not re-run end-to-end
  (`Chriz IWD Encounters v0.3.6` passed all four two-pass WeiDU overwrite scenarios `base`,
  `edited`, `embedded`, and `stack` plus `230/230` checks on a live full-stack installation).
- Neither the NSIS setup nor `chriz-easy-iwd.exe` was launched interactively on the host.
- `Chriz Easy BG 0.1.9` (`BG Rebalance v0.8.14` #303 already pinned on `main`) remains waiting for
  `cebg-updater.key` before packaging & signing.

# Chriz Easy IWD 0.1.20 package acceptance

Status: source checks, final package verification, updater-signature acceptance, and the
Defender scan below passed. Version **0.1.20**, its update channel, and the distribution README
are public and verified.

## Source and scope

- **Build source:** `main` at `5379040a` (`Merge pull request #179`),
  merging [PR #179](https://github.com/Chrizhermann/chriz-bg-collection/pull/179)
  (`39789070` + `6611372`).
- **App and recipe:** **0.1.20** and collection **0.1.27** (`supersedes = "0.1.26"`, hotpatch base
  `iwd-0.1.27`, SHA-256 `99ef6459531cca3a77abe359b36df4d0a15eae20f8070b4858f2409341902451`),
  with **152 default components across 37 install runs and 36 mods**, and **18 recruitable
  companions**.
- **Changes since 0.1.19 (collection 0.1.26):**
  - **BG Rebalance v0.8.14** (component `303` default ON): ensures all Fire Shields, Frost Shields,
    Fire/Frost Salamander auras, shapeshifted Salamanders, Elemental Transformations, and kit auras
    block and disperse *Summon Insects*, *Insect Plague*, and *Creeping Doom* for new
    installations (also pinned on `main` for the upcoming `Chriz Easy BG 0.1.9` release).

## Automated source checks & package verification

- Local test & lint gates passed (`tools/own_mod_pins.py`, `cargo fmt --check`,
  `cargo test -p chriz-bg-engine`, `cargo test -p chriz-bg-app`, `iwd_bridge`,
  `pytest tools/tests` `494 passed, 1 skipped`, `vitest` `575/575`, and `vite build --mode iwd`),
  plus GitHub CI (`Windows x64 checks and unsigned package` and `Same newest release of our mods`).
- Built from detached `origin/main` (`5379040a`), verified zero `CHRIZ_BG_COLLECTION_TEST_*`
  strings in exe and setup, signed temporarily using the retrieved Bitwarden signing key
  (`KEY_DELETED=True` immediately after signing):
  - `built_update_signature_matches_the_bundled_public_key`: ok.
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`0.1.19` -> `0.1.20`): ok.
  - Microsoft Defender (`MpCmdRun.exe -Scan -ScanType 3`): found no threats (`exit 0`).

## Published artifacts

- **Release:** [v0.1.20](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.20):
  - `Chriz.Easy.IWD_0.1.20_x64-setup.exe` (`7,156,412` bytes), SHA-256
    `15d6b5c2fae5376ca595f422c77893b8a3a4ee966929daf82f173707fd1f40fc`
  - `Chriz.Easy.IWD_0.1.20_x64-setup.exe.sig` (`428` bytes), SHA-256
    `3091ff7668c21b59bd80fba8cf83bc4b33a2468723358864e7371c0eed6e085c`
  - `latest.json` (`1,066` bytes, `pub_date` `2026-11-30T01:02:33Z`, `recipe_version` `0.1.27`),
    SHA-256 `ff41b84de2057d43149ec2b461adf821ec33556be152d8cad29184f299fe5aa3`
  - `SHA256SUMS` (`449` bytes, SHA-256
    `727b32d6dbf91428867848dbba46a6475cc5d6466975672c44355458b28e0f71`),
    `LICENSE` (`1,097` bytes, SHA-256
    `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19`),
    `THIRD_PARTY_NOTICES.md` (`909,907` bytes, SHA-256
    `8e633cd93a91c6d80b57775367c9960f4b116686060fb29974996f900ec05779`) —
    all six assets downloaded anonymously (`curl.exe -fsSL`) and matched against `SHA256SUMS`.
- **Update channel:** [updates/latest.json](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json)
  verified serving `0.1.20`.
- **Distribution README:** Updated on `Chrizhermann/chriz-easy-iwd` at commit
  [`f5b4784`](https://github.com/Chrizhermann/chriz-easy-iwd/commit/f5b47847551ffc053db0742ddca368adc665c710).

## Not covered

- A full combined app-driven 37-run WeiDU installation and full IWD campaign playthrough remain
  pending for collection 0.1.27 (`Chriz BG Magic v0.2.2` / `BG Rebalance` #303 behavior passed
  31/31 live lab checks in BG2:EE quiet lab).
- Neither the NSIS setup nor `chriz-easy-iwd.exe` was launched interactively on the host.
- `Chriz Easy BG 0.1.9` (`BG Rebalance v0.8.14` #303 already pinned on `main`) remains waiting for
  `cebg-updater.key` before packaging & signing.

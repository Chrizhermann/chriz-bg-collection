# Chriz Easy IWD 0.1.19 package acceptance

Status: source checks, final package verification, updater-signature acceptance, and the
Defender scan below passed. Version **0.1.19**, its update channel, the distribution README,
and the deployed website are public and verified.

## Source and scope

- **Build source:** `main` at `419396fd` (`Merge pull request #177 from Chrizhermann/release/iwd-0.1.19`),
  merging [PR #177](https://github.com/Chrizhermann/chriz-bg-collection/pull/177) (`142fcfbf` + `cfce2492`),
  after [PR #176](https://github.com/Chrizhermann/chriz-bg-collection/pull/176) (`c94eeaff`).
- **App and recipe:** **0.1.19** and collection **0.1.26** (`supersedes = "0.1.25"`, hotpatch base
  `iwd-0.1.26`, SHA-256 `fcbb1e606e7d647d8771dd796bf15cc01d2af2ddfbc77b4433e8f65201a8ae8e`),
  with **151 default components across 37 install runs and 36 mods**, and **18 recruitable
  companions**.
- **Changes since 0.1.18 (collection 0.1.24):**
  - **Chriz IWD Encounters v0.3.5** (`310` & hotpatch `315` `chriz-iwd-encounters-0.3.5-yxunomei`
    for `iwd-0.1.6`..`iwd-0.1.25`): replaces SCS 35.21's repeating Throne of Bhaal Marilith loops
    on Yxunomei with a calibrated `235 HP` Chapter 2 boss at Caster Level `12` (`1×` opening
    *Stoneskin* + `1×` `24 s` *Protection from Magical Weapons*, Heartstone Gem *True Sight*,
    ~`40 s` *Cloudkill*, Lv-`11` Abjuration *Remove Magic*, `2×` *Defiled Temple Histachii* brood
    at `0 XP`, `< 50 %` six-armed Blood War backline frenzy with 2nd *Stoneskin* + `18 s` *Blade
    Barrier* + `12 s` *Improved Haste*, and `2` spawned Yuan-ti Mages).
  - **Chriz BG Modpack v0.2.0-alpha.24** (pinned in collection `0.1.25` via PR #176): adds default
    EEex **Merchant Vigilance, Store Stealing & Fence Economy** (`701`) alongside `470` and `690`.

## Automated source checks & package verification

- Local full test & lint suite passed (`tools/own_mod_pins.py check --release` `OK: no installer is out of step.`,
  `491` Python tests, `cargo fmt`, `chriz-bg-engine` tests + clippy, `chriz-bg-app` IWD tests + clippy,
  and `36` Vitest + Vite IWD build).
- Built with `createUpdaterArtifacts = false` from detached `origin/main` (`419396fd`), verified
  zero `CHRIZ_BG_COLLECTION_TEST_*` strings (ASCII and UTF-16LE, `NO_TEST_HOOK_STRINGS_OK_IWD=True`),
  signed temporarily using the retrieved Bitwarden signing key (`TEMP_IWD_KEY_REMOVED=True` verified
  immediately after):
  - `built_update_signature_matches_the_bundled_public_key`: ok (`0.11s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`0.1.18` → `0.1.19`): ok (`0.45s`).
  - Microsoft Defender (`MpCmdRun.exe -Scan -ScanType 3`): found no threats (`DEFENDER_EXIT=0`).

## Published artifacts & website

- **Release:** [v0.1.19](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.19),
  published `2026-11-29T22:21:58Z`:
  - `Chriz.Easy.IWD_0.1.19_x64-setup.exe` (`7,158,279` bytes), SHA-256
    `67514fb129516108f32e06462d8ebacd4a20a9e5f5be4dbb4e7ce1e0d2ae053d`
  - `Chriz.Easy.IWD_0.1.19_x64-setup.exe.sig` (`428` bytes), SHA-256
    `2082aa34816ec19bb27ee732afd16da9d4730dda6c63bdf9c08986c3150bd7c6`
  - `latest.json` (`1,225` bytes, `pub_date` `2026-11-29T22:20:01Z`, `recipe_version` `0.1.26`),
    SHA-256 `cc72345cb2452ddd286a2fe9f44ef2c3e8a640821fc611359510d35030c5b1e9`
  - `SHA256SUMS` (`449` bytes, SHA-256 `bf353754fd6ad735a96ca13c7042f57b7bc9eccce1ea7ddaed1b9b94a6f9ff43`),
    `LICENSE` (`1,097` bytes, SHA-256 `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19`),
    `THIRD_PARTY_NOTICES.md` (`909,907` bytes, SHA-256 `8e633cd93a91c6d80b57775367c9960f4b116686060fb29974996f900ec05779`) —
    all six assets downloaded anonymously (`curl.exe -fsSL`) and matched against `SHA256SUMS`.
- **Update channel:** [updates/latest.json](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json)
  verified (`cc72345cb2452ddd286a2fe9f44ef2c3e8a640821fc611359510d35030c5b1e9`; prior `0.1.18`
  `latest.json` was `1,047` bytes, SHA-256
  `05dd0077737f3b539df08e43729876b55e09af25fa957adec8d530b170fb399b`).
- **Distribution README:** Updated on `Chrizhermann/chriz-easy-iwd` at commit
  [`2c04f47`](https://github.com/Chrizhermann/chriz-easy-iwd/commit/2c04f4736773f9d1cecdd6724fde87b1b8266c3a).
- **Website:** Verified live at [bg.chrizfader.org/iwd](https://bg.chrizfader.org/iwd) and
  [bg.chrizfader.org/iwd-encounters](https://bg.chrizfader.org/iwd-encounters) via
  [twitch-setup-chriz PR #126](https://github.com/Chrizhermann/twitch-setup-chriz/pull/126)
  (`cd369bc7b0eec5acda20f607c3550f98ffbdcfe9`).

## Not covered

- A full combined app-driven 37-run WeiDU installation and full IWD campaign playthrough remain
  pending for collection 0.1.26 (component `315` was installed and verified on `Chriz Easy IWD Stream 2`).
- Neither the NSIS setup nor `chriz-easy-iwd.exe` was launched interactively on the host.

# Chriz Easy IWD 0.1.18 package acceptance

Status: source checks, final package verification, updater-signature acceptance, and the
Defender scan below passed. Version **0.1.18**, its update channel, the distribution README,
and the deployed website are public and verified.

## Source and scope

- **Build source:** `main` at `a337be8491a72ea7d57e4008f37498435c16220b`, the merge of
  [PR #174](https://github.com/Chrizhermann/chriz-bg-collection/pull/174) (`e1a251e1de563cec213048f2842a913e48bb20b1`),
  after [PR #173](https://github.com/Chrizhermann/chriz-bg-collection/pull/173) (`b83d6afdecbac6cb256255f4ca836757e2cc2ef9`),
  [PR #171](https://github.com/Chrizhermann/chriz-bg-collection/pull/171), and
  [PR #162](https://github.com/Chrizhermann/chriz-bg-collection/pull/162).
- **App and recipe:** **0.1.18** and collection **0.1.24** (`supersedes = "0.1.23"`, hotpatch base
  `iwd-0.1.24`, SHA-256 `750b41f5b7cb425239a2d2565ce0a8e4a12310dbd673ab5668a5443a3678df4c`),
  with **150 default components across 37 install runs and 36 mods**, and **18 recruitable
  companions**.
- **Changes since 0.1.17 (collection 0.1.22):**
  - **Chriz IWD Party AI v0.1.0** (component `0`, default ON without EEex): restores BG-style
    Advanced AI and repairs player scripts so idle AI actions never interrupt manual player
    orders or Shamanic Dance.
  - **Chriz BG Modpack v0.2.0-alpha.23** (from `v0.2.0-alpha.21`): enables **Fast Traps** (`690`)
    by default with EEex alongside `470`, adds optional Challenge Mode **Disable Quick Loot during
    combat** (`696`), and keeps optional mutually exclusive unpaused-inventory modes (`699` /
    `700`, added in `v0.2.0-alpha.22`).
  - **BG Rebalance v0.8.13** pinned alongside Round Clock (`361`).
  - **BG Radar Overlay `3.0.3.1`** native injection and backup runtime exclusions ([PR #162](https://github.com/Chrizhermann/chriz-bg-collection/pull/162)).

## Automated source checks & package verification

- PR #174 checks: `Own mod pins` ([46239836498](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/46239836498) / [46239828337](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/46239828337))
  and `Windows x64 checks and unsigned package` ([46239836510](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/46239836510) / [46239828357](https://github.com/Chrizhermann/chriz-bg-collection/actions/runs/46239828357)) passed.
- Own-mods release check passed on `a337be84` at `2026-11-29T08:25:59.8409593Z` (`OK: no installer is out of step.`).
- Built with `createUpdaterArtifacts = false` from detached `origin/main` (`a337be84`), verified
  clean `cargo tree` (`CARGO_TREE_CLEAN_IWD=True`) and zero `CHRIZ_BG_COLLECTION_TEST_*` strings
  (ASCII and UTF-16LE, `NO_TEST_HOOK_STRINGS_OK_IWD=True`), signed temporarily using the
  retrieved Bitwarden signing key (`TEMP_IWD_KEY_REMOVED=True` verified immediately after):
  - `built_update_signature_matches_the_bundled_public_key`: ok (`0.10s`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`0.1.17` → `0.1.18`): ok (`0.43s`).
  - Microsoft Defender (`MpCmdRun.exe -Scan -ScanType 3`, product `4.18.26100.4`, engine
    `1.1.26100.4`, security intelligence `1.463.516.0`): found no threats.

## Published artifacts & website

- **Release:** [v0.1.18](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.18),
  published `2026-11-29T08:33:27Z`:
  - `Chriz.Easy.IWD_0.1.18_x64-setup.exe` (`7,153,034` bytes), SHA-256
    `758c7d0f26b5f34c9bad2eef5f427bf125119cef0de0cabbcec5ffe01e9cfac0`
  - `Chriz.Easy.IWD_0.1.18_x64-setup.exe.sig` (`428` bytes), SHA-256
    `018571337ed1cf98f0ed79e70cac283c4884a97ce615e7f84fe3016064485d4c`
  - `latest.json` (`1,047` bytes, `pub_date` `2026-11-29T08:32:26Z`, `recipe_version` `0.1.24`),
    SHA-256 `05dd0077737f3b539df08e43729876b55e09af25fa957adec8d530b170fb399b`
  - `SHA256SUMS` (`449` bytes, SHA-256 `4d036f600aad7812e0e9a90f19a344b5240e53cc0b8c702d0198b8e51b440257`),
    `LICENSE` (`1,097` bytes, SHA-256 `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19`),
    `THIRD_PARTY_NOTICES.md` (`892,416` bytes, SHA-256 `2de7aec907a7ab4da8535ee25e333b94fe03d5b032f056a177ad05c205353532`) —
    all six assets downloaded anonymously (`curl.exe -fsSL`) and matched against `SHA256SUMS`.
- **Update channel:** [updates/latest.json](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/updates/latest.json)
  verified anonymously (`05dd0077737f3b539df08e43729876b55e09af25fa957adec8d530b170fb399b`; rollback
  copy for `0.1.17` `latest.json` `1,109` bytes, SHA-256
  `dea82b98ec58ebac25ae00c9847425f1984a36ad7469c81a6e9cb3d16bdaa07c`).
- **Distribution README:** Updated on `Chrizhermann/chriz-easy-iwd` at commit
  [`18b5db8`](https://github.com/Chrizhermann/chriz-easy-iwd/commit/18b5db8dcedcc8280443ea8e79fd9a8de197a5cf).
- **Website:** Verified live at [bg.chrizfader.org/iwd](https://bg.chrizfader.org/iwd) via
  [twitch-setup-chriz PR #119](https://github.com/Chrizhermann/twitch-setup-chriz/pull/119)
  (`55be569d60c198d62ff3d04b38f3a30d7357b8a0`).

## Not covered

- A full combined app-driven 37-run WeiDU installation and full IWD campaign playthrough remain
  pending for collection 0.1.24.
- Neither the NSIS setup nor `chriz-easy-iwd.exe` was launched interactively on the host.

# Chriz Easy IWD 0.1.22 — Package Acceptance (2026-12-01)

Release of **Chriz Easy IWD 0.1.22** (collection **0.1.29**, hotpatch base `iwd-0.1.29`) pinning
**Chriz BG Modpack v0.2.0-alpha.25** (`702` *Classic Grouped Weapon Proficiencies*, default ON, pure
WeiDU without EEex dependency).

## Source & Pin Commits

- **chriz-bg-modpack:** [PR #33](https://github.com/Chrizhermann/chriz-bg-modpack/pull/33) merged at
  `40a9a19d2866e4f94aeaa8529eddc4edaf6cc3d8` (`v0.2.0-alpha.25`).
- **chriz-bg-collection:** [PR #183](https://github.com/Chrizhermann/chriz-bg-collection/pull/183)
  (`cc159a6edf341b875d82099273754a3ab2fe39df` + `8fafadb3`), merged to `main` at
  `147fb2524d416c58d759f7891b5d63a27940fc17`.
- Hotpatch base `iwd-0.1.29` `content_sha256`:
  `4ec61bbaa042bffd66ffcd5ce08215255e2c867a902f5e3187e6b4082dbb1a5e`.

## Verification Gates

- `python -I tools/own_mod_pins.py check --release`: exit `0` (`OK: no installer is out of step.`).
- `python -m unittest discover -s tools/tests`: `500` tests (`OK`, `skipped=1`).
- `cargo fmt --all -- --check`: exit `0`.
- `cargo test --locked --workspace --no-fail-fast`: exit `0`.
- `cargo clippy --locked --workspace --all-targets -- -D warnings`: exit `0`.
- `app/` JS checks (`npm run check`, `vitest run tests/iwd-flavor.test.ts --mode iwd`, `npm run build -- --mode iwd`): exit `0` (`575` unit/app tests + `27` IWD flavor tests passed).
- IWD Tauri flavor Rust suite & clippy (`TAURI_CONFIG=app/src-tauri/tauri.iwd.conf.json`): `72 + 65 + 14 + 7 + 3 + 2` passed (`ignored=3` env-gated release tests), clippy `-D warnings` exit `0`.
- Release binary test-marker check (`CHRIZ_BG_COLLECTION_TEST_` in `chriz-easy-iwd.exe` and `Chriz Easy IWD_0.1.22_x64-setup.exe`): `0` matches.
- Signed updater acceptance tests against `tauri.iwd.conf.json`:
  - `built_update_signature_matches_the_bundled_public_key`: `ok` (`1 passed`).
  - `real_tauri_updater_downloads_and_verifies_the_signed_nsis` (`0.1.21` -> `0.1.22`): `ok` (`1 passed`).
- Windows Defender offline file scan (`MpCmdRun.exe -Scan -ScanType 3`): exit `0` (`found no threats`).

## Published Assets (`v0.1.22` & `updates` channel)

Published to [`Chrizhermann/chriz-easy-iwd` `v0.1.22`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.22)
and updated on [`updates`](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/updates); all
assets downloaded anonymously via `curl.exe -fsSL` and verified against `SHA256SUMS`:

| File | Bytes | SHA-256 |
| --- | ---: | --- |
| `Chriz.Easy.IWD_0.1.22_x64-setup.exe` | 7,160,101 | `101d25e3ffebd3be1226d5067535da074844784f3550d9bdd96d4e06bf72a793` |
| `Chriz.Easy.IWD_0.1.22_x64-setup.exe.sig` | 428 | `8599476fd9419a9e6cdc2b9c4d593ff78b339fdb4baa127b6980386f7970486c` |
| `latest.json` (`v0.1.22` + `updates`) | 1,484 | `4751eb46eb3bb1c9e1ca30a71ff1bd7ee37ad46bfcbf41d49b2ad422a85a4b2e` |
| `SHA256SUMS` | 449 | `ae899567b25e75dd3f15b49bcea3cea690dc4f4c34dc9972a19838282d4e400f` |
| `LICENSE` | 1,097 | `554232c3c694355ec4d60fd6fd9d4a3cc30b9f03e280bfc5979d96b6d656db19` |
| `THIRD_PARTY_NOTICES.md` | 909,907 | `8e633cd93a91c6d80b57775367c9960f4b116686060fb29974996f900ec05779` |

## Downstream Sync

- **`Chrizhermann/chriz-easy-iwd` `README.md`:** updated on `main` (`a641b85` + `d31feea`).
- **`Chrizhermann/twitch-setup-chriz` (`bg.chrizfader.org`):** synced in [PR #129](https://github.com/Chrizhermann/twitch-setup-chriz/pull/129) (commit `34d878c5935f40aaf9848b158cb0beb57cad5dd2`, `183/183` site tests passing).
- **`Chriz Easy BG 0.1.9`:** `Chriz BG Modpack v0.2.0-alpha.25` (`701` & `702`, `385` base / `480` curated default components) and `BG Rebalance v0.8.14` (`303`) are pinned on `main`, awaiting `cebg-updater.key` for packaging and publication.

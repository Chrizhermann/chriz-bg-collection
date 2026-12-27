# Chriz Easy BG 0.1.28

**Bundled collection:** `0.1.25` (supersedes `0.1.24`)
**Recommended setup:** `490` default components across `73` install runs and `59` mods
**Installer build:** Windows x64 NSIS setup with in-app updater feed (`alpha` channel)

## Highlights

- **Chriz Item Randomiser v1.1.2 replaces legacy Item Randomiser v8.1.1:**
  - Installs `cir/cir.tp2` in `post-eet-end` (immediately before `buffbot-bg2` in `manifest`, and immediately before `klatu-armor-thieving-bg2` → `buffbot-bg2` in `curated-full-current`) with components `[0, 9000, 10200, 10210]` by default under recommended SCS settings (`10300` stays available when SCS component `8040` is disabled), zero WeiDU prompts, and a default-ON **Chriz Item Randomiser** Main Choice switch in the installer (removing legacy toggles `500`, `510`, `530`, `540`, `560`, and `570`).
  - Automatically applies the recommended default CIR configuration headlessly at the end of installation (disabling cursed-item disguises when Modpack component `630` *Hide Unidentified Item Appearance* is selected), so every new game shuffles items cleanly without manual post-install setup.
  - Adds a **Configure Item Randomiser** button on the launcher home screen (`cir\cir-configurator.exe`) to customize presets and item pools for your next new game.
  - Removes the `item-randomiser` hold in `manifest/own-mods.toml` and documents the follow-up design in [`docs/plans/2026-12-28-run-modes-randomiser-and-certificates.md`](plans/2026-12-28-run-modes-randomiser-and-certificates.md).
- **Carries everything from [`0.1.27`](release-notes-0.1.27.md)** (`SoD Remix v0.6.19` direct `BD0103` palace start, post-Council Korlasz, silent XP & pre-SoD Skip menu).

## Verification

- Verified live in an isolated Quiet Lab (`EET 2.7.3.0 + EEex v1.3.1` LuaJIT): headless `cir_setup` applied `eet-original` in `38.12s` with `0` orphan processes, configurator state persisted `cebg-default`, and two consecutive fresh BG1 New Games launched cleanly with distinct randomiser seeds (`615618902` vs. `587735464`), `flpr_state == 2`, zero error logs, zero audio, and `0x00000000` exits.
- Verified across `chriz-bg-collection` unit/integration suites and independent cross-agent review; final signed packaging, updater signature/download verification, and Windows Defender scans are recorded in `docs/package-acceptance-0.1.28-2026-12-28.md` after release.
- Existing installations and saves stay unchanged until you start a new installation.

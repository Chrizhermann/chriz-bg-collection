# Chriz Easy BG 0.1.27

**Bundled collection:** `0.1.24` (supersedes `0.1.23`)  
**Recommended setup:** `495` default components across `73` install runs and `59` mods  
**Installer build:** Windows x64 NSIS setup with in-app updater feed (`alpha` channel)

## Highlights

- **SoD Remix `v0.6.19` — Clean Palace Start, Post-Council Korlasz, Silent XP & Pre-SoD Skip Menu:**
  - **True direct start in the Ducal Palace (`140`, `145`, `160`):** Patches `SODSTRTA.2DA` and `SODSTPOS.2DA` straight to `BD0103` so Korlasz's skipped starting dungeon (`BD0120`) never loads on either a fresh SoD start or a BG1→SoD import (eliminating the dungeon flash, transition waits, `bdrejuve` sound spam, 30k gold ping-pong, and dungeon journal chimes), migrates essential `BD0120`/`BDINTRO` bootstrap (EET `NEWGAME_SOD` + Bhaalspawn abilities `SPIN101–106`, staged starter gear, third-party mod `BDINTRO` companion rewires) cleanly into `BD0103.BCS`, and zeroes the static `BDIMOEN` schedule.
  - **Palace flow & post-War-Council Korlasz (`150`, `170`, `177`, `180`):** Adds an opening *The Ducal Palace Celebration* quest journal entry and pre-celebration servant directions, and moves Korlasz's jailbreak spawn, stairs hint, basement trap, and breakout dialog to after the War Council (`CSR_COUNCIL_DONE`), so direct SoD starters can recruit Baldur's Gate companions and shop first.
  - **Silent, consolidated XP payouts (`175`–`177`, `215`, `220`, `225`, `260`/`265`, `270`):** Replaces stacked per-character `AddXPObject` audio chimes with clean-room silent MR-bypassing `op104` XP rewards (`lib/xp_silent.tpa`) plus one feedback line, and consolidates back-to-back party XP blocks.
  - **SoD & BG2 direct-start fixes (`198`, `294`):** Fresh SoD starts (`NEWGAME_SOD=1`) ignore EET's unfreed BG1 Branwen statue flag so Branwen spawns normally in `BD0010` (BG1 imports still respect a petrified statue), and direct BG2:SoA starts (`NEWGAME_SOA=1`) never invoke `#294`'s Imoen dual-class helper.
  - **Pre-SoD 3-choice Skip Menu (`910`, `292`–`294`):** Opens right after BG1's `ENDMOVIE` in `BDSODTRN.BCS` (before `SODCIN01` and `BD0103`) as a standalone UI-mod-safe EEex in-game modal (automatic dialog fallback without EEex) with confirmation: *Play Siege of Dragonspear*, *Skip SoD (Keep Current XP)*, or *Skip SoD (+250,000 XP)* (silent `csrxp910.spl` in `AR0602`, with explicit Challenge Mode warning and `CSR_SOD_SKIPPED` / `CSR_SOD_SKIP_XP_BOOST` global flags).
- **Carries everything from [`0.1.26`](release-notes-0.1.26.md)** (15-switch live Challenge Mode menu, Wave-1 EEex toggles, Modpack sync, and Kitpack fixes).

## Verification

- Verified `chriz-sod-remix v0.6.19` across all 598 offline regression tests, WeiDU 249 parse checks across all 98 TPA libraries, and 5/5 live 2.7.3.0 EET + EEex v1.3.1 + LeUI-SoD quiet-lab scenarios (direct `BD0103` start, all three `#910` Skip modal paths + visual screenshots, and BG2:SoA direct start).
- Verified across `chriz-bg-collection` unit/integration suites (`own_mod_pins.py check --release`, `cargo test --locked --workspace`, `clippy`, frontend checks, Python recipe/curation suites, third-party notices), clean signed Windows packaging, updater signature/download verification (`0.1.26` -> `0.1.27`), and Windows Defender custom scans.
- Existing installations and saves stay unchanged until you start a new installation.

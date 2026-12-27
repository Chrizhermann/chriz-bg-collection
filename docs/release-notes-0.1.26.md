# Chriz Easy BG 0.1.26

**Bundled collection:** `0.1.23` (supersedes `0.1.22`)  
**Recommended setup:** `495` default components across `73` install runs and `59` mods  
**Installer build:** Windows x64 NSIS setup with in-app updater feed (`alpha` channel)

## Highlights

- **Expanded 15-Switch Live Challenge Mode Menu (`BG Rebalance v0.8.20` + `Chriz BG Modpack v0.2.0-alpha.37`):**
  - Expands **Options -> EEex Options -> Challenge Mode** to 15 live switches by adding *Chapter XP Caps & XP Bank*, *Once-per-Spell Scribing XP*, *Store Vigilance & Fence Lock*, *Block Quick Loot in Combat*, and *Party Physical DR Cap*.
  - Adds a bilingual EN / DE purity confirmation modal (`CBRCHM_TAINT_CONFIRM`) before disabling any Core Purity rule on an active pure save (`Cancel` keeps the save pure).
  - Wires live 2-way synchronization across Modpack `650/652` (callback-lifetime-safe boolean flag), `696`, `701`, `710`, and Rebalance `310`.
- **Wave-1 Live EEex Gameplay & QoL Toggles (`BG Rebalance v0.8.20`):**
  - **Party Physical DR Cap (`310`):** Live toggle under **Gameplay** that immediately caps or restores raw resistance values across portraits `0..5` even while paused, stays synced with Challenge Mode when active, and remains independently toggleable when Challenge Mode is off.
  - **True Time Stop, Haste & Slow Clocks (`360`):** Live toggle under **Gameplay**; changes made mid-Time-Stop defer cleanly until Time Stop ends.
  - **Personal Round Clock (`361`):** Live toggle merged into a clean single-column **Chriz QoL** tab alongside *Summon Formations* without clipping wide multi-toggle controls.
- **Artisan's Kitpack (Chriz Fork `v4.81a-dev.85928f9-chriz.9`):**
  - Fixes **Eldritch Knight** clone/image spellcasting in armour and restores the **Arcane Trickster** sorcerer backstab multiplier (`8004`: x2 at levels 1–9, x3 at 10–17, x4 from level 18 in either install order alongside the Mage/Thief kit).
- **Carries everything from [`0.1.25`](release-notes-0.1.25.md)** (`BG Rebalance v0.8.19` wand fixes and `Smart Summon Formations v0.1.0`).

## Verification

- Verified offline across all updated mod suites (`BG Rebalance` `1,040 passed`, `Modpack` callback-lifetime & companion suites `517 passed` + `sync_campaign_xp.py --check`, `Artisan's Kitpack` `159 passed`), and live in quiet lab (`BG2:EE 2.7.3.0 + EEex v1.3.1`), confirming all 8 EEex runtime modules coexisting with zero errors, visual tab screenshots (*Challenge Mode*, *Gameplay*, *Chriz QoL*, and *Taint Confirm* modal), pause-safe `90% <-> 100%` DR cap restore/re-cap, live 2-way companion sync, and clean `0x00000000` exit.
- Verified across `chriz-bg-collection` unit/integration suites (`own_mod_pins.py check --release`, `cargo test --locked --workspace`, `clippy`, frontend checks, Python recipe/curation suites, third-party notices), clean signed Windows packaging, updater signature/download verification (`0.1.25` -> `0.1.26`), and Windows Defender custom scans.
- Existing installations and saves stay unchanged until you start a new installation.

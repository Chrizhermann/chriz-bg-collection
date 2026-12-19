# Chriz Easy IWD 0.1.39

**Bundled collection:** `0.1.46` (supersedes `0.1.45`, hotpatch base `iwd-0.1.46`; first published installer after `0.1.37` / `0.1.44`)  
**Recommended setup:** `159` default components across `38` install runs and `37` mods (`18` recruitable companions)  
**Installer build:** Windows x64 NSIS setup with in-app updater feed (`updates` channel)

## Highlights

- **Chriz BG Modpack v0.2.0-alpha.36 — Challenge Mode: Once-per-spell scribing XP (Component `710`, Optional, EEex):**
  - Off by default in Chris's Recommended.
  - Prevents a single character from earning spell-learning XP (`opcode 147`) more than once for the same spell — blocking learn → erase → re-learn loops, erasing starting/NPC spells to re-scribe them, and duplicate `opcode 147` grants — while still allowing spells to be re-learned into the spellbook and letting other party members earn their own first-time XP.
  - Persists across saves, `LeaveParty()` → `JoinParty()`, and respawned companion copies sharing the same script name via dual-layer EEex marshalling (`"CZSXP"` on each sprite plus Player1's `actors[DV]` save ledger).
- **Includes all additions since [`0.1.37`](release-notes-iwd-0.1.37.md) (from unpublished `0.1.38`):**
  - **Store & Fence Immersive Readout (`701`, Default, EEex):** Replaces raw numbers in the stone trough and combat log with a 6-tier immersive word readout by default, adds a live `Show Exact Steal Numbers` toggle (`+Alert` instead of `Vig`) under `EEex Options -> Store & Fence`, and automatically hides steal odds and `Tier I`–`IV` badges when the selected character lacks active `Pick Pockets` capability (keeping fences, ban fines, and active `+10% Buy Prices` notices visible).
  - **Container QoL (`709`, Default, EEex):** Native `Store All` inside party-owned containers in `STORE_BUYSELL` (`CStore::CompressItems` trampoline), party-wide Lore auto-identify and Spell/Scroll `Identify` on bagged items (even with a full `16/16` backpack), green `Learnable` scroll hints with direct arcane `Write Magic`, and out-of-combat potion/tome use from owned bags while merchant/fence windows stay excluded. Modpack `708` stays excluded because Chriz Easy IWD installs and hotpatches `override/M_CBMQOL.lua` natively.
- **Hotpatch base `iwd-0.1.46`:** Registered in `hotpatches/iwd/catalog.toml` so future hotpatches recognize `0.1.39` installations.
- **Carries everything from [`0.1.37`](release-notes-iwd-0.1.37.md)** (live `Options -> EEex -> Quality of Life` tab `M_CBMQOL.lua` v1.0.0 and retired Tweaks Anthology `3340–3347`).

## Verification

- Component `710` was verified offline against real `IWD:EE 2.7.3.0` executables, synthetic `iwdee` WeiDU `249.00` install/reinstall/uninstall, and live in a two-phase cold-restart quiet-lab run on `BG2:EE 2.7.3.0 + EEex v1.3.1` (exact same `M_CZSXP.lua` byte-pattern match across all four builds).
- Verified across `chriz-bg-collection` unit/integration suites (`own_mod_pins.py check --release`, `cargo test --locked`, IWD flavor `chriz-bg-app` tests & Clippy, frontend IWD checks/build, Python suites, third-party notices), clean signed Windows packaging, updater signature/download verification (`0.1.37` -> `0.1.39`), and Windows Defender custom scans.
- Existing installations and saves stay unchanged until you start a new installation.

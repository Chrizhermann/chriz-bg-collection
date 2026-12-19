# Chriz Easy BG 0.1.23

**Bundled collection:** `0.1.19` (supersedes `0.1.18`)  
**Recommended setup:** `494` default components across `72` install runs and `58` mods  
**Installer build:** Windows x64 NSIS setup with in-app updater feed (`alpha` channel)

## Highlights

- **Chriz BG Modpack v0.2.0-alpha.34 — Container QoL (Component `709`, Default, EEex):**
  - Injects `M_CZBAG.lua` / `CZBAG.lua` / `CZBAG.MENU` cleanly via `EEex_Menu_InjectTemplate` across **BG:EE, SoD, BG2:EE, and EET `2.7.3.0`** without editing `UI.MENU` on disk or conflicting with custom UIs.
  - **Store All:** Adds a native `Store All` button inside party-owned holding containers (`Scroll Case`, `Potion Case`, `Gem Bag`, `Ammo Belt`, `Bag of Holding`, and compatible bags) with a native `CStore::CompressItems` trampoline so slots compact cleanly without item loss or ghost icons.
  - **Full-Party Lore & In-Container Identify:** Automatically checks full-party Lore to identify items stored in owned bags and lets Spell/Scroll `Identify` operate directly on container items even with a full `16/16` backpack.
  - **Direct Scroll Learning & Potion/Tome Use:** Highlights learnable arcane scrolls (`Learnable`), supports direct **Write Magic** straight out of owned containers without free backpack slots, and lets party members drink potions or read stat tomes from owned bags out of combat (merchant and fence windows stay strictly excluded).
  - Modpack `708` (`cbm_quality_of_life_options`) remains excluded because Chriz Easy BG manages `override/M_CBMQOL.lua` natively in the app and hotpatch catalog.
- **Chriz BG Modpack v0.2.0-alpha.34 — Safana: Bard — Abettor of Mask (Component `226`, Default in curated setup) & Returning BG1 Companion SoA Join-XP Fixes (`189`, `199`, `239`):**
  - **Safana Abettor of Mask (`226`):** Converts joinable Safana templates (`SAFANA`, `SAFANA4`, `SAFANA6`, `SAFANA7`; leaves non-joinable `C6SAFA` untouched) to Bard / Abettor of Mask (`C0ABETT`) with pre-CLAB Lore/Pick Pockets, `SPCL412` removal, `SPIN119` preserved, Spell Revisions-safe L1–L5 Wizard spellbook resolution, and accurate memorization slots (requires `Safana in Amn` and `Bardic Wonders 1004`).
  - **SoA Join-XP Scaling Fixes (`189`, `199`, `239`):** Resets `BD_JOINXP` on SoA arrival for Safana (`189`, `AR0311.BCS`) and returning BG1 Xan / Yeslick (`199`, `AR1000.BCS` / `AR2010.BCS`), and extends `239` to scan SoA area scripts (`AR0000`–`AR2999`) for `ChangeAIScript(...,OVERRIDE)` so `SAFANA2.BCS` is discovered and patched automatically.
- **Carries everything from [`0.1.22`](release-notes-0.1.22.md)** (live `Options -> EEex -> Quality of Life` tab `M_CBMQOL.lua` v1.0.0 + one-click patch for existing installs and retired Tweaks Anthology `3340–3347`).

## Verification

- Verified across `chriz-bg-collection` unit/integration suites (`own_mod_pins.py check --release`, `cargo test --locked`, `clippy`, frontend checks, Python recipe/curation suites, third-party notices), clean signed Windows packaging, updater signature/download verification (`0.1.22` -> `0.1.23`), and Windows Defender custom scans.
- Component `709` was verified live in quiet-lab gameplay across `BG2:EE 2.7.3.0 + EEex v1.3.1` and `IWD:EE 2.7.3.0 + EEex v1.3.1` (`0` failures), plus Modpack `v0.2.0-alpha.34` automated/Windows package tests.
- Existing installations and saves stay unchanged until you start a new installation.

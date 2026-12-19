# Chriz Easy BG 0.1.24

**Bundled collection:** `0.1.20` (supersedes `0.1.19`; first published installer after `0.1.22` / `0.1.18`)  
**Recommended setup:** `494` default components across `72` install runs and `58` mods  
**Installer build:** Windows x64 NSIS setup with in-app updater feed (`alpha` channel)

## Highlights

- **Chriz BG Modpack v0.2.0-alpha.36 — Challenge Mode: Once-per-spell scribing XP (Component `710`, Optional, EEex):**
  - Member of the **Challenge Mode** group (off by default in Chris's Recommended).
  - Prevents a single character from earning spell-learning XP (`opcode 147`) more than once for the same spell — blocking learn → erase → re-learn loops, erasing starting/NPC spells to re-scribe them, and duplicate `opcode 147` grants.
  - Still lets characters re-learn spells into their spellbook and lets other party members earn full XP for their own first learn.
  - Persists across saves, dismissing and re-recruiting companions (`LeaveParty()` → `JoinParty()`), and respawned companion copies sharing the same script name via dual-layer EEex marshalling (`"CZSXP"` on each sprite plus Player1's `actors[DV]` save ledger).
  - Ignores repeatable innate removals (`opcode 172`) and respects `[Challenge Mode] OncePerSpellLearnXP` plus Rebalance `370`.
- **Includes all additions since [`0.1.22`](release-notes-0.1.22.md) (from unpublished `0.1.23`):**
  - **Store & Fence Immersive Readout (`701`, Default, EEex):** Replaces raw numbers in the stone trough and combat log with a 6-tier immersive word readout by default, adds a live `Show Exact Steal Numbers` toggle (`+Alert` instead of `Vig`) under `EEex Options -> Store & Fence`, and automatically hides steal odds and `Tier I`–`IV` badges when the selected character lacks active `Pick Pockets` capability (keeping fences, ban fines, and active `+10% Buy Prices` notices visible).
  - **Container QoL (`709`, Default, EEex):** Native `Store All` inside party-owned holding containers (`CStore::CompressItems` trampoline), full-party Lore auto-identify and Spell/Scroll `Identify` on bagged items (even with a full `16/16` backpack), green `Learnable` scroll tinting with direct arcane `Write Magic`, and out-of-combat potion/tome use from owned bags (merchant and fence windows stay excluded). Modpack `708` stays excluded because Chriz Easy BG manages `override/M_CBMQOL.lua` natively.
  - **Safana: Bard — Abettor of Mask (`226`, Default in curated setup) & Returning BG1 Companion SoA Join-XP Fixes (`189`, `199`, `239`):** Converts joinable Safana templates (`SAFANA`, `SAFANA4`, `SAFANA6`, `SAFANA7`; leaves `C6SAFA` untouched) to Bard / `C0ABETT` with a Spell Revisions-safe spellbook and `SPCL412` removal; resets `BD_JOINXP` on SoA arrival for Safana (`189`) and returning BG1 Xan / Yeslick (`199`); and extends `239` to discover `SAFANA2.BCS` from SoA area scripts (`AR0000`–`AR2999`).
- **Carries everything from [`0.1.22`](release-notes-0.1.22.md)** (live `Options -> EEex -> Quality of Life` tab `M_CBMQOL.lua` v1.0.0 and retired Tweaks Anthology `3340–3347`).

## Verification

- Component `710` was verified offline (`198` checks across Lua 5.1, Lua 5.2, LuaJIT 2.1, Keystone/Unicorn x64 emulation, real `2.7.3.0` / `2.6.6.0` executables, `470 + 710` coexistence, and WeiDU `249.00` install/reinstall/uninstall) and live in a two-phase cold-restart quiet-lab run on `BG2:EE 2.7.3.0 + EEex v1.3.1` (first learn `+9,000 XP`, erase & re-learn `0 XP`, `LeaveParty()` → `SaveGame(1)` → cold restart → `JoinParty()` re-learn `0 XP`, respawned `EDWIN11` sharing DV `"Edwin"` `0 XP`, and distinct companion `nalia` first learn `+9,000 XP`).
- Verified across `chriz-bg-collection` unit/integration suites (`own_mod_pins.py check --release`, `cargo test --locked`, `clippy`, frontend checks, Python recipe/curation suites, third-party notices), clean signed Windows packaging, updater signature/download verification (`0.1.22` -> `0.1.24`), and Windows Defender custom scans.
- Existing installations and saves stay unchanged until you start a new installation.

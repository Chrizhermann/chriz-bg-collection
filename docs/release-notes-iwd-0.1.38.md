# Chriz Easy IWD 0.1.38

**Bundled collection:** `0.1.45` (supersedes `0.1.44`, hotpatch base `iwd-0.1.45`)  
**Recommended setup:** `159` default components across `38` install runs and `37` mods (`18` recruitable companions)  
**Installer build:** Windows x64 NSIS setup with in-app updater feed (`updates` channel)

## Highlights

- **Chriz BG Modpack v0.2.0-alpha.36 — Store & Fence Immersive Word-Tier Readout, `Show Exact Steal Numbers` Toggle & Non-Thief Auto-Hide (`701`):**
  - Switches `CZSTL.lua` to a 6-tier immersive word readout by default (`Almost Certain`, `Likely`, `Even Odds`, `Risky`, `Long Shot`, `Near Impossible` plus stage name, zero raw numbers in the stone trough or combat log).
  - Adds a live `Show Exact Steal Numbers` toggle (`[Merchant Vigilance] ShowExactNumbers`, default `0`) under `Esc -> Options -> EEex Options -> Store & Fence` showing `Steal: X% (+Y Alert)` (replacing `Vig`), `(vig/100)`, and combat-log roll breakdowns.
  - Auto-hides steal odds and `Tier I`–`IV` badges when the selected character lacks active `Pick Pockets` capability, while keeping `UNDERWORLD FENCE`, `BANNED` fine payment, and active `+10% Buy Prices` notices visible. Component `710` remains excluded pending Challenge Mode curation.
- **Chriz BG Modpack v0.2.0-alpha.36 — Container QoL (Component `709`, Default, EEex):**
  - Injects `M_CZBAG.lua` / `CZBAG.lua` / `CZBAG.MENU` cleanly via `EEex_Menu_InjectTemplate` across **IWD:EE `2.7.3.0` + EEex** without modifying `UI.MENU` on disk or conflicting with custom UIs.
  - **Store All:** Native `Store All` button inside party-owned containers in `STORE_BUYSELL` with automatic `CStore::CompressItems` slot compaction.
  - **Full-Party Lore & In-Container Identify:** Automatic party Lore identification and direct Spell/Scroll `Identify` on items inside owned containers even with a full backpack.
  - **Direct Scroll Learning & Out-of-Combat Consume:** Green `Learnable` scroll hints, direct arcane `Write Magic`, and out-of-combat potion/tome use straight from owned inventory containers while merchant/fence windows remain strictly excluded.
  - Modpack `708` stays excluded because Chriz Easy IWD continues to install and hotpatch `override/M_CBMQOL.lua` natively.
- **Modpack `v0.2.0-alpha.34` pin sync & hotpatch base `iwd-0.1.45`:** Synchronizes the shared Modpack release (`v0.2.0-alpha.34`, also carrying BG/EET-only Safana Abettor `226` and SoA join-XP fixes) and registers `iwd-0.1.45` in `hotpatches/iwd/catalog.toml` so future hotpatches recognize `0.1.38` installations.
- **Carries everything from [`0.1.37`](release-notes-iwd-0.1.37.md)** (live `Options -> EEex -> Quality of Life` tab `M_CBMQOL.lua` v1.0.0 + one-click patch for existing installs and retired Tweaks Anthology `3340–3347`).

## Verification

- Verified across `chriz-bg-collection` unit/integration suites (`own_mod_pins.py check --release`, `cargo test --locked`, IWD flavor `chriz-bg-app` tests & Clippy, frontend IWD checks/build, Python suites, third-party notices), clean signed Windows packaging, updater signature/download verification (`0.1.37` -> `0.1.38`), and Windows Defender custom scans.
- Component `709` was verified live in quiet-lab gameplay on `IWD:EE 2.7.3.0 + EEex v1.3.1` (`0` failures: `menuInjected=True`, `compressRVA=0x24FB10`, `Store All`, party Lore, `16/16` full-backpack Identify and Write Magic, out-of-combat vs. combat potion gate, merchant gate block, and `EEex_Options` toggle persistence).
- Existing installations and saves stay unchanged until you start a new installation.

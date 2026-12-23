# Chriz Easy IWD 0.1.40

**Bundled collection:** `0.1.48` (supersedes `0.1.47`, hotpatch base `iwd-0.1.48`; first published installer after `0.1.39` / `0.1.46`)  
**Recommended setup:** `160` default components across `39` install runs and `38` mods (`18` recruitable companions)  
**Installer build:** Windows x64 NSIS setup with in-app updater feed (`updates` channel)

## Highlights

- **Smart Summon Formations (`Chriz Summon Formations v0.1.0`, Default, EEex — carried from unpublished `0.1.47`):**
  - UI-independent formation engine that keeps your chosen party formation intact while placing frontline melee summons in a symmetric **Vanguard** shield wall ahead (**Close / Standard / Wide** spacing), an outward-facing **Protective Ring**, or **Off** (vanilla), with live right-click drag rotation previews and an unclamped 6-slot movement limit.
  - Protects familiars and clones (*Simulacrum*, *Project Image*, *Mislead*) in the rear, sorts ranged attackers and frail casters behind the party, adds a rebindable 1-key mode cycle (`Left Alt+S`), and includes an optional experimental **Auto-Pause During Find Traps** toggle (default OFF) under `EEex Options`.
- **BG Rebalance v0.8.19 (Synchronized Pin):**
  - Keeps Chriz Easy IWD synchronized with the latest `BG Rebalance v0.8.19` release (which fixes BG-only Wand Rebalance `225` bugs); Chriz Easy IWD's selected BG Rebalance components (`303`, `304`, and `361`) and defaults stay unchanged.
- **Hotpatch base `iwd-0.1.48`:** Registered in `hotpatches/iwd/catalog.toml` so future hotpatches recognize `0.1.40` installations.
- **Carries everything from [`0.1.39`](release-notes-iwd-0.1.39.md)** (`Modpack 710` optional once-per-spell scribing XP, `Store & Fence` 6-tier immersive readout, and `Container QoL` `709`).

## Verification

- Verified across `chriz-bg-collection` unit/integration suites (`own_mod_pins.py check --release`, `cargo test --locked --workspace`, IWD flavor `chriz-bg-app` tests & Clippy, frontend IWD checks/build, Python suites, third-party notices), clean signed Windows packaging, updater signature/download verification (`0.1.39` -> `0.1.40`), and Windows Defender custom scans.
- Existing installations and saves stay unchanged until you start a new installation.

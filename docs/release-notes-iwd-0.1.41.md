# Chriz Easy IWD 0.1.41

**Bundled collection:** `0.1.49` (supersedes `0.1.48`, hotpatch base `iwd-0.1.49`)  
**Recommended setup:** `160` default components across `39` install runs and `38` mods (`18` recruitable companions)  
**Installer build:** Windows x64 NSIS setup with in-app updater feed (`updates` channel)

## Highlights

- **Live EEex Toggle for Party-Wide Dialogue Checks (`Chriz IWD Party Dialog v0.2.0`):**
  - Adds an in-game **Party-Wide Class, Kit & Race Dialogue Checks** toggle (default **On**, persisted in `Baldur.lua`, EN / DE) that takes effect starting with the next dialogue.
- **Live EEex Toggle for Personal Round Clock (`BG Rebalance v0.8.20`, Component `361`):**
  - Adds a live **Personal Round Clock Across Time Jumps** toggle merged together with *Party Dialogue* and *Summon Formations* into a compact single-column **Chriz QoL** tab under **Options -> EEex Options** with zero horizontal clipping.
- **Chriz BG Modpack `v0.2.0-alpha.37` (Synchronized Pin):**
  - Keeps Chriz Easy IWD synchronized with the latest Modpack release (`696`, `701`, and `710` live Challenge Mode companion sync); Chriz Easy IWD component selections and defaults stay unchanged.
- **Hotpatch base `iwd-0.1.49`:** Registered in `hotpatches/iwd/catalog.toml` so future hotpatches recognize `0.1.41` installations.
- **Carries everything from [`0.1.40`](release-notes-iwd-0.1.40.md)** (`Smart Summon Formations v0.1.0`).

## Verification

- Verified offline (`Chriz IWD Party Dialog` `163/163` incl. WeiDU 249 & read-only IWD:EE 2.7.3.0 checks, `BG Rebalance` `1,040 passed`, `Modpack` `517 passed`) and live in quiet lab (`IWD:EE 2.7.3.0 + EEex v1.3.1`), confirming all 3 *Chriz QoL* modules (`M_CIPDLG`, `CBRRC`, `M_CZSF`) active and rendered cleanly in one vertical column without clipping, live ON/OFF toggling persisted to `Baldur.lua`, and clean `0x00000000` exit.
- Verified across `chriz-bg-collection` unit/integration suites (`own_mod_pins.py check --release`, `cargo test --locked --workspace`, IWD flavor `chriz-bg-app` tests & Clippy, frontend IWD checks/build, Python suites, third-party notices), clean signed Windows packaging, updater signature/download verification (`0.1.40` -> `0.1.41`), and Windows Defender custom scans.
- Existing installations and saves stay unchanged until you start a new installation.

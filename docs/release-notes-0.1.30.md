# Chriz Easy BG 0.1.30

**Bundled collection:** `0.1.27` (supersedes `0.1.26`)  
**Recommended setup:** `501` default components across `75` install runs and `59` mods  
**Installer build:** Windows x64 NSIS setup with in-app updater feed (`alpha` channel)

## Highlights

- **Run Modes & Certificate Modal UI Hotfix (`BG Rebalance v0.8.22`):**
  - Rebuilt *Choose Your Run* (`CBRRUN_MENU`) and *Custom Run* (`CBRRUN_CUSTOM_MENU`) on BG2:EE's native full-size `GUICREDT` (`1024×768`) stone frame with beveled `rectangle 0` panels, exact native button sizes (`GUIOSTCL` `300×44`, `GUIOSTUL` `232×44`, `GUIOSTUR` `238×44`), and native `ROUNDBUT` checkboxes (`frames 0/2`).
  - Rebuilt the in-game Run Certificate popup (`CBRCRT_MENU`) with an opaque dark panel (`fill 14 16 22 244`), `rectangle 4` outer border, inner `rectangle 0` frame, `GUIOSTCL` (`300×44`) Close button, and nil-safe body rendering.
  - Replaced unsupported `·` (`U+00B7`) separators in `CBRRUN.lua` with ASCII `|` so BG2:EE bitmap fonts render zero missing-glyph boxes.
  - Popped `CBRRUN_MENU` while *Custom Run* is open (restored via *Back*) so background text never bleeds through.
- **Banked XP Display on Character Record (`Chriz BG Modpack v0.2.0-alpha.39`):**
  - Fixes a startup ordering bug where Campaign XP Banking (`650`/`652`) failed to attach to the Character Record screen during normal launches and fixes `nil` scrollbar handle detection on EEex `v1.3.1`.
  - Adds a compact `Banked XP` readout directly under `Next Level` on the **Information** tab plus full cap and Challenge Mode pause explanation on the **Class** tab, alongside adapters for **LeUI**, **Infinity UI++**, and **Dragonspear UI++**.
- **Carries everything from [`0.1.29`](release-notes-0.1.29.md)** (unified *Gold / Silver / Custom* Run Modes, dormant-safe Challenge Mode defaults, Honestman Ironman backups, Run Certificates, and CIR official-default verification).

## Verification

- Verified live in isolated Quiet Labs (`BG Rebalance v0.8.22`: all 5 in-game screens + `62/62` unit tests; `Chriz BG Modpack v0.2.0-alpha.39`: Information/Class tabs + `3,444` CI pytest cases), plus `chriz-bg-collection` (`own_mod_pins.py check --release`, `cargo test --locked --workspace`, `clippy -D warnings`, frontend checks, Python `tools/tests`, third-party notices), clean signed Windows packaging, updater verification, and Windows Defender custom scans.
- Existing installations and saves stay unchanged until you start a new installation.

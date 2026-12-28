# Chriz Easy BG 0.1.29

**Bundled collection:** `0.1.26` (supersedes `0.1.25`)  
**Recommended setup:** `501` default components across `75` install runs and `59` mods  
**Installer build:** Windows x64 NSIS setup with in-app updater feed (`alpha` channel)

## Highlights

- **Unified Run Modes (*Gold / Silver / Custom*), Ironman Backups & Run Certificates:**
  - All 11 Challenge Mode members are now installed by default inside one standard *Chriz Easy BG* installation, dormant-safe and live-toggleable under EEex (`CBRCHM`) so **Gold (*Chriz Challenge*)**, **Silver (*Adventurer's Run*)**, and **Custom Run** switch cleanly at New Game without reinstalling.
  - **`SoD Remix v0.6.20`:** Makes Insane bridge sequencers (`257`) live-toggleable under EEex (`CBRCHM`).
  - **`BG Rebalance v0.8.21`:** Ships dormant-safe live-toggleable `110`, `301`, `331`, `370`, and `372`, the crash-safe Ironman backup journal (`CBRIRN.lua`), and the in-game *Choose Your Run* New Game flow and Run Certificates (`CBRRUN.lua`). Live-toggleable *Potion Uniqueness* `331` stays selected (removing the static `330` override).
  - **`Chriz BG Modpack v0.2.0-alpha.38`:** Makes `235` (Baeloth spellbook), `652` (Baeloth Chapter 5+ gate & standalone XP-cap toggle), and `680` (EET world progression) dormant-safe and live-toggleable under EEex (`CBRCHM`).
  - **Official-default CIR receipt:** Installer setup now writes `randomiser-campaigns/cebg-official-default.json` atomically so *Uncharted* vs. *Custom Run* randomiser status is verified explicitly against the official preset and options.
  - **Tweaks Anthology `2760`:** Remains available as an individual optional Tweaks choice outside `challenge-mode` because Modpack `701` (`CZSTL.lua`) + `CBRCHM` `StoreVigilance` now block fence stealing dynamically per run.
  - **Reciprocal-conflict fix (`engine/src/recipe_view.rs`):** Turning `challenge-mode` on preserves a player's explicit mutually exclusive Shadows of Amn XP cap (`651`) choice instead of re-enabling `652`.
- **Carries everything from [`0.1.28`](release-notes-0.1.28.md)** (*Chriz Item Randomiser v1.1.2* replacing legacy Item Randomiser `v8.1.1`).

## Verification

- Verified across upstream release suites (`SoD Remix v0.6.20` `112/112` unittest; `BG Rebalance v0.8.21` `1,123` offline tests + 48 WeiDU 249 parse-checks + 36 Lua 6-runtime checks; `Chriz BG Modpack v0.2.0-alpha.38` CI `WeiDU 249` + deterministic archive build/install/uninstall tests) and `chriz-bg-collection` (`own_mod_pins.py check --release`, `cargo test --locked --workspace`, `clippy -D warnings`, frontend checks, Python `tools/tests`, third-party notices), clean signed Windows packaging, updater signature/download verification, and Windows Defender custom scans.
- Existing installations and saves stay unchanged until you start a new installation.

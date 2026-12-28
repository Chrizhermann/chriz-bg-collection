# Run Modes, Item Randomiser Integration, and Run Certificates

**Status:** Shipped across Package 1 (BG `0.1.28` / `0.1.25`), Package 2 & Package 3 (BG `0.1.29` / `0.1.26`, `SoD Remix v0.6.20`, `BG Rebalance v0.8.21`, `Chriz BG Modpack v0.2.0-alpha.38`).
**Scope:** Single standard *Chriz Easy BG* installation with all 11 Challenge Mode members default-ON and dormant-safe under EEex (`CBRCHM`), live-toggleable `331`, Ironman protected backup journal (`CBRIRN.lua`), official-default CIR receipt (`cebg-official-default.json`), New Game *Choose Your Run* flow (`CBRRUN.lua`), and Run Certificates.

## 1. Shared Experience Principle

**"One install, two official experiences, custom tucked underneath."**

Players should install *Chriz Easy BG* once and never need to reinstall to try a different run mode, toggle randomisation, or adjust difficulty rules. Rather than confronting players with dozens of checkboxes before installation or at New Game, the standard installation ships Chriz Item Randomiser (CIR) and all Challenge Mode modules (dormant until enabled for a run), and the New Game screen presents **two prominent official run modes** plus an unobtrusive custom link underneath.

### Official New Game Modes

1. **Gold — *Chriz Challenge***
   - Difficulty preset: **Insane without Double Damage**, rolled hit points (full HP at level 1 only).
   - Rules: **100% of official Challenge Mode rules active.**
   - Two equal official Gold paths:
     - **Uncharted (Randomized):** all official randomiser modules active with their official default preset.
     - **Classic (Fixed World):** zero randomiser modules active.
2. **Silver — *Adventurer's Run***
   - Difficulty preset: **Core Rules**, fair/rolled hit points.
   - Rules: immersive anti-cheese baseline ON (no combat Quick Loot, store vigilance, once-per-spell-learn XP, combat party-reform lock); brutal punishment hooks OFF (no permanent dragon-melee death, no chapter XP caps, no Insane bridge sequencers, standard potion uniqueness allowing Genius stacking, campaign back-travel open).
   - Offered as **Uncharted (Randomized)** or **Classic (Fixed World)**.
3. **Unobtrusive link below — *Custom Run***
   - Does not visually compete with the two official modes.
   - Expands per-rule toggles and individual randomiser toggles so players can mix future modules freely (for example, randomized enemy spells ON while item and companion-class randomisers stay OFF).

## 2. Positive Run Certificates & Optional Badges

Completed campaigns (BG1, SoD, SoA, ToB) record an in-game summary and write a shareable certificate card into the installation's profile folder so players can share runs on Discord or stream (including the Randomiser seed so others can replay the exact world).

- **Tier certificates:**
  - **Gold:** *Chriz Challenge — Uncharted* or *Chriz Challenge — Classic*.
  - **Silver:** *Adventurer's Run — Uncharted* or *Adventurer's Run — Classic*.
  - **Custom Run:** factual, positive listing of which rules and randomisers were ON vs. OFF (never shamed as "tainted" or "broken").
- **Optional bonus badges:**
  - **Unbroken (Ironman / 0 Reloads):** earned when Ironman mode is enabled and the run finishes with zero deaths and zero emergency-backup reloads.
  - **Certifiably Insane (Double Damage):** bonus stamp for players who opt into double damage on top of Insane.

## 3. Honestman Guardrails & Bug Resilience ("A mod, not an MMO")

This is a free community mod for an old engine with no server authority. The design intentionally avoids anti-cheat policing in favor of honest, friction-light guardrails that never ruin an 80-hour run because of an engine bug.

- **No anti-cheat or file-integrity policing:** No hashes, locks, or checks against Near Infinity, save editors, or manual file edits.
- **When a run transitions to *Custom Run*:**
  - **Only** when the player actively relaxes an official rule, lowers difficulty below the tier preset, enables Story Mode, or enables Max HP on Level Up — always preceded by a clear `"Switch to Custom Run?"` confirmation dialog.
  - Starting a randomized run with a modified/non-default randomiser configuration classifies that run as *Custom Run* from the start. Package 3 must record and compare the explicit official preset and option set rather than treating `cir-config`'s `original_fit_sha256` alone as proof of official defaults (since CIR uses `original_fit_sha256` to identify an unchanged fitted configuration, including custom choices).
- **Bug Emergency / Console (`Ctrl+J` / `CLUAConsole`):**
  - Pure combat cheat hotkeys (`Ctrl+Y`, `Ctrl+R`) stay muted by default to prevent accidental or impulse presses.
  - Unlocking Bug Emergency / Console to fix a stuck quest or clipped NPC **does NOT void Gold or Silver certificates**; it only increments a factual footnote counter on the certificate (`0 Console Interventions`, `1 Bug Intervention`, etc.).
- **Ironman Mode (Single Active Save + Protected Backups):**
  - Plays on **one active autosave slot**, updated on rest, area transition, rolling interval, and Save & Quit; manual multi-slot saving and mid-combat quick-loading are hidden during play to encourage no-reload commitment.
  - Maintains protected **chapter-start** and **second-latest rolling interval** emergency backups so a corrupted quest or softlock never destroys a playthrough.
  - **Never deletes saves on main-character death.** If a player dies and continues or loads an emergency backup, Gold/Silver remains intact and the certificate transparently reports the death / emergency-backup count (`0` for non-combat crashes).

## 4. Modular "Randomized World" Block

The New Game randomiser toggle is structured as a modular **Randomized World** section. Today it controls **Chriz Item Randomiser**; future modules (such as randomized enemy spells or companion classes) plug into the same section — all OFF in *Classic*, official package ON in *Uncharted*, and individually selectable under *Custom Run*.

## 5. Three-Package Roadmap

1. **Package 1 (this PR):** Replace Wisp's Item Randomiser `v8.1.1` with **Chriz Item Randomiser `v1.1.2`** in *Chriz Easy BG* (`post-eet-end`, immediately before `buffbot-bg2` in `manifest`, and immediately before `klatu-armor-thieving-bg2` → `buffbot-bg2` in `curated-full-current`). Add a default-ON **Chriz Item Randomiser** Main Choice (`[[feature_groups]]` supporting `Decision::Default` members), automatically apply the recommended default CIR configuration at the end of installation via `cir/cir-configurator.exe` (before capturing `final/game-files.json`), add a **Configure Item Randomiser** button to the launcher home screen, and verify in an isolated EET `2.7.3.0` + EEex `v1.3.1` Quiet Lab.
2. **Package 2:** Ship the remaining 7 static Challenge Mode rules dormant inside the standard installation and wire them to the live run profile; add mid-run Difficulty / Story Mode / Max-HP-on-Level-Up confirmation & Custom transition; implement the crash-safe Ironman backup/counter journal and console intervention counter.
3. **Package 3:** Build the in-game *Choose Your Run* New Game flow (including per-run Randomiser ON/OFF via CIR's `forget_new_game()` bypass without altering `next.lua`) and the end-of-campaign Run Certificate generator.

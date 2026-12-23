# Chriz Easy BG 0.1.25

**Bundled collection:** `0.1.22` (supersedes `0.1.21`; first published installer after `0.1.24` / `0.1.20`)  
**Recommended setup:** `495` default components across `73` install runs and `59` mods  
**Installer build:** Windows x64 NSIS setup with in-app updater feed (`alpha` channel)

## Highlights

- **BG Rebalance v0.8.19 — Wand Rebalance (`225`) Double-Cast & Ability Fixes:**
  - **No more stray instant pre-cast projectiles:** Clears residual item-ability projectiles (`+0x2A` -> `1` None) across all 16 `op146`/`op148`-converted combat wands so wands fire only their real timed, interruptible spell cast at their fixed per-wand caster level (CL 5–9) instead of firing the old instant wand projectile immediately beforehand.
  - **Spell Deflection & Spell Turning delivery fix:** Zeroes wrapper `op146`/`op148` power and resist/dispel so *Spell Deflection* and *Spell Turning* interact strictly with the actual cast spell rather than absorbing or reflecting the delivery wrapper onto the caster.
  - **Wand of Frost (`WAND06`) cone fix:** Switches *Wand of Frost* to point-targeted `op148` (`ab_target = 4`) -> `CBRWN06.SPL` (`CONECOLD`, Mirror Image bypass), fixing the zero-damage `PointInCone` NaN bug.
  - **Monster Summoning I–IV & Lesser Paralyzation fixes:** Resolves *Monster Summoning I–IV* dynamically via `SPELL.IDS` (`SPWI309`/`SPWI407`/`SPWI504`/`SPWI610`), and repairs *Lesser Wand of Paralyzation* (`CBRWN04P.SPL`) humanoid targeting (`GENERAL.IDS = HUMANOID`).
  - **Real casting time on bespoke direct wands & restored helper visuals:** Wraps `WAND18`, `IRENBRCH`, `IRENPRCE`, `BDWAND01`, and `OHNWAND1` into real timed helper spells, and restores helper projectiles (`48`/`52`), *Wand of the Heavens* Flame Strike VFX (`SPFLAST2`/`SPFLSRIN`), Mirror Image bypass flags, and *Wand of Fire* Fireball/Scorcher icons.
- **Includes Smart Summon Formations (`Chriz Summon Formations v0.1.0`, Default, EEex — carried from unpublished `0.1.21`):**
  - UI-independent formation engine that keeps your chosen party formation intact while placing frontline melee summons in a symmetric **Vanguard** shield wall ahead (**Close / Standard / Wide** spacing), an outward-facing **Protective Ring**, or **Off** (vanilla), with live right-click drag rotation previews and an unclamped 6-slot movement limit.
  - Protects familiars and clones (*Simulacrum*, *Project Image*, *Mislead*) in the rear, sorts ranged attackers and frail casters behind the party, adds a rebindable 1-key mode cycle (`Left Alt+S`), and includes an optional experimental **Auto-Pause During Find Traps** toggle (default OFF) under `EEex Options`.
- **Carries everything from [`0.1.24`](release-notes-0.1.24.md)** (`Modpack 710` once-per-spell scribing XP, `Store & Fence` 6-tier immersive readout, `Container QoL` `709`, and Safana Abettor `226`).

## Verification

- **BG Rebalance v0.8.19** was verified offline (`34/34` WeiDU & Lupa tests including idempotent reinstall and byte-exact uninstall) and live in quiet lab (`BG2:EE 2.7.3.0 + EEex v1.3.1`), confirming `proj = 1` on `UseItem`/`UseItemPoint` (zero stray pre-cast projectiles), real interruptible casting times, fixed CL 5 *Wand of Magic Missiles* (`3` missiles on both Level-1 and Level-18 casters), clean *Spell Deflection*/*Spell Turning*/*Minor Globe* behavior, working *Wand of Frost* cone damage, *Lesser Paralyzation* humanoid hold, *Monster Summoning I* (`SPWI309`), Flame Strike VFX, and real casting times on bespoke wands.
- Verified across `chriz-bg-collection` unit/integration suites (`own_mod_pins.py check --release`, `cargo test --locked --workspace`, `clippy`, frontend checks, Python recipe/curation suites, third-party notices), clean signed Windows packaging, updater signature/download verification (`0.1.24` -> `0.1.25`), and Windows Defender custom scans.
- Existing installations and saves stay unchanged until you start a new installation.

# SAFANA — components

Listed at installed version **v0.5**.
1 entries, 1 installed. ✓ = installed. Subgroup = choose one.

## UI/readiness notes

- Component `0` is the sole core route and is included automatically when Safana is
  selected. The upstream installer supports EET only; keep the parent unavailable on
  other game types.
- September 16 approval: include the official core by default with modpack 189's
  implemented one-time arrival inventory cleanup. The original SoD actor's progression
  is retained; inherited inventory is cleared only on the first SoA arrival. Equipment
  acquired later is preserved. Core and cleanup turn off together when Safana is omitted.

## Related Safana-Bard preset

As of **Chriz BG Modpack `v0.2.0-alpha.34`** (2026-12-19), Safana's Bard / Abettor of
Mask conversion is implemented and enabled by default in the generated full recipe:

- Component `226` (`cbm_safana_abettor`) requires `mod:safana` and Bardic Wonders
  `1004` (`C0ABETT`), removes obsolete Thief *Set Snare* (`SPCL412`) automatically,
  preserves personal innates (`SPIN119`), sets pre-CLAB Lore and Pick Pockets, and
  resolves L1–L5 Wizard spells semantically via `SPELL.IDS`, actual `.SPL` levels,
  and `HIDESPL.2DA` (safe with Spell Revisions).
- Component `189` resets `BD_JOINXP` to `0` at Safana's SoA arrival (`AR0311.BCS`),
  and component `239` scans SoA area scripts (`AR0000`–`AR2999`) read-only to discover
  `SAFANA2.BCS` and install the `125,000–1,250,000` SoA join-XP ladder.

| # | Component | Group | Subgroup | ✓ | Decision |
|---|---|---|---|---|---|
| 0 | Safana in Amn |  |  | ✓ | mandatory |

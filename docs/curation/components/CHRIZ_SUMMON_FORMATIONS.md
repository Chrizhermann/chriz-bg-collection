# CHRIZ_SUMMON_FORMATIONS — components

Listed at **v0.1.0** (tag commit `73ad4ab`, reviewed 2026-12-21). Not installed in the August 2026
reference snapshot; added on by default in both Chriz Easy BG and Chriz Easy IWD (Christopher,
2026-12-21).
1 entry, 0 reference-installed. ✓ = installed in the reference. Subgroup = choose one.

| # | Component | Group | Subgroup | ✓ | Decision |
|---|---|---|---|---|---|
| 0 | Smart Summon Formations (EEex) | Convenience |  |  | default |

## UI and dependency behavior

- Component `0` hooks Infinity Engine group formation calculation (`CAIGroup::GetOffsets` and
  `CAIGroup::GetFacings`, plus unclamping `CAIGroup::GroupSetTarget` past slot 6) via pure EEex Lua
  (`override/M_CZSF.lua`, zero `UI.MENU`, `dialog.tlk`, or `.db` edits; compatible with Lua 5.2 and
  LuaJIT 2.1 on EEex v1.2.0 and v1.3.1 across BG:EE, SoD, BG2:EE, EET, and IWD:EE on 2.7.3.0 and
  2.6.6.0).
- Keeps the party's chosen formation intact while placing frontline melee summons in a symmetric
  shield wall ahead (**Vanguard**, default ON, with **Close / Standard / Wide** spacing), an
  outward-facing **Protective Ring**, or **Off** (vanilla), complete with live right-click drag
  rotation previews.
- Protects familiars and spell clones (*Simulacrum*, *Project Image*, *Mislead*) in the deepest
  rear by default, sorts ranged attackers and frail casters behind the party while keeping melee
  bruisers (such as Planetars, Devas, Elementals, and Skeleton Warriors) in front, offers a
  rebindable 1-key mode cycle (`Left Alt+S`), and includes an optional experimental **Auto-Pause
  During Find Traps** toggle (default OFF) under a compact bilingual EN/DE EEex Options tab.
- Needs EEex (`override/M___EEex.lua`, component `1`) at install time; without it the component
  installs as a logged no-op. In Chriz Easy BG it runs in `post-eet-end` directly after Chriz
  Object Pool; in Chriz Easy IWD directly after Chriz Object Pool in `main`.

## Release and acceptance follow-up

- Collection intake on 2026-12-21 verified the published `v0.1.0` asset via anonymous download,
  `chriz-bg-author artifact inspect` / `artifact verify`, and `check_native_component_order.py`
  (`manifest/evidence/release-intake-20261221-chriz-summon-formations-chriz-easy-bg-chriz-easy-iwd.toml`).
- Standalone verification passed 47 offline tests (Lua 5.2 and LuaJIT 2.1 formation geometry, role
  and protection classification, EEex v1.3.1/v1.2.0 options, PE pattern and Capstone disassembly
  checks across all five `2.7.3.0`/`2.6.6.0` EXEs, and WeiDU 249 install/reinstall/uninstall) plus
  a live `BG2:EE 2.7.3.0 + EEex v1.3.1` quiet-lab run verifying 9-unit Vanguard and Protective Ring
  movement, hotkey cycling, experimental Find Traps auto-pause, and live screenshots. Combined
  full-collection installs and campaign playthrough remain tracked under collection acceptance.

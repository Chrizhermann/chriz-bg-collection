# ARTISANSKITPACK — components

Listed at reference version **6.0**; refreshed for the selected fork release
**chriz-v1.3.1** (`ac718614991e34b4f720807bec5edc96266c6c5e`). Both Chriz Easy BG
recipes pin **v4.81a-dev.85928f9-chriz.9** (tag commit `f2b1ded`, 2026-12-28), replacing
**v4.81a-dev.85928f9-chriz.8** (tag commit `84d915f`, 2026-11-29),
**v4.81a-dev.85928f9-chriz.7** (tag commit `b806532`, 2026-11-18) and
**v4.81a-dev.85928f9-chriz.6** (tag commit `d70d213`, pinned 2026-11-02), which replaced
chriz.5 (tag commit `10a4a29`, pinned 2026-10-29). The main TP2 declares the same 59 components
in the same order. Changes since chriz.1 follow; chriz.9 fixes Eldritch Knight image spellcasting in armour (PR #22) and Arcane Trickster sorcerer backstab multiplier (`8004`, PR #23, restoring x2/x3/x4 progression in either install order); chriz.8 fixes Berserker Enrage's self-replacing immunity marker (`C0BER#I1.SPL`) so `C0BER#H2` re-applies cleanly across consecutive rages. The first three apply when EEex weapon
usability is installed. [chriz.9 release](https://github.com/Chrizhermann/The-Artisan-s-Kitpack-Chriz-Balance-Patch/releases/tag/v4.81a-dev.85928f9-chriz.9)

- chriz.2: every sorcerer kit, the Dragon Disciple included, can equip daggers,
  quarterstaves, darts and slings without proficiency pips again, like mages. Since
  upstream commit `7464043` the class weapon grants come from `WEAPPROF.2DA`, which has
  no sorcerer column; both the first-run generator and the "Update EEex-based Weapon
  Usability Changes" tweak now use the mage column for sorcerers.
- chriz.3: Eldritch Knight and Arcane Trickster sorcerers keep their extra kit weapons
  when `C0PR#CL` runs, at a level-up and on joining, instead of losing them until
  Kitpack's helper creature gives them back. The new `eeex/kit_weapon_grants.tpa` makes
  "apply `C0PR#KG`" the last effect of `C0PR#CL`, and `C0PR#KG` runs again the kit
  chains that grant or remove weapons. It runs in the weapon usability generator and
  where Kitpack registers such a chain: in the collection, the Eldritch Knight sorcerer
  part of `20000` and tweak `8204` (also Favored Soul `30001` and tweak `1010000`,
  which the collection does not offer).
- chriz.4: monks can equip quarterstaves after Monk Revisions (`10001`), which gives them
  quarterstaff pips in `WEAPPROF.2DA` after the weapon usability generator has written
  `C0PR#CL`'s class grants; `10001` now writes them again. Plain shamans and the kits
  that a component adds late, such as Sacred Fist and Enlightened Fist (`10003`) and the
  Ninja (`10004`), are held to their class and kit weapons from joining the party and
  at every level-up instead of only once Kitpack's helper creature applies `C0PR#CL`:
  every component of this installer now ends by giving every class and kit ability
  table, the shaman's `CLABSH01` included, "apply `C0PR#CL`" at every level, and so do
  NPC `2001` and `5102` and tweak `1020000`. The class grants and these entries come
  from the new `eeex/class_weapon_grants.tpa`; both do nothing without `C0PR#CL.SPL`.
  The fork's labs passed on BG2:EE 2.7.3.0 with EEex 1.3.1, in the collection's
  Kitpack order and in another order; EET was not covered.
- chriz.5: the Invisible Blade (`7005`) and Bardic Wonders' Dancer can use the katanas
  they may train and the rogue and bard items that the item files closed to them. Like
  the Elementalist (`5001`), they borrow the Shapeshifter's item usability bit to keep
  out of armor, and the item files set that bit wherever druids may not use an item.
  `7005` and `5001` now call a pass (`lib/shapeshifter_kit_bit.tpa`) after adding their
  kit: it takes the bit off such items, body armor excepted, and blocks every other kit
  with the bit there through an exact kit check, so the Shapeshifter and the
  Elementalist, both druid kits, stay blocked. Tweak `7205` and tweak `1010000` run the
  same pass for items and kits that later mods add (see
  [ARTISANSKITPACK_TWEAK](ARTISANSKITPACK_TWEAK.md)). The fork's labs passed on three
  BG2:EE 2.7.3.0 games with EEex 1.3.1; EET and installations without EEex were not
  covered.
- chriz.6: the Shapeshifter's white and greater white werewolf forms (Shapeshifter
  Overhaul `5110`/`5111` animations) no longer crash the game. Their attack 1 files
  `werewolf_white/C0W2A1.BAM` and `werewolf_greater_white/C0W5A1.BAM` were copies of
  the `A1E` files, without frames for the five base directions; when BG2:EE 2.7.3.0
  draws such an empty cycle near a wall, it builds the sprite's FX rectangle from
  uninitialized values and the wall clipping crashes the game or corrupts memory (seen in
  play and reproduced in a lab on 2026-11-02). Both files are now copies of the same
  fur's attack 2, so in those five directions attack 1 shows attack 2's art. A fork test
  checks every werewolf animation for empty direction cycles. Only the two files and the
  three VERSION lines change.

- chriz.7 gives recurring kit auras, Combat Casting, Tracking, Totemic Guardian and
  Bushido proximity checks save-compatible projectile delivery. It refreshes owned
  profiles already registered by WeiDU and uses their current local IDs. Tracking still
  reveals creatures, so visible hostiles can still prevent saving or resting. The
  owner verified 154 offline and WeiDU tests, all three TP2 parses, and synthetic
  BG2:EE/EET installer and We Overwrite mutation checks. Live playtesting is pending.
  [chriz.7 release](https://github.com/Chrizhermann/The-Artisan-s-Kitpack-Chriz-Balance-Patch/releases/tag/v4.81a-dev.85928f9-chriz.7)

The component selection and native order carry forward. These fixes reach new collection
installations, as described for the earlier fixes in chriz.5's and chriz.6's release notes.
The separate chriz.2 sorcerer tail `AKCB_SORCERER_WEAPONS` is outside the collection.

59 entries, 47 reference-installed. ✓ = installed in the reference. Subgroup = choose one.

## UI/dependency notes

- `2/3`, `8101/8102`, `8002/8003`, `1007/1002`, and `5110/5111` are
  mutually exclusive choices.
- `8101/8102` require `8001` and are unavailable with Spell Revisions.
- `10003/10004` require `10001` and EEex; `8004` also requires EEex.
- `1001` and `2003` require `1000`; `5110/5111` require `5100`.
- `5110` is ready in `chriz-v1.3.1`, which includes the maintained
  Shapeshifter pathfinding-footprint fix. Uncurated alternative `5111` remains excluded.
- `30001` is unavailable for every recommended collection route. Its global priest
  delivery is based on a stale snapshot and remains unsafe even without Spell Revisions.
- `1` genuinely broadens ordinary class/race availability, but deliberately does not
  remove every kit, dual-class, or gnome Mage restriction. Default Tweaks Anthology
  `2380` complements it by expanding playable kit eligibility, including elf mage
  specialists; it does not replace `1/2`. Future overlapping `2350/2351/2353/2357/2358`
  and `2550`–`2552` choices must be mutually exclusive in the UI.
- Martyr `3005`: Sirene NPC for BG2, installed after it, replaces its unused
  `c0ilms2a.spl` with an unrelated, also unused file of the same name. No in-game effect
  in the tested Recommended install; see [SIRENE_BG2](SIRENE_BG2.md).

| # | Component | Group | Subgroup | ✓ | Decision |
|---|---|---|---|---|---|
| 1 | Artisan's Kitpack: Enable All Classes for All Races | Rule Tweaks |  | ✓ | default |
| 2 | All Races | Rule Tweaks | Artisan's Kitpack: Enable Multi-Classes for | ✓ | default |
| 3 | All Races Except Human | Rule Tweaks | Artisan's Kitpack: Enable Multi-Classes for |  | |
| 20000 | Artisan's Kitpack: Eldritch Knight (Fighter / Mage Kit) | Multi-Class Kits |  | ✓ | default |
| 20001 | Artisan's Kitpack: Arcane Trickster (Mage / Thief Kit) | Multi-Class Kits |  | ✓ | default |
| 8001 | Artisan's Kitpack: Pale Master Sorcerer Kit | Sorcerer Kits |  | ✓ | default |
| 8101 | 'Unholy' Necromancy Spells Only (Cause Wounds, Disease, Poison, etc.) | Sorcerer Kits | Artisan's Kitpack: Pale Master Spells | ✓ | default |
| 8102 | All Necromancy Divine Spells (including Cure Wounds, Neutralize Poison, etc.) | Sorcerer Kits | Artisan's Kitpack: Pale Master Spells |  | |
| 8002 | Original Stat Bonuses | Sorcerer Kits | Artisan's Kitpack: 3e-accurate Dragon Disciple | ✓ | default |
| 8003 | Nerfed stat bonuses (net +2 to STR) | Sorcerer Kits | Artisan's Kitpack: 3e-accurate Dragon Disciple |  | |
| 8004 | Artisan's Kitpack: Arcane Trickster Sorcerer Kit—EEEx required | Sorcerer Kits |  | ✓ | default |
| 10002 | Artisan's Kitpack: Brawler Kit | Monk Kits |  | ✓ | default |
| 10001 | Artisan's Kitpack: Monk Revisions | Monk Kits |  | ✓ | default |
| 10003 | Artisan's Kitpack: Sacred Fist (Cleric) and Enlightened Fist (Sorcerer) Kits—EEEx required | Monk Kits |  | ✓ | default |
| 10004 | Artisan's Kitpack: Ninja "Class" (Monk Kit)—EEEx required | Monk Kits |  | ✓ | default |
| 1003 | Artisan's Kitpack: Berserker Overhaul | Fighter Kits |  | ✓ | default |
| 1006 | Artisan's Kitpack: Wizard Slayer Overhaul | Fighter Kits |  | ✓ | default |
| 1004 | Artisan's Kitpack: Kensai Overhaul | Fighter Kits |  | ✓ | default |
| 1005 | Artisan's Kitpack: Barbarian Overhaul | Fighter Kits |  | ✓ | default |
| 1007 | Artisan's Kitpack: Dwarven Defender Overhaul + Vanguard Fighter Kit | Fighter Kits |  | ✓ | default |
| 1002 | Artisan's Kitpack: Vanguard Fighter Kit | Fighter Kits |  |  | |
| 1000 | Artisan's Kitpack: Arcane Archer Fighter Kit | Fighter Kits |  | ✓ | default |
| 1001 | Artisan's Kitpack: Arcane Archer (Fighter/Mage) | Fighter Kits |  | ✓ | default |
| 1008 | Artisan's Kitpack: Siegemaster Fighter Kit | Fighter Kits |  | ✓ | default |
| 1009 | Artisan's Kitpack: Dreadnought Fighter Kit | Fighter Kits |  | ✓ | default |
| 1010 | Artisan's Kitpack: Samurai Fighter Kit | Fighter Kits |  |  | |
| 1100 | Artisan's Kitpack: Fighter Overhaul | Fighter Kits |  | ✓ | default |
| 2000 | Artisan's Kitpack: Ranger Overhaul | Ranger Kits |  | ✓ | default |
| 2010 | Artisan's Kitpack: Archer Overhaul | Ranger Kits |  | ✓ | default |
| 2011 | Artisan's Kitpack: Stalker Overhaul | Ranger Kits |  | ✓ | default |
| 2012 | Artisan's Kitpack: Beast Master Overhaul | Ranger Kits |  | ✓ | default |
| 2002 | Artisan's Kitpack: Dark Hunter Ranger Kit | Ranger Kits |  | ✓ | default |
| 2003 | Artisan's Kitpack: Arcane Archer (Ranger variant) | Ranger Kits |  |  | |
| 3000 | Artisan's Kitpack: Paladin Overhaul | Paladin Kits |  | ✓ | default |
| 3010 | Artisan's Kitpack: Cavalier Overhaul | Paladin Kits |  | ✓ | default |
| 3003 | Artisan's Kitpack: Inquisitor Overhaul | Paladin Kits |  | ✓ | default |
| 3011 | Artisan's Kitpack: Undead Hunter Overhaul | Paladin Kits |  | ✓ | default |
| 3004 | Artisan's Kitpack: Blackguard Overhaul | Paladin Kits |  | ✓ | default |
| 3001 | Artisan's Kitpack: Divine Champion Paladin Kit | Paladin Kits |  | ✓ | default |
| 3002 | Artisan's Kitpack: Mystic Fire Paladin Kit | Paladin Kits |  | ✓ | default |
| 3005 | Artisan's Kitpack: Martyr Paladin Kit | Paladin Kits |  | ✓ | default |
| 5300 | Artisan's Kitpack: Totemic Druid Overhaul | Druid Kits |  |  | |
| 5100 | Artisan's Kitpack: Shapeshifter Overhaul | Druid Kits |  | ✓ | default |
| 5110 | Shapeshifter Form Only | Druid Kits | Artisan's Kitpack: Shapeshifter Overhaul – Custom Werewolf Sprite | ✓ | default |
| 5111 | Replace all NPC Werewolf Sprites | Druid Kits | Artisan's Kitpack: Shapeshifter Overhaul – Custom Werewolf Sprite |  | |
| 5200 | Artisan's Kitpack: Avenger Overhaul | Druid Kits |  |  | |
| 5001 | Artisan's Kitpack: Elementalist Druid Kit | Druid Kits |  | ✓ | default |
| 5002 | Artisan's Kitpack: Hivemaster Druid Kit | Druid Kits |  | ✓ | default |
| 7000 | Artisan's Kitpack: Thief Overhaul | Thief Kits |  |  | |
| 7004 | Artisan's Kitpack: Assassin Overhaul | Thief Kits |  | ✓ | default |
| 7007 | Artisan's Kitpack: Bounty Hunter Overhaul | Thief Kits |  |  | |
| 7006 | Artisan's Kitpack: Swashbuckler Overhaul | Thief Kits |  | ✓ | default |
| 7008 | Artisan's Kitpack: Shadowdancer Overhaul | Thief Kits |  |  | |
| 7001 | Artisan's Kitpack: Rogue Archer Thief Kit | Thief Kits |  | ✓ | default |
| 7002 | Artisan's Kitpack: Magekiller Thief Kit | Thief Kits |  | ✓ | default |
| 7003 | Artisan's Kitpack: Trickster Thief Kit | Thief Kits |  | ✓ | default |
| 7005 | Artisan's Kitpack: Invisible Blade Thief Kit | Thief Kits |  | ✓ | default |
| 9001 | Artisan's Kitpack: Warhorn Shaman Kit | Shaman Kits |  | ✓ | default |
| 30001 | Artisan's Kitpack: Favored Soul (EEex only, under Shaman in chargen) | Other |  | ✓ | |

The selected source is Chris's released fork, which already contains the Berserker
rebalance. Do not install the standalone `AKCB_BERSERKER` component as well.

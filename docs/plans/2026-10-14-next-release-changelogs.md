# Next release — changelog drafts

The current Chriz Easy BG and Chriz Easy IWD drafts are followed by the historical 0.1.2 and 0.1.0 drafts.
The original drafts started on 14 October 2026, after app alpha.21 / collection alpha.20.
Labels: **Mandatory** = always installed with its mod; **Default** = selected in
Chris's Recommended; **Optional** = offered, unchecked; **Pending** = waiting for
Christopher's choice. Version the next release properly; never republish over
alpha.21. The [alpha.20 drafts](2026-10-13-next-release-changelogs.md) are already
published. Christopher chose app and collection **0.1.0** for the alpha.22
candidate on 2026-11-01. The player-facing notes are in
[`docs/release-notes-0.1.0.md`](../release-notes-0.1.0.md).

## Next Chriz Easy BG release (draft)

### Changed behavior

- **Chriz Item Randomiser v1.1.4 (was v1.1.3)** fixes a crash before character creation in New Game when companion equipment is loaded. Update existing games through Updates and keep the current shuffle. [Windows archive and component checks](../../manifest/evidence/release-intake-20270102-item-randomiser-chriz-easy-bg.toml).
- **Chriz BG Modpack v0.2.0-alpha.44 (was v0.2.0-alpha.43)** fixes portrait selection in Infinity UI++ with component 705. Easy BG 0.1.41 (collection 0.1.36) can replace the script for existing games without a new run or reinstall. Easy IWD 0.1.53 (collection 0.1.58) keeps its character creation flow. [Archive and component checks](../../manifest/evidence/release-intake-20270102-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd-alpha44.toml).
- **Chriz BG Modpack v0.2.0-alpha.43 (was v0.2.0-alpha.42)** extends the default party XP boost (695) to Shadows of Amn. In Easy BG 0.1.40 (collection 0.1.35) choose **SoA party XP** in Updates for existing games with 695. Only future shared awards change. Easy IWD 0.1.52 (collection 0.1.57) shares the archive without installing 695.
- **Chriz Item Randomiser v1.1.3 (was v1.1.2)** keeps randomised drops unidentified and merchant stock identified. **Chriz BG Modpack v0.2.0-alpha.42 (was v0.2.0-alpha.41)** extends plain pictures by item type to other campaigns with component 630. Easy BG 0.1.39 ships collection 0.1.34.
- **Chriz BG Modpack v0.2.0-alpha.41 (was v0.2.0-alpha.40)** fixes a disabled Level Up button after dual-classing with Campaign XP Caps in Easy BG 0.1.38 (collection 0.1.33). The active class can advance within the chapter limit. Easy IWD 0.1.50 (collection 0.1.55) takes the shared archive with unchanged components and defaults.
- **Chriz BG Modpack v0.2.0-alpha.40 (was v0.2.0-alpha.39) — Dual Class confirmation fix in Campaign XP Banking** (Chriz Easy BG `0.1.36` / `0.1.31` & Chriz Easy IWD `0.1.48` / `0.1.54`, unchanged components and defaults). Fixes an EEex userdata array-read bug (`m_proficiencies:get(i)` instead of `m_proficiencies[i]`) in Campaign XP Banking (`650`/`652`, `dual_reward_receipts.lua`) that aborted opening the Dual Class character-creation screen right after confirming **Yes** on Chriz Easy BG `0.1.29`–`0.1.35`. Dual-classing now opens character creation normally, preserves active and banked XP, and completes cleanly; Icewind Dale keeps the same components and gameplay.
- **SoD Remix v0.6.22 (was v0.6.21)** adds Simplified Chinese to the standalone installer and translates the pre-SoD menu. Easy BG 0.1.37 (collection 0.1.32) keeps English and the existing component choices.
- **SoD Remix v0.6.21 (was v0.6.20) — Clear one-way Avernus portal** (Chriz Easy BG `0.1.35` / `0.1.30`, unchanged components and defaults). Removes the leftover iron elevator grate, overhead chains, and orphaned wall occluders from the Avernus Basalt Tower platform (`BD4600`, component `285`), replaces them with a seamless carved-basalt floor and glowing standing portal, and opens a spoiler-free pure-WeiDU confirmation dialog from either the center portal or plinth so players can buff and prepare before teleporting straight to the summit.
- **BuffBot v1.19.0 (was v1.18.1)** in BG and IWD. BuffBot can cast from identified scrolls and wands and remember familiar and summon targets across reloads. Both installers keep `1` and `0` in order.
- **Choose your run once** (Chriz Easy BG `0.1.34`, collection `0.1.29`). New Game and Import open the run menu across the supported interfaces. Finishing character creation uses the selected difficulty. Load, Continue, pre-generating a character and backing out clear abandoned selections.
- **Item Randomiser setup** now verifies the revision written by Chriz Item Randomiser 1.1.2 and saves its default settings receipt, including when the configurator writes Lua decimal escapes.
- **BuffBot v1.18.1 (was v1.18.0) — Discover memorized-only innates and spells** (Chriz Easy BG `0.1.32` / `0.1.28`, Chriz Easy IWD `0.1.45` / `0.1.52`). Discovers CRE-baked innate abilities and spells stored directly in `m_memorizedSpells*` without a matching `m_knownSpells*` entry (such as Dusk NPC's *Infused Valor* and *Heroic Defense*), keeps them visible even when all daily uses are spent (`count = 0`), and falls back to cataloging valid castable `GetQuickButtons` SPL entries. Unchanged components `[1, 0]`, order, defaults, and `v10` save schema in both installers.
- **Run Modes & Certificate UI Hotfix + Banked XP Record Display** (BG Rebalance `v0.8.22`, Chriz BG Modpack `v0.2.0-alpha.39`; Chriz Easy BG `0.1.30` / `0.1.27`, Chriz Easy IWD `0.1.43` / `0.1.51`). Rebuilds `CBRRUN_MENU` and `CBRRUN_CUSTOM_MENU` on native `GUICREDT` (`1024×768`) with `ROUNDBUT` checkboxes and ASCII `|` separators, rebuilds `CBRCRT_MENU` with `rectangle 4` + `rectangle 0` frames and nil-safe body, pops `CBRRUN_MENU` behind *Custom Run*, and fixes Campaign XP Banking (`650`/`652`) Character Record display on normal startup (Information & Class tabs plus LeUI, Infinity UI++, and Dragonspear UI++ adapters). Unchanged component sets and defaults in both installers.
- **Unified Run Modes (Gold / Silver / Custom), Ironman Backups & Run Certificates** (SoD Remix `v0.6.20`, BG Rebalance `v0.8.21`, Chriz BG Modpack `v0.2.0-alpha.38`; Chriz Easy BG `0.1.29` / `0.1.26`, Chriz Easy IWD `0.1.42` / `0.1.50`). Makes every remaining static Challenge Mode component (`sod 257`, `reb 110/301/370/372`, `modpack 235/650/652/680/696/710`) dormant-safe and live-toggleable under EEex (`CBRCHM`), enables all 11 members by default in *Chriz Easy BG* while keeping live-toggleable Potion Uniqueness `331` selected (dropping the static `330` override and leaving Tweaks `2760` optional outside `challenge-mode`), adds the crash-safe Ironman backup journal (`CBRIRN.lua`) and New Game *Choose Your Run* + Run Certificate runtime (`CBRRUN.lua`), and writes `randomiser-campaigns/cebg-official-default.json` during CIR setup. *Chriz Easy IWD* syncs `BG Rebalance v0.8.21` and `Chriz BG Modpack v0.2.0-alpha.38` with unchanged selections and defaults (`696` and `710` stay optional and off).
- **Chriz Item Randomiser v1.1.2 replaces legacy Item Randomiser v8.1.1** (Default, new
  Main Choice switch `Chriz Item Randomiser`, requires EEex with LuaJIT). Every new game
  shuffles item locations afresh while existing saves keep their layout. The recommended
  default setup is applied automatically at the end of installation (disabling cursed-item
  disguises when Hide Unidentified Item Appearance is selected), and the launcher adds a
  **Configure Item Randomiser** button (`cir\cir-configurator.exe`) to customize presets
  and pools for your next new game. Design overview:
  [`docs/plans/2026-12-28-run-modes-randomiser-and-certificates.md`](2026-12-28-run-modes-randomiser-and-certificates.md).
- **Saving and resting with passive kit abilities and bard songs.** Recurring Artisan's
  Kitpack effects such as Awareness, Combat Casting and Tracking, and Bardic Wonders'
  songs, Inspirations and kit auras now use projectiles that allow saving and resting.
  Visible hostiles and active combat can still prevent both. The changes reach new
  Chriz Easy BG installations after this recipe ships.
  [Artisan chriz.7](https://github.com/Chrizhermann/The-Artisan-s-Kitpack-Chriz-Balance-Patch/releases/tag/v4.81a-dev.85928f9-chriz.7) · [Bardic balance.9](https://github.com/Chrizhermann/Bardic-Wonders-Chriz-Balance-Patch/releases/tag/v2.9c-balance.9)
- **Round Clock** (BG Rebalance component 361, Default, requires EEex). Time spent
  travelling, resting or advancing the clock in a script counts toward the wait after
  casting a spell, using an item, swinging a weapon or trying to hide. It also counts
  toward the next contingency check. When Hide in Shadows is ready, you can use Stealth
  while paused. Only elapsed game time counts.
- **No more crash after the multiplayer lobby, and saves copy between single player and
  multiplayer** (Default, each part separately, requires EEex). Leaving Beamdog's multiplayer
  lobby, for example on Multiplayer > Local network game > Load, no longer crashes the game at
  random. A new button at the bottom of the Load screen copies the selected save into the other
  mode's save list, so a party created in multiplayer can continue in single player and back; the
  original save stays. (Chriz Multiplayer Fix v0.1.0)
- **No travel back into an earlier campaign** (part of Challenge Mode, Optional; Chriz BG
  Modpack component 680). Once you move on to the next campaign (Baldur's Gate, then Siege
  of Dragonspear, Shadows of Amn and Throne of Bhaal), you can no longer travel back to the
  earlier campaign's areas. Watcher's Keep stays open in Shadows of Amn and Throne of Bhaal.
  It also fixes several Siege of Dragonspear camp problems: companions stranded in an
  abandoned camp, the storage chest, leftover sentries and a duplicate Jegg. Switching
  Challenge Mode on turns it on. Not yet tested in a full playthrough.
- **Spell scroll learning matches Rules as Written** (Chriz BG Modpack component 470, Default
  in BG and IWD, requires EEex). Fixes the vanilla Enhanced Edition engine bug where kitted
  bards (Blade, Jester, Skald, mod kits), Wild Mages, kitted dual-class mages, and custom
  multi-bit specialists took the -15% spell-scribing penalty on regular scrolls. Only
  Mage-class characters carrying one or more of the 8 wizard specialist bits receive +15% on
  their own school and -15% on opposing/other schools; all other kits use the pure INTMOD
  chance.
- **BG1 early-party XP boost** (Chriz BG Modpack component 695, Default in BG only, requires
  EEex). Encourages gathering a full party early in Baldur's Gate 1 instead of solo-farming:
  party-divided XP scales by +70% per additional living companion (100% solo, 85% duo, down to
  75% in a full party of six) until each living protagonist or companion reaches 16,000 total XP
  (counting retired dual-class XP as well as active XP). Inactive in solo play, Siege of
  Dragonspear, Shadows of Amn, and Throne of Bhaal; works standalone and with Challenge Mode.
- **No Quick Loot during combat** (Chriz BG Modpack component 696, Optional, off by default;
  turning Challenge Mode on turns it on; requires EEex). Disables the Quick Loot bar while you
  are in combat so items must be looted from bodies, ground piles, or containers directly, and
  restores Quick Loot once combat clears if it was open beforehand.
- **Watcher's Keep instant teleporters and instant room-hazard cleanup** (Chriz BG Modpack
  components 697 and 698, Default in BG only; 698 requires EEex). Watcher's Keep teleporters
  move the party immediately with crisp portal visuals and sound instead of multi-second black-screen
  fade stalls, while keeping quest/statue/item gates and autosaves intact. Room-pulsed hazard debuffs
  (Dead Magic, Wild Magic, Vicross's magic-null field, and Watcher's Keep Ice Library slow/freeze)
  clear immediately upon teleporting, travelling, or stepping outside the hazard room, including while
  paused, so spellcasting recovers immediately without waiting for the round timer.

- **Unpaused inventory: always or in combat only** (Chriz BG Modpack components 699 and 700, Optional mutually exclusive in BG and IWD, off by default, requires EEex). Lets you keep Inventory unpaused either always (`699`: cancels pause on open, suppresses pausing inside Inventory, keeps world unpaused on close) or during combat only (`700`: pauses normally out of combat and unpauses / suppresses pausing whenever combat is active, including auto-unpausing if combat starts while paused in Inventory).
- **Rasaad's BG1 ambush stays in BG1 quest areas** (Chriz BG Modpack component 136, Default in BG only). Prevents Gamaz's BG1 quest script (`RSGAMAZ.BCS`) from forcing Rasaad's confrontation outside his intended BG1 quest areas.
- **Fast Traps (~1s Find Traps checks)** (Chriz BG Modpack component 690, Default in BG and IWD, requires EEex). Speeds up active Find Traps checks to roughly once per second (15 AI ticks) without changing Detect Illusion, passive secret-door searches, or native detection rules.
- **Ducal Palace Coronation: hostility & Confusion fix** (BG Rebalance component 102, Default in BG only). Grants Belt and Liia permanent immunity to Confusion, Fear, and Charm against SCS's broken protection opcode and adds a 6-second one-hit friendly-fire / confused-ally guard to the Coronation betrayal scripts.
- **Berserker Enrage consecutive-use immunity marker fix** (The Artisan's Kitpack fork chriz.8). Repairs `C0BER#I1.SPL` so `C0BER#H2` re-applies cleanly across consecutive rages.
- **Chriz IWD Party AI** (Chriz IWD Party AI v0.1.0 component 0, Default in Chriz Easy IWD). Restores BG-style Advanced AI controls (`BDDEFAI.BCS` and `UI.MENU` Smart Script options) and repairs player scripts so idle AI actions never interrupt manual player commands or Shamanic Dance.
- **Merchant Vigilance, Store Stealing & Fence Economy** (Chriz BG Modpack component 701, Default in BG and IWD, requires EEex). Replaces exploitable shop stealing with four store security tiers (`Tier I`–`IV`), S-curve `Pick Pockets` checks against value and bulk (relieved by `Bags of Holding`), four visible vigilance stages (`Unnoticed`, `Watched`, `On Alert`, `Locked Down`) with persistent ledgers and anti-rest XP/purchase decay, no-reload-safe fines and shop bans instead of town-wide hostility, stack-laundering protection, and underworld fences (`-20%` commission in BG; `-65%` frontier commission in IWD across The Root Cellar in Kuldahar, Dirty Llew, Nym, and Hobart, plus a relocated non-overlapping `Steal` button). Toggleable in `EEex Options -> Store & Fence`.
- **Fire Shield, Salamander & Elemental Transformation immunity to insect swarms** (BG Rebalance component 303, Default in BG and IWD). Protects creatures and shapeshifted characters shrouded in any Fire Shield, Frost Shield, Aura of Flaming Death, or Salamander/Elemental flame or frost aura against *Summon Insects*, *Insect Plague*, *Creeping Doom*, and dragon insect swarms, and immediately disperses active insect swarms on shield activation.
- **Classic Grouped Weapon Proficiencies** (Chriz BG Modpack component 702, Default in BG and IWD, pure WeiDU). Restores classic 9-group weapon proficiencies (*Large Swords*, *Curved Blades*, *Small Swords*, *Blunt Weapons*, *Spiked Weapons*, *Axes*, *Polearms*, *Bows*, and *Missile Weapons*, plus unchanged fighting styles) dynamically across items, creatures, companion join levels, CLAB kits, and UI text after all item and kit mods.
- **Dragonspear UI++ EET 2.7 startup fix** (Chriz BG Modpack component 640, Mandatory in BG). Upgrades the 2.7 legacy UI translation shim to a two-way `getUiString` <-> `_G.t` bridge so Dragonspear UI++ `22.01.3` lazy-loads `UIStrings` cleanly when opening the main menu.
- **Spell & Buff-Expiry Audio Leveling** (Chriz BG Modpack component 703, Default in BG and IWD). Silences continuous full-volume ambient loops on *Grease*, *Web*, and *Entangle*, updates `GREASE.PRO` / `WEB.PRO` deployment cues, replaces 18 overdriven/clipping spell and buff-expiry `.wav` sounds with peak-leveled `<= -6.0 dBFS` assets without altering third-party `.SPL` definitions, and (with EEex installed) coalesces same-tick duplicate `opcode 174` sounds and Rest/Travel buff-expiry chimes into a single clean cue.
- **Combat & Targeting Quality of Life** (Chriz BG Modpack component 704, Default in BG and IWD, requires EEex). Prevents bare-fist melee charges when ranged ammo or summoned weapons run out by switching to backup ammo/weapons and halting active `Attack` orders, preserves the current target across manual Quick Weapon switches, refunds the 6-second personal round when an item, wand, scroll, or potion windup is cancelled before delivery without resetting existing cooldowns, and aligns cone hit detection and cursor-aimed AoE overlays in true `4:3` isometric ground space.
- **Challenge Mode Wave 1 — Item, Wand, Potion, Slayer & Arrow Balance** (BG Rebalance v0.8.15 components 221, 225–229, and 371 Default in BG; component 370 Optional Challenge Mode member in BG, requires EEex). Closes Improved Haste doubling gaps on Ring of Gaxx, Amulet of Cheetah Speed, Improved Cloak of Protection, Darkfire/Tansheron's Bow, and Wish (`221`); rebalances wands with real casting speed, aura cooldown, finite 1–5 charges without shop recharging, and tiered scarcity (`225`); updates Magic Blocking/Protection/Shielding potions and removes Phase-1 Protection from Magic scrolls (`226`); replaces blanket undead invisibility on Protection from Undead with 3-stage HD scaling and scarcity (`227`); smooths Slayer/Ascension Ravager MR (`60%` max), raw-HP burn curve, Ascension fixes, and 30s Essence Burnout (`228`); nerfs grenade potions and instant blast rings/necklaces (`229`); removes Arrows of Detonation and makes Arrows of Dispelling scarce (`371`); and adds the live-toggleable `Options -> EEex Options -> Challenge Mode` tab (`370`) for trap/Skull Trap/Wish/Time Stop/combat-reform/Balthazar persuasion enforcement and run-purity tracking.
- **Candlekeep Prologue `.CHR` import fix & save healing for Campaign XP Banking** (Chriz BG Modpack v0.2.0-alpha.29, Challenge Mode components 650/652 in BG). Exporting a character as a `.CHR` file during EET's Candlekeep Prologue (`CHAPTER == 0`) now writes a valid `chrTransfer` receipt, `.CHR` imports reconcile cleanly across `CHAPTER == 0` -> `CHAPTER >= 1` (preserving dual-class threshold accounting), `R.ManualOwnership` completes paused save-load promotion, and already affected saves missing `chrTransfer` heal automatically when loaded so Level-Up unlocks across the party.
- **FPS audit fixes, EEex_Options crash fix, and Infinity UI++ frame throttle** (Chriz BG Modpack v0.2.0-alpha.30, BG Rebalance v0.8.16, BuffBot v1.16.4; Chriz Easy BG and Chriz Easy IWD). Fixes the desktop crash when clicking `EEex_Options` -> `Challenge Mode` after viewing `Store & Fence` and preserves translated tab labels across `L_en_US` reloads; eliminates continuous idle `15 Hz` sight/LOS enemy scans in Challenge Mode and Quick Loot (`0` idle scans/sec) plus unthrottled room/XP checks; gates BuffBot's per-item list render hook to only when BuffBot's window is open; and adds mandatory Modpack component `705` (installed whenever both `EEex` and `Infinity UI++` are chosen) to throttle Infinity UI++'s per-frame HUD effect/NPC scans and stop its script-ID leak.
- **SoD Remix: carried companion continuity & Boareskyr Bridge lockdown** (SoD Remix v0.6.18, Chriz Easy BG). Keeps carried BG1/SoD companions intact across SoD areas and camps (blocking duplicate spawns and guarding `BDPFAUG`/`BDTROLL2`), restores Bridgefort Wardstone re-entry (`BDCUT24`) and Spellstone Khalid routing (`KHALIJ`/`BDKHALIJ`), locks `BD2000` exits and resting during the post-Siege-Break bridge demolition assault with an active quest journal entry until victory, and guarantees unbreakable `GameOver` handling when the bridge collapse timer expires.
- **Native Store & Fence HUD and wide caught modal** (Chriz BG Modpack v0.2.0-alpha.31, component `701` in Chriz Easy BG and Chriz Easy IWD). Replaces the plain grey store badge on the default `STORE_CHOOSER` screen with an engraved `CZSTL_TierBadge` above `DONE` and a 2-line `CZSTL_StatusWell` placed cleanly to the right of the four store/temple/inn mode buttons (skipping custom UIs like Lefreut, Infinity UI++, and Dragonspear UI++ automatically while welcoming player feedback), and upgrades `CZSTL_CAUGHT` to the wide native `GUIERR6` window with two balanced fine/refusal actions, single `Step Back` fallback on minor slips, full `Gold` / `Reputation` copy without shorthand, stack counts stripped, and immediate panel refresh on resolution.
- **Purist Default UI Search Bars for Inventory, Containers/Bags & Shops** (Chriz BG Modpack v0.2.0-alpha.32, component `706` Default in Chriz Easy BG and Chriz Easy IWD, requires EEex; conflicts with custom UIs). Adds dark carved-stone `Ctrl+F` and icon-toggled search bars cleanly into default `INVENTORY`, `ITEM_DESCRIPTION` (open bags/containers), and `STORE_BUYSELL` with live gold matched-slot borders, companion portrait hit badges, closed holding-container item-hit badges, and non-destructive store item-list filtering.
- **BuffBot: Classic Enhanced Edition UI themes, game-matched HUD button & 3-slice search bar** (BuffBot v1.17.0, Chriz Easy BG and Chriz Easy IWD). Adds three Classic EE themes matching BG2 (sandstone & ruby), BG1 (Sword Coast blue-grey granite & sapphire), and Siege of Dragonspear (forged dragon-iron & ember) in light and dark modes (auto-matched on fresh installs while preserving saved preferences, with all 6 color schemes selectable across 9 languages in `EEex Options -> BuffBot`), a game-matched `54×54` actionbar gear icon, and an unstretched 3-slice search bar whose magnifying glass stays round at any panel width.
- **BuffBot: Multiplayer unassigned-caster read-only lock** (BuffBot v1.17.1, Chriz Easy BG and Chriz Easy IWD). Locks characters, summons, and clones not assigned to the local player read-only as casters in multiplayer (with a dimmed tab tooltip and 9-language read-only notice, no `UDAux` edits on remote slots, auto-select of the first controlled character on open, and live refresh if Character Arbitration changes), while keeping all party members selectable as buff recipients and eliminating false `caster_not_controlled` warnings when guests load a host save.
- **AoE/Scorcher Ranged On-Hit Fix & Tactical 3d6 Arrows of Detonation** (BG Rebalance v0.8.17; component `304` Default in Chriz Easy BG and Chriz Easy IWD without EEex; component `371` Default in Chriz Easy BG). Routes AoE and Scorcher ranged projectiles (`AROW06`, Jan's Frag Grenades & Scorcher Ammunition, Flasher Launcher, and Fire Bullets) through single-target delivery and an `op146` blast subspell so shooter on-hit riders such as Assassin *Poison Weapon* or bow effects never broadcast across the entire AoE blast (`304`); reworks *Arrows of Detonation* (`371`) into a non-magical tactical arrow (`12-ft` `3d6` fire blast, triggers only on real hit, `Save vs. Breath` for half, Power `3` blocked by *Minor Globe*, curated scarcity across shops/chests/archers/`RNDMAGIC`).
- **Challenge Mode Combat Exit Locks & Dungeon Pursuit (Rule #24)** (BG Rebalance v0.8.18; component `372` Optional, part of Challenge Mode in Chriz Easy BG, requires EEex; no component change in Chriz Easy IWD). Works standalone without BGSE and syncs live with Challenge Mode (`370`): hard-seals verified BG1/SoD/BG2/ToB boss arenas (including Type-1 script portals such as Watcher's Keep and Odamaron) until `0` hostiles remain, locks core dungeon exits for 1 full round during combat/sight contact without unseen-wing softlocks, keeps Level-1 retreats open while binding open exits for 1 round after offensive actions or until incoming hostile projectiles land (zero combat reset), and enables curated native door pursuit while protecting peaceful towns and dragon lairs via a purity-safe live toggle.
- **BuffBot: Temporary suppression of Auto-Pause: Spell Cast during buff runs** (BuffBot v1.18.0, Chriz Easy BG and Chriz Easy IWD). Clears only the engine's *Auto-Pause: Spell Cast* option while a buff run is executing so queued casts proceed unattended without spacebar prompts while keeping enemy-sighted, trap, injury, and per-character auto-pauses active, restoring the player's preference automatically on completion, stop, watchdog timeout, reset, or crash recovery.
- **Safana: Bard - Abettor of Mask, returning BG1 companion SoA join-XP fixes, Container QoL & Store & Fence immersive UI** (Chriz BG Modpack v0.2.0-alpha.36; component `226` Default in curated Chriz Easy BG requiring `mod:safana` and `Bardic Wonders 1004`; `189`, `199`, `239` fixes in Chriz Easy BG; default EEex component `709` Container QoL and upgraded `701` Store & Fence in Chriz Easy BG and Chriz Easy IWD `0.1.45`). Converts joinable Safana templates to Bard / Abettor of Mask with a Spell Revisions-safe spellbook and automatic `SPCL412` removal; resets `BD_JOINXP` on SoA arrival for Safana (`189`) and returning BG1 Xan / Yeslick (`199`); extends `239` to discover `SAFANA2.BCS` from SoA area scripts (`AR0000`–`AR2999`); adds `Store All`, party-wide Lore auto-identify, Spell/Scroll `Identify`, `Learnable` scroll tinting with direct arcane `Write Magic`, and out-of-combat potion/tome use inside party-owned bags; and switches `701` Store & Fence to a 6-tier immersive word readout by default, a live `Show Exact Steal Numbers` toggle (`+Alert`) under `EEex Options -> Store & Fence`, and auto-hiding without `Pick Pockets` (`708` stays excluded because `M_CBMQOL.lua` is managed natively).
- **Once-per-spell scribing XP** (Chriz BG Modpack v0.2.0-alpha.36 component `710`, Optional Challenge Mode member in Chriz Easy BG `0.1.24` / `0.1.20` and Optional in Chriz Easy IWD `0.1.39` / `0.1.46`, off by default, requires EEex). Prevents the same character from gaining spell-learning XP (`opcode 147`) more than once for the same spell (closing learn → erase → re-learn loops and duplicate grants while persisting across saves, party dismiss/re-recruit, and respawned `.CRE` copies sharing the same Death Variable). Re-learning a spell into the spellbook still works, and other party members keep their own first-time XP.
- **Smart Summon Formations** (Chriz Summon Formations v0.1.0 component `0`, Default in Chriz Easy BG `0.1.21` and Chriz Easy IWD `0.1.47`, requires EEex). UI-independent formation engine that keeps your chosen party formation intact while placing frontline melee summons in a symmetric shield wall ahead (**Vanguard**, default ON, with **Close / Standard / Wide** spacing), an outward-facing **Protective Ring**, or **Off** (vanilla) — including live right-click drag rotation previews and fixing the vanilla 6-slot movement clamp. Protects familiars and clones (*Simulacrum*, *Project Image*, *Mislead*) in the deepest rear, sorts ranged attackers and frail spellcasters behind the party while keeping bruisers in front, adds a rebindable 1-key mode cycle (`Left Alt+S`), and offers an optional experimental **Auto-Pause During Find Traps** toggle (default OFF) under a compact bilingual EN/DE EEex Options tab.
- **Wand Rebalance (`225`) double-cast & ability fixes** (BG Rebalance v0.8.19; Default in Chriz Easy BG `0.1.25` / `0.1.22`; synchronized pin in Chriz Easy IWD `0.1.40` / `0.1.48` with unchanged IWD components). Clears stale ITM ability projectiles (`+0x2A` -> `1` None) across all 16 `op146`/`op148` combat wands so wands no longer fire their old instant projectile before casting their timed spell, zeroes delivery wrapper power/resist for clean *Spell Deflection* and *Spell Turning* handling, fixes *Wand of Frost* (`WAND06`) cone targeting and damage, resolves *Monster Summoning I–IV* dynamically via `SPELL.IDS`, fixes *Lesser Wand of Paralyzation* humanoid targeting, wraps bespoke direct-effect wands (`WAND18`, `IRENBRCH`, `IRENPRCE`, `BDWAND01`, `OHNWAND1`) into real timed spells, and restores helper spell visuals and icons while preserving fixed per-wand caster levels (CL 5–9).
- **Live Challenge Mode menu (15 switches), Wave-1 EEex toggles & Modpack companion sync** (BG Rebalance v0.8.20, Chriz BG Modpack v0.2.0-alpha.37, Chriz IWD Party Dialog v0.2.0; Chriz Easy BG `0.1.26` / `0.1.23` and Chriz Easy IWD `0.1.41` / `0.1.49`, unchanged components and defaults). Expands `Options -> EEex Options -> Challenge Mode` (`370`) to 15 live switches with a bilingual purity confirmation modal (`CBRCHM_TAINT_CONFIRM`) and live companion sync across `310` Party Physical DR Cap, `650`/`652` Campaign XP Caps, `696` No Quick Loot During Combat, `701` Store Vigilance, and `710` Once-per-Spell Scribing XP; adds Wave-1 live EEex toggles for `310` Physical DR Cap (pause-safe immediate restore/re-cap in `Gameplay`), `360` True Time Stop (`Gameplay`), `361` Personal Round Clock (`Chriz QoL`, BG & IWD), and Chriz IWD Party Dialog (`Chriz QoL`, IWD); and packs `Chriz QoL` and `Gameplay` vertically into a clean single column with zero horizontal clipping.
- **Artisan's Kitpack: Eldritch Knight clone spellcasting in armour & Arcane Trickster sorcerer backstab multiplier** (The Artisan's Kitpack fork `v4.81a-dev.85928f9-chriz.9`, Chriz Easy BG `0.1.26` / `0.1.23`, unchanged components and defaults). Preserves *Eldritch Knight* armoured spellcasting cleanly on *Simulacrum* / *Project Image* clones and restores the intended sorcerer-multiclass backstab multiplier for *Arcane Trickster* (`8004`).
- **SoD Remix: direct Ducal Palace opening, post-War-Council Korlasz & native pre-SoD Skip menu** (SoD Remix v0.6.19, Chriz Easy BG `0.1.27` / `0.1.24`, unchanged components and defaults). Replaces the old Korlasz dungeon bounce and repeated XP chimes with a direct silent `BD0103` Ducal Palace start across both BG1->SoD transitions and standalone SoD starts (while keeping standalone SoA starts intact), moves the Korlasz cellar jailbreak behind the Ducal War Council (`BD0102`) with explicit journal guidance so players can recruit companions before fighting her, respects Branwen's BG1 petrification state (`198`), and replaces the bedroom skip dialog (`910`) with an engine-native pre-SoD modal menu offering *Play SoD*, *Skip to BG2 (Keep current XP)*, or *Skip to BG2 (+250,000 XP)*.

### Mod versions

- Chriz BG Modpack v0.2.0-alpha.44 corrects the first portrait choice in Infinity UI++ for Baldur's Gate.
- Chriz BG Modpack v0.2.0-alpha.43 adds party XP in Shadows of Amn.
- The Artisan's Kitpack fork v4.81a-dev.85928f9-chriz.9 (was chriz.8; fixes Eldritch Knight clone spellcasting in armour and Arcane Trickster sorcerer backstab multiplier `8004`), main, NPC and tweak installers in both Chriz Easy BG recipes.
- Bardic Wonders v2.9c-balance.9 (was balance.8), curated Chriz Easy BG.
- BG Rebalance v0.8.23 (was v0.8.22, component `370` now handles the supported start screens and skips the second difficulty prompt).
- BG Rebalance v0.8.22 (was v0.8.21; UI layout hotfix rebuilding `CBRRUN_MENU`/`CBRRUN_CUSTOM_MENU` on native `GUICREDT` `1024×768`, `CBRCRT_MENU` dark beveled panel, `ROUNDBUT` checkboxes, ASCII `|` separators, and menu-stack pop/restore), both Chriz Easy BG recipes and Chriz Easy IWD (`303`, `304`, and `361` unchanged).
- BuffBot v1.18.0 (was v1.17.1; temporarily suppresses Auto-Pause: Spell Cast during active buff runs while preserving all other auto-pauses and restoring the player's setting automatically on finish, stop, timeout, or recovery), both Chriz Easy BG recipes and Chriz Easy IWD.
- Chriz Multiplayer Fix v0.1.0 (new), both Chriz Easy BG recipes and Chriz Easy IWD.
- Chriz IWD Party AI v0.1.0 (new, component 0 default), Chriz Easy IWD.
- Chriz IWD Party Dialog v0.2.0 (was v0.1.0; adds live `Options -> EEex Options -> Chriz QoL` toggle with clean single-column layout), Chriz Easy IWD.
- Chriz BG Modpack v0.2.0-alpha.42 (was v0.2.0-alpha.41) updates the shared download for Easy IWD 0.1.51, collection 0.1.56. Its item rules and defaults stay the same.
- Chriz BG Modpack v0.2.0-alpha.41 (was v0.2.0-alpha.40) fixes Level Up after dual-classing with Campaign XP Caps.
- Chriz BG Modpack v0.2.0-alpha.40 (was v0.2.0-alpha.39; fixes Campaign XP Banking `650`/`652` Dual Class preview abort by reading `m_baseStats.m_proficiencies` via EEex's `:get(i)` accessor), both Chriz Easy BG recipes and Chriz Easy IWD `0.1.54` (unchanged selections and defaults).
- Chriz BG Modpack v0.2.0-alpha.39 (was v0.2.0-alpha.38; Character Record Banked XP readout on Information & Class tabs on normal startup plus LeUI, Infinity UI++, and Dragonspear UI++ adapters for `650`/`652`), both Chriz Easy BG recipes and Chriz Easy IWD `0.1.51` (unchanged selections and defaults).
- SoD Remix v0.6.22 (was v0.6.21) keeps both BG recipes on English. IWD does not include this mod.
- SoD Remix v0.6.21 (was v0.6.20; removes the leftover Avernus elevator grate and chains in `BD4600` and adds a glowing one-way portal with a spoiler-free confirmation dialog on component `285`), both Chriz Easy BG recipes (`257` stays default-ON inside `challenge-mode`).
- SoD Remix v0.6.20 (was v0.6.19; dormant-safe live-toggleable Insane bridge sequencers `257`), both Chriz Easy BG recipes (`257` default-ON inside `challenge-mode`).

### Notes for the release integrator

- [Modpack alpha.43 intake](../../manifest/evidence/release-intake-20270102-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd-alpha43.toml) covers all three profiles. The BG runtime update replaces only override/M_CZXPBG.lua and is independent of the picture update.
- [Modpack alpha.42](../../manifest/evidence/release-intake-20270101-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml) and [Randomiser 1.1.3](../../manifest/evidence/release-intake-20270101-item-randomiser-chriz-easy-bg.toml) archive and component checks.
- [Modpack alpha.41 intake](../../manifest/evidence/release-intake-20270102-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml) verifies the shared archive for both installers. Existing BG games with alpha.40 and Campaign XP Caps can use the [separate update](https://github.com/Chrizhermann/chriz-bg-modpack/releases/tag/v0.2.0-alpha.41).
- `artifact:chriz-bg-modpack-0.2.0-alpha.40` updates both installers (Chriz Easy BG `0.1.36` / `0.1.31` and Chriz Easy IWD `0.1.48` / `0.1.54`). See `manifest/evidence/release-intake-20261231-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml` for the archive and native order checks.
- `artifact:chriz-sod-remix-0.6.22` updates both BG recipes. See `manifest/evidence/release-intake-20270101-chriz-sod-remix-chriz-easy-bg.toml` for the download and native order checks.
- `artifact:chriz-sod-remix-0.6.21` updates Chriz Easy BG only (Chriz Easy IWD does not ship SoD Remix). See `manifest/evidence/release-intake-20261230-chriz-sod-remix-chriz-easy-bg.toml` for the archive and native order checks.
- `artifact:buffbot-1.19.0` updates both installers. See `manifest/evidence/release-intake-20261230-buffbot-chriz-easy-bg-chriz-easy-iwd.toml` for the archive and native order checks.
- `artifact:chriz-bg-rebalance-0.8.23` changes only the shared archive pin. See `manifest/evidence/release-intake-20261230-chriz-bg-rebalance-chriz-easy-bg-chriz-easy-iwd.toml` for source and native order checks.
- Christopher approved this save/rest bug-fix exception to the two forks' freeze on
  2026-11-18. The pins carry forward the component selections and native order. Owner
  evidence includes 154 Artisan offline and WeiDU tests and synthetic BG2:EE/EET
  installer and We Overwrite checks. Bardic passed 211 automated tests, 54 WeiDU syntax
  and version checks, and 15 native fixtures across BG2:EE, EET and IWD:EE. Live
  gameplay and a combined collection install with these pins remain untested.
  [Collection intake](../../manifest/evidence/release-intake-20261118-artisan-chriz7-bardic-balance9.toml)
- The next recipe update ledger needs entries for
  `artifact:artisans-kitpack-4.81a-dev.85928f9-chriz.7` and
  `artifact:bardicwonders-v2.9c-balance.9`.
- The BG Rebalance intake verified the archive and native component order in all three
  recipes. Recommended selects 468 components in curated BG and 143 in IWD, where 361 is
  the only BG Rebalance component. [Collection intake](../../manifest/evidence/release-intake-20261118-chriz-bg-rebalance-chriz-easy-bg-chriz-easy-iwd.toml)
- Upstream's single-player BG2:EE 2.7.3.0 quiet lab covered world-map travel, completed
  and interrupted rest, and using Stealth while paused with components 360 and 361. The
  standalone IWD:EE quiet lab also verified paused Stealth. A combined full-collection
  install, EET and IWD campaign gameplay, waylaid travel and multiplayer remain untested.
- The next BG recipe update ledger must cover `artifact:chriz-bg-rebalance-0.8.12` and
  `feature:feature:chriz-bg-rebalance:component-361`.
- **Chriz Multiplayer Fix v0.1.0** (taken in 2026-11-22, Christopher's decision of that day)
  adds components `0` and `1` as defaults in both Chriz Easy BG recipes
  (`chriz-multiplayer-fix-bg2`, in `post-eet-end` directly after `chriz-overhead-text-bg2` and
  before `eeexremote-bg2`) and in Chriz Easy IWD (`chriz-multiplayer-fix-main`, directly after
  `chriz-overhead-text-main`; `0` always comes with the mod, `1` is a default). Both need EEex's
  core. The BG Recommended plans grow by two components in one new run, IWD's by two. The IWD
  collection is numbered 0.1.18 with a ledger entry, and existing IWD installations get both
  components through the hotpatch `chriz-multiplayer-fix-0.1.0`. Its record
  (`manifest/evidence/release-intake-20261122-chriz-multiplayer-fix-chriz-easy-bg-chriz-easy-iwd.toml`)
  covers the published release: a fresh download, length, SHA-256, `artifact verify` for every
  artifact TOML and native order (`fresh_download` and `published_release_verified` are true).
  Combined full-collection installs
  and multiplayer sessions remain untested. The next BG recipe update ledger must cover
  `artifact:chriz-multiplayer-fix-0.1.0`, `feature:feature:chriz-multiplayer-fix:component-0`
  and `feature:feature:chriz-multiplayer-fix:component-1`.
- **Chriz Object Pool v0.1.0** (taken in 2026-12-04, Christopher's decision of that day) adds
  component `0` as a default in both Chriz Easy BG recipes (`chriz-object-pool-bg2`, in
  `post-eet-end` directly after `chriz-multiplayer-fix-bg2` and before `eeexremote-bg2`) and in
  Chriz Easy IWD (`chriz-object-pool-main`, directly after `chriz-bg-modpack-main` and before
  `eeexremote-main`; mandatory child of the default `mod:chriz-object-pool` requiring EEex). Both
  Recommended plans grow by one component in one new run. IWD collection `0.1.33` adds its
  ledger entry and existing IWD installations get component `0` via the hotpatch
  `chriz-object-pool-0.1.0`. The BG recipe `0.1.9` ledger covers `artifact:chriz-object-pool-0.1.0`,
  `feature:feature:chriz-object-pool:component-0`, and `run:chriz-object-pool-bg2`. Its record
  (`manifest/evidence/release-intake-20261204-chriz-object-pool-chriz-easy-bg-chriz-easy-iwd.toml`)
  verifies the published release anonymously via `chriz-bg-author` and
  `check_native_component_order.py`.
- The Chriz BG Modpack v0.2.0-alpha.17 intake verified the fresh download, archive, TP2
  declaration order (`680` between `670` and `650`), and the wiring in both Chriz Easy BG
  recipes. Christopher decided on 2026-11-22 that `680` is on only with Challenge Mode: it
  is optional, a member of the Challenge Mode group and off in Chris's Recommended, so the
  Recommended plans do not grow with this pin. Real-EET and
  isolated WeiDU 249 install/uninstall fixture verification passed upstream; live combined
  collection installation and full campaign playthrough remain untested.
  [Collection intake](../../manifest/evidence/release-intake-20261122-chriz-bg-modpack-chriz-easy-bg.toml)
- The Chriz BG Modpack v0.2.0-alpha.18 intake verified the fresh download, archive, TP2
  declaration order (`470` between `460` and `610`; `690` stays unoffered/off), and default
  wiring in both Chriz Easy BG recipes and Chriz Easy IWD (collection 0.1.19, where `470` is
  the sole Modpack component). Standalone live quiet-lab `op147` checks passed on BG2:EE
  `2.7.3.0` (`BuffBot-Dev`) and IWD:EE `2.7.3.0` (`IWD-MP-Lab-20261122`) with EEex `v1.3.1`,
  alongside synthetic/extracted WeiDU 249 and x64 emulation checks; `BG:EE / SoD` live lab,
  combined collection installation, and full campaign playthrough remain untested.
  [Collection intake](../../manifest/evidence/release-intake-20261123-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml)
- The next BG recipe update ledger must cover `artifact:chriz-bg-modpack-0.2.0-alpha.18`,
  `feature:feature:chriz-bg-modpack:component-680`, and
  `feature:feature:chriz-bg-modpack:component-470`.
- The Chriz BG Modpack v0.2.0-alpha.19 intake verified the fresh download, archive, TP2
  declaration order (`695` between `680` and `650`; `690` stays unoffered/off), default wiring in
  both Chriz Easy BG recipes (`chriz-bg-modpack-bg2` + `chris-recommended.toml`), and exclusion from
  Chriz Easy IWD (collection `0.1.20`, where `470` stays sole Modpack component). Offline real
  `EEex_PreprocessAssembly` + Keystone/Unicorn emulation and synthetic WeiDU 249 install/uninstall
  passed upstream, and standalone live quiet-lab verification (`2026-11-27`) passed `27/27` checks across `BG:EE 2.7.3.0` (`6/6`) and `EET 2.7.3.0` (`21/21`: `N = 2..6`, dead intermediate slot exclusion, dual-class `XPLEVEL.2DA` thresholds, SoD/`CHAPTER` gating, and Challenge Mode `650`/`652` coexistence) with `EEex v1.3.1`; combined collection installation and full campaign playthrough remain untested.
  [Collection intake](../../manifest/evidence/release-intake-20261127-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml)
- The next BG recipe update ledger must also cover `artifact:chriz-bg-modpack-0.2.0-alpha.19` and
  `feature:feature:chriz-bg-modpack:component-695`.
- The Chriz BG Modpack v0.2.0-alpha.20 / v0.2.0-alpha.21 intake verified the fresh download, archive, TP2
  declaration order (`696`, `697`, and `698` after `695` and before `650`; `690` stays unoffered/off),
  optional Challenge Mode wiring of `696` (off in Chris's Recommended) and default wiring of `697`/`698`
  in both Chriz Easy BG recipes (`chriz-bg-modpack-bg2` + `chris-recommended.toml`),
  and exclusion from Chriz Easy IWD (collection `0.1.21`, where `470` stays sole Modpack
  component). Upstream verified `696` live on BG2:EE `2.7.3.0` + EEex `v1.3.1` (`BuffBot-Dev`, `5/5`
  checks passing) plus Lua 5.1/5.2/LuaJIT and WeiDU 249 checks, and verified `697`/`698` live in
  `Magic-Lab-20261104` (`6/6` checks passing) plus 89 offline/WeiDU/archive checks;
  combined full-collection installation and campaign playthrough remain untested.
  [Collection intake](../../manifest/evidence/release-intake-20261127-chriz-bg-modpack-v0.2.0-alpha.21-chriz-easy-bg-chriz-easy-iwd.toml)
- The next BG recipe update ledger must also cover `artifact:chriz-bg-modpack-0.2.0-alpha.21`,
  `feature:feature:chriz-bg-modpack:component-696`,
  `feature:feature:chriz-bg-modpack:component-697`, and
  `feature:feature:chriz-bg-modpack:component-698`.
- The Chriz BG Modpack v0.2.0-alpha.22 intake verified the deterministic archive, TP2 declaration order (`699` and `700` after `698` and before `650`; `690` stays unoffered/off), and optional mutually exclusive wiring of `699` and `700` (off in Chris's Recommended) in both Chriz Easy BG recipes and Chriz Easy IWD (collection `0.1.23`, keeping `695`–`698` omitted from IWD). Upstream verified `699` and `700` live in `BuffBot-Dev` (`BG2:EE 2.7.3.0` + `EEex v1.3.1`, `11/11` checks, zero audio leak) alongside Lua 5.2 / LuaJIT 2.1, Keystone/Unicorn x64 emulation, real `2.7.3.0` EXEs, WeiDU 249, and deterministic archive checks; combined full-collection installation and campaign playthrough remain untested.
  [Collection intake](../../manifest/evidence/release-intake-20261127-chriz-bg-modpack-v0.2.0-alpha.22-chriz-easy-bg-chriz-easy-iwd.toml)
- The next BG recipe update ledger must also cover `artifact:chriz-bg-modpack-0.2.0-alpha.22`,
  `feature:feature:chriz-bg-modpack:component-699`, and
  `feature:feature:chriz-bg-modpack:component-700`.
- The Chriz BG Modpack v0.2.0-alpha.24 intake verified the fresh download, archive, TP2 declaration order (`701` after `700` and before `650`), and default wiring of `701` in both Chriz Easy BG recipes and Chriz Easy IWD (collection `0.1.25`). Upstream verified `701` live in quiet labs on both `BG2:EE 2.7.3.0` (`Magic-Lab-20261104\bg2ee`, `18/18` checks) and `IWD:EE 2.7.3.0` (`IWD-MP-Lab-20261122`, `4/4` checks, zero audio leak) alongside 2,938 offline CI checks; combined full-collection installation and campaign playthrough remain untested.
  [Collection intake](../../manifest/evidence/release-intake-20261129-chriz-bg-modpack-v0.2.0-alpha.24-chriz-easy-bg-chriz-easy-iwd.toml)
- The next BG recipe update ledger must also cover `artifact:chriz-bg-modpack-0.2.0-alpha.24` and
  `feature:feature:chriz-bg-modpack:component-701`.

## Next Chriz Easy IWD release (draft)

### Changed behavior

- **No more crash after the multiplayer lobby, and saves copy between single player and
  multiplayer** (requires EEex). Leaving Beamdog's multiplayer lobby no longer crashes the game
  at random, and a small Copy button on each save of the Load screen copies the save into the
  other mode's save list; the original save stays. The crash fix always comes with the mod, the
  Copy button can be turned off. Games already installed get both through the hotpatch.
  (Chriz Multiplayer Fix v0.1.0, collection 0.1.18)
- **Chapters 2-6 bring mixed elite squads, and the finale's dispel is back.** Six mixed
  squads with real multiclasses, using SCS caster and combat AI, replace the uniform five-man
  squads, Kaylessa fights as a level-15 elven weapons master, the related quests need fewer
  kills, and an endless staircase respawn is fixed. Poquelin's transformation in the finale dispels the party again as
  in the base game. The optional Heart of Winter and Trials of the Luremaster overhaul repairs
  the Polar Bear Spirit's roar, thins Burial Isle's undead and puts a Frost Giant War-Shaman
  on the glacier in Gloomfrost. New games only. (Chriz IWD Encounters v0.3.2,
  collection 0.1.18)
- **Dragon's Eye, Severed Hand, and Dorn's Deep quest kill counters fixed, plus elite stats,
  loot economy, and dungeon pacing overhaul.** Preserves quest death variables on custom squad
  placements in Dragon's Eye Level 2 and the Severed Hand and aligns thinned-area quest kill
  thresholds across Dragon's Eye (`> 5 / < 6`), the Severed Hand (`> 11`), and Lower Dorn's Deep
  (`> 8` and `> 4`). Also fixes triple-stacked AC/THAC0/APR mastery bonuses on custom elites,
  marks bespoke elite equipment and AI buff potions undroppable, recalibrates the Talonite Coven
  (`Priestess + Champion + Venom-Troll`), stretches Kresselack's antechamber wave timers (`48 s` /
  `+54 s`), removes the remaining Bombardier Beetles, adds six apex guardians, and trims additional
  late-chapter and Watchknight hordes. Existing `0.1.15`–`0.1.16` games get the quest-counter
  repair on saves in progress through the hotpatch (component `425`). (Chriz IWD Encounters v0.3.4,
  collection 0.1.22)
- **Spell scroll learning matches Rules as Written** (requires EEex). Bards (such as Blades),
  Wild Mages, kitted dual-class mages, and non-mages no longer take a -15% penalty on spell
  scrolls; only specialist mages apply +/-15% school modifiers. New games only. (Chriz BG
  Modpack v0.2.0-alpha.18 component 470, collection 0.1.19; package updated to v0.2.0-alpha.19 in
  collection 0.1.20 with BG1-only 695 omitted from IWD, and to v0.2.0-alpha.21 in collection 0.1.21
  with BG-only/Challenge Mode 696, 697, and 698 omitted from IWD)

- **Unpaused inventory: always or in combat only** (Optional mutually exclusive, off by default, requires EEex). Lets you keep Inventory unpaused either always (`699`) or during combat only (`700`: pauses normally out of combat and unpauses / suppresses pausing while combat is active, including auto-unpausing if combat starts while paused in Inventory). (Chriz BG Modpack v0.2.0-alpha.22, collection 0.1.23)
- **Merchant Vigilance, Store Stealing & Fence Economy** (Default, requires EEex). Enables shop stealing across Icewind Dale's item merchants with security tiers `Tier I`–`IV`, S-curve `Pick Pockets` checks against value and bulk (relieved by `Bags of Holding`), four visible vigilance stages, no-reload-safe fines and shop bans instead of town-wide hostility, relocated non-overlapping `Steal` button, and frontier fences (Whitcomb at *The Root Cellar* in Kuldahar, Dirty Llew, Nym, and Hobart) at a strict `-65%` risk commission that protects Icewind Dale's gold economy. (Chriz BG Modpack v0.2.0-alpha.24 component 701, collection 0.1.25)
- **Yxunomei's sanctum rebuilt for Chapter 2 without infinite immunity loops.** Replaces SCS's late-game Marilith cooldown loops (endless repeating *Protection from Magical Weapons*, *Stoneskin*, and *Animate Dead*) with a `235` HP Chapter 2 boss at Caster Level `12`: one opening `24 s` weapon ward, Heartstone Gem *True Sight*, paced ~`40 s` *Cloudkill*, Caster-Level-`11` *Remove Magic*, and Defiled Temple Histachii brood calls, a one-time `< 50 %` HP six-armed Blood War frenzy backline jump (2nd *Stoneskin*, `18 s` *Blade Barrier*, `12 s` *Improved Haste*), and two spawned Yuan-ti Mages instead of three. Existing `0.1.6`–`0.1.18` installations receive the fix through hotpatch component `315`. (Chriz IWD Encounters v0.3.5, collection 0.1.26)
- **Upper Dorn's Deep Drow first-bridge remix, caster-cluster balance & full Chapter 1–6 XP parity.** Replaces 16 generic Drow clone casters in Upper Dorn's Deep (`AR6002`) with a three-commander ambush on the first bridge (*Drow Rift-Sorcerer* with 1× *Remove Magic* & *Spider Spawn*, pure divine *Priestess of Lolth* without *Stoneskin*/*Dispel*, and *Drow House Blademaster* without *Remove Magic*) alongside cross-chasm archers and Orog flankers, trims excessive placed and scripted caster pileups in Dragon's Eye (`AR4002`/`4004`/`4005`, `Talonite > 4 / < 5`), Severed Hand Labelas Tower (`8 -> 4` Bladesinger Circle), Marketh's Kraken Quarters (`4 -> 1` scripted mage), and optional Heart of Winter (`AR9300` `6 -> 3`, `AR9800` `5 -> 3`), and restores full `102–115 %` base-game XP parity across Chapters 1–6. Existing `0.1.15`–`0.1.20` installations receive the update through hotpatch component `426`. (Chriz IWD Encounters v0.3.6, collection 0.1.28)
- **Hold Person & Hold Animal work reliably again** (Default in new installs, hotpatch `125` for all existing `0.1.1`–`0.1.27` games). Removes an EE Fixpack creature-type filter that blocked paralysis whenever a target failed its saving throw (`0 %` success rate on *Hold Person* `SPPR208`/`SPWI306`/`SPPR989`/`SPWM122` and *Hold Animal* `SPPR305`), restoring normal humanoid/animal targeting. (Chriz IWD Encounters v0.3.7, collection 0.1.35)
- **Smart Summon Formations** (Default, requires EEex). Places controlled frontline summons ahead of your intact party formation (**Vanguard** with **Close / Standard / Wide** spacing) or in an outward-facing **Protective Ring**, protects familiars and clones in the rear, sorts ranged and frail caster summons behind the party, fixes the vanilla 6-slot movement clamp, and adds a rebindable 1-key mode cycle (`Left Alt+S`) plus an optional experimental Find Traps auto-pause toggle under EEex Options. Works with Vanilla UI, Infinity UI++, and LeUI-IWDEE. (Chriz Summon Formations v0.1.0, collection 0.1.47)

### Mod versions

- BuffBot v1.19.0 (was v1.18.1) brings scroll and wand buffs and familiar targets to IWD.
- BG Rebalance v0.8.23 (was v0.8.22) in Chriz Easy IWD `0.1.47`, collection `0.1.53`. IWD still uses `303`, `304` and `361`. The start-screen changes apply only to BG.
- Chriz IWD Encounters v0.3.7 (was v0.3.6; same recipe components 100..420 and optional 500, plus hotpatch-only 125, 315, 425, and 426).
- Chriz Multiplayer Fix v0.1.0 (new).
- Chriz BG Modpack v0.2.0-alpha.24 (was v0.2.0-alpha.23; mandatory 470, default 690 and 701, optional 696, and optional mutually exclusive 699/700 with EEex; 136/695/697/698 omitted in IWD).

## Collection 0.1.2 (draft)

Historical draft for Chriz Easy BG 0.1.2. The 0.1.0 draft follows this section.
[0.1.2 release notes](../release-notes-0.1.2.md) · [0.1.1 release notes](../release-notes-0.1.1.md)

### Changed behavior

- **A new installation without Spell Revisions no longer stops at BG Rebalance.** This
  was the known issue of 0.1.1: with Spell Revisions unticked, Flail of the Ages balance
  (Default) did not recognize the Haste and Slow spells SCS uses without Spell Revisions and
  stopped the installation. It now installs there, so you no longer need to keep Spell
  Revisions ticked or untick Flail of the Ages balance. A target that makes its save against
  the flail's Slow is not slowed and keeps its Haste; a hasted target that fails it loses its
  Haste instead of being slowed, as SCS intends. (Rebalance v0.8.10)
- **The Flail of the Ages +5 lets Potion of Haste and Haste rings work** (Default), not only
  the Haste and Improved Haste spells, with and without Spell Revisions. It still gives Free
  Action and immunity to Slow, Hold, Web and Entangle, and the Slow saves of all four flails
  are unchanged. (Rebalance v0.8.10)
- **Hit points on level-up are rolled again in Chris's Recommended.** Higher HP on Level Up
  (Maximum) and Maximum HP Creatures (For all creatures in game) are now **Optional** (were
  **Default**), unchecked in Chris's Recommended. Both stay available under Customize. Max HP
  at Level One stays **Default**. (Tweaks Anthology)
- **The installer asks when a single part fails.** When the installer of one component stops
  with an error, the installation pauses and names the mod and the part, instead of needing a
  fresh start. You choose to leave it out and continue or to stop, and to try it again when
  nothing was installed after it. Only that part leaves, with what needs it; the mod's other
  parts stay, and the end of the installation names everything left out. A part the collection
  cannot do without is not left out.
- **BuffBot's party table** (Default):
  - New: the panel can show the whole party at once. A button beside the character tabs
    switches between By caster, as before, and By recipient, with one row per buff and
    everybody who gets it. A character's name in the search box shows what they receive.
    (BuffBot v1.12.8)
  - New: you choose buffs in that table. Every buff anybody in the party can cast has a row
    and every character a box to tick, and the box says whether somebody will really cast
    it, only some of the repeats are covered, or nobody can. A box that cannot be ticked
    says why. A filter shows all, planned, not chosen or problems, and clicking a character
    shows what they receive. (BuffBot v1.13.0)
  - New: the table can list buffs in cast order instead of A-Z, and Up, Down and Sort work
    there for every character who casts the buff; A-Z stays the default. (BuffBot v1.15.0)
    Repeat and Variant work there too. (BuffBot v1.16.0)
- **BuffBot plans your clones and buffs your summons** (Default):
  - New: a Project Image or Simulacrum can be set up before you conjure it. As soon as a
    preset creates one, it gets a tab in the Summons view with the spells it will have. A
    Project Image shares its owner's spells, so the plan does not hand out the same Haste
    twice; a Simulacrum has its own. (BuffBot v1.14.0)
  - New: the Clones switch in the table's footer (off, image, simulacrum, both; off by
    default) plans casts from a clone. The plan also shows which casts a Project Image takes
    from its owner, so you can move a buff in front of it. (BuffBot v1.15.0)
  - New: a summon or clone can receive buffs, so a cleric can put Stoneskin on the Planetar
    next to him. The target list scrolls and has no limit of six rows any more. A cast at a
    summon cannot be interrupted and does not wait for an aura; items refuse a summon as
    target and say so in the log. (BuffBot v1.16.0)
- **BuffBot keeps 5E spells in its table** (Default). A hand-edited 5E wrapper whose named
  target cannot be used no longer hides the row; BuffBot uses the table's usable target or
  keeps the scanned row and records the exceptional route once in its diagnostic log.
  Unchanged 5E installations keep their casting behaviour. (BuffBot v1.16.1)
- **SoD Remix writes its selected scenes on a modded game** (Mandatory). An edited value,
  missing owned dialogue state or placement, occupied script slot, or another mod's version
  no longer stops, warns or skips a selected remix component: it writes the decided result.
  Its components, order and defaults do not change. (SoD Remix v0.6.17)
- **BG Rebalance writes every selected balance change as decided** (Default). Edited values,
  another mod's version of the same spell, item or table, and missing pieces no longer stop,
  warn or skip it. Bard spell-level ceilings also find their tables on case-sensitive installs.
  Components, order and Chris's Recommended selection stay the same. (BG Rebalance v0.8.11)
- **Chriz BG Modpack writes every selected result as decided** (Default). Edited values,
  another mod's version and missing owned pieces no longer stop, warn or skip a component. Its
  XP table is copied as `xplevel.2da`, so case-sensitive WeiDU finds it. Components, order and
  Chris's Recommended selection stay the same. (Chriz BG Modpack v0.2.0-alpha.16)
- **Voicepacks write their registrations as decided** (Default, each separately). Every one of
  the 18 packs writes its player-soundset registration whatever `CHARSND.2DA` holds; the audio
  is unchanged. The generated packs are now 1.0.2, Ajantis is 2.0.1, Viconia BG1/BG2 are 1.0.1,
  and Garithos is 1.1.1. (ChrizFader's voicepacks v1.2.0)
- **Spoken lines above characters stay visible with Tab / Reveal Details and overhead HP**
  (Default). Holding or toggling Tab / Reveal Details or enabling `HP Over Head` no longer
  suppresses or clears spoken overhead lines (`DisplayStringHead*`, `VerbalConstant`): the spoken
  box stacks cleanly above the nameplate or HP bar. (Chriz Overhead Text v0.1.0)
- **Smaller BuffBot changes** (Default):
  - New: five text sizes instead of three. Tiny and Huge join Small, Medium and Large, and
    your setting stays. Large and Huge change only the title and the button captions.
    (BuffBot v1.12.9, v1.13.0)
  - Changed: Uses shows how many of a buff you have, not how many are left over after the
    preset. Delete Preset sits with Rename and New. (BuffBot v1.12.8, v1.12.9)
  - Fixed: a pressed button no longer stays bright after you let go. (BuffBot v1.12.7)
  - Fixed: the parchment colour scheme is readable again, Reset no longer sits on the
    panel's corner, and the frame meets its corners. (BuffBot v1.12.8, v1.12.9)

These changes apply to new installations; existing games and saves are unchanged.

### Mod versions

- BG Rebalance v0.8.11 (was v0.8.9)
- Chriz BG Modpack v0.2.0-alpha.16 (was alpha.15)
- BuffBot v1.16.1 (was v1.12.6)
- SoD Remix v0.6.17 (was v0.6.16)
- ChrizFader's voicepacks v1.2.0 (was v1.1.0)
- Chriz Overhead Text v0.1.0 (new)

### Notes for the release integrator

- **Rebalance v0.8.10** (pinned 2026-11-04, Christopher's OK of that day) changes only
  Flail of the Ages `302`; its components, their order and the Recommended selection stay.
  Its owner suite (840 tests with WeiDU 249) and dry runs on copies of a CEBG test install
  without Spell Revisions, of Spell Revisions data and of vanilla data passed; the flail has
  not been tested in a running game, in a localized game or with other item or spell
  overhauls of the flail (its release notes). The 0.1.1 known issue ends with this pin, so
  0.1.2's release notes drop it, and the 0.1.2 update ledger needs an entry that covers
  `artifact:chriz-bg-rebalance-0.8.11`.
- **Rebalance v0.8.11** (pinned 2026-11-08) keeps its 36 components, their source order and
  the Recommended selection. Every component overwrites its decided spell, item or table
  result regardless of edited data, another mod's version or missing owned pieces, and `420`
  copies bard progression tables by exact file name for case-sensitive WeiDU. Its fresh-download
  evidence is source/package verification only; no WeiDU or gameplay acceptance is claimed.
- **Chriz BG Modpack v0.2.0-alpha.16** (pinned 2026-11-08) keeps its component declarations,
  source order and Recommended selection. Every selected component overwrites its decided result
  regardless of edited values, another mod's version or missing owned pieces; its XP table is
  copied as tracked `xplevel.2da` for case-sensitive WeiDU. Its source/package evidence is
  `manifest/evidence/release-intake-20261108-chriz-bg-modpack-chriz-easy-bg.toml`; no WeiDU or
  gameplay acceptance is claimed. The 0.1.2 update ledger needs an entry covering
  `artifact:chriz-bg-modpack-0.2.0-alpha.16`.
- **ChrizFader's voicepacks v1.2.0** (pinned 2026-11-08) keep the 18 component-0 runs, their
  order and Recommended selection. All write their registrations regardless of `CHARSND.2DA`;
  audio is unchanged. Fourteen generated packs are 1.0.2, Ajantis is 2.0.1, Viconia BG1/BG2
  are 1.0.1 and Garithos is 1.1.1. Their intake record separates fresh-download/artifact-verify
  and owner fixture evidence from a combined collection install or gameplay acceptance.
- **SoD Remix v0.6.19** (pinned 2026-12-28 in both Chriz Easy BG recipes, tag commit `a8b165f`;
  `manifest/evidence/release-intake-20261228-chriz-sod-remix-chriz-easy-bg.toml`) keeps all 49
  native declarations, component order and Recommended selections unchanged from `v0.6.18`.
  Replaces the `BD0120` dungeon detour with a direct `BD0103` palace opening and silent lump-sum
  XP, gates the Korlasz cellar jailbreak (`BD0116`) behind the Ducal War Council (`CSR_COUNCIL_DONE`),
  preserves Branwen's BG1 petrification state (`198`), and upgrades `910` to an engine-native
  pre-SoD 3-choice modal menu (verified in 598 offline checks and 5/5 live EET `2.7.3.0` + EEex
  `v1.3.1` + LeUI-SoD quiet-lab scenarios).
- **SoD Remix v0.6.18** (pinned 2026-12-09 in both Chriz Easy BG recipes, tag commit `b74828e`;
  `manifest/evidence/release-intake-20261209-chriz-sod-remix-chriz-easy-bg.toml`) keeps all 49
  native declarations, component order and Recommended selections unchanged from `v0.6.17`.
  Updates `110`/`115`/`198`/`210` for carried BG1/SoD companion tracking and Bridgefort
  Wardstone/Spellstone continuity plus `256`/`258` Boareskyr Bridge exit/rest lockdown, active
  assault journal entry, and unbreakable timer-expiry `GameOver`.
- **Rolled HP in Recommended** (Christopher, 2026-11-04): Tweaks Anthology `3000` and `3010`
  are unchecked options. The Recommended plan loses both components (468 to 466), and its 69
  runs and their order stay. The 0.1.2 update ledger needs an entry that covers
  `feature:feature:cdtweaks:component-3000` and `feature:feature:cdtweaks:component-3010`.
- **A failed component** (Christopher, 2026-11-04: "Er soll nachfragen") is a question of its
  own now, `failed_component`, in the ledger, `check-decision`, `decide` and the app's dialog.
  It replaces the automatic leave-out of 0.1.1. A script that wants the old behaviour passes
  `--answer failed-component=leave-out`; without an answer a run ends with the question open.
  The recipe gains `core_components` and `[[component_needs]]`, which only decide what leaves
  with a failed part: plans and selections stay the same. A feature of several components says
  what it exists for, and a dependent that needs one part of it gets a row in
  `manifest/collection.toml`, read from its own installer. Campaigns frozen before 0.1.2 have
  neither, so their features of several components only leave whole.
- **BuffBot v1.16.0** (with v1.12.7 to v1.15.0; Christopher, 2026-11-04: newer BuffBot releases
  go into both installers for 0.1.2) keeps components `1` and `0`, their order and the
  Recommended selection. Its TP2 adds `BfBotSum.lua`, and component `0` now installs without
  the LuaJIT loader instead of stopping, which is what `core_components` already says of `1`.
  Save data stays at schema 10, and the panel opens as before: By caster, the A-Z list, Clones
  off. Its owner suite (2,122 tests; in-game 909 checks, 31 phases) passed; the only in-game
  setup its notes name is BG2:EE 2.7.3.0, so BG:EE, SoD, EET and IWD:EE are not recorded as
  checked for the new views, and its README still calls the configuration with Modpack `430`
  not accepted. Its
  v1.15.0 and v1.16.0 notes say EEex v1.3.1 or newer; new installations get EEex v1.3.1. The
  hold in `manifest/own-mods.toml` records the split until Chriz Easy IWD pins it
  ([PR #107](https://github.com/Chrizhermann/chriz-bg-collection/pull/107)), and the PR that
  completes it removes the hold. The 0.1.2 update ledger needs an entry that covers
  `artifact:buffbot-1.16.0`.
- **BuffBot v1.16.1** (pinned 2026-11-08) keeps its two components, their order, defaults and
  schema-10 save data. It keeps scanned 5E rows visible when a hand-edited wrapper has no
  usable named target or an overlay fails, recording the fallback once in the diagnostic log.
  Its owner records 2,123 offline tests and 909 passing headless BG2:EE 2.7.3.0 / EEex 1.3.1
  checks; the hand-edited wrapper was not tried in a live game. The completed two-installer pin
  removes BuffBot's hold. The 0.1.2 update ledger needs an entry covering
  `artifact:buffbot-1.16.1`.
- **SoD Remix v0.6.17** (pinned 2026-11-08) keeps the 49 native declarations, components,
  order and Recommended selection of v0.6.16, while each component overwrites its decided
  result regardless of edited game data, missing owned targets, occupied script slots or another
  mod's resource version. The owner reports 537 unit tests, 40 research scripts and a completed
  466-component BG2:EE 2.7.3.0 Recommended installation that started and loaded a save;
  playing the changed scenes remains untested. The 0.1.2 update ledger needs an entry covering
  `artifact:chriz-sod-remix-0.6.17`.
- **Chriz Overhead Text v0.1.0** (taken in 2026-11-16, Christopher's OK of that day) adds
  component `0` as a default in both Chriz Easy BG (`chriz-overhead-text-bg2`, in `post-eet-end`
  immediately before `eeexremote-bg2`) and Chriz Easy IWD (`chriz-overhead-text-main`,
  immediately after `buffbot-main` and before `eeexremote-main`). The Recommended BG plan grows
  from 466 to 467 components across 70 runs, and IWD's Recommended plan grows from 140 to 141
  components. Owner verification covers 173 offline checks across synthetic `2.7.3.0`
  BG:EE/SoD/BG2:EE/EET/IWD:EE layouts plus live in-game screenshots in a disposable BG2:EE
  `2.7.3.0` + EEex `v1.3.1` lab; fresh-download/artifact-verify and native-order evidence are in
  `manifest/evidence/release-intake-20261116-chriz-overhead-text-chriz-easy-bg-chriz-easy-iwd.toml`.
  Combined full-collection EET and IWD:EE runtime checks remain untested. The 0.1.2 update ledger
  needs an entry covering `feature:feature:chriz-overhead-text:component-0`.
- **BuffBot v1.16.2** (pinned 2026-11-16 in both Chriz Easy BG and Chriz Easy IWD) updates
  the Italian translation catalog (`buffbot/lang/italian/setup.tra`, 72 updated entries across
  the 252-entry catalog; [bg-eeex-buffbot#119](https://github.com/Chrizhermann/bg-eeex-buffbot/pull/119))
  with no runtime Lua logic, `.menu`, component, order, default or save-schema changes. Owner
  validation covers 2,124 offline tests and a BG2:EE 2.7.3.0 / EEex 1.3.1 headless suite with
  909 passing checks plus a live Italian catalog smoke check; fresh-download evidence is in
  `manifest/evidence/release-intake-20261116-buffbot-chriz-easy-bg-chriz-easy-iwd.toml`. The
  next recipe update ledger needs an entry covering `artifact:buffbot-1.16.2` (existing games
  already receive it via **Updates -> BuffBot**).
- **BuffBot v1.16.4, BG Rebalance v0.8.16, and Chriz BG Modpack v0.2.0-alpha.30** (pinned
  2026-12-09 in Chriz Easy BG 0.1.15 / recipe 0.1.12 and Chriz Easy IWD 0.1.30 / recipe
  0.1.37): eliminates continuous idle `15 Hz` Challenge Mode & Quick Loot scans, gates
  BuffBot's list-render hook (`BeforeListRenderingItem_Enabled`), fixes the `CZSTL_Tab` ->
  `CBRCHM_Tab` `EEex_Options` desktop crash and `L_en_US` translation loss, throttles `698`
  and `610`/`611`, and adds mandatory `EEex + Infinity UI++` component `705` (Infinity UI++
  HUD scan throttle). Evidence: `manifest/evidence/release-intake-20261209-buffbot-chriz-easy-bg-chriz-easy-iwd.toml`,
  `manifest/evidence/release-intake-20261209-chriz-bg-rebalance-chriz-easy-bg-chriz-easy-iwd.toml`,
  `manifest/evidence/release-intake-20261209-chriz-bg-modpack-chriz-easy-bg-chriz-easy-iwd.toml`,
  plus live quiet-lab E2E and menu verification (`BuffBot-Dev`).

## Installer changelog

- **Uninstalling with "Delete the application data" removes it completely and
  safely.** The uninstaller used to delete CEBG's folders in AppData in a way
  that left files with very long paths behind (such as unpacked mods) and could
  follow a folder link to delete files outside CEBG. CEBG now removes its own
  application data itself. If something is left, the uninstaller names the
  folders instead of guessing.
- **Interrupted installations stay resumable after the download folder was
  deleted.** They used to show "folder moved or changed". CEBG now recreates the
  folder and downloads what is missing.
- **Stop works while another program holds a download.** A download or unpack
  that waited for another CEBG process used to ignore Stop.
- **Removing an installation finishes** when its removal record cannot be
  cleaned up because another program holds it open. The installation used to
  stay listed as if removal had failed.
- **Game fixes, the BuffBot update and removing an installation can no longer be
  redirected by a folder link.** For these, including their Undo and backup
  restore, CEBG now writes and deletes the game's files only through the game
  folder it holds open, so a link swapped in meanwhile cannot lead it to files
  outside the installation. While an installation is being removed, another
  program can also no longer move a file out of it and have CEBG delete it there.
- **A step whose WeiDU copy could not be prepared can be retried.** It used to
  require a fresh copy of the games.
- **Challenge Mode can pick an option of a choice.** Switching it on now also
  picks the strict potion rule instead of the recommended one, and switching it
  off restores the recommended rule. The Challenge Mode card lists it with the
  other changes, and the choice under its mod shows the Challenge Mode mark.
- **EET's desktop shortcut and EET's 64-bit tools work in every environment.**
  If Windows had `NoDefaultCurrentDirectoryInExePath` set, EET's shortcut
  component failed and EET's core quietly used its 32-bit tools. Mod installers
  no longer inherit that setting.
- **Large downloads on slower connections no longer fail after 30 seconds.**
  Every download attempt used to stop 30 seconds after it started, even while
  data was still arriving, so EET or Infinity UI could not be downloaded below
  roughly 60 Mbit/s. A download is now retried only when it actually stalls: when
  no data has arrived for a minute.
- **The game can write its own log for crash reports.** Open **Troubleshooting**
  at the end of an installation on the home screen and check **Write a game log
  for crash reports**. It works for existing installations without reinstalling,
  takes effect at the next game start and turns off the same way; close the game
  before changing it. The game starts a new log each time, so **Play** first keeps
  the last session's log as `InfinityLoader-previous.log`. The section shows where
  the log, that copy and the game's crash reports are, and which files to send.
- **Unticking an optional mod no longer adds setup notes for its components.**
  Unticking Hidden Gameplay Options, for example, added one setup note per default
  component, each saying "Available when Hidden Gameplay Options is selected." A
  default that is unavailable while its mod is ticked still gets its note.
- **Removing an installation also removes its saved-game profile if the game never
  used it.** CEBG creates the profile folder in Documents when it installs, and until
  the game first starts it holds only CEBG's marker file. Removing the installation
  used to leave that folder behind; now the confirmation names it and it is deleted
  too. A profile with settings or saves in it is kept as before.

## Collection changelog

The new mod setup is for fresh installations. Existing games and saves are
unchanged.

### New choices

- **Companion stats** — **Default**, each separately: Rasaad Dexterity 17 and
  Constitution 16; Dorn Constitution 16; Eldoth Strength 17, Constitution 16,
  Wisdom 9 and Intelligence 14; Garrick Dexterity 17 and Intelligence 15; Quayle
  Constitution 15. Only the base scores change; class, kit, equipment and current
  hit points stay as they are. (Modpack alpha.12)
- **Join XP for every joinable NPC** — **Default.** NPCs whose scripts lack EET's
  join-XP catch-up, mostly from mods, get EET's own: on joining in SoA they rise
  to the highest protagonist XP threshold reached, from 125,000 up to 1,250,000,
  and in ToB to 2,500,000. Sarah, for example, used to join at 89,000 XP. Never
  lowers XP and doesn't repeat when an NPC rejoins. (Modpack alpha.13)
- **Fine weapons instead of +1 weapons; they never break** — **Default.** Most
  standard +1 weapons become nonmagical "fine" weapons: still +1 to hit and
  damage, but no initiative bonus, no harm to creatures immune to normal weapons,
  and about a third of the price. They never break in BG1's iron crisis. (SCS)
- **Fine ammunition instead of +1 ammunition** — **Optional**, not part of
  Challenge Mode. +1 arrows, bolts, darts and sling bullets become "fine"
  ammunition: +1 to hit and damage, but no harm to creatures immune to normal
  weapons, and Protection from Normal Missiles stops them. (SCS)
- **Potions: one dose of each type at a time** — **Default** with Potions of
  Genius still stacking. Drinking a potion type that is already active restarts
  its duration instead of stacking its bonus; Heroism, Power and other potions
  that raise maximum hit points keep the first dose until it ends. Different
  potion types still combine. The strict version, where Genius does not stack
  either, is **Optional** and part of **Challenge Mode**: switching Challenge
  Mode on picks it instead, and switching it off restores the default. (Rebalance
  v0.8.3)
- **Heroism effects don't combine** — **Default.** Heroism, Greater Heroism
  (Bardic Wonders), their copies and the Potion of Heroism: the first one active
  on a creature wins. Song of Heroism, Aid and the Potion of Power stay
  separate. (Rebalance v0.8.3)
- **Chris Revisions: Aid, Luck, Bless, Chaotic Commands, Prayer and Recitation** —
  **Default.** Christopher's own spell balance changes, with or without Spell
  Revisions. Aid grants only hit points, 1d8 +1 per caster level (at most +10), and
  casting it again replaces the bonus. Luck lasts 90 seconds. Bless lasts 30
  seconds plus 1 round per caster level (36 seconds at level 1, 150 from level 20).
  Druids can cast Bless and Chaotic Commands again, and rangers Bless. Prayer and
  Recitation no longer stack: Recitation's bonus or penalty replaces Prayer's while
  it lasts. Exact copies, such as Bardic Wonders' Troubadour Aid, change with them.
  (Rebalance v0.8.5)
- **True Time Stop – fair Haste & Slow** — **Default.** Time Stop stops everything
  but the caster, and Haste and Slow only change actions and movement. In a Time Stop,
  the frozen creatures' spells and potions no longer run out while they cannot act, and
  their poison and regeneration wait too; everything continues afterwards with the time
  it had left. Haste and Slow no longer speed up or slow down poison, regeneration and
  other repeated effects; attacks, actions and movement stay hasted or slowed. It
  applies to new installations only: install it before a playthrough, because adding or
  removing it during one is not supported. Saving, dispelling, curing or dying during a
  Time Stop are not covered yet. (Rebalance v0.8.6; named in v0.8.7)
- **Kit weapon rules for weapons from later mods** — **Default.** Artisan's Kitpack's
  kit weapon rules now also cover weapons that mods installed after the Kitpack add. For
  example, the Priest of Tempus and the Eldritch Knight can use IWDification's two-handed
  axes, and the Arcane Trickster sorcerer the SCS Drow Katana. (Artisan's Kitpack)
- **Druid weapons** — **Default.** Druids and every druid kit can use axes and short bows
  and put one point into them; fighter/druids can also use long bows, with up to two
  points in all three. (Rebalance v0.8.8)
- **Alaghor of Clangeddin weapons** — **Default.** Yeslick's kit trains and uses the
  cleric weapons plus axes, Clangeddin's weapon, with up to two points; the thief weapons
  its weapon list allowed drop out, and points already spent stay. Needs EEex and
  Artisan's Kitpack's weapon rules. (Rebalance v0.8.8)
- **Sirene in BG1 and Siege of Dragonspear** — **Default.** Sirene, a paladin, can join
  the party in BG1 and in Siege of Dragonspear, and with Sirene NPC for BG2 (Default) she
  carries on into Shadows of Amn. As in BG2, she is a True Paladin with the Sirick
  portrait; Cavalier, Inquisitor and Undead Hunter are **Optional**. Pick the same class
  for her in both games. (Sirene NPC for BG:EE)
- **EEex attack info** — **Optional.** Shows your chance to hit when the attack
  cursor is over a target. You can also switch it on or off later in EEex's
  options; the change takes effect after a restart. (EEex v1.3.1)
- **Summoned creatures clear the fog of war** — **Default.** (Tweaks Anthology)
- **Ribald's special stock in his regular store** — **Default.** One store
  instead of two. (Tweaks Anthology)
- **Sensible entrance points** — **Default.** Now available on EET. Travelling
  to the Bridge District from areas further south now arrives at a new southern
  entrance. (Tweaks Anthology)
- **No stealing from fences** — **Optional**, part of **Challenge Mode**: you
  can no longer steal from fences, and reputation no longer changes their
  prices. At fences this also replaces the chosen store-price option. (Tweaks
  Anthology)
- **Voicepacks** — **Default**, each separately: 18 player voicepacks from
  ChrizFader's voicepacks v1.1.0, made from the characters' original game audio:
  Neera, Safana (BG1 and SoD), Jaheira (BG1 and BG2), Yeslick, Edwin (BG1 and
  BG2), Aerie, Imoen (BG1 and BG2), Sarevok, Amelyssan, Gromnir Il-Khan, Ajantis,
  Viconia (BG1 and BG2), and Lord Garithos from Warcraft III (IAIWE's soundset).
  Choose them as your character's voice in character creation. They add voices
  only; companions keep their own.
- **Imoen in Shadows of Amn** — choose one (EET). **Default:** she becomes the
  BG2 thief/mage dual-class Imoen plus the tome boosts she read in BG1 and SoD.
  **Optional:** she continues as taken along, or (with EEex) she dual-classes to
  mage at her end-of-SoD thief level and Shadows of Amn's catch-up XP goes into
  mage. With every choice her SoD gear is handed over like the party's, and she
  keeps only her BG2 belt, correctly equipped; she no longer reaches Shadows of
  Amn with all her gear and her belt in the magic-weapon slot. Raise a dead
  Imoen before ending SoD. (SoD Remix v0.6.14)
- **Quest mods** — **Optional**, experimental, each separately, in the new "Quest
  mods" category: Northern Tales of the Sword Coast (new quests, areas and dungeons
  north of Baldur's Gate and along the Sword Coast) and Ascalon's Questpack (nine
  small BG1 quests and one for Shadows of Amn). Also new, optional and experimental,
  in the existing categories: Thalantyr Item Upgrade (Thalantyr in High Hedge
  improves BG1 items) in "Items", the Icewind Dale Voice Pack (Icewind Dale's player
  voices) in "Audio" and Portraits Portraits Everywhere (dialogue portraits for
  speaking NPCs, about 0.4 GB) in "Visuals". They are third-party mods, offered as
  they are and not yet tested in a combined installation.
  - **Pending:** which of their components start selected when you tick one.
    Christopher decides.
- **Black Hearts** — **Optional**, experimental, third-party: a BG1 and Siege of
  Dragonspear quest in which Illasera hires the party. It can't be combined with the
  SoD Remix, because its Siege of Dragonspear part runs through areas the remix
  restructures, so the installer offers it only with the SoD Remix unticked. (Black
  Hearts v2.05)
- **Dorn's BG1 ambush no longer crashes the game** — **Default.** When Dorn catches
  up with Senjak and Dorotea, the cutscene no longer locks the camera on Senjak. If
  their conversation stalled, leaving the area crashed the game; a completed
  conversation still ends in the fight. (Modpack alpha.13)
- **Defensive Stance follows "Use special abilities"** — **Default.** With the option
  off in the AI settings, your main character and others on the default party AI no
  longer enter Defensive Stance on their own in BG1. (Modpack alpha.13)
- **Chapter-by-chapter XP caps** — **Optional**, experimental, instead of the Shadows of
  Amn cap; needs "Campaign XP caps with banked XP". Usable XP is capped per chapter, from
  16,000 in BG1 Chapters 1-2 up to 8,900,000 in ToB's last chapter, and XP above the cap
  is banked until a later chapter raises it. Baeloth's Larswood scene waits for Chapter 5,
  so his starting XP fits under the cap. (Modpack alpha.13)

### Changed behavior

- **Unfinished Business (BG2)** — now **Optional** (was **Default**). All 22
  offered components remain available in the installer, unchecked by default in
  Chris's Recommended.
- **BG1 Unfinished Business** — now **Optional** (was **Default**), like Unfinished
  Business for BG2. All 16 offered components remain available in the installer,
  unchecked by default in Chris's Recommended. Its Nim Furlwing and Svlast encounters
  and the versions in Northern Tales of the Sword Coast are either-or; with both mods
  ticked, BG1 Unfinished Business keeps them.
- **Druids level like clerics** (Alter Druid Spell and Level Progression Tables) —
  now **Optional** (was **Default**), unchecked in Chris's Recommended. Druids keep
  their own XP table: level 15 at 3,000,000 XP instead of 1,575,000. (Tweaks Anthology)
- **Grandmastery** (Default, unchanged choice): High Mastery now gives +5
  damage instead of +4, matching Grand Mastery. To-hit and the other levels are
  unchanged. (Tweaks Anthology)
  - With Spell Revisions, the Black Blade of Disaster now also gets +3/2 attacks
    per round and +8 to hit / +10 damage (it was +5/+5). Christopher keeps this
    for alpha.22 and revisits its balance later. (Upstream's fix for Black Blade
    attacks stacking with grandmastery changes nothing here: v18 never had that
    bug.)
- **The Martyr paladin kit** (Default, unchanged choice) now comes from Artisan's Kitpack
  alone. Both Sirene mods install after the Kitpack and leave their own copy out, so the
  Martyr stays available at character creation, unchanged.
- **Move NPCs to convenient locations** (Default) now also moves **Ajantis**
  to the Friendly Arm Inn, along with Alora, Eldoth, Quayle, Shar-Teel, Tiax and
  Viconia. (Tweaks Anthology)
- **Tweaks Anthology fixes** in the new version, for components the collection
  installs:
  - The SoD Death Cam no longer hangs in two cutscenes.
  - Mages can decline the Sphere stronghold (Multiple Strongholds).
  - Familiars no longer get the boosted hit points meant for party members.
  - The kit ability table change that SCS reads is labelled correctly.
- **Customize (via cdtweaks.txt)** for party movement speed outside combat (Optional,
  unchanged choice) now uses the collection's settings: 125% movement, no faster casting
  and portrait icons on. Before, it installed the Tweaks Anthology's default of 200%.
- **Modpack** (since alpha.12) also installs companion fixes `196`/`197` when only
  some of the files they patch are present, and says which ones it skipped.
- **Campaign XP caps with banked XP** (Optional, experimental, unchanged choice)
  now work, on EEex v1.3.1 too. With Modpack alpha.11 and alpha.12 no character
  got a bank account, so with the caps installed every permanent XP award was
  refused. This includes the optional SoA cap. (Modpack alpha.13)
  - Script variables survive saving and loading with the bank again: up to alpha.13,
    an XP change the bank could not take held up that character's other effects, and
    variables set behind it were lost at the next save. If the bank cannot start, XP
    stays uncapped and unbanked; the reason goes to the game's loader log, not into the
    game. (Modpack alpha.14)
- **Scrolls at the reader's caster level** (Default, unchanged choice) stay on for the
  whole session. Modpack alpha.11 to alpha.13 turned them off after a load, a new game,
  an NPC joining or opening a container, showed an EEex message box, and scrolls then
  cast at their normal level until the game was restarted. Technical notices now go to
  the loader log; only in one rare case, when the scroll rule cannot start cleanly and
  cannot undo its start, does one box ask you to restart the game as it starts.
  (Modpack alpha.14)
- **Fade and Evandra's SoA join XP** (Default) recognise a catch-up an NPC
  already has under EET, so they no longer add a second one. (Modpack alpha.13)
- **SoD Remix's Boareskyr Bridge finale** (Mandatory) installs alongside
  "Summoned creatures clear the fog of war" (Default). Chris's Recommended used to
  stop there; the hostile bridge elementals now leave that ally-only effect out.
  (SoD Remix v0.6.15)
- **SoD Remix's victory ending** (Mandatory) installs alongside mods that add their own
  victory remark after the battle of Avernus, such as Sirene NPC for BG:EE, and keeps the
  pause after every remark short. Other SoD Remix parts no longer stop when a mod gives
  one of the game's timer lengths another name. (SoD Remix v0.6.16)
- **Bardic Wonders fixes** (Default components; Bardic Wonders v2.9c-balance.8):
  - The Troubadour, Deathsinger and New Bard Spells copies of priest spells are
    now found by the spell's name, so they follow Spell Revisions. Recasting one
    of these copies refreshes it instead of stacking with the earlier cast.
  - The Troubadour and Deathsinger descriptions name the spells the kits
    actually get, as Spell Revisions and the game's language call them.
  - The Gallant now gets the new bard spells. In the collection's install order
    it got none of them.
  - Symphony of the Dark Children (Abettor of Mask): the party turns invisible
    again when the song ends. Before, nothing happened at the end, and a
    disabled singer gave Invisibility every round.
- **EEex v1.3.1** (Mandatory; was v1.2.0): the EEex Options menu pauses the game
  while it is open and no longer opens during dialogs or cutscenes, and
  InfinityLoader no longer fails to start the game on some systems. EEex's new
  attack info display (to-hit chances when the attack cursor is over a target) is
  offered as an optional checkbox (see New choices) and can also be turned on in
  EEex's options.
- **BuffBot** (Default): the "Combat detected - casting stopped" and "casting timed
  out" notices now appear over the party leader's head. Before, both notices were
  always lost; stopping the buff run itself worked. (BuffBot v1.10.1)
  - New: an optional 2x or 4x speed while a buff run lasts (Normal stays the
    default), a search by buff name, a named preset picker when you right-click
    the HUD gear, item powers that work through a spell found automatically, and
    the enable and lock cells drawn as artwork. (BuffBot v1.11.0)
  - Fixed: a configured spell variant no longer skips its casting time and aura;
    wearable items are no longer refused to characters without a kit; and
    restoring temporarily equipped items no longer risks overwriting the first
    backpack slot on BG2:EE 2.7.3.0, which could corrupt the character's name and
    crash the game. (BuffBot v1.11.0)
  - New: a preset can cast its longest-lasting buffs first ("Order: Duration"; your
    own order stays the default), and buffs that are nearly over can be cast again,
    through "Refresh buffs that are nearly over" in the EEex options (off by default)
    or the panel's "Active: Skip / Refresh Low / Force All" toggle. The panel's
    buttons, tabs, scrollbars and frame now wear the theme's artwork, and the theme
    colours show, so the Duration, Uses and Target columns are readable on dark
    themes. (BuffBot v1.12.0)
  - Removed: the F12 preset abilities. To buff without the panel, right-click the
    HUD gear and choose a preset. BuffBot no longer adds text to the game's
    `dialog.tlk`. (BuffBot v1.12.0)
  - Fixed: on a small panel, button captions no longer spill onto the neighbouring
    buttons, so a click lands on the button you see; spare tab slots stay inside
    the panel; and the quick-preset menu's captions move with the menu.
    (BuffBot v1.12.1)
  - Fixed: with a party of one to five, the panel can switch from the Summons view back
    to the party again, and a companion who joins while the panel is open gets a tab of
    their own instead of one stacked under the last tab. (BuffBot v1.12.2)
  - Fixed: the Summons view lists only creatures your party summoned or cloned. A
    friendly NPC such as Vithal, or a charmed enemy, no longer shows up there with his
    spells. (BuffBot v1.12.3)
  - Changed: the colour schemes carry the right game's names. The default panel looks
    as before and is now called "Baldur's Gate" (was "Baldur's Gate II"); a scheme you
    picked yourself now shows the colours of the game it names. On a wide panel the
    footer buttons spread out in their groups. (BuffBot v1.12.4)
  - Changed: a button you press now looks pressed. (BuffBot v1.12.5)
  - Fixed: a buff run no longer speeds the game up while the options, the character
    record, a level-up, the journal, a shop or another mod's dialog is open; before, the
    2x or 4x speed went on there. (BuffBot v1.12.6)
- **BG Rebalance fixes** for components the collection installs (Rebalance v0.8.4):
  - Bracers of Blinding Strike and Spell Revisions' Haste or Improved Haste no
    longer combine when the spell is cast first.
  - Party physical resistance: a short full immunity, such as SCS's Divine
    Protection, stays at 100% for as long as it lasts. Everything else stays
    capped at 90%.
  - Combat cloud forms: only immunities of 100% or more become 75% resistance;
    lower values from other mods stay as they are.
  - Elemental arrows: only the arrow's bow-fired hit changes; other mods' effects
    on the arrows stay.
  - The Cleric of Tempus rework finds what it changes by what it does, so it works
    with Artisan's Kitpack and other layouts, and keeps other mods' visuals, sounds
    and markers.
  - The optional Emotion spells accept other mods' casting times, ranges, schools
    and levels, and their descriptions state the spell's own values.
- **Spell Revisions fixes** (Spell Revisions fork v4.21-chriz.6):
  - With Rogue Rebalancing's encounters, Aran Linvail, the Zhentarim Mercenary and
    Selina prepare Hold Monster, Feeblemind and Domination in place of Rogue
    Rebalancing's level-5 Chaos. Before, the Chaos copies were moved to level 7,
    where Aran and the Mercenary could never cast them.
  - The Lightning Bolt choice keeps damage another mod adds to the bolt instead
    of stopping the installation.
- **Sorcerers can equip daggers, quarterstaves, darts and slings again** without
  proficiency points, like mages. This affects every sorcerer kit, the Dragon
  Disciple included. (Artisan's Kitpack fork chriz.2)
- **Eldritch Knight and Arcane Trickster sorcerers no longer lose their kit weapons
  when they level up or join the party.** (Artisan's Kitpack fork chriz.3)
- **Monks can equip quarterstaves with Monk Revisions** (Default), and **shamans without
  a kit, Sacred Fists, Enlightened Fists and Ninjas are held to their weapons from the
  start.** Before, a monk without quarterstaff proficiency could not equip a quarterstaff,
  and these characters could equip any weapon after joining the party until the game
  next loaded or entered an area; their level-ups did not apply the weapon limits either.
  (Artisan's Kitpack fork chriz.4)
- **The Invisible Blade and Bardic Wonders' Dancer can use katanas** (Default) and the
  rogue and bard items that kept them out by mistake, also those that mods installed
  later add, such as SCS's Drow Katana. The Shapeshifter and the Elementalist still
  cannot use them. (Artisan's Kitpack fork chriz.5)
  - Existing games keep the old sorcerer, Eldritch Knight, Arcane Trickster, monk,
    shaman, Invisible Blade and Dancer weapon behavior until you install again.
- **The Shapeshifter's white and greater white werewolves no longer crash the game**
  (Default, with the Shapeshifter Overhaul's werewolf sprites). Their overhand swing had
  no animation in five of the eight directions; drawing it next to a wall could crash the
  game or silently corrupt memory. In those directions the swing now shows the same
  werewolf's other attack. (Artisan's Kitpack fork chriz.6)
- **Pierce Magic and Spellstrike describe what they do** (Default). Their descriptions now
  have Spell Revisions' usual layout, with level, school, range, the list of protections
  they remove, and the changed effects: Pierce Magic halves Magic Resistance for 5 rounds
  (by at least 10 and at most 40 points), and Spellstrike gives a 15% chance of spell
  failure for 2 rounds. Their scrolls, the Wand of Spell Striking and the monk's
  Spellstrike show the same texts. Only the texts change. (Rebalance v0.8.9)
- **EEex Remote Console** (Optional, experimental): after you return to the main menu
  from character creation, the load screen or the options, the single-player menu no
  longer stays behind the game's screens for the rest of the session. Its installer
  messages now name the EEex v1.2/v1.3 components it needs. (Remote Console v0.2.1)

### Mod versions

- Chriz BG Modpack v0.2.0-alpha.14 (was alpha.11)
- BG Rebalance v0.8.9 (was v0.8.2)
- Bardic Wonders v2.9c-balance.8 (was balance.7)
- EEex v1.3.1 (was v1.2.0)
- The Tweaks Anthology: development version `7649ced`, 134 changes after v18
  (was v18). There is no newer release yet; the collection pins this exact
  version, as it does for EET.
- ChrizFader's voicepacks v1.1.0 (new)
- SoD Remix v0.6.16 (was v0.6.13)
- BuffBot v1.12.6 (was v1.10.0)
- EEex Remote Console v0.2.1 (was v0.2.0)
- Spell Revisions fork v4.21-chriz.7 (was v4.21-chriz.5)
- The Artisan's Kitpack fork v4.81a-dev.85928f9-chriz.6 (was chriz.1)
- Northern Tales of the Sword Coast: development version `f0ef953`, 35 changes after
  v5.0.0 (new). The collection pins this exact version because v5.0.0 lacks a fix
  that SCS needs and the Island of the Sirines on the worldmap.
- Ascalon's Questpack v7.0 (new)
- Thalantyr Item Upgrade v4.5.1 (new)
- Icewind Dale Voice Pack 1.2.0 (new)
- Portraits Portraits Everywhere: DaftHunk's fork at `417226e` (its readme says
  v1.03) (new)
- Black Hearts v2.05 (new)
- Sirene NPC for BG:EE: development version `1c86000` (new). The collection pins this
  exact version because the last release, v3.1, installs on BG:EE only, not on EET.

## Release-note entry (collection 0.1.0)

**Collection 0.1.0** updates Chriz BG Modpack to v0.2.0-alpha.14, BG
Rebalance to v0.8.9, Bardic Wonders to v2.9c-balance.8, SoD Remix to v0.6.16,
EEex to v1.3.1, BuffBot to v1.12.6, EEex Remote Console to v0.2.1, the Spell
Revisions fork to v4.21-chriz.7, the Artisan's Kitpack fork to
v4.81a-dev.85928f9-chriz.6 and The Tweaks Anthology to its current development
version. New in Chris's Recommended: Christopher's revisions of Aid, Luck, Bless,
Chaotic Commands, Prayer and Recitation; True Time Stop – fair Haste & Slow, with a
Time Stop that stops everything but the caster and Haste and Slow that no longer change
poison and regeneration; companion
stat adjustments for Rasaad,
Dorn, Eldoth, Garrick and Quayle; EET's join XP for every joinable NPC that
lacked it; a fix for the crash after Dorn's BG1 ambush; party AI that uses Defensive
Stance only with "Use special abilities" on; SCS fine weapons that never break; one potion
dose of each type at a time (Potions of Genius still stack); Heroism effects
that don't combine; summoned creatures that clear the fog of war; Ribald's
special stock in his regular store; sensible entrance points; 18 player
voicepacks from ChrizFader's voicepacks; Artisan's Kitpack weapon rules that also cover
weapons from later mods; axes and short bows for druids, and long bows as well for
fighter/druids; the cleric weapons plus axes for Yeslick's Alaghor of Clangeddin kit;
Sirene in BG1 and Siege of Dragonspear, who carries on into BG2;
and a choice of how Imoen continues
into Shadows of Amn, by default as the BG2 thief/mage Imoen. Challenge
Mode adds that fences can't be stolen from and ignore reputation, and picks the
strict potion rule where Potions of Genius don't stack either. The optional,
experimental campaign XP caps with banked XP now work and keep script variables across
saving and loading, with chapter-by-chapter caps as a new option, and scrolls at the
reader's caster level now stay on for the whole session. New and optional, all
experimental: two third-party quest mods in a new "Quest mods" category (Northern
Tales of the Sword Coast and Ascalon's Questpack), Thalantyr Item Upgrade, the
Icewind Dale Voice Pack and Portraits Portraits Everywhere, and Black Hearts for
installations without the SoD Remix. Unfinished Business for BG1 and BG2 is now
optional, and druids level on their own XP table again instead of the clerics';
High Mastery now gives +5 damage, and the NPC move now includes Ajantis. In Bardic Wonders, the
Troubadour and Deathsinger spell copies and descriptions follow Spell Revisions,
the Gallant gets the new bard spells, and Symphony of the Dark Children ends
with its round of Invisibility. BuffBot's combat-stop notices now appear over the
party leader, BuffBot can speed up a buff run to 2x or 4x, cast the longest-lasting
buffs first and cast buffs that are nearly over again, draws its panel in the theme's
artwork, takes presets from the HUD gear instead of F12 abilities, lists only your own
summons in its Summons view and no longer risks a crash when it puts equipped items
back, and the optional EEex Remote Console no longer
leaves the single-player menu behind the game's screens. Sorcerers, the Dragon Disciple
included, can equip daggers, quarterstaves, darts and slings again, and Eldritch
Knight and Arcane Trickster sorcerers keep their kit weapons when they level up or
join the party. Monks can equip quarterstaves with Monk Revisions, and shamans without a
kit, Sacred Fists, Enlightened Fists and Ninjas are held to their weapons from the start.
The Invisible Blade and Bardic Wonders' Dancer can use katanas and the rogue and bard
items that kept them out, also those that later mods add. The Shapeshifter's white and
greater white werewolves no longer crash the game, and Pierce Magic and Spellstrike, their
scrolls and the Wand of Spell Striking describe what the spells now do.
EEex's attack info display is offered as an option. These changes
apply to new installations; existing games and saves are unchanged.

## Notes for the release integrator

- **This recipe needs the new app.** Challenge Mode's potion choice uses the new
  feature-group `variants` field, and older apps reject unknown recipe fields.
  The release that ships this recipe must set `minimum_app_version` to the app
  version that adds variants.
- **Bardic Wonders v2.9c-balance.8** has not been played in a game yet (its
  release notes). Its standalone Abettor tail 1.2.0 is for existing
  playthroughs; the collection installs component 2004 fresh and doesn't use it.
- **Modpack alpha.14** fixes `430` (scrolls at the reader's caster level, Default) on
  EEex v1.3.1, which alpha.11 to alpha.13 turned off for the session, and the script
  variables `650` lost ([#19](https://github.com/Chrizhermann/chriz-bg-collection/issues/19)).
  Its owner labs ran on disposable 2.7.3.0 installs with EEex v1.3.1, the last one with the
  release candidate's package on a copy of the Recommended install; no ongoing
  playthrough has run with `430` yet, so the Recommended lab run checks the loader log,
  together with BuffBot v1.12.6 (see `FOLLOW_UPS.md`).
  `135` and `460` were checked in game for alpha.13 on a copy of the Recommended install.
  Chapter caps `652` stay experimental: their lab set chapters and gave XP from the
  console, not through the story (the Modpack's banking guide).
- **SoD Remix v0.6.15** fixes the bridge finale `256` with Tweaks Anthology `3500`
  on; the owner lab reinstalled the remix tail on a copy of the Recommended stack.
  The combined lab install of the whole Recommended selection with `3500` on passed on
  2026-10-29, from the v0.6.16 candidate (see `FOLLOW_UPS.md`). The Imoen choice
  (v0.6.14) passed the owner lab for all three options; thief kits other than
  `C0TRICKS` and games without Spell Revisions were not covered there.
- **SoD Remix v0.6.16** (pinned on 2026-10-29) lets `290` accept other mods' victory
  remarks in the vanilla shape and lets `265` and six more components read timer names
  from the game's own `GTIMES.IDS`. Its mod files equal those of the candidate in the
  October 29 Recommended lab with Sirene NPC for BG:EE, where the ending ran from the
  victory remarks into SoA's opening; only part of the way there was played natively. The
  owner tracks two frozen expectations of the ending verifier
  ([chriz-sod-rebalance#36](https://github.com/Chrizhermann/chriz-sod-rebalance/issues/36))
  and `290` skipping SoD's `bdcut61`
  ([chriz-sod-rebalance#37](https://github.com/Chrizhermann/chriz-sod-rebalance/issues/37)).
- **Voicepacks** (18 defaults, release v1.1.0) passed per-pack fixture installs
  with the pinned WeiDU only; this release needs one combined lab install with the
  full Recommended selection first (see `FOLLOW_UPS.md`).
- **EEex v1.3.1** reaches new installations only. EEex installs early, so moving an
  existing installation means reinstalling everything after it; how existing
  games move is Christopher's call (see `FOLLOW_UPS.md`).
- **BuffBot v1.10.1** changes only BuffBot's Lua code; its components and TP2 are
  unchanged apart from the version. Its lab check on EET 2.7.3.0 with EEex v1.3.1
  made the engine attach the notice over the party leader; a real combat stop with
  the notice on screen, EEex v1.2.0 and BG:EE or BG2:EE outside EET were not checked
  (its release notes).
- **BuffBot v1.11.0** changes BuffBot's Lua code and adds control artwork (the
  `buffbot/visual` BAM files with PVRZ pages `MOS88809`–`MOS88993`); its components
  and their order are unchanged. Its owner labs on 2.7.3.0 with EEex v1.3.1 passed
  Normal, 2x and 4x, but its EET/SR/SCS/Modpack matrix ran with Modpack `430`
  uninstalled: its notes call the configuration with `430`, which Chris's
  Recommended installs, not accepted yet. The column headers and the artwork were
  not checked in game, and nobody checked the new PVRZ page numbers against the
  interface mods' pages.
- **BuffBot v1.12.1** (with v1.12.0) changes BuffBot's Lua code and menu, and its panel
  now draws the control artwork that v1.11.0 only shipped. Its TP2 also accepts IWD:EE,
  no longer appends the eight F12 ability names to the TLK, no longer writes
  `override/bfbot_strrefs.txt` or copies `BFBOTIB.BAM`, and copies the new
  `BfBotPln.lua`; components `1` and `0`, their order, the EEex checks and the artwork's
  PVRZ pages are unchanged. Its owner labs ran on BG2:EE 2.7.3.0 and IWD:EE 2.7.3.0 with
  EEex v1.3.1, with the panel and its artwork seen on screen in all six themes; BG:EE and
  EET were not checked in game, and its README still calls the configuration with Modpack
  `430` not accepted. Christopher took it into this release on 2026-10-29, to test it in
  the release candidate; v1.12.6 replaces it (below). The PVRZ page check above still
  applies, now with the artwork on screen.
- **BuffBot v1.12.6** (with v1.12.2 to v1.12.5) changes only BuffBot's Lua code and menu;
  its TP2 changes only the version and two comments, so components `1` and `0`, their
  order, the EEex checks and the installed files stay as in v1.12.1. No save data
  changes. The colour scheme names move (the default look stays), and the Summons view
  now leaves out creatures the party did not summon. Its owner labs ran on BG2:EE 2.7.3.0
  with EEex v1.3.1 (all 28 in-game phases); BG:EE, SoD, EET and IWD:EE, a real EEex
  v1.2.0, a real mouse press and a save and reload with a summon were not checked in
  game, and its README still calls the configuration with Modpack `430` not accepted.
  Open upstream: a pressed button might keep looking pressed
  ([bg-eeex-buffbot#105](https://github.com/Chrizhermann/bg-eeex-buffbot/issues/105), not
  seen here). Christopher takes it into this release and into Chriz Easy IWD
  (2026-11-01).
- **Rebalance `340`** (Chris Revisions, Default) was installed on scratch copies of
  game resources only and has not run in a game yet (its release notes). Its "ready"
  flag, like EEex `9`'s, stays as it is until the Recommended lab run decides
  (Christopher, 2026-10-26). Since v0.8.4,
  Rebalance components that cannot apply a change correctly stop the installation
  with the reason instead of guessing.
- **Rebalance `360`** (True Time Stop – fair Haste & Slow, Default; Christopher,
  2026-10-27) needs EEex installed before it, `data/PATCH27.BIF` and the 64-bit
  BG2:EE 2.7.3.0 executable (PE timestamp `0x6a18d73d`). CEBG's only accepted
  `Baldur.exe` has that timestamp, and EEex runs before Rebalance in both recipes.
  CEBG's game check does not fingerprint `data/PATCH27.BIF`. Its owner labs passed on
  BG2:EE 2.7.3.0 and in the full CEBG stack (EET, Recommended, Spell Revisions), both
  with EEex's LuaJIT option; it has not been accepted in real gameplay yet (its release
  notes). Saving, dispel, cure and death during a stop are not covered. It is marked
  "ready" like `340`, without a recorded readiness decision of its own. v0.8.7 renamed
  it (it was *Time Stop and Haste effect clocks*; Christopher took v0.8.7 into this
  release on 2026-10-28) and added a check against its new standalone package
  `CBR_TRUE_TIMESTOP`, which the collection does not install; its other checks, its two
  files and what it does in the game are unchanged.
- **Rebalance `410` and `411`** (Druid weapons and Alaghor of Clangeddin weapons, Default;
  Christopher, 2026-10-29) run in the Rebalance run after every Artisan's Kitpack run, the
  late tweak run with `1010000` included, as their release notes ask: `1010000` rebuilds
  the Kitpack's class weapon grants before `410` adds the druid grants, and no later run
  rebuilds them. `411` needs EEex, Yeslick's Fighter-Alaghor and the Kitpack's EEex weapon
  rules, and it refuses an executable in which its hook site does not occur exactly once.
  Their owner labs ran on BG2:EE 2.7.3.0 with EEex v1.3.1, not on EET and not in the full
  Recommended stack (`CHRIZ-BG-REBALANCE.md`).
- **Spell Revisions fork v4.21-chriz.7**: the Rogue Rebalancing level-5 replacements
  (v4.21-chriz.6) have not been checked in game yet (its release notes).
- **Artisan's Kitpack fork chriz.5** (with chriz.2's sorcerer fix, chriz.3's kit weapon
  fix and chriz.4's monk and shaman fix) reaches new installations only: existing
  installations get the weapon fixes only through a new installation (Christopher,
  2026-10-26 and 2026-10-27; chriz.5's release notes say the same), as the collection
  changelog says. The fork's `AKCB_SORCERER_WEAPONS` tail is not part of the
  collection, and the kit, monk and shaman weapon fixes have no tail; in existing games
  the helper creature gives the weapons back as before. chriz.5's Invisible Blade and
  Dancer fix has no tail either. chriz.3's lab ran on BG2:EE
  2.7.3.0, not EET, with a fresh install in the collection's Kitpack order. chriz.4's labs
  ran on three disposable BG2:EE 2.7.3.0 games with EEex 1.3.1: chriz.3 and chriz.4 in
  CEBG's order, and chriz.4 in another order without Spell Revisions. Not covered there:
  EET, kits other than the Favored Soul and the Ninja, and characters created before the
  installation (its release notes; see `FOLLOW_UPS.md`). chriz.5's three labs (BG2:EE
  2.7.3.0, EEex 1.3.1; with and without Spell Revisions, and another layout with
  `1010000` instead of `7205`) did not cover EET, the NPC installer or installations
  without EEex. Its new tweak `7205` (Default; Christopher, 2026-10-29) runs before
  `8204` in the late tweak run, and `1010000`, which ends that run, ends with the same
  pass (`ARTISANSKITPACK_TWEAK.md`).
- **Artisan's Kitpack fork chriz.6** (pinned 2026-11-02, Christopher's OK of that day)
  changes only the two white werewolf attack 1 files and the three VERSION lines; the
  components, their order and every decision stay. The crash was seen in play and
  reproduced in a lab on a copy of a CEBG game on 2.7.3.0, where the old `C0W5A1.BAM`
  crashed within two minutes and the A2 copy ran seven minutes without a crash; the
  fork's new test checks every werewolf BAM for empty direction cycles. The
  lab used the fixed file as an override copy, not an install of the release, and the
  white fur `C0W2A1` was checked offline only. There is no tail: existing games keep the
  broken files until a new installation (a one-off repair for a running game is
  possible and waits for Christopher).
- **Rebalance v0.8.9** (pinned 2026-11-02, Christopher's OK of that day) changes texts
  only: `210` and `211` write their descriptions in Spell Revisions' layout and repoint the
  scrolls, the Wand of Spell Striking's charge line and sibling spells (Artisan's Kitpack's
  `C0MK#009`, SCS's `DW#WNDSS`) that still showed the old mechanic. The recipe installs
  `210`/`211` fresh, so its selection does not change; the texts-only components
  `212`/`213` for existing installations ship in the separate `CBR_SR_ANTIMAGIC` package,
  which the collection does not install. Its owner suite (833 tests with WeiDU 249) and dry
  runs on copies of two real installations' resources passed; the texts have not been
  seen in a running game yet, and other languages keep the English texts as before.
- **Sirene NPC for BG:EE** (Default; Christopher, 2026-10-29) is a GitHub commit archive
  of unreleased `master`, like the Sirene NPC for BG2 pin. Both Sirene mods now install
  after Artisan's Kitpack's main run, Sirene BG1 first: the Kitpack's Martyr kit stays
  selectable, and on EET Sirene NPC for BG2 continues a Sirene who travelled with the
  party from SoD into SoA. Sirene NPC for BG2's files are therefore no longer changed by
  Spell Revisions' main component, Bardic Wonders `2003`/`2005` and the Kitpack's main
  item passes (`SIRENE_BG2.md`). The EET lab result is recorded in `FOLLOW_UPS.md`.
- **Artisan's Kitpack `1010000`** (kit weapon rules for weapons from later mods, Default;
  Christopher, 2026-10-26) installs only where `C0PR#CL.SPL` exists, which within the
  collection means EEex with Eldritch Knight `20000` or Arcane Trickster `8204`; the
  feature requires exactly that. It ends the late tweak run, after Tweaks Anthology and
  SCS; weapons that later runs add are not swept. Its examples come from the October 29
  EET lab, which compared every swept file with its state before the sweep: 20 items came
  under the Kitpack's weapon rules; six of them, Sirene's weapons and Tweaks Anthology's
  copies of them, only because that lab also had PR #58's Sirene order
  (`ARTISANSKITPACK_TWEAK.md`). The lab check is recorded in `FOLLOW_UPS.md`.
- **EEex Remote Console v0.2.1** is a tag without GitHub release assets, like
  v0.2.0, so the pin is GitHub's commit archive of the tag commit. Its `START_SP` fix
  passed the README checklist on EET 2.7.3.0 with EEex v1.3.1 in the October 18 lab.
- **The game-log switch** is tested against synthetic game folders, against
  Windows' own reading of the loader settings, and against copies of two real
  loader settings files, as EEex v1.3.1 ships it and from a played game; no game
  was started with it. Check it once in a lab before the release (see
  `FOLLOW_UPS.md`).
- **The six new third-party mods** (the quest mods, Thalantyr Item Upgrade, the
  Icewind Dale Voice Pack and PPE; optional and experimental) and the now optional
  BG1 Unfinished Business have static recipe checks only; nothing was installed.
  They stay experimental until one combined lab install with the full Recommended
  selection and these mods ticked (see `FOLLOW_UPS.md`). NTotSC and
  PPE are GitHub commit archives without a release; PPE is a 387 MB download.
- **Default components under an unticked optional mod** are no longer reported as
  omitted defaults, neither in the installer's setup notes nor in release
  validation (see the installer changelog). The new mods' main components rely
  on this: without it, Chris's Recommended would show five setup notes and need
  omission records for them. A default that drops out while its optional parent is
  ticked is still reported.

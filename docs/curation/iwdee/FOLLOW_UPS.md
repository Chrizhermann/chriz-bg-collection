# Chriz Easy IWD — follow-ups

This queue tracks outstanding work; it does not select components or replace the
user's decisions. Started 2026-09-10.

## Curation and sources

- [x] Record the name, same-repo architecture and existing user choices.
- [x] Set up the BG-style worksheet/component-review workflow and additions intake.
- [ ] Inventory shared candidate mods and exact source versions against the reviewed BG collection.
- [ ] Extract full candidate menus and separately verify IWDEE predicates. Keep pending
  inventories outside authoritative catalogs; preserve numeric IDs and semantic labels.
- [ ] Review SCS and CDTweaks choices in spoiler-free batches.
- [ ] Complete Artisan's/Bardic and UI/buff component curation.
- [ ] Finish NPC choices, per-mod expansion checks and crossmod component selections.
- [ ] Review any new quest/item candidates; Frostforged remains deferred.
- [ ] The recipe generator does not know what was added to `collection.toml` by hand: Chriz IWD
  Encounters' fights 300-410, its banter guard 110, Arszyk's Wonderful Decay, Klatu's
  thievery in armor (2150), Chriz Overhead Text (0), Chriz IWD Party Dialog (0), Chriz IWD Party AI v0.1.0 (0), BG Rebalance v0.8.14
  (303 Fire Shield, Salamander & Elemental Transformation insect-swarm immunity default, and 361 Round Clock on by default with EEex), Chriz Multiplayer Fix (0, 1) and Chriz BG Modpack v0.2.0-alpha.36 (470 mandatory RAW Spell Learning, 690 default Fast Traps, 701 default Merchant Vigilance, Store Stealing & Fence Economy with engraved HUD, 6-tier immersive word readout, `Show Exact Steal Numbers` toggle & wide `GUIERR6` modal, 704 default Combat & Targeting Quality of Life, 705 mandatory when EEex + Infinity UI++ #0 are active, 706 default Purist Default UI Inventory/Bag/Shop Search conflicting with LeUI-IWDEE & Infinity UI++, 709 default Container QoL: Store All + Direct Scroll, Identify & Potion Use, optional 696 combat Quick Loot disable, optional 710 once-per-spell scribing XP, optional mutually exclusive 699 always / 700 combat only unpaused inventory — all requiring EEex — plus pure-WeiDU default 702 Classic Grouped Weapon Proficiencies and default 703 Spell & Buff-Expiry Audio Leveling with optional EEex sound coalescing; 708 excluded and BG-only 136, 695, 697, and 698 omitted) and Chriz Object Pool v0.1.0 (0 default long-session CGameObjectArray slot/ID recycling with EEex), and Chriz Summon Formations v0.1.0 (0 default UI-independent smart summon formations with EEex). Add them before it
  regenerates the recipe.
- [ ] Create the explicit IWD curation map and reconcile every catalog row to an outcome.

## SCS enhancement research

- [x] Inspect SCS v35.21's IWDEE mage/priest routes, generated spellbooks/prebuffs and
  authored override data; see [the source audit](SCS-RESEARCH.md). This is source evidence.
- [ ] Verify release-payload parity and trace the unresolved override-array plumbing
  before concluding that all authored individual spell choices take effect.
- [ ] Build an isolated SCS baseline later and measure actual coverage anonymously:
  actor selection, generated spellbooks, prebuff routines, first-contact behavior.
- [ ] Distinguish absent coverage, delayed execution, weak choices and deliberately
  unprepared casters. Do not infer all enemies are affected from source support alone.
- [ ] Propose conservative caster-role recipes or targeted exceptions where justified,
  preserving identity/level, spell availability, resources and interruption behavior.
- [ ] Adapt existing Chriz readiness/prebuff fixes only after checking their dependencies.
- [ ] Validate with controlled cases and report aggregate results without encounter spoilers.

## Technical implementation and acceptance

- [ ] Confirm supported source builds and pin the matched EEex release.
- [ ] Complete BuffBot IWDEE enablement and focused UI/casting/persistence checks in its repo.
- [ ] Verify selected Artisan/Bardic components and custom NPC interactions.
- [ ] Add explicit collection identity/game profiles to shared app/engine contracts,
  including one-source staging and per-collection updates; preserve existing BG campaigns.
- [ ] Build and verify a self-contained IWD recipe, source hashes and component order.
- [ ] Complete an isolated installation with exact log/receipt reconciliation.
- [ ] Complete launch, creation/levelling, spell/kit/song, NPC and save/load smoke checks.
- [ ] Gather campaign gameplay/balance evidence separately from installation success.

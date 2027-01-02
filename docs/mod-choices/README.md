# Quality of life only for Chriz Easy BG

In Chriz Easy BG 0.1.42, choose **Quality of life only** in the setup list for a new game
with the standard EET interface. **Full curated setup** is still the default. Use **Customize** to change
individual choices. **Show all mods** opens the entire catalog without resetting your picks.
**Reset to QoL choices** restores this starting setup.

## Importing the same choices

If the setup list has no QoL entry, download the
[Quality of life choices file](Chriz-Easy-BG-Quality-of-Life-0.1.36.json).
It works with [Chriz Easy BG 0.1.41](https://github.com/Chrizhermann/chriz-easy-bg/releases/tag/v0.1.41)
and collection **0.1.36** on Windows.

1. Start a new installation with clean copies of BG:EE, Siege of Dragonspear and BG2:EE.
2. Open **Full curated setup > Customize > Saved mod choices > Import choices** and select the JSON file.
3. Check for **57 choices included** before customizing. With a different collection version, review the selections first. New options can come on by default.
4. Click **Done**, then **Install Chriz Easy BG**. The installer creates a separate copy. Your existing installations and saves stay as they are.

**On 0.1.41**, switch off **Fast Traps** under **Options > EEex Options > Quality of Life** for the original detection interval. That release enables it separately from the import file. Builds with the new setup seed the original interval for new EEex installations when Fast Traps is left out.

## What's included

| Area | Starting choices |
| --- | --- |
| Core | DLC Merger, EE Fixpack core and text fixes for both games, and the EET campaign merge. Fixes and campaign transitions can differ from the original games. |
| Stability and bug fixes | Multiplayer lobby crash, game object limits in long sessions, Dorn's camera lock, Rasaad's misplaced encounters, Defensive Stance ignoring the party AI option, and the incorrect spell-learning penalty for non-specialist kits. |
| Inventory | **Ctrl+F** searches items, bags and shops. **Container QoL** adds Store All, identification and scroll handling inside owned bags, plus out-of-combat potion and tome use. It respects bag capacity. |
| Interface | EEex, Bubb's Spell Menu Extended, BuffBot, overhead text, attack chance, copying saves between single player and multiplayer, and Hidden Gameplay Options for tooltips, combat feedback, spell targeting, shortcuts and other settings. |
| Tweaks Anthology | Improved item and container icons, distinct container names, separate fire and cold resistance icons, colorblind overlays, outlined spell icons, named autosaves and four rotating interval saves every 15 minutes. |
| Sound and travel | Leveled spell sounds, quieter loops and shorter fades on Watcher's Keep teleporters. |

Extra bags, bottomless storage, larger stacks, shop changes,
combat and targeting changes, and summon formations start off. SCS, Challenge Mode,
Spell Revisions, rebalances, random loot, extra quests, companions and XP changes are also off.
You choose the difficulty in game.

## In the launcher and in game

- Tick **Start Radar with the game** before pressing **Play**. The launcher tries to install BG Radar Overlay after setup. If needed, use **Updates > BG Radar Overlay > Install overlay**.
- Click a name in Radar for levels and buffs. Right-click the card to close it. For damage numbers, right-click the Radar button and enable **Show floating combat text**. Restart if prompted.
- Hold **Left Shift** over a character for EEex's effects menu. Press **F11** for BuffBot. Use **Normal** speed and leave **Quick Cast** off for normal casting times.
- Under **Options > EEex Options > Quality of Life**, change movement and casting speed outside combat, trap checks and inventory pausing. Speed boosts start off.
- Under **EEex Options > Container QoL**, turn the bag tools on or off together. Inventory search is a separate choice during setup.

The earlier [minimal BuffBot file](Chriz-Easy-BG-QoL-Only-0.1.36.json) includes just the required core, EEex and BuffBot (12 choices). It leaves out the additional fixes and inventory tools above.

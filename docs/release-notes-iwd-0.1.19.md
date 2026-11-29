# Chriz Easy IWD 0.1.19

App **0.1.19** bundles collection **0.1.26** (hotpatch base `iwd-0.1.26`). Chris's Recommended
includes **151 default components across 37 install runs and 36 mods**, with **18 recruitable
companions**.

## Highlights

- **Yxunomei's sanctum rebuilt for Chapter 2 (`Chriz IWD Encounters v0.3.5`, component `310` &
  hotpatch `315`).**
  Replaces SCS 35.21's generic Throne of Bhaal Marilith cooldown loops on Yxunomei (which gave a
  Chapter 2 boss infinitely self-renewing *Protection from Magical Weapons* for 24 out of every 30
  seconds alongside `+1`/normal weapon immunity, 18-second *Stoneskin*, and 30-second *Animate Dead*
  at Caster Level 18+) with a calibrated **`235` HP** Chapter 2 boss at **Caster Level `12`**:
  - Opens once with *Stoneskin* and a single `24 s` *Protection from Magical Weapons* (never
    repeated), pulses the **Heartstone Gem** for *True Sight*, and pressures chokepoints on ~`40 s`
    cooldowns with *Cloudkill*, **Caster-Level-`11` Abjuration *Remove Magic***, and pairs of
    **Defiled Temple Histachii** rising from the pentagram (`0 XP`).
  - Below **50 % HP**, unleashes a one-time six-armed Blood War frenzy: teleports onto a backline
    target with her second *Stoneskin*, `18 s` *Blade Barrier*, and `12 s` *Improved Haste* (`8`
    attacks/round), and trims her spawned Yuan-ti Mages from three to two.
  - **Hotpatch for existing playthroughs (`component 315`):** Installations on `0.1.6`–`0.1.18` can
    apply **Yxunomei's sanctum loop fix & Chapter 2 overhaul** under **Updates** without
    reinstalling mid-stack mods (takes effect in running games before Yxunomei transforms, including
    saves already on Dragon's Eye Level 5).
- **Merchant Vigilance, Store Stealing & Fence Economy (`Chriz BG Modpack v0.2.0-alpha.24`,
  component `701`, added to `main` in collection `0.1.25`).**
  Enabled by default with EEex: adds shop stealing across Icewind Dale's item merchants with
  security tiers I–IV, S-curve `Pick Pockets` checks, four vigilance stages, no-reload-safe fines
  and shop bans, relocated non-overlapping `Steal` button, and frontier fences (including Whitcomb
  at *The Root Cellar* in Kuldahar at a `-65 %` risk commission).

## Testing and limits

- `Chriz IWD Encounters v0.3.5` passed all `87/87` automated template, banter, and four-scenario
  `test_overwrite.py` checks (`227` installed-output checks plus second-install byte-idempotence)
  and live installation checks on `Chriz Easy IWD Stream 2`.
- `Chriz BG Modpack v0.2.0-alpha.24` (`701`) passed quiet-lab verification on both `BG2:EE 2.7.3.0`
  and `IWD:EE 2.7.3.0` (`4/4` checks) alongside static recipe-pin and install-order checks.

## Installing and updating

- On app **0.1.7–0.1.18**, choose **Updates → Update Chriz Easy IWD app**, then apply the
  **Yxunomei's sanctum loop fix** hotpatch on existing playthroughs if desired.
- On **0.1.1–0.1.6** or for a first-time setup, download and run
  [Chriz.Easy.IWD_0.1.19_x64-setup.exe](https://github.com/Chrizhermann/chriz-easy-iwd/releases/download/v0.1.19/Chriz.Easy.IWD_0.1.19_x64-setup.exe)
  from the [v0.1.19 release page](https://github.com/Chrizhermann/chriz-easy-iwd/releases/tag/v0.1.19).
- Choose **New installation** in app **0.1.19** for the full collection **0.1.26** stack.

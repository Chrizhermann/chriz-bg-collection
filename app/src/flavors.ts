// Extensions here and in vite.config.ts keep this file loadable by the Vite config loader.
import type { GameRole } from "./contracts.ts";

/**
 * Product words and feature switches of each app built from this frontend. Pure data without
 * `import.meta`, so `vite.config.ts` can read it too; `flavor.ts` picks the build's flavor.
 */
export type FlavorId = "bg" | "iwd";

/** Wire slot of a source game. A standalone collection uses only `bg2` for its one game. */
export type SourceSlot = "bg1" | "bg2";

export interface SourceDefinition {
  readonly slot: SourceSlot;
  readonly role: GameRole;
  /** Title of the source card on the install screen. */
  readonly label: string;
  /** The game's name in "… source" labels and in sentences about this source. */
  readonly name: string;
  /** Term for this source on the review screen. */
  readonly reviewLabel: string;
}

export interface FlavorFeatures {
  readonly radar: boolean;
  readonly randomiserConfigurator?: boolean;
  readonly installPatches: boolean;
  /** Whole-mod upgrades such as BuffBot. */
  readonly modUpgrades: boolean;
  /** Hotpatches: new mod components for completed installations, running games included. */
  readonly hotpatches: boolean;
  readonly manualPauses: boolean;
  readonly appUpdates: boolean;
  readonly buffBotTip: boolean;
  readonly radarTip: boolean;
}

/** Sentences whose wording differs beyond the product name, e.g. one game instead of two. */
export interface FlavorText {
  readonly lookingForGames: string;
  readonly preparingSetupDetail: string;
  readonly gamesIntro: string;
  readonly installIntro: string;
  readonly installSafetyNote: string;
  readonly destinationPending: string;
  readonly sourcesMissingTitle: string;
  readonly sourcesMissingDetail: string;
  readonly findingGamesAndSetup: string;
  readonly findingOriginalGames: string;
  readonly removalKeepsSources: string;
  readonly gameSettingsFailed: string;
  readonly copyGamesPhase: string;
  /** What adding manual mods means, above the pauses on the setup screen. */
  readonly manualModsWarning: string;
  /** Manual-mod guide: which folder to change at a pause. */
  readonly manualPauseFolderStep: string;
  /** Manual-mod guide: what a manual addition may change. */
  readonly manualPauseLimitsStep: string;
  /** Shown with manual additions before the player accepts them. */
  readonly manualAdditionsAcceptNote: string;
  /** Launcher note on an installation with manual mods. */
  readonly customizedLauncherNote: string;
  /** Updates-screen note on an installation with manual mods. */
  readonly customizedUpdatesNote: string;
}

/** A whole installed mod the app can bring to its newest release in a finished installation. */
export interface ModUpdateOffer {
  readonly scope?: string;
  /** The mod's id in the recipe and in the app's update catalog. */
  readonly modId: string;
  readonly title: string;
}

/** Where reports about this product go, as the report dialog names it; the bridge holds the addresses. */
export interface FlavorReport {
  /** The GitHub issue page that "Open GitHub issue" leads to. */
  readonly issuesLabel: string;
  /** The Discord server where reports are read. */
  readonly chatLabel: string;
  /** The channel for reports on that server; null while it has no fixed name. */
  readonly chatChannel: string | null;
}

export interface Flavor {
  readonly id: FlavorId;
  /** Full product name, e.g. in titles and on the Play button. */
  readonly productName: string;
  /** The name used in running sentences. */
  readonly shortName: string;
  /** The game or games this app installs. */
  readonly gameName: string;
  readonly sources: readonly SourceDefinition[];
  readonly features: FlavorFeatures;
  /** Whole-mod updates offered under Updates, one card each, below the hotpatch section. */
  readonly modUpdates: readonly ModUpdateOffer[];
  readonly report: FlavorReport;
  readonly text: FlavorText;
}

export const FLAVORS: Readonly<Record<FlavorId, Flavor>> = {
  bg: {
    id: "bg",
    productName: "Chriz Easy BG",
    shortName: "CEBG",
    gameName: "Baldur's Gate",
    sources: [
      { slot: "bg1", role: "bgee_sod", label: "Baldur's Gate + Siege of Dragonspear", name: "Baldur's Gate", reviewLabel: "BG1 source" },
      { slot: "bg2", role: "bg2ee", label: "Baldur's Gate II", name: "Baldur's Gate II", reviewLabel: "BG2 source" },
    ],
    features: {
      radar: true,
      randomiserConfigurator: true,
      installPatches: true,
      modUpgrades: true,
      hotpatches: false,
      manualPauses: true,
      appUpdates: true,
      buffBotTip: true,
      radarTip: true,
    },
    modUpdates: [
      { modId: "buffbot", title: "BuffBot" },
      {
        modId: "randomiser", title: "Chriz Item Randomiser",
        scope: "Fixes a crash before character creation in New Game with the randomiser. Keep your current shuffle and save. New randomised loot starts unidentified, shops sell identified goods and unknown items use plain pictures. No new run or reinstall is needed. Close the game first. Undo restores the previous scripts.",
      },
      {
        modId: "chriz-bg-modpack", title: "Unidentified item pictures",
        scope: "For games with Hide Unidentified Item Appearance. Use plain pictures by type in your current save, including outside randomised campaigns. No new run or reinstall is needed. Undo restores the previous scripts.",
      },
      {
        modId: "soa-party-xp", title: "SoA party XP",
        scope: "For games with the early party XP boost (695). In Shadows of Amn each extra living party member adds 70% to shared XP below 500,000 XP per character and 35% from there to 1,250,000. Only future awards change. Keep playing your save with no new run or reinstall. Close the game first. Undo restores the previous script.",
      },
      {
        modId: "infinity-chargen", title: "Character creation in Infinity UI++",
        scope: "For Baldur’s Gate with Infinity UI++ and Modpack component 705. Fixes the first portrait selection in Gender & Appearance. Continue your current save. No new run or reinstall is needed. Close the game first. Undo restores the previous script.",
      },
    ],
    report: { issuesLabel: "github.com/Chrizhermann/chriz-easy-bg", chatLabel: "ChrizFader's Discord", chatChannel: "#mod-feedback" },
    text: {
      lookingForGames: "Looking for your Baldur's Gate games…",
      preparingSetupDetail: "Checking your game folders and mod choices. Your original games stay unchanged.",
      gamesIntro: "Choose your original Baldur's Gate games. CEBG will check that they are ready to use.",
      installIntro: "Your games, with Chriz's recommended mods. Ready to install in a separate folder.",
      installSafetyNote: "Your original games stay unchanged. CEBG installs into this separate folder.",
      destinationPending: "The installer will verify that it is separate from both clean source games.",
      sourcesMissingTitle: "Choose both game sources",
      sourcesMissingDetail: "Use Change source for each missing game before CEBG checks this install location.",
      findingGamesAndSetup: "CEBG is finding your games and recommended setup.",
      findingOriginalGames: "CEBG is finding your original games.",
      removalKeepsSources: "Your original game sources and shared downloads stay untouched. Saves stored outside this folder are kept.",
      gameSettingsFailed: "Lefreut's interfaces need this update to offer the trilogy campaigns. Close the game, then use Play again to retry.",
      copyGamesPhase: "Copy your games",
      manualModsWarning: "Add your own mods at the pauses you choose. CEBG records accepted changes, and game updates remain available.",
      manualPauseFolderStep: "At the pause, use the displayed managed BG1 or BG2 folder, never either original game. Back up that folder before making changes: CEBG does not automatically create a full checkpoint backup. Keep the game closed and retain the manual installer’s backups and diagnostics.",
      manualPauseLimitsStep: "Only new WeiDU components are supported. Do not remove, reinstall or reorder managed components or edit WeiDU.log. BG1 changes after EET imports it will not enter the combined campaign.",
      manualAdditionsAcceptNote: "Accepting records these additions. Game hotpatches and whole-mod updates remain available.",
      customizedLauncherNote: "Customized — manual mods added. Game hotpatches and whole-mod updates remain available.",
      customizedUpdatesNote: "Customized — manual mods added. Game hotpatches and whole-mod updates remain available, with their usual backup and recovery checks.",
    },
  },
  iwd: {
    id: "iwd",
    productName: "Chriz Easy IWD",
    shortName: "Chriz Easy IWD",
    gameName: "Icewind Dale: Enhanced Edition",
    sources: [
      { slot: "bg2", role: "iwdee", label: "Icewind Dale: Enhanced Edition", name: "Icewind Dale: Enhanced Edition", reviewLabel: "Game source" },
    ],
    features: {
      radar: true,
      randomiserConfigurator: false,
      installPatches: false,
      modUpgrades: false,
      hotpatches: true,
      manualPauses: true,
      appUpdates: true,
      buffBotTip: true,
      radarTip: true,
    },
    modUpdates: [{ modId: "buffbot", title: "BuffBot" }],
    report: { issuesLabel: "github.com/Chrizhermann/chriz-easy-iwd", chatLabel: "ChrizFader's Discord", chatChannel: "#mod-feedback" },
    text: {
      lookingForGames: "Looking for your Icewind Dale game…",
      preparingSetupDetail: "Checking your game folder and mod choices. Your original game stays unchanged.",
      gamesIntro: "Choose your original Icewind Dale: Enhanced Edition game. Chriz Easy IWD will check that it is ready to use.",
      installIntro: "Your game, with Chriz's recommended mods. Ready to install in a separate folder.",
      installSafetyNote: "Your original game stays unchanged. Chriz Easy IWD installs a separate copy into this folder, with its own game profile.",
      destinationPending: "The installer will verify that it is separate from your clean source game.",
      sourcesMissingTitle: "Choose your game source",
      sourcesMissingDetail: "Use Change source to choose your game before Chriz Easy IWD checks this install location.",
      findingGamesAndSetup: "Chriz Easy IWD is finding your game and recommended setup.",
      findingOriginalGames: "Chriz Easy IWD is finding your original game.",
      removalKeepsSources: "Your original game and shared downloads stay untouched. Saves stored outside this folder are kept.",
      gameSettingsFailed: "Close the game, then use Play again to retry.",
      copyGamesPhase: "Copy your game",
      // Accepted additions retain the shared backup and recovery requirements.
      manualModsWarning: "Add your own mods at the pauses you choose. Accepted changes are recorded, and game updates remain available.",
      manualPauseFolderStep: "At the pause, use the displayed managed game folder, never your original game. Back up that folder before making changes: Chriz Easy IWD does not automatically create a full checkpoint backup. Keep the game closed and retain the manual installer’s backups and diagnostics.",
      manualPauseLimitsStep: "Only new WeiDU components are supported. Do not remove, reinstall or reorder managed components or edit WeiDU.log.",
      manualAdditionsAcceptNote: "Accepting records these additions. Game hotpatches and whole-mod updates remain available.",
      customizedLauncherNote: "Customized — manual mods added. Game hotpatches and whole-mod updates remain available.",
      customizedUpdatesNote: "Customized — manual mods added. Game hotpatches and whole-mod updates remain available, with their usual backup and recovery checks.",
    },
  },
};

/** The page's theme stylesheet for each app; `index.html` links the BG one. */
export function themeStylesheet(id: FlavorId): string {
  return `/src/themes/${id}.css`;
}

/** The product words and theme that `index.html` carries for the BG app, and their replacements. */
export function indexHtmlReplacements(target: FlavorId): readonly (readonly [string, string])[] {
  const from = FLAVORS.bg;
  const to = FLAVORS[target];
  return target === "bg" ? [] : [[from.productName, to.productName], [themeStylesheet("bg"), themeStylesheet(target)]];
}

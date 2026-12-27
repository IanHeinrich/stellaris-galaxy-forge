import { followGalaxySize, followNotes, followSession, followWatchlist } from "./follow/document";
import {
  followDamage,
  followDetails,
  followGameData,
  followMissedIssues,
  followRegistries,
  followScenarioInitializers,
  followSpecial,
} from "./follow/gameData";
import { followLandedEdits } from "./follow/landedEdits";
import {
  followFlagBrush,
  followGroups,
  followHeightPreview,
  followIssuesTab,
  followLocks,
  followPlanetMove,
  followScene,
  followSymmetry,
  followTerritory,
  followTool,
} from "./follow/map";
import {
  followBodyPages,
  followBodySelectionPage,
  followCountryPages,
  followFleetPages,
  followLeaderPages,
  followListedPages,
  followPlacedRows,
  followReadPages,
  followStaleDetails,
} from "./follow/pages";
import { followExportProfile, followPaintMod, followUserDir } from "./follow/paintMod";
import { followPrepare } from "./follow/prepare";
import { followModelPrewarm } from "./megastructures/modelPrewarm";

let bound = false;

/**
 * Subscribes the stores that follow one another: what the open file decides for the
 * selection, the issues, the map chrome, the map's tool and the entities read from it, what a
 * source with nothing drawing decides for the inspector's sections filled from it, what
 * the dock's Issues tab and the Flag brush borrow from the map, what each side of the game data owes
 * the other, and what a fresh read of the launcher says about the Paint a Galaxy mod.
 * Called once, where the app boots.
 */
export function bindStores(): void {
  if (bound) return;
  bound = true;
  followSession();
  followGroups();
  followIssuesTab();
  followFlagBrush();
  followGameData();
  followRegistries();
  followMissedIssues();
  followDamage();
  followDetails();
  followSpecial();
  followLocks();
  followPlacedRows();
  followScenarioInitializers();
  followPaintMod();
  followGalaxySize();
  followUserDir();
  followNotes();
  followTool();
  followTerritory();
  followScene();
  followSymmetry();
  followWatchlist();
  followPlanetMove();
  followBodySelectionPage();
  followBodyPages();
  followFleetPages();
  followLeaderPages();
  followReadPages();
  followStaleDetails();
  followListedPages();
  followCountryPages();
  followLandedEdits();
  followHeightPreview();
  followPrepare();
  followExportProfile();
  followModelPrewarm();
}

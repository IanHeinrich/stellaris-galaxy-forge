/** The words, the icon and the frame of a starbase level, by its key. */
import type { CountryNode } from "../../generated/CountryNode";
import type { StarbaseLevelView } from "../../generated/StarbaseLevelView";
import type { Names } from "../names";
import { keyWords } from "../text";
import { starbaseTileKey, type IconFrame } from "./icons";

type StarbaseLevels = ReadonlyMap<string, StarbaseLevelView>;

/** The sheet's first frame, the outpost: what the game shows for a level with no frame of its own. */
const OUTPOST_FRAME = 1;

const STARBASE_LEVEL_PREFIX = "starbase_level_";
const ORDINARY_STARBASE_LEVELS = new Set(
  ["outpost", "starport", "starhold", "starfortress", "citadel"].map(
    (l) => `${STARBASE_LEVEL_PREFIX}${l}`,
  ),
);

const WAYSTATION_LEVEL_PREFIX = `${STARBASE_LEVEL_PREFIX}waystation`;
/** What the game calls the three levels of `starbase_level_waystation_1..3`, in order. */
const WAYSTATION_LEVEL_WORDS = ["Waystation", "Wayport", "Wayhold"];
const WAYSTATION_KIND_PREFIX = "swaystation_";
const WAYSTATION_TYPES = new Set(["research", "energy", "mining", "trade", "piracy"]);

/** Whether the map shows an icon for a level: a plain outpost has none, as the border says it. */
export function starbaseShown(level: string, levels: StarbaseLevels): boolean {
  return levels.get(level)?.map_icon ?? level !== `${STARBASE_LEVEL_PREFIX}outpost`;
}

export function starbaseKeys(
  level: string,
  levels: ReadonlyMap<string, StarbaseLevelView>,
  owner?: CountryNode,
): string[] {
  const symbol = owner?.flag_icon;
  if (empireShield(level, levels) && symbol) {
    return [`symbol:${symbol.category}/${symbol.file}`];
  }
  const frame = levels.get(level)?.icon_frame ?? OUTPOST_FRAME;
  return [starbaseTileKey(frame)];
}

/** Vanilla levels flagged `display_empire_shield`, for when the game's definitions are not loaded. */
const EMPIRE_SHIELD_FALLBACK = /^starbase_level_(marauder|caravaneer|exd|gatebuilders|hatchery)$/;

/** Whether the game marks this station with its owner's flag rather than a level glyph. */
export function empireShield(
  level: string,
  levels: ReadonlyMap<string, StarbaseLevelView>,
): boolean {
  return levels.get(level)?.empire_shield ?? EMPIRE_SHIELD_FALLBACK.test(level);
}

/** Owner-built levels get the station ring; enclaves, marauders and the like the point-of-interest one. */
export function starbaseFrame(level: string, levels: StarbaseLevels): IconFrame {
  const ownerBuilt = levels.get(level)?.owner_built ?? ORDINARY_STARBASE_LEVELS.has(level);
  return ownerBuilt ? "station" : "poi";
}

/** Whether a level is one a wayline network's stations wear. */
export function isWaystationLevel(level: string, levels: StarbaseLevels): boolean {
  return levels.get(level)?.waystation ?? level.startsWith(WAYSTATION_LEVEL_PREFIX);
}

/** `swaystation_research` → `research`; null for a plain or unknown one. */
export function waystationType(kind: string): string | null {
  if (!kind.startsWith(WAYSTATION_KIND_PREFIX)) return null;
  const type = kind.slice(WAYSTATION_KIND_PREFIX.length);
  return WAYSTATION_TYPES.has(type) ? type : null;
}

/** `starbase_level_starport` → `Starport`, `starbase_level_waystation_2` → `Wayport`. */
export function starbaseLabel(level: string): string {
  if (level.startsWith(WAYSTATION_LEVEL_PREFIX)) {
    const tier = Number(level.slice(WAYSTATION_LEVEL_PREFIX.length).replace(/^_/, ""));
    return WAYSTATION_LEVEL_WORDS[tier - 1] ?? WAYSTATION_LEVEL_WORDS[0];
  }
  const name = level.startsWith(STARBASE_LEVEL_PREFIX)
    ? level.slice(STARBASE_LEVEL_PREFIX.length)
    : level;
  return keyWords(name);
}

/** What a starbase level is called: the game's name for its ship size, else its key's words. */
export function starbaseName(
  level: string,
  levels: ReadonlyMap<string, StarbaseLevelView>,
  names: Names,
): string {
  const size = levels.get(level)?.ship_size ?? null;
  return (size !== null && names.get(size)) || starbaseLabel(level);
}

/** The Landscape field of a save body's page: the picture shown behind it in the planet view. */
import type { PlanetLandscapeChoice } from "../../generated/PlanetLandscapeChoice";
import { t, type MessageKey } from "../i18n";
import type { Find } from "../read";

/** The row that takes the body's own landscape off, back to its class's. */
export const DEFAULT_LANDSCAPE = "";

/** The Landscape field's hover text. */
export const LANDSCAPE_TITLE: MessageKey = "details.landscape.title";

/** The Landscape field's hover text while no game data lists the landscapes. */
export const LANDSCAPES_NEED_GAME_DATA: MessageKey = "details.landscape.needs_game_data";

/** One landscape the field offers, and the texture key of its picture. */
export interface LandscapeRow {
  key: string;
  label: string;
  art: string;
}

function row(key: string, label: string, landscape: string): LandscapeRow {
  return { key, label, art: `landscape:${landscape}` };
}

/**
 * The row of the landscape a body of `planetClass`, named `className`, shows: `current`, its own,
 * else its class's. One that `find` doesn't know goes by its key.
 */
export function landscapeRow(
  find: Find<PlanetLandscapeChoice> | null,
  planetClass: string,
  className: string,
  current: string | null,
): LandscapeRow {
  if (current === null) {
    const own = find?.((l) => l.classes.includes(planetClass))?.landscape ?? planetClass;
    return row(DEFAULT_LANDSCAPE, t("details.landscape.default", { className }), own);
  }
  const label = find?.((l) => l.landscape === current)?.label ?? current;
  return row(current, label, current);
}

/**
 * The one `planetClass`, named `className`, shows on its own, then every one of `landscapes`. A
 * landscape the body has that they lack comes between, by key.
 */
export function landscapeRows(
  landscapes: readonly PlanetLandscapeChoice[],
  planetClass: string,
  className: string,
  current: string | null,
): LandscapeRow[] {
  const find: Find<PlanetLandscapeChoice> = (is) => landscapes.find(is);
  const rows = [landscapeRow(find, planetClass, className, null)];
  if (current !== null && !landscapes.some((l) => l.landscape === current)) {
    rows.push(landscapeRow(find, planetClass, className, current));
  }
  return [...rows, ...landscapes.map((l) => row(l.landscape, l.label, l.landscape))];
}

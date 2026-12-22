/** The Landscape field of a save body's page: the picture shown behind it in the planet view. */
import type { PlanetLandscapeChoice } from "../../generated/PlanetLandscapeChoice";
import { t, type MessageKey } from "../i18n";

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
 * The one `planetClass`, named `className`, shows on its own, then every one of `landscapes`. A
 * landscape the body has that they lack comes between, by key.
 */
export function landscapeRows(
  landscapes: readonly PlanetLandscapeChoice[],
  planetClass: string,
  className: string,
  current: string | null,
): LandscapeRow[] {
  const own = landscapes.find((l) => l.classes.includes(planetClass))?.landscape ?? planetClass;
  const rows = [row(DEFAULT_LANDSCAPE, t("details.landscape.default", { className }), own)];
  if (current !== null && !landscapes.some((l) => l.landscape === current)) {
    rows.push(row(current, current, current));
  }
  return [...rows, ...landscapes.map((l) => row(l.landscape, l.label, l.landscape))];
}

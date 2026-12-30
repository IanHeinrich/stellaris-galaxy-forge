import { documentCapabilities } from "../lib/capabilities";
import type { MessageKey } from "../lib/i18n";
import type { MovedPlanet, WarningNames } from "../lib/planetMove";
import { useFileSessionStore } from "../store/fileSessionStore";
import { useGalaxyStore } from "../store/galaxyStore";
import { useGameDataStore } from "../store/gameDataStore";
import { usePlanetMoveStore } from "../store/bodies/planetMoveStore";
import { useMapPlacementStore } from "../store/pickers/mapPlacementStore";
import { useBodyLookup } from "./useBodyName";

const NONE: readonly number[] = [];

/** The names a move's warnings read out. */
export function useWarningNames(): WarningNames {
  const lookup = useBodyLookup();
  const country = useGalaxyStore((s) => s.countryName);
  return { planet: (id) => lookup(id).name, country };
}

/** Planets `ids` as the copy names them: a moon among them arrives as a planet. */
export function useMovedPlanets(ids: readonly number[]): MovedPlanet[] {
  const lookup = useBodyLookup();
  return ids.map((id) => lookup(id));
}

/** What waits for a paste: cut planets and the system they stand in, or copied planets. */
export type Clipboard =
  | { kind: "cut"; planets: MovedPlanet[]; from: string; fromId: number; count: number }
  | { kind: "copy"; planets: readonly MovedPlanet[]; count: number };

/** The planets waiting for a paste; null with none, or with a copy this document cannot take. */
export function useClipboard(): Clipboard | null {
  const cut = usePlanetMoveStore((s) => s.cut);
  const copy = usePlanetMoveStore((s) => s.copy);
  const takesCopy = useFileSessionStore((s) => documentCapabilities(s).add_bodies);
  const planets = useMovedPlanets(cut?.planets ?? NONE);
  const from = useGalaxyStore((s) => (cut === null ? "" : s.systemName(cut.from)));
  if (cut !== null) {
    return { kind: "cut", planets, from, fromId: cut.from, count: cut.planets.length };
  }
  if (copy === null || !takesCopy) return null;
  return { kind: "copy", planets: copy.planets, count: copy.copies.length };
}

/**
 * What waits for a click on the map to say where it goes, by name, and what the map says of it;
 * null without one.
 */
export function useWaiting(): { what: string; line: MessageKey } | null {
  const waiting = useMapPlacementStore((s) => s.waiting);
  // The name is read again when more names are in.
  useGameDataStore((s) => s.names);
  if (waiting === null) return null;
  const line =
    waiting.belt === null ? "chrome.cut_bar.place_line" : "chrome.cut_bar.place_belt_line";
  return { what: waiting.name(), line };
}

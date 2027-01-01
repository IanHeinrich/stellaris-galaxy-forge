import type { Pt } from "../../lib/geometry/pt";
import type { MapLayer } from "../layers/MapLayer";

/** The country whose territory `layers` show at a world point; null where none does. */
export function territoryAt(layers: readonly MapLayer[], at: Pt): number | null {
  for (const layer of layers) {
    const owner = layer.ownerAt?.(at) ?? null;
    if (owner !== null) return owner;
  }
  return null;
}

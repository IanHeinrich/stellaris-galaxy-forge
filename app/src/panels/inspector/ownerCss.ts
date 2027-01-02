import { ownerSwatch } from "../../lib/empires/ownership";
import { toCss } from "../../lib/visual/color";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useOwnership } from "../../store/empires/ownership";

/** The colour the map paints an owner's territory with, as CSS; the neutral border without one. */
export function useOwnerCss(owner: number | null): string | null {
  const countries = useGalaxyStore((s) => s.countries);
  const mapColors = useGameDataStore((s) => s.mapColors);
  const ownership = useOwnership();
  return owner === null ? null : toCss(ownerSwatch(owner, ownership, countries, mapColors));
}

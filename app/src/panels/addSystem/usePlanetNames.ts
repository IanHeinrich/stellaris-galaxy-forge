import type { PlacedSystem } from "../../generated/PlacedSystem";
import type { PlanetSummary } from "../../generated/PlanetSummary";
import { shownBodyName } from "../../lib/details/labels";
import { givenNamesFrom } from "../../lib/details/spawnNames";
import { useGameDataStore } from "../../store/gameDataStore";
import { useNameFormats } from "../useBodyName";

/** The names of `planets`, those of `system`, as the game gives them; none before they are known. */
export function usePlanetNames(
  system: PlacedSystem | undefined,
  planets: readonly PlanetSummary[] | null,
): string[] {
  const names = useGameDataStore((s) => s.names);
  const formats = useNameFormats(system?.details.planets ?? undefined);
  const given = givenNamesFrom(system?.details.planets, system?.node.name, names, formats);
  return (planets ?? []).map((body) => shownBodyName(body, given, names));
}

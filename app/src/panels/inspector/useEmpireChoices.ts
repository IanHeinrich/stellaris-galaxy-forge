import type { CountryNode } from "../../generated/CountryNode";
import { countryRows, empireGroups, type EmpireGroup } from "../../lib/browserRows";
import { empireFlagKey } from "../../lib/details/fleets";
import { ownerSwatch } from "../../lib/ownership";
import { toCss } from "../../lib/visual/color";
import { rowLookups } from "../../store/browserRows";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useTextMemo } from "../../store/languageStore";
import { useOwnership } from "../../store/ownership";
import type { EmpireChoice } from "./EmpireField";

/** The galaxy's countries as the Empires tab groups and orders them. */
export function useEmpireGroups(): EmpireGroup[] {
  const countries = useGalaxyStore((s) => s.countries);
  const systems = useGalaxyStore((s) => s.systems);
  const types = useGameDataStore((s) => s.countryTypes);
  const names = useGameDataStore((s) => s.names);
  const ownership = useOwnership();
  return useTextMemo(
    () => empireGroups(countries, types, rowLookups(systems, names), ownership),
    [countries, types, systems, names, ownership],
  );
}

/** What an empire field shows of country `id`, named `name`. */
export function useEmpireChoice(): (
  id: number,
  name: string,
  country: CountryNode | undefined,
) => EmpireChoice {
  const countries = useGalaxyStore((s) => s.countries);
  const mapColors = useGameDataStore((s) => s.mapColors);
  const ownership = useOwnership();
  return (id, name, country) => ({
    id,
    name,
    flagKey: empireFlagKey(country),
    color: toCss(ownerSwatch(id, ownership, countries, mapColors)),
  });
}

/** Every empire the Empires tab lists, the player's first. */
export function useEmpireChoices(): EmpireChoice[] {
  const player = useGalaxyStore((s) => s.galaxy?.player_country);
  const rows = countryRows(useEmpireGroups());
  const choice = useEmpireChoice();
  const first = rows.filter((row) => row.id === player);
  return [...first, ...rows.filter((row) => row.id !== player)].map((row) =>
    choice(row.id, row.name, row.country),
  );
}

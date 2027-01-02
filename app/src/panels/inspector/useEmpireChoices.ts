import type { CountryNode } from "../../generated/CountryNode";
import { countryRows } from "../../lib/browserRows";
import { empireFlagKey } from "../../lib/details/fleets";
import { ownerSwatch } from "../../lib/empires/ownership";
import { toCss } from "../../lib/visual/color";
import { useCountryName, useEmpireGroups, useNewOwnerRows } from "../../store/browserRows";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useOwnership } from "../../store/empires/ownership";
import type { EmpireChoice } from "./EmpireField";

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
export function useEveryEmpire(): EmpireChoice[] {
  const player = useGalaxyStore((s) => s.galaxy?.player_country);
  const rows = countryRows(useEmpireGroups());
  const choice = useEmpireChoice();
  const first = rows.filter((row) => row.id === player);
  return [...first, ...rows.filter((row) => row.id !== player)].map((row) =>
    choice(row.id, row.name, row.country),
  );
}

/**
 * The empires a field gives a system of `owner` to, null for none, and `current` as the field
 * shows it, null for none.
 */
export function useEmpireChoices(
  owner: number | null,
  current: number | null,
): { empires: EmpireChoice[]; current: EmpireChoice | null } {
  const countries = useGalaxyStore((s) => s.countries);
  const rows = useNewOwnerRows(owner);
  const currentName = useCountryName(current) ?? "";
  const choice = useEmpireChoice();
  return {
    empires: rows.map((row) => choice(row.id, row.name, row.country)),
    current: current === null ? null : choice(current, currentName, countries.get(current)),
  };
}

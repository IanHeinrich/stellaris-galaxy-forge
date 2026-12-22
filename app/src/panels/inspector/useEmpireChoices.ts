import type { CountryNode } from "../../generated/CountryNode";
import { empireFlagKey } from "../../lib/details/fleets";
import { ownerSwatch } from "../../lib/ownership";
import { toCss } from "../../lib/visual/color";
import { useCountryName, useNewOwnerRows } from "../../store/browserRows";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useOwnership } from "../../store/ownership";
import type { EmpireChoice } from "./EmpireField";

/**
 * The empires a field gives a system of `owner` to, null for none, and `current` as the field
 * shows it, null for none.
 */
export function useEmpireChoices(
  owner: number | null,
  current: number | null,
): { empires: EmpireChoice[]; current: EmpireChoice | null } {
  const countries = useGalaxyStore((s) => s.countries);
  const mapColors = useGameDataStore((s) => s.mapColors);
  const ownership = useOwnership();
  const rows = useNewOwnerRows(owner);
  const currentName = useCountryName(current) ?? "";
  const choice = (id: number, name: string, country: CountryNode | undefined): EmpireChoice => ({
    id,
    name,
    flagKey: empireFlagKey(country),
    color: toCss(ownerSwatch(id, ownership, countries, mapColors)),
  });
  return {
    empires: rows.map((row) => choice(row.id, row.name, row.country)),
    current: current === null ? null : choice(current, currentName, countries.get(current)),
  };
}

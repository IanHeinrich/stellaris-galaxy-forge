import type { CountryNode } from "../generated/CountryNode";
import * as rows from "../lib/browserRows";
import { damagedName } from "../lib/issues";
import { entityName } from "../lib/names";
import {
  centralOwnedSystems,
  missingName,
  systemNameOf,
  useGalaxyStore,
  type Systems,
} from "./galaxyStore";
import { useGameDataStore } from "./gameDataStore";
import { useIssuesStore } from "./issuesStore";
import { currentOwnership, useOwnership } from "./empires/ownership";
import { useT, useTextMemo } from "./app/languageStore";

export { issueCopy } from "../lib/issueCopy";
export { issueGroups, issueRowText, issueTitle } from "../lib/browserRows";
export type { EmpireRow, PointGroup, PointRow } from "../lib/browserRows";

/** What the browser rows look up, from a galaxy and a localisation handed in. */
export function rowLookups(systems: Systems, names: ReadonlyMap<string, string>): rows.RowLookups {
  let central: Map<number, number> | null = null;
  return {
    countryName: (country) => entityName("country", country),
    systemName: (id) => systemNameOf(systems, names, id),
    centralSystem: (ownerId) => {
      central ??= centralOwnedSystems(systems);
      return central.get(ownerId) ?? null;
    },
  };
}

/** The countries a system of `owner` can go to, null for an unowned one, as the stores stand. */
export function newOwnerRows(owner: number | null): rows.CountryRow[] {
  const { systems, countries } = useGalaxyStore.getState();
  const { countryTypes, names } = useGameDataStore.getState();
  const lookups = rowLookups(systems, names);
  const groups = rows.empireGroups(countries, countryTypes, lookups, currentOwnership());
  return rows.newOwnerRows(groups, countryTypes, owner);
}

/** The galaxy's countries as the Empires tab groups and orders them. */
export function useEmpireGroups(): rows.EmpireGroup[] {
  const countries = useGalaxyStore((s) => s.countries);
  const systems = useGalaxyStore((s) => s.systems);
  const types = useGameDataStore((s) => s.countryTypes);
  const names = useGameDataStore((s) => s.names);
  const ownership = useOwnership();
  return useTextMemo(
    () => rows.empireGroups(countries, types, rowLookups(systems, names), ownership),
    [countries, types, systems, names, ownership],
  );
}

/** What `newOwnerRows` gives, re-rendered when anything it reads changes. */
export function useNewOwnerRows(owner: number | null): rows.CountryRow[] {
  const types = useGameDataStore((s) => s.countryTypes);
  return rows.newOwnerRows(useEmpireGroups(), types, owner);
}

/** A system's name, re-rendered when the node or the localisation behind it changes. */
export function useSystemName(id: number): string {
  const systems = useGalaxyStore((s) => s.systems);
  const names = useGameDataStore((s) => s.names);
  return systemNameOf(systems, names, id);
}

/** Several system names, in the order they were asked for, on the same terms as `useSystemName`. */
export function useSystemNames(ids: readonly number[]): string[] {
  const systems = useGalaxyStore((s) => s.systems);
  const names = useGameDataStore((s) => s.names);
  return ids.map((id) => systemNameOf(systems, names, id));
}

/** Country `id`'s name among `countries`, or its id for one they don't have. */
export function countryNameIn(countries: ReadonlyMap<number, CountryNode>, id: number): string {
  const country = countries.get(id);
  return country ? entityName("country", country) : missingName("country", id);
}

/** A country's name, re-rendered when the countries behind it change; `null` for no country. */
export function useCountryName(id: number | null): string | null {
  const countries = useGalaxyStore((s) => s.countries);
  return id === null ? null : countryNameIn(countries, id);
}

/** Country `id`'s name, or its kind and id for one the galaxy doesn't list. */
export function useCountryLabel(id: number): string {
  const country = useGalaxyStore((s) => s.countries.get(id));
  const damaged = useIssuesStore((s) => damagedName(s.issues, "country", id));
  const t = useT();
  if (country !== undefined) return entityName("country", country);
  return damaged ?? t("core.entity_hash.country", { id: String(id) });
}

/** What a panel that mirrors the whole galaxy reads: every load and every delta bumps it. */
export function useGalaxyVersion(): number {
  return useGalaxyStore((s) => s.version);
}

/** How many empires the Empires tab lists, recomputed only when what it reads changes. */
export function useEmpireCount(): number {
  const countries = useGalaxyStore((s) => s.countries);
  const systems = useGalaxyStore((s) => s.systems);
  const types = useGameDataStore((s) => s.countryTypes);
  const names = useGameDataStore((s) => s.names);
  const ownership = useOwnership();
  return useTextMemo(
    () =>
      rows
        .empireGroups(countries, types, rowLookups(systems, names), ownership)
        .reduce((n, g) => n + g.rows.length, 0),
    [countries, systems, types, names, ownership],
  );
}

/** How many points of interest the tab lists, recomputed only when what it reads changes. */
export function usePointCount(): number {
  const systems = useGalaxyStore((s) => s.systems);
  const special = useGameDataStore((s) => s.special);
  const withGameData = useGameDataStore((s) => s.specialWithGameData);
  const names = useGameDataStore((s) => s.names);
  return useTextMemo(
    () =>
      rows
        .pointGroups(special, withGameData, names, (id) => systemNameOf(systems, names, id))
        .reduce((n, g) => n + g.count, 0),
    [systems, special, withGameData, names],
  );
}

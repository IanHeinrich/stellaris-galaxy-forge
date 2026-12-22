import type { CountryNode } from "../../generated/CountryNode";
import type { MapColor } from "../../generated/MapColor";
import type { Ownership } from "../../lib/ownership";
import { toCss } from "../../lib/visual/color";
import { ownerColor } from "../../lib/visual/ownerColors";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useOwnership } from "../../store/ownership";

let indexes: { countries: unknown; byId: Map<number, number> } | null = null;

/** File order, the order the owners layer's fallback palette follows. */
function countryIndex(countries: ReadonlyMap<number, CountryNode>, id: number): number {
  if (indexes?.countries !== countries) {
    indexes = { countries, byId: new Map([...countries.keys()].map((key, i) => [key, i])) };
  }
  return indexes.byId.get(id) ?? 0;
}

/** What an owner's colour is read from. */
export interface OwnerCssSources {
  countries: ReadonlyMap<number, CountryNode>;
  mapColors: ReadonlyMap<string, MapColor>;
  table: Ownership["table"];
}

/** The colour the map paints an owner's territory with, as CSS. */
export function ownerCss(owner: number, { countries, mapColors, table }: OwnerCssSources): string {
  const painted = table.get(owner)?.colors.outline;
  if (painted !== undefined) return toCss(painted);
  return toCss(ownerColor(countries.get(owner), countryIndex(countries, owner), mapColors));
}

/** `ownerCss`, re-rendered when what it reads changes; null without an owner. */
export function useOwnerCss(owner: number | null): string | null {
  const countries = useGalaxyStore((s) => s.countries);
  const mapColors = useGameDataStore((s) => s.mapColors);
  const { table } = useOwnership();
  return owner === null ? null : ownerCss(owner, { countries, mapColors, table });
}

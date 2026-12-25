import type { CountryNode } from "../../../../generated/CountryNode";
import { civilisationsIn } from "../../../../lib/empires/preFtl";
import { useCanEdit } from "../../../../store/fileSessionStore";
import { useGalaxyStore } from "../../../../store/galaxyStore";

/** The civilisations with a homeworld in `systems` whose age can be set. */
export function useAgedCivilisations(systems: readonly number[]): CountryNode[] {
  const ages = useCanEdit("pre_ftl_ages");
  const countries = useGalaxyStore((s) => s.countries);
  return ages ? civilisationsIn(systems, countries) : [];
}

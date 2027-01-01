/**
 * The parts of an empire's page that open in the panel from a card or a row on it, each a page
 * above the empire's own, so Back returns to the empire.
 */
import { msg, type MessageKey } from "../../lib/i18n";
import { labelled, useInspectorStore, type Entry } from "../inspectorStore";

export type CountryPart =
  | "resources"
  | "leaders"
  | "relics"
  | "government"
  | "species"
  | "precursors"
  | "flags"
  | "knowledge"
  | "about";

export const COUNTRY_PARTS: Record<CountryPart, MessageKey> = {
  resources: "entity.stored.title",
  leaders: "entity.leaders.heading",
  relics: "entity.relics.title",
  government: "entity.government.title",
  species: "entity.species.heading",
  precursors: "entity.precursor.title",
  flags: "flags.block.script_title",
  knowledge: "entity.knowledge.title",
  about: "entity.common.about",
};

export function countryPartEntry(country: number, part: CountryPart): Entry {
  return { ref: { kind: "country_part", country, part }, ...labelled(msg(COUNTRY_PARTS[part])) };
}

/** Opens `part` of country `country`, called `label`, from outside the inspector. */
export function openCountryPart(country: number, label: string, part: CountryPart): void {
  const { openPage, open } = useInspectorStore.getState();
  openPage({ ref: { kind: "country", id: country }, label });
  open(countryPartEntry(country, part));
}

import type { CapabilityFlag } from "./capabilities";
import { NULL_ID } from "../generated/constants";
import type { EntityKind } from "../generated/EntityKind";
import type { ScalarForm } from "../generated/ScalarForm";
import { t, type MessageKey } from "./i18n";
import { searchText } from "./text";

/** What a value reads as, with the title it needs when the text alone does not say it. */
export interface ValueText {
  text: string;
  title?: string;
}

const TRUE = new Set(["yes", "true", "1"]);

/** A scalar as the Data tab shows it: the form decides, since a key may have no schema entry. */
export function scalarText(text: string, form: ScalarForm): ValueText {
  switch (form) {
    case "bool":
      return { text: TRUE.has(text) ? "yes" : "no" };
    case "null":
      return { text: "—", title: t("edits.entities.no_reference") };
    case "empty":
      return { text: "—", title: t("edits.entities.written_empty") };
    case "int":
    case "decimal":
    case "date":
    case "quoted":
    case "ident":
      return { text };
    default:
      return form satisfies never;
  }
}

/**
 * A reference's cell: `#42`, or nothing at all. A reference names nothing as the null id, as
 * the literal `none` the save also writes, and as anything that is not a number.
 */
export function referenceText(text: string, form: ScalarForm): ValueText {
  const id = Number(text);
  if (form === "null" || form === "empty" || !Number.isInteger(id) || id === NULL_ID) {
    return { text: "—", title: t("edits.entities.no_reference") };
  }
  return { text: `#${id}` };
}

/** `survey_planet_order` → `survey planet`: what a fleet is doing, in words. */
export function orderLabel(order: string): string {
  return order.replace(/_order$/, "").replace(/_/g, " ");
}

/** What a page calls each kind of entity. */
const KIND_WORDS: Readonly<Record<EntityKind, MessageKey>> = {
  system: "entity.kind.system",
  planet: "entity.kind.planet",
  colony: "entity.kind.colony",
  fleet: "entity.kind.fleet",
  ship: "entity.kind.ship",
  starbase: "entity.kind.starbase",
  megastructure: "entity.kind.megastructure",
  country: "entity.kind.country",
  pop_group: "entity.kind.pop_group",
  sector: "entity.kind.sector",
  deposit: "entity.kind.deposit",
  wormhole: "entity.kind.wormhole",
  leader: "entity.kind.leader",
  species: "entity.kind.species",
};

/** `pop_group` → `pop group`: a kind in words, for a row the save gives no name. */
export function kindWords(kind: EntityKind): string {
  return t(KIND_WORDS[kind]);
}

/** A fact's `GFX_` key as the texture cache wants it. */
export function iconKeys(icon: string): string[] {
  return [icon.startsWith("sprite:") ? icon : `sprite:${icon}`];
}

/** What the open document must support for a kind to be worth drilling into. */
export function capabilityFor(kind: EntityKind): CapabilityFlag | undefined {
  if (kind === "system") return undefined;
  return kind === "country" || kind === "sector" ? "empires" : "details";
}

/** Whether a row answers the filter, which narrows by key and by value alike. */
export function rowMatches(label: string, value: string, needle: string): boolean {
  if (needle === "") return true;
  const query = searchText(needle);
  return searchText(label).includes(query) || searchText(value).includes(query);
}

import type { SearchHit } from "../../generated/SearchHit";
import { bodyClassName, bypassName } from "../../lib/details/labels";
import { displayName, displayTemplate, templateName, entityName } from "../../lib/names";
import { useEditorStore } from "../../store/editorStore";
import { systemNameOf, type Systems } from "../../store/galaxyStore";
import type { CountryNode } from "../../generated/CountryNode";
import type { EmpirePrecursor } from "../../generated/EmpirePrecursor";
import { empireName, searchRowName, SEARCH_ROW_SUBLINE } from "../../lib/empires/empirePrecursors";
import { useEmpirePrecursorStore } from "../../store/empires/empirePrecursorStore";
import { type RowKind } from "./icons";
import { GROUP_LABELS, KIND_ORDER, type Query } from "./query";
import { messageText, t } from "../../lib/i18n";

/** One line of the palette: a hit, under the heading of its group. */
export interface Row {
  key: string;
  group: string;
  icon: RowKind;
  /** A star type row's class, whose map icon the row shows. */
  starClass?: string;
  /** The texture the row shows in place of its icon, once there is one. */
  picture?: string;
  /** Resolved at render so a row picks up localisation as it arrives. */
  name(): string;
  subline: string;
  /** `add` is Shift+Enter: take the row without closing the palette. */
  activate(add: boolean): void;
}

/** The hits of one query; the text they were found for goes stale as soon as the field changes. */
export interface Hits {
  text: string;
  items: SearchHit[];
}

/** The fields the core fills in, joined the way every other row in the app joins them. */
function parts(fields: Array<string | null>): string {
  return fields.filter((field): field is string => field !== null && field !== "").join(" · ");
}

function systemCount(n: number | null): string | null {
  return n === null ? null : t("counts.system", { n });
}

/** The galaxy and the localisation a row's subline is read through, as the panel has them. */
export interface Lookups {
  systems: Systems;
  names: ReadonlyMap<string, string>;
}

function systemName(look: Lookups, id: number | null): string | null {
  return id === null ? null : systemNameOf(look.systems, look.names, id);
}

function classLabel(look: Lookups, key: string | null): string | null {
  if (key === null) return null;
  return bodyClassName(key, look.names);
}

/** What a system found by its contents matched on: a special kind, a bypass, a planet class, or a key. */
function matchedLabel(look: Lookups, hit: SearchHit): string | null {
  if (hit.matched_special !== undefined) return messageText(hit.matched_special);
  if (hit.matched_bypass !== undefined) return bypassName(hit.matched_bypass);
  const matched = hit.matched_on;
  if (matched === null) return null;
  return matched.startsWith("pc_") ? classLabel(look, matched) : displayName(matched);
}

/** What each kind of hit says under its name. */
function subline(hit: SearchHit, look: Lookups): string {
  const owner = hit.owner === null ? null : displayTemplate(hit.owner);
  switch (hit.kind) {
    case "system":
      return parts([owner ?? t("browser.search.unclaimed"), matchedLabel(look, hit)]);
    case "country":
      return parts([hit.country_type, systemCount(hit.system_count)]);
    case "planet":
      return parts([classLabel(look, hit.planet_class), systemName(look, hit.system_id)]);
    case "fleet":
      return parts([owner, systemName(look, hit.system_id)]);
    case "nebula":
    case "star_type":
      return systemCount(hit.system_count) ?? "";
    default:
      return hit.kind satisfies never;
  }
}

/** A star type rings and frames its systems, or adds them all to the selection. */
function starTypeRow(hit: SearchHit, group: string, look: Lookups): Row {
  const systems = hit.systems ?? [];
  return {
    key: `${hit.kind}.${hit.id}`,
    group,
    icon: hit.kind,
    starClass: hit.star_class,
    name: () => templateName(hit),
    subline: subline(hit, look),
    activate: (add) => {
      const editor = useEditorStore.getState();
      if (add) void editor.setSelection(systems, "add");
      else editor.ringSystems(systems, templateName(hit));
    },
  };
}

/** What a hit is called: the kind and id of an entity whose name could not be read. */
function hitName(hit: SearchHit): string {
  switch (hit.kind) {
    case "system":
    case "country":
    case "planet":
    case "fleet":
      return entityName(hit.kind, hit);
    case "nebula":
    case "star_type":
      return templateName(hit);
    default:
      return hit.kind satisfies never;
  }
}

function hitRow(hit: SearchHit, group: string, look: Lookups): Row {
  if (hit.kind === "star_type") return starTypeRow(hit, group, look);
  const editor = useEditorStore.getState();
  return {
    key: `${hit.kind}.${hit.id}`,
    group,
    icon: hit.kind,
    name: () => hitName(hit),
    subline: subline(hit, look),
    activate: (add) => {
      editor.noteSearchHit(hit);
      if (hit.system_id === null) {
        if (hit.position) editor.panTo(hit.position[0], hit.position[1]);
      } else if (add) {
        void editor.setSelection([hit.system_id], "add");
        if (hit.position) editor.panTo(hit.position[0], hit.position[1]);
      } else {
        void editor.jumpTo(hit.system_id);
      }
    },
  };
}

/** A human empire's precursors, as an empire row that opens its Precursors block. */
export function precursorRow(
  empire: EmpirePrecursor,
  countries: ReadonlyMap<number, CountryNode>,
  names: ReadonlyMap<string, string>,
): Row {
  const label = empireName(countries, empire.country);
  return {
    key: `precursor.${empire.country}`,
    group: t(GROUP_LABELS.country),
    icon: "country",
    name: () => searchRowName(label, empire.held, names),
    subline: t(SEARCH_ROW_SUBLINE),
    activate: () => useEmpirePrecursorStore.getState().openBlock(empire.country, label),
  };
}

/** The palette's lines: the hits of the wanted kind, or the recent hits, after `first`. */
export function buildRows(
  { kind, text }: Query,
  hits: Hits,
  recent: SearchHit[],
  look: Lookups,
  first: readonly Row[],
): Row[] {
  if (text === "") {
    return recent
      .filter((hit) => hit.system_id === null || look.systems.has(hit.system_id))
      .map((hit) => hitRow(hit, t("browser.search.recent"), look));
  }
  if (hits.text !== text) return [];
  return [
    ...first,
    ...hits.items
      .filter((hit) => kind === null || hit.kind === kind)
      .sort((a, b) => KIND_ORDER.indexOf(a.kind) - KIND_ORDER.indexOf(b.kind))
      .map((hit) => hitRow(hit, t(GROUP_LABELS[hit.kind]), look)),
  ];
}

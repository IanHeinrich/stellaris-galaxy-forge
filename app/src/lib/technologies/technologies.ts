/**
 * The technologies window: what stands in its list, the groups down its side, and the words for
 * how a technology stands for an empire.
 */
import type { ResearchArea } from "../../generated/ResearchArea";
import type { ResearchView } from "../../generated/ResearchView";
import type { Founders } from "../../generated/Founders";
import type { GiverKind } from "../../generated/GiverKind";
import type { ShownAs } from "../../generated/ShownAs";
import type { TechnologyBar } from "../../generated/TechnologyBar";
import type { TechnologyStanding } from "../../generated/TechnologyStanding";
import type { TechnologyStatus } from "../../generated/TechnologyStatus";
import type { TechnologyView } from "../../generated/TechnologyView";
import type { UnlockKind } from "../../generated/UnlockKind";
import { t, type MessageKey } from "../i18n";
import { listed } from "../text";
import { search, type Found, type FoundAs, type FoundBy, type SearchIndex } from "./search";

export const AREAS: readonly ResearchArea[] = ["physics", "society", "engineering"];

export const AREA_NAMES: Record<ResearchArea, MessageKey> = {
  physics: "technologies.area.physics",
  society: "technologies.area.society",
  engineering: "technologies.area.engineering",
};

/** The resource each area's research points are, whose icon stands for the area. */
export const AREA_RESOURCES: Record<ResearchArea, string> = {
  physics: "physics_research",
  society: "society_research",
  engineering: "engineering_research",
};

export const UNLOCK_NAMES: Record<UnlockKind, MessageKey> = {
  ship: "technologies.unlock.ship",
  ship_part: "technologies.unlock.ship_part",
  ship_section: "technologies.unlock.ship_section",
  building: "technologies.unlock.building",
  district: "technologies.unlock.district",
  zone: "technologies.unlock.zone",
  megastructure: "technologies.unlock.megastructure",
  starbase: "technologies.unlock.starbase",
  army: "technologies.unlock.army",
  edict: "technologies.unlock.edict",
  decision: "technologies.unlock.decision",
  policy: "technologies.unlock.policy",
  ascension_perk: "technologies.unlock.ascension_perk",
  resource: "technologies.unlock.resource",
  bombardment: "technologies.unlock.bombardment",
  job: "technologies.unlock.job",
  relic: "technologies.unlock.relic",
  trait: "technologies.unlock.trait",
};

export const GIVER_NAMES: Record<GiverKind, MessageKey> = {
  ascension_perk: "technologies.unlock.ascension_perk",
  tradition: "technologies.giver.tradition",
  origin: "technologies.giver.origin",
  civic: "technologies.giver.civic",
  relic: "technologies.unlock.relic",
  patron: "technologies.giver.patron",
  crisis_level: "technologies.giver.crisis_level",
  crisis_perk: "technologies.giver.crisis_perk",
  decision: "technologies.unlock.decision",
  edict: "technologies.unlock.edict",
  policy: "technologies.unlock.policy",
  building: "technologies.unlock.building",
  megastructure: "technologies.unlock.megastructure",
  artifact_action: "technologies.giver.artifact_action",
  astral_action: "technologies.giver.astral_action",
  archaeological_site: "technologies.giver.archaeological_site",
  astral_rift: "technologies.giver.astral_rift",
  anomaly: "technologies.giver.anomaly",
  situation: "technologies.giver.situation",
  operation: "technologies.giver.operation",
  special_project: "technologies.giver.special_project",
  event: "technologies.giver.event",
};

/** One technology as the window lists it. */
export interface TechnologyRow {
  /** Its place in the catalogue. */
  at: number;
  def: TechnologyView;
  /** `null` while the empire's own research is not read. */
  standing: TechnologyStanding | null;
  /** How many times the empire has researched it. */
  level: number;
}

/** `def` as the empire sees it, such as one with biological ships. */
function asShown(def: TechnologyView, shown: ShownAs | null | undefined): TechnologyView {
  if (!shown) return def;
  const others = [def.name, ...def.other_names].filter((name) => name !== shown.name);
  return { ...def, ...shown, other_names: [...new Set(others)] };
}

/** The technology `key` as the empire sees it; undefined where the install has none. */
export function shownTechnology(
  catalogue: readonly TechnologyView[],
  { standings }: ResearchView,
  key: string,
): TechnologyView | undefined {
  const at = catalogue.findIndex((each) => each.key === key);
  const known = standings.length === catalogue.length;
  return at < 0 ? undefined : asShown(catalogue[at], known ? standings[at].shown_as : null);
}

/** Every technology with how it stands, in the order the list shows them. */
export function technologyRows(
  catalogue: readonly TechnologyView[],
  research: ResearchView | null,
): TechnologyRow[] {
  const levels = new Map(research?.held.technologies.map((each) => [each.technology, each.level]));
  const known = research !== null && research.standings.length === catalogue.length;
  return catalogue
    .map((def, at) => ({
      at,
      def: asShown(def, known ? research.standings[at].shown_as : null),
      standing: known ? research.standings[at] : null,
      level: levels.get(def.key) ?? 0,
    }))
    .sort(
      (a, b) =>
        AREAS.indexOf(a.def.area) - AREAS.indexOf(b.def.area) ||
        a.def.tier - b.def.tier ||
        a.def.name.localeCompare(b.def.name),
    );
}

const STATUS: Record<TechnologyStatus, MessageKey> = {
  researched: "technologies.status.researched",
  researching: "technologies.status.researching",
  on_offer: "technologies.status.on_offer",
  kept_on_offer: "technologies.status.kept_on_offer",
  can_be_offered: "technologies.status.can_be_offered",
  needs_others: "technologies.status.needs_others",
  tier_locked: "technologies.status.tier_locked",
  cant_be_offered: "technologies.status.cant_be_offered",
  may_be_offered: "technologies.status.may_be_offered",
  no_chance: "technologies.status.no_chance",
  from_events: "technologies.status.from_events",
  from_events_or_debris: "technologies.status.from_events_or_debris",
  needs_mod: "technologies.status.needs_mod",
};

/** How a technology stands, in the words every part of the window uses. */
export function statusText({ def, standing, level }: TechnologyRow): string {
  if (def.repeatable && level > 0) return t("technologies.status.level", { level });
  return standing === null ? "" : t(STATUS[standing.status], { tier: def.tier });
}

/** The game's category of ships that are grown. */
const BIOLOGICAL = "bio_ship";

const FOUNDED_BY: Record<Founders, MessageKey> = {
  individual_machines: "technologies.bar.founded_by_machines",
  lithoids: "technologies.bar.founded_by_lithoids",
  infernals: "technologies.bar.founded_by_infernals",
};
const NOT_FOUNDED_BY: Record<Founders, MessageKey> = {
  individual_machines: "technologies.bar.not_founded_by_machines",
  lithoids: "technologies.bar.not_founded_by_lithoids",
  infernals: "technologies.bar.not_founded_by_infernals",
};

/** Why the game leaves the empire out of a technology. */
export function barText(bar: TechnologyBar): string {
  switch (bar.kind) {
    case "needs":
      return t("technologies.bar.needs", { names: listed(bar.names, "or") });
    case "excludes":
      return t("technologies.bar.excludes", { name: bar.name });
    case "nomads_only":
      return t("technologies.bar.nomads_only");
    case "no_nomads":
      return t("technologies.bar.no_nomads");
    case "ships":
      return bar.category === BIOLOGICAL
        ? t("technologies.bar.biological_ships")
        : t("technologies.bar.ships", { category: bar.category });
    case "other_ships":
      return bar.category === BIOLOGICAL
        ? t("technologies.bar.no_biological_ships")
        : t("technologies.bar.no_ships", { category: bar.category });
    case "founded_by":
      return t(FOUNDED_BY[bar.founders]);
    case "not_founded_by":
      return t(NOT_FOUNDED_BY[bar.founders]);
    case "planets":
      return t("technologies.bar.planets");
    case "other_countries":
      return t("technologies.bar.other_countries");
    case "not_yet":
      return t("technologies.bar.not_yet");
    case "too_late":
      return t("technologies.bar.too_late");
    case "condition":
      return t("technologies.bar.condition", { condition: bar.key });
  }
}

const NOTES: Partial<Record<TechnologyStatus, MessageKey>> = {
  from_events: "technologies.note.from_events",
  from_events_or_debris: "technologies.note.from_events_or_debris",
  no_chance: "technologies.note.no_chance",
  needs_mod: "technologies.note.needs_mod",
  may_be_offered: "technologies.note.may_be_offered",
};

/** What a status needs said about it, where its words are not enough. */
export function statusNote({ standing }: TechnologyRow): string | null {
  const note = standing === null ? undefined : NOTES[standing.status];
  return note === undefined ? null : t(note);
}

/** The groups by how a technology stands. */
export type StandingGroup =
  | "researched"
  | "on_offer"
  | "can"
  | "needs_others"
  | "tier"
  | "not_offered"
  | "events"
  | "repeatable";

/** What the side of the window narrows the list to. */
export type TechnologyGroup =
  StandingGroup | `area:${ResearchArea}` | `category:${ResearchArea}:${string}`;

const WITH: Partial<Record<StandingGroup, readonly TechnologyStatus[]>> = {
  researched: ["researched"],
  on_offer: ["on_offer", "kept_on_offer", "researching"],
  can: ["can_be_offered", "may_be_offered"],
  needs_others: ["needs_others"],
  tier: ["tier_locked"],
  not_offered: ["cant_be_offered", "no_chance", "needs_mod"],
  events: ["from_events", "from_events_or_debris"],
};

const GROUP_NAMES: Record<StandingGroup, MessageKey> = {
  researched: "technologies.status.researched",
  on_offer: "technologies.group.now",
  can: "technologies.group.next",
  needs_others: "technologies.status.needs_others",
  tier: "technologies.group.tier",
  not_offered: "technologies.group.not_offered",
  events: "technologies.group.events",
  repeatable: "technologies.group.repeatable",
};

function stands(row: TechnologyRow, group: StandingGroup): boolean {
  if (group === "repeatable") return row.def.repeatable;
  if (group === "researched" && row.level > 0) return true;
  return row.standing !== null && (WITH[group]?.includes(row.standing.status) ?? false);
}

/** Whether `row` stands in the group `id`; every row does in none. */
export function inGroup(row: TechnologyRow, id: string | null): boolean {
  if (id === null) return true;
  const [kind, area, ...category] = id.split(":");
  if (kind === "area") return row.def.area === area;
  if (kind === "category") {
    return row.def.area === area && row.def.category === category.join(":");
  }
  return stands(row, kind as StandingGroup);
}

/** A group of the window's side, as `GroupTree` draws it. */
export interface ShownGroup {
  id: TechnologyGroup;
  label: string;
  count: number;
  /** Which way of standing it gathers, for one that gathers by that. */
  standing?: StandingGroup;
  /** The texture of its picture. */
  icon?: string | null;
  apart?: boolean;
  part?: boolean;
}

/** The groups `rows` stand in: by how they stand, then each area with its categories. */
export function technologyGroups(
  all: readonly TechnologyRow[],
  rows: readonly TechnologyRow[],
): ShownGroup[] {
  const count = (id: TechnologyGroup) => rows.filter((row) => inGroup(row, id)).length;
  const group = (id: TechnologyGroup, label: string, more: Partial<ShownGroup> = {}) => ({
    id,
    label,
    count: count(id),
    ...more,
  });
  const standing = (Object.keys(GROUP_NAMES) as StandingGroup[]).map((id) =>
    group(id, t(GROUP_NAMES[id]), { standing: id }),
  );
  const areas = AREAS.flatMap((area) => {
    const categories = new Map(
      all
        .filter((row) => row.def.area === area)
        .map((row) => [row.def.category, row.def.category_icon]),
    );
    return [
      group(`area:${area}`, t(AREA_NAMES[area]), { apart: true }),
      ...[...categories]
        .sort(([a], [b]) => a.localeCompare(b))
        .map(([category, icon]) =>
          group(`category:${area}:${category}`, category, { part: true, icon }),
        ),
    ];
  });
  return [...standing, ...areas];
}

/** What narrows the list beside its group: the search, what is unlocked, and the mod it is from. */
export interface TechnologyFilter {
  query: string;
  unlocks: UnlockKind | null;
  /** A mod's name, `""` for the base game, or null for all. */
  source: string | null;
}

export const NO_FILTER: TechnologyFilter = { query: "", unlocks: null, source: null };

/** A row of the list, with what a search found it by. */
export interface ListedTechnology extends TechnologyRow {
  found: Found | null;
}

/** The rows `filter` leaves, a search's best first. */
export function filteredRows(
  rows: readonly TechnologyRow[],
  index: SearchIndex,
  { query, unlocks, source }: TechnologyFilter,
): ListedTechnology[] {
  const kept = rows.filter(
    ({ def }) =>
      (unlocks === null || def.unlocks.some(({ kind }) => kind === unlocks)) &&
      (source === null || (def.source ?? "") === source),
  );
  if (query.trim() === "") return kept.map((row) => ({ ...row, found: null }));
  const byPlace = new Map(kept.map((row) => [row.at, row]));
  return search(index, query).flatMap((found) => {
    const row = byPlace.get(found.at);
    return row === undefined ? [] : [{ ...row, found }];
  });
}

const FOUND_TITLES: Record<FoundAs, MessageKey> = {
  match: "technologies.found.match",
  close: "technologies.found.close",
  related: "technologies.found.related",
  described: "technologies.found.described",
  nearest: "technologies.found.nearest",
};

/** What a row stands under: how a search found it, or its area and tier. */
export function rowHeading({ def, found }: ListedTechnology): string {
  if (found !== null) return t(FOUND_TITLES[found.as]);
  const area = t(AREA_NAMES[def.area]);
  return t("technologies.list.heading", { area, tier: def.tier });
}

const FOUND_BY: Partial<Record<FoundBy, MessageKey>> = {
  other_name: "technologies.by.other_name",
  unlock: "technologies.by.unlock",
  effect: "technologies.by.effect",
  key: "technologies.by.key",
};

/** The line under a row's name: what a search found it by, or where it belongs. */
export function rowLine({ def, found }: ListedTechnology): string {
  const by = found === null ? undefined : FOUND_BY[found.by];
  if (found !== null && by !== undefined) {
    return t(by, { text: found.by === "key" ? def.key : found.text });
  }
  return found === null
    ? def.category
    : t("technologies.list.place", { area: t(AREA_NAMES[def.area]), category: def.category });
}

/** One thing a technology needs: any of `any`, and whether the empire has one. */
export interface Requirement {
  any: TechnologyView[];
  /** The keys of those the install does not define. */
  missing: string[];
  met: boolean;
}

export function requirements(
  def: TechnologyView,
  byKey: ReadonlyMap<string, TechnologyRow>,
): Requirement[] {
  return def.requires.map((keys) => {
    const rows = keys.flatMap((key) => byKey.get(key) ?? []);
    return {
      any: rows.map((row) => row.def),
      missing: keys.filter((key) => !byKey.has(key)),
      met: rows.some((row) => row.level > 0),
    };
  });
}

/** The technologies that name `key` among what they need, in the list's order. */
export function leadsTo(key: string, rows: readonly TechnologyRow[]): TechnologyRow[] {
  return rows.filter(({ def }) => def.requires.some((group) => group.includes(key)));
}

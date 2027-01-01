/** How an empire's diplomacy is worded and narrowed. */
import type { OtherEmpire } from "../../generated/OtherEmpire";
import type { Pact } from "../../generated/Pact";
import type { RelationsBand } from "../../generated/RelationsBand";
import type { Tie } from "../../generated/Tie";
import { msg, type MessageKey, type MessageRef } from "../i18n";
import { searchText } from "../text";

export const BAND_NAMES: Record<RelationsBand, MessageKey> = {
  excellent: "diplomacy.band.excellent",
  positive: "diplomacy.band.positive",
  neutral: "diplomacy.band.neutral",
  tense: "diplomacy.band.tense",
  terrible: "diplomacy.band.terrible",
};

export const TIE_NAMES: Record<Tie, MessageKey> = {
  overlord: "diplomacy.tie.overlord",
  subject: "diplomacy.tie.subject",
  fellow_subject: "diplomacy.tie.fellow_subject",
  federation: "diplomacy.tie.federation",
};

export const PACT_NAMES: Record<Pact, MessageKey> = {
  alliance: "diplomacy.pact.alliance",
  defensive: "diplomacy.pact.defensive",
  guarantee: "diplomacy.pact.guarantee",
  non_aggression: "diplomacy.pact.non_aggression",
  commercial: "diplomacy.pact.commercial",
  research: "diplomacy.pact.research",
  migration: "diplomacy.pact.migration",
  embassy: "diplomacy.pact.embassy",
};

/** A level of relations, or what moves it, as the game writes one, with its sign: `+766`, `−34`, `0`. */
export function signed(value: number): string {
  const whole = Math.round(value);
  const sign = whole > 0 ? "+" : whole < 0 ? "−" : "";
  return `${sign}${Math.abs(whole).toLocaleString("en")}`;
}

/** What a tile says of the two: their tie, or until when their truce lasts. Its heading says the rest. */
export function tileLine(empire: OtherEmpire): MessageRef | null {
  const { tie, at_war, truce } = empire;
  return tie !== undefined || (truce !== undefined && !at_war) ? tieLine(empire) : null;
}

/** What the window says of the two besides their relations; null where there is nothing. */
export function tieLine({ tie, at_war, truce, kind }: OtherEmpire): MessageRef | null {
  if (tie !== undefined) return msg(TIE_NAMES[tie]);
  if (at_war) return msg("diplomacy.tie.at_war");
  if (truce !== undefined) {
    return truce.ends === undefined
      ? msg("diplomacy.tie.truce_open")
      : msg("diplomacy.tie.truce", { year: truce.ends.split(".")[0] });
  }
  if (kind === "fallen") return msg("diplomacy.tie.fallen");
  return kind === "awakened" ? msg("diplomacy.tie.awakened") : null;
}

/** An embassy is on its own no pact a player looks for. */
const isPact = (pact: Pact) => pact !== "embassy";

export const FILTERS = {
  all: { name: "diplomacy.filter.all", keeps: () => true },
  truces: { name: "diplomacy.filter.truces", keeps: (each) => each.truce !== undefined },
  pacts: { name: "diplomacy.filter.pacts", keeps: (each) => each.pacts.some(isPact) },
  hostile: {
    name: "diplomacy.filter.hostile",
    keeps: ({ at_war, rival, relations }) =>
      at_war || rival || relations === "tense" || relations === "terrible",
  },
} as const satisfies Record<string, { name: MessageKey; keeps: (each: OtherEmpire) => boolean }>;

export type DiplomacyFilter = keyof typeof FILTERS;

/** The `empires` a filter and a search leave, in their order. */
export function shownEmpires(
  empires: readonly OtherEmpire[],
  filter: DiplomacyFilter,
  query: string,
  nameOf: (country: number) => string,
): OtherEmpire[] {
  const needle = searchText(query.trim());
  return empires.filter(
    (each) => FILTERS[filter].keeps(each) && searchText(nameOf(each.country)).includes(needle),
  );
}

/** The empires that can be made the overlord in place of `overlord`, those that are subjects last. */
export function overlordChoices(
  empires: readonly OtherEmpire[],
  overlord: number,
): readonly OtherEmpire[] {
  const offered = empires.filter((each) => each.kind === "empire" && each.country !== overlord);
  return [...offered.filter((each) => !each.subject), ...offered.filter((each) => each.subject)];
}

const GROUPS = [
  { key: "ties", name: "diplomacy.group.ties", holds: ({ tie }) => tie !== undefined },
  { key: "war", name: "diplomacy.group.war", holds: ({ at_war }) => at_war },
  { key: "truces", name: "diplomacy.group.truces", holds: ({ truce }) => truce !== undefined },
  { key: "fallen", name: "diplomacy.group.fallen", holds: ({ kind }) => kind !== "empire" },
  {
    key: "poor",
    name: "diplomacy.group.poor",
    holds: ({ rival, relations }) => rival || relations === "tense" || relations === "terrible",
  },
  {
    key: "good",
    name: "diplomacy.group.good",
    holds: ({ relations }) => relations === "excellent" || relations === "positive",
  },
  { key: "neutral", name: "diplomacy.group.neutral", holds: () => true },
] as const satisfies readonly {
  key: string;
  name: MessageKey;
  holds: (each: OtherEmpire) => boolean;
}[];

type GroupKey = (typeof GROUPS)[number]["key"];

/** The order the window lists them in, which isn't the order they claim an empire in. */
const LISTED: readonly GroupKey[] = ["ties", "war", "truces", "good", "neutral", "poor", "fallen"];

export interface EmpireGroup {
  key: GroupKey;
  name: MessageKey;
  empires: readonly OtherEmpire[];
}

/** The `empires` under the headings of the window, each once, in their order; no empty heading. */
export function groupedEmpires(empires: readonly OtherEmpire[]): EmpireGroup[] {
  const held = new Map<GroupKey, OtherEmpire[]>();
  for (const empire of empires) {
    const { key } = GROUPS.find((group) => group.holds(empire)) ?? GROUPS[GROUPS.length - 1];
    held.set(key, [...(held.get(key) ?? []), empire]);
  }
  return LISTED.flatMap((key) => {
    const group = GROUPS.find((each) => each.key === key);
    const empires = held.get(key);
    return group === undefined || empires === undefined ? [] : [{ key, name: group.name, empires }];
  });
}

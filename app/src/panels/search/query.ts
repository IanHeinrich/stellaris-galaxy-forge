import type { SearchHit } from "../../generated/SearchHit";
import type { SearchKind } from "../../generated/SearchKind";
import { t, type MessageKey } from "../../lib/i18n";

/** What each kind prefix (`e:`) restricts the palette to. */
export const KIND_PREFIXES: ReadonlyArray<[prefix: string, kind: SearchKind]> = [
  ["s", "system"],
  ["e", "country"],
  ["p", "planet"],
  ["f", "fleet"],
  ["n", "nebula"],
  ["t", "star_type"],
];

/** The group heading each kind of hit sits under, in the order the core returns them. */
export const GROUP_LABELS: Record<SearchKind, MessageKey> = {
  star_type: "browser.search.group_star_type",
  system: "browser.search.group_system",
  country: "browser.search.group_country",
  planet: "browser.search.group_planet",
  fleet: "browser.search.group_fleet",
  nebula: "browser.search.group_nebula",
};

export const KIND_ORDER: readonly SearchKind[] = [
  "star_type",
  "system",
  "country",
  "planet",
  "fleet",
  "nebula",
];

export interface Query {
  /** Only hits of this kind, or null for every kind. */
  kind: SearchKind | null;
  /** What is left to match on, without the prefix. */
  text: string;
}

/** `e:vex` searches empires for "vex"; anything else searches everything. */
export function parseQuery(raw: string): Query {
  const text = raw.trimStart();
  for (const [prefix, kind] of KIND_PREFIXES) {
    if (text.toLowerCase().startsWith(`${prefix}:`)) {
      return { kind, text: text.slice(prefix.length + 1).trim() };
    }
  }
  return { kind: null, text: text.trim() };
}

/** What the prefix a query carries is called in the field's own hint. */
export function prefixLabel(q: Query): string {
  return q.kind === null ? t("browser.search.everything") : t(GROUP_LABELS[q.kind]);
}

const CYCLE: readonly string[] = ["", ...KIND_PREFIXES.map(([p]) => `${p}:`)];

/** Tab: the same words under the next prefix, everything → systems → … → star types → everything. */
export function nextPrefix(raw: string): string {
  const q = parseQuery(raw);
  const current = q.kind === null ? "" : kindPrefix(q.kind);
  const next = CYCLE[(CYCLE.indexOf(current) + 1) % CYCLE.length];
  return `${next}${q.text}`;
}

function kindPrefix(kind: SearchKind): string {
  return `${KIND_PREFIXES.find(([, k]) => k === kind)?.[0] ?? ""}:`;
}

/** Every localisation key the sublines of `hits` show. */
export function sublineKeys(
  hits: readonly Pick<SearchHit, "planet_class" | "matched_on">[],
): string[] {
  return hits
    .flatMap((hit) => [hit.planet_class, hit.matched_on])
    .filter((key): key is string => key !== null);
}

/** The id of the palette's row `index`, counting the pinned searches first. */
export function paletteRowId(index: number): string {
  return `search-palette-row-${index}`;
}

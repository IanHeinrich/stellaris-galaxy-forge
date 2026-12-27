import type { InitializerView } from "../../generated/InitializerView";
import type { InitPlanetView } from "../../generated/InitPlanetView";
import type { Span } from "../../generated/Span";
import { searched } from "../addSystemRows";
import { fileName } from "../paths";
import { browserKey, browserLabel, type BrowserEntry } from "./initializerBrowser";

/** One row reduced to the lowercase text the browser's filter matches against. */
export interface SearchEntry {
  entry: BrowserEntry;
  /** Its key and its name, lowercase: what a prefix or substring is ranked on. */
  key: string;
  label: string;
  /** Every searchable field of the entry joined, lowercase. */
  haystack: string;
  usage: string;
  /** The mod's name and the file it is written in, or the bare file name for the base game. */
  source: string;
  /** The star class as the file writes it and as the game localises it. */
  starClass: string;
  flags: string;
  /** How many planets it can have, as its row says. */
  planets: Span;
}

/**
 * Where the initializer comes from: the mod that holds it and the file it is written in. The
 * folders between them are left out: `solar_system_initializers` would match half the words a
 * user types.
 */
function sourceLabel(view: InitializerView): string {
  const file = fileName(view.source);
  return view.mod_name === null ? file : `${view.mod_name} ${file}`;
}

/** The name of every body of `bodies`, moons included, that `names` has. */
function bodyNames(
  bodies: readonly InitPlanetView[],
  names: ReadonlyMap<string, string>,
): string[] {
  return bodies.flatMap((body) => [
    (body.name !== null && names.get(body.name)) || "",
    ...bodyNames(body.moons, names),
  ]);
}

/** The localisation key of every body `view` names, its moons included. */
export function bodyNameKeys(view: InitializerView): string[] {
  const keys = (bodies: readonly InitPlanetView[]): string[] =>
    bodies.flatMap((body) => [...(body.name === null ? [] : [body.name]), ...keys(body.moons)]);
  return keys(view.planets);
}

/**
 * One lowercase haystack per row, built once so filtering a few hundred of them on every
 * keystroke only scans strings.
 */
export function buildIndex(
  entries: readonly BrowserEntry[],
  names: ReadonlyMap<string, string>,
): SearchEntry[] {
  return entries.map((entry) => {
    const key = browserKey(entry).toLowerCase();
    const label = browserLabel(entry).toLowerCase();
    const special = entry.special === null ? "" : searched(entry.special);
    if (entry.kind === "cluster") {
      const { planets } = entry.special.pick.summary;
      const words = `${label} ${special}`;
      return {
        entry,
        key,
        label,
        haystack: words,
        usage: "",
        source: "",
        starClass: "",
        flags: "",
        planets,
      };
    }
    const { view } = entry;
    const raw = view.class ?? "";
    const starClass = `${raw} ${names.get(raw) ?? ""}`.trim().toLowerCase();
    const usage = (view.usage ?? "").toLowerCase();
    const source = sourceLabel(view).toLowerCase();
    const flags = view.flags.join(" ").toLowerCase();
    const countries = view.countries.map((c) => c.name_key).join(" ");
    const bodies = bodyNames(view.planets, names).join(" ");
    const rest = `${bodies} ${countries}`.toLowerCase();
    return {
      entry,
      key,
      label,
      haystack: `${key} ${label} ${starClass} ${usage} ${source} ${flags} ${rest} ${special}`,
      usage,
      source,
      starClass,
      flags,
      planets: view.planet_span,
    };
  });
}

type FieldName = "usage" | "mod" | "class" | "flag";

const FIELDS: Record<FieldName, (e: SearchEntry) => string> = {
  usage: (e) => e.usage,
  mod: (e) => e.source,
  class: (e) => e.starClass,
  flag: (e) => e.flags,
};

export type Term =
  | { kind: "text"; text: string }
  | { kind: "field"; field: FieldName; text: string }
  | { kind: "planets"; op: ">" | "<" | "="; count: number };

function planetsTerm(value: string): Term | null {
  const op = value.startsWith(">") ? ">" : value.startsWith("<") ? "<" : "=";
  const count = Number(op === "=" ? value : value.slice(1));
  if (!Number.isFinite(count)) return null;
  return { kind: "planets", op, count };
}

function parseTerm(token: string): Term | null {
  const colon = token.indexOf(":");
  if (colon > 0) {
    const field = token.slice(0, colon);
    const value = token.slice(colon + 1);
    if (field === "planets") return value === "" ? null : planetsTerm(value);
    if (field in FIELDS && value !== "") {
      return { kind: "field", field: field as FieldName, text: value };
    }
  }
  return { kind: "text", text: token };
}

/** The words and field terms of a query; every one of them has to match. */
export function parseTerms(query: string): Term[] {
  const terms: Term[] = [];
  for (const token of query.toLowerCase().split(/\s+/)) {
    if (token === "") continue;
    const term = parseTerm(token);
    if (term !== null) terms.push(term);
  }
  return terms;
}

function matches(entry: SearchEntry, term: Term): boolean {
  if (term.kind === "text") return entry.haystack.includes(term.text);
  if (term.kind === "field") return FIELDS[term.field](entry).includes(term.text);
  const { min, max } = entry.planets;
  if (term.op === ">") return max > term.count;
  if (term.op === "<") return min < term.count;
  return min <= term.count && term.count <= max;
}

/** Whether `query` finds `name`, which is all there is to search by. */
export function findsName(name: string, query: string): boolean {
  const text = name.toLowerCase();
  return parseTerms(query).every((term) => term.kind === "text" && text.includes(term.text));
}

/** 0 for a name or key the query opens, 1 for one it appears inside, 2 for a hit on any other field. */
function rank(entry: SearchEntry, terms: readonly Term[]): number {
  let best = 2;
  for (const term of terms) {
    if (term.kind !== "text") continue;
    const own = [entry.label, entry.key];
    if (own.some((name) => name.startsWith(term.text))) return 0;
    if (own.some((name) => name.includes(term.text))) best = 1;
  }
  return best;
}

/**
 * Every entry whose haystack satisfies all of the query's terms, those it finds by name first and
 * input order within each rank. An empty query is every entry, unranked.
 */
export function search(
  index: readonly SearchEntry[],
  query: string,
  limit = Number.POSITIVE_INFINITY,
): BrowserEntry[] {
  const terms = parseTerms(query);
  if (terms.length === 0) return index.slice(0, limit).map((e) => e.entry);
  const buckets: BrowserEntry[][] = [[], [], []];
  for (const entry of index) {
    if (!terms.every((term) => matches(entry, term))) continue;
    buckets[rank(entry, terms)].push(entry.entry);
  }
  return buckets.flat().slice(0, limit);
}

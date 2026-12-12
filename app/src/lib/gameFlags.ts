/**
 * The flags scripts set and test on the galaxy, a system, a body or a country: which catalogue
 * level each holder reads, the date or timer a row shows, the template a dynamic name was made
 * from, the card a flag's scripts make, and one flag's edit over several holders.
 */
import type { CardItem } from "../panels/inspector/HoverCard";
import type { Capabilities } from "../generated/Capabilities";
import type { FlagHolder } from "../generated/FlagHolder";
import type { FlagLevel } from "../generated/FlagLevel";
import type { FlagRow } from "../generated/FlagRow";
import type { FlagSiteView } from "../generated/FlagSiteView";
import type { FlagValue } from "../generated/FlagValue";
import type { FlagView } from "../generated/FlagView";
import type { Op } from "../generated/Op";
import type { SystemNode } from "../generated/SystemNode";
import { FLAG_DATES } from "../generated/constants";
import { doneIn, oneStep } from "./systemsBatch";
import { counted } from "./text";

/** Who holds a flag, as the ops name it. */
export type FlagHolderKind = FlagHolder["kind"];

/** The catalogue level each holder's flags are listed under. */
export const FLAG_LEVELS: Readonly<Record<FlagHolderKind, FlagLevel>> = {
  galaxy: "global",
  system: "system",
  body: "planet",
  country: "country",
};

/** The catalogue level `holder`'s flags are listed under. */
export function flagLevel(holder: FlagHolder): FlagLevel {
  return FLAG_LEVELS[holder.kind];
}

/** Whether the open document adds and removes flags on a holder of `kind`. */
export function editsFlags(capabilities: Capabilities, kind: FlagHolderKind): boolean {
  return capabilities.flags[kind];
}

/** Tells one holder from another, as `<kind>:<id>`. */
export function holderKey(holder: FlagHolder): string {
  switch (holder.kind) {
    case "galaxy":
      return "galaxy";
    case "system":
      return `system:${holder.system}`;
    case "body":
      return `body:${holder.body}`;
    case "country":
      return `country:${holder.country}`;
  }
}

export function addFlagOp(holder: FlagHolder, name: string): Op {
  return { type: "AddFlag", holder, name };
}

export function removeFlagOp(holder: FlagHolder, name: string): Op {
  return { type: "RemoveFlag", holder, name };
}

/** A holder and the names of the flags it has. */
export interface HeldFlags {
  holder: FlagHolder;
  names: readonly string[];
}

/** A save system as a holder of its flags. */
export function systemHeld(system: SystemNode): HeldFlags {
  return { holder: { kind: "system", system: system.id }, names: system.flags.map((f) => f.name) };
}

/** What several holders of each kind are counted as. */
const HOLDER_NOUNS: Readonly<Record<FlagHolderKind, readonly [string, string]>> = {
  galaxy: ["galaxy", "galaxies"],
  system: ["system", "systems"],
  body: ["planet", "planets"],
  country: ["empire", "empires"],
};

/** What one holder of `kind` is called: "system", "planet". */
export function holderNoun(kind: FlagHolderKind): string {
  return HOLDER_NOUNS[kind][0];
}

/** `n` holders of `kind`: "15 systems", "1 planet". */
export function holdersCounted(kind: FlagHolderKind, n: number): string {
  const [one, many] = HOLDER_NOUNS[kind];
  return counted(n, one, many);
}

/** The holders of `held` that have flag `name`, and those that lack it. */
export function flagHolders(
  held: readonly HeldFlags[],
  name: string,
): { have: FlagHolder[]; lack: FlagHolder[] } {
  const have: FlagHolder[] = [];
  const lack: FlagHolder[] = [];
  for (const each of held) (each.names.includes(name) ? have : lack).push(each.holder);
  return { have, lack };
}

/** The flags every one of `held` has. */
export function heldByAll(held: readonly HeldFlags[]): string[] {
  if (held.length === 0) return [];
  const [first, ...rest] = held;
  return first.names.filter((name) => rest.every((each) => each.names.includes(name)));
}

/** A flag any of several holders has, and how many of them have it. */
export interface FlagSpread {
  name: string;
  have: number;
}

/** Each flag any of `held` has, by name, leaving out those `hidden` names. */
export function flagSpread(
  held: readonly HeldFlags[],
  hidden: (name: string) => boolean = () => false,
): FlagSpread[] {
  const counts = new Map<string, number>();
  for (const each of held) {
    for (const name of new Set(each.names)) counts.set(name, (counts.get(name) ?? 0) + 1);
  }
  return [...counts]
    .filter(([name]) => !hidden(name))
    .map(([name, have]) => ({ name, have }))
    .sort((a, b) => a.name.localeCompare(b.name));
}

/**
 * What adding or removing `what` on `holders` did: "Added flag guardian to 15 systems". `what` is
 * the flag as the player knows it, `flag ${name}` unless the caller names it otherwise.
 */
export function flagDone(
  change: "add" | "remove",
  what: string,
  holders: readonly FlagHolder[],
): string {
  const many = holders.length === 0 ? "nothing" : holdersCounted(holders[0].kind, holders.length);
  return change === "add" ? `Added ${what} to ${many}` : `Removed ${what} from ${many}`;
}

/**
 * Flag `name` added to each of `holders`, or taken off each, as one undo step: the op alone for
 * one holder, else a Batch described as `flagDone` says, of `where` where given; `null` for no
 * holder.
 */
export function flagBatch(
  change: "add" | "remove",
  name: string,
  holders: readonly FlagHolder[],
  where: string | null = null,
): Op | null {
  if (holders.length === 0) return null;
  const opOf = change === "add" ? addFlagOp : removeFlagOp;
  const done = flagDone(change, `flag ${name}`, holders);
  return oneStep(
    holders.map((holder) => opOf(holder, name)),
    where === null ? done : doneIn(done, where),
  );
}

/** The ids of the systems of `systems` that have flag `name`. */
export function systemsWithFlag(systems: Iterable<SystemNode>, name: string): number[] {
  const ids: number[] = [];
  for (const system of systems) {
    if (system.flags.some((flag) => flag.name === name)) ids.push(system.id);
  }
  return ids;
}

const { origin: FLAG_ORIGIN, month_days: MONTH_DAYS, year_days: YEAR_DAYS } = FLAG_DATES;
const DAY_HOURS = 24;

/** A flag's date in hours as the game writes dates, `2200.01.01`; `null` before year 0. */
export function flagDate(hours: number): string | null {
  const days = Math.floor((hours - FLAG_ORIGIN) / DAY_HOURS);
  if (days < 0) return null;
  const year = Math.floor(days / YEAR_DAYS);
  const month = Math.floor((days % YEAR_DAYS) / MONTH_DAYS) + 1;
  const day = (days % MONTH_DAYS) + 1;
  const two = (n: number) => String(n).padStart(2, "0");
  return `${year}.${two(month)}.${two(day)}`;
}

/** A save's `yyyy.mm.dd` as the game's day count; `null` for anything else. */
export function gameDay(date: string): number | null {
  const parts = date.split(".").map((part) => (/^\d+$/.test(part) ? Number(part) : NaN));
  if (parts.length !== 3 || parts.some(Number.isNaN)) return null;
  const [year, month, day] = parts;
  if (month < 1 || month > 12 || day < 1 || day > MONTH_DAYS) return null;
  return year * YEAR_DAYS + (month - 1) * MONTH_DAYS + day - 1;
}

/**
 * What a flag row says of its value: the date it was set, how long a timed flag has left on the
 * save's date `today` (a `yyyy.mm.dd`, `null` where unknown), or the text of another shape.
 */
export function flagWhen(value: FlagValue, today: string | null): string {
  switch (value.kind) {
    case "plain":
      return flagDate(value.date) ?? String(value.date);
    case "timed": {
      const now = today === null ? null : gameDay(today);
      const set = Math.floor((value.date - FLAG_ORIGIN) / DAY_HOURS);
      if (now === null) return `timed, ${counted(value.days, "day")}`;
      const left = set + value.days - now;
      return left > 0 ? `timed, ${counted(left, "day")} left` : "timed, ran out";
    }
    case "other":
      return value.text;
  }
}

/**
 * The catalogue's `name@scope` template `name` was made from: one of `templates` whose base it is
 * with an id appended, the longest base first; `null` for none.
 */
export function flagTemplate(name: string, templates: readonly FlagRow[]): string | null {
  let best: { name: string; base: number } | null = null;
  for (const row of templates) {
    if (row.template?.kind !== "scoped") continue;
    const { base } = row.template;
    if (!name.startsWith(base) || !/^\d+$/.test(name.slice(base.length))) continue;
    if (best === null || base.length > best.base) best = { name: row.name, base: base.length };
  }
  return best?.name ?? null;
}

/** What a site's object is called: its localised name, else its key. */
function objectName(site: FlagSiteView): string {
  return site.object.label ?? site.object.key;
}

/** How many objects a card line names before it counts the rest. */
const CARD_OBJECTS = 3;

/** `names` once each, the first few joined and the rest counted. */
function objectList(names: readonly string[]): string {
  const once = [...new Set(names)];
  const rest = once.length - CARD_OBJECTS;
  const shown = once.slice(0, CARD_OBJECTS).join(" · ");
  return rest > 0 ? `${shown} · +${rest} more` : shown;
}

/** What a set site says: its object, and the option it sits in where it has one. */
function setter(site: FlagSiteView): string {
  return site.option === null ? objectName(site) : `${objectName(site)} (option ${site.option})`;
}

/** How long the timed sets of a flag last, the longest constant first; `null` for a permanent flag. */
function lasts(sites: readonly FlagSiteView[]): string | null {
  const days = sites.flatMap((site) =>
    site.action.kind === "set" && site.action.lasts.kind === "days" ? [site.action.lasts.days] : [],
  );
  if (days.length > 0) return `Lasts ${counted(Math.max(...days), "day")}`;
  const varies = sites.some(
    (site) => site.action.kind === "set" && site.action.lasts.kind === "varies",
  );
  return varies ? "Lasts a while" : null;
}

export const NOTHING_SETS_IT = "Nothing in your game sets or tests it";
export const ONLY_TESTED = "Nothing in your game sets it";

/**
 * A flag's hover card from what the catalogue read of it: its name and label, then what its tests
 * allow, block and weigh, and what sets it, each naming the objects as the game does. `view` is
 * `null` for a flag the catalogue does not hold; for a dynamic flag it is that of `template`, the
 * catalogue name the flag was made from.
 */
export function flagCard(
  name: string,
  view: FlagView | null,
  template: string | null = null,
): CardItem {
  const from = template === null ? null : `Made from ${template}`;
  if (view === null) {
    return { label: name, effects: [], note: [from, NOTHING_SETS_IT].filter(Boolean).join(" · ") };
  }
  const tests = (role: "allows" | "blocks" | "weights") =>
    view.sites
      .filter((site) => site.action.kind === "test" && site.action.role === role)
      .map(objectName);
  const lines: [string, string[]][] = [
    ["Allows", tests("allows")],
    ["Blocks", tests("blocks")],
    ["Weights", tests("weights")],
    ["Set by", view.sites.filter((site) => site.action.kind === "set").map(setter)],
  ];
  const effects = lines
    .filter(([, names]) => names.length > 0)
    .map(([what, names]) => `${what}: ${objectList(names)}`);
  const note = [from, lasts(view.sites), view.set ? null : ONLY_TESTED].filter((n) => n !== null);
  const label = view.label === view.name ? view.hint : view.label;
  return {
    label: name,
    category: label ?? undefined,
    effects,
    note: note.length === 0 ? undefined : note.join(" · "),
  };
}

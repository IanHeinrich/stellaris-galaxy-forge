/**
 * What a scenario system's initializer says beyond a save's fields, in the words the Inspector
 * shows: how many bodies it places, how a class or a star is decided, what a body's deposits,
 * features and anomalies are, and the facts only a random galaxy uses.
 */
import type { BodySpawn } from "../../generated/BodySpawn";
import type { ClassPool } from "../../generated/ClassPool";
import type { CountRange } from "../../generated/CountRange";
import type { DepositStep } from "../../generated/DepositStep";
import type { ListMember } from "../../generated/ListMember";
import type { ModifierView } from "../../generated/ModifierView";
import type { NeighborSystem } from "../../generated/NeighborSystem";
import type { PoolClass } from "../../generated/PoolClass";
import type { PlanetClassView } from "../../generated/PlanetClassView";
import type { PlanetSummary } from "../../generated/PlanetSummary";
import type { RawStatement } from "../../generated/RawStatement";
import type { SpawnPool } from "../../generated/SpawnPool";
import type { SpawnRing } from "../../generated/SpawnRing";
import type { StatedFeatures } from "../../generated/StatedFeatures";
import type { SystemDetails } from "../../generated/SystemDetails";
import type { SystemSpawn } from "../../generated/SystemSpawn";
import type { UnknownClass } from "../../generated/UnknownClass";
import { ASTEROID_CLASS_PREFIX } from "../../generated/constants";
import { dedent, scriptTokens } from "../scriptText";
import { msg, t, type MessageKey } from "../i18n";
import { keyWords } from "../text";
import { boundsText } from "./labels";
import { NOUN_MESSAGES, type BodyNoun } from "./nounMessages";
import type { ModifierRow } from "./planetPage";

/** What the die mark beside a rolled value says on hover, wherever it shows. */
export const ROLLED_TITLE: MessageKey = "details.spawn.rolled_title";

const COUNT_RANGES: Record<BodyNoun, MessageKey> = {
  planet: "details.count_range.planet",
  moon: "details.count_range.moon",
  asteroid: "details.count_range.asteroid",
  star: "details.count_range.star",
};

/** `2 to 4 planets`, `3 moons`: a range of bodies with their kind, singular where `max` is one. */
function rangeWords(bounds: string, n: number, noun: BodyNoun): string {
  return t(COUNT_RANGES[noun], { bounds, n });
}

/** `2 to 10 planets`, `1 planet`, `0 to 1 moon`: a count with its noun, singular when it can be no more than one. */
export function countWords(range: CountRange, noun: BodyNoun): string {
  return range.min === range.max
    ? rangeWords(String(range.min), range.min, noun)
    : rangeWords(boundsText(range), range.max, noun);
}

/** Whether a count may come out to more than one value. */
export function isRanged(range: CountRange): boolean {
  return range.min !== range.max;
}

/** How many planets, moons and asteroids a system has; `null` where a script places them. */
export interface PlanetCounts {
  planets: CountRange | null;
  moons: CountRange | null;
  asteroids: CountRange | null;
}

const exactly = (n: number): CountRange => ({ min: n, max: n });

/**
 * A system's planets, moons and asteroids: the initializer's ranges for a scenario system, else
 * the bodies its details list, counted as the initializer's are. Stars count as neither, and an
 * asteroid counts as an asteroid wherever it orbits.
 */
export function planetCounts(
  details: Pick<SystemDetails, "planets" | "spawn">,
  isStar: (p: PlanetSummary) => boolean,
  isAsteroid: (p: PlanetSummary) => boolean,
): PlanetCounts {
  const spawn = details.spawn;
  if (spawn !== undefined) {
    return { planets: spawn.planets, moons: spawn.moons, asteroids: spawn.asteroids };
  }
  let planets = 0;
  let moons = 0;
  let asteroids = 0;
  for (const body of details.planets) {
    if (isStar(body)) continue;
    if (isAsteroid(body)) asteroids += 1;
    else if (body.moon) moons += 1;
    else planets += 1;
  }
  return { planets: exactly(planets), moons: exactly(moons), asteroids: exactly(asteroids) };
}

/** Whether a class is an asteroid's, as the core tells: by the install's flag, or by its key where the install lacks it. */
export function isAsteroidClass(
  planetClass: string,
  planetClasses: ReadonlyMap<string, PlanetClassView>,
): boolean {
  const view = planetClasses.get(planetClass);
  return view === undefined
    ? planetClass.startsWith(ASTEROID_CLASS_PREFIX)
    : view.asteroid === true;
}

/** Whether a class is a habitat's, which the save lists among the planets. */
export function isHabitatClass(
  planetClass: string,
  planetClasses: ReadonlyMap<string, PlanetClassView>,
): boolean {
  const change = planetClasses.get(planetClass)?.change;
  return (
    typeof change === "object" &&
    "structure" in change &&
    change.structure.district_set === "habitat"
  );
}

/** Whether a class is a ring world section's, which the save lists among the planets. */
export function isRingSectionClass(
  planetClass: string,
  planetClasses: ReadonlyMap<string, PlanetClassView>,
): boolean {
  return planetClasses.get(planetClass)?.ringworld === true;
}

/** What the system's head says of an unknown count: a script places the bodies. */
export const PLANETS_FROM_SCRIPT: MessageKey = "details.spawn.planets_from_script";

/** The moons and asteroids beside the planets, each left out where there can be none. */
export function moonsAndAsteroids(counts: PlanetCounts): string[] {
  const words: string[] = [];
  if (counts.moons !== null && counts.moons.max > 0) words.push(countWords(counts.moons, "moon"));
  if (counts.asteroids !== null && counts.asteroids.max > 0) {
    words.push(countWords(counts.asteroids, "asteroid"));
  }
  return words;
}

/** One star of an `rl_` list, with its share of the draw; `share` is null where a weight is unknown. */
export interface StarOdds {
  key: string;
  share: number | null;
}

/** `items` likeliest first by `chance`, the order given kept among equals and unknown chances last. */
export function likeliestFirst<T>(items: readonly T[], chance: (item: T) => number | null): T[] {
  return items
    .map((item, index) => ({ item, index }))
    .sort((a, b) => (chance(b.item) ?? -1) - (chance(a.item) ?? -1) || a.index - b.index)
    .map(({ item }) => item);
}

/** A star list's members, likeliest first, each with its share of the draw. */
export function starOdds(members: readonly ListMember[]): StarOdds[] {
  const known = members.every((m) => m.weight !== null);
  const total = members.reduce((sum, m) => sum + (m.weight ?? 0), 0);
  return likeliestFirst(members, (m) => m.weight ?? 0).map((m) => ({
    key: m.key,
    share: known && total > 0 ? (m.weight ?? 0) / total : null,
  }));
}

/** The classes a random draw can give at a body's orbit, likeliest first, each with its share where every weight is known. */
export function classOdds(classes: readonly PoolClass[]): StarOdds[] {
  return starOdds(classes.map((c) => ({ key: c.class, weight: c.weight })));
}

/** What the Class row says under classes listed without odds: which fit depends on the roll. */
export function classFitHint(orbitRanged: boolean, starRolled: boolean): string {
  if (orbitRanged && starRolled) return t("details.spawn.class_fit_both");
  return t(orbitRanged ? "details.spawn.class_fit_orbit" : "details.spawn.class_fit_star");
}

/** What the Class row says under a planet list's members: the list may not be held to the orbit. */
export const LIST_ORBIT_HINT: MessageKey = "details.spawn.list_orbit_hint";

/** `24%`: a share of a draw as the star list shows it; `<1%` for one too small to round up. */
export function percent(share: number): string {
  const whole = Math.round(share * 100);
  return whole === 0 && share > 0 ? "<1%" : `${whole}%`;
}

/** Where a star list comes from, in its card. */
export function starListSource(list: string): string {
  return t("details.spawn.star_list_source", { list });
}

/** Where a planet class list comes from, in its card. */
export function classListSource(list: string): string {
  return t("details.spawn.class_list_source", { list });
}

/** `One of 6 star classes`, the value of a star's class rolled from a list. */
export function starClassesWords(count: number): string {
  return t("details.spawn.one_of_star_classes", {
    classes: msg("counts.star_class", { n: count }),
  });
}

/** What the system's head says of its star when the initializer names no class it can show. */
export const RANDOM_STAR: MessageKey = "details.spawn.random_star";
export const UNKNOWN_STAR: MessageKey = "details.spawn.unknown_star";

/** What each of the engine's random rolls picks among, in a few words, capitalised, and as its card says it. */
const RANDOM_DRAWS: Record<string, { words: MessageKey; capital: MessageKey; hint: MessageKey }> = {
  random: {
    words: "details.spawn.draw_random",
    capital: "details.spawn.draw_random_capital",
    hint: "details.spawn.draw_random_hint",
  },
  random_colonizable: {
    words: "details.spawn.draw_habitable",
    capital: "details.spawn.draw_habitable_capital",
    hint: "details.spawn.draw_habitable_hint",
  },
  random_non_colonizable: {
    words: "details.spawn.draw_uninhabitable",
    capital: "details.spawn.draw_uninhabitable_capital",
    hint: "details.spawn.draw_uninhabitable_hint",
  },
  random_asteroid: {
    words: "details.spawn.draw_asteroid",
    capital: "details.spawn.draw_asteroid_capital",
    hint: "details.spawn.draw_asteroid_hint",
  },
};

/** What a list row says of a body whose class the game picks with no draw it can name. */
export const RANDOM_CLASS: MessageKey = RANDOM_DRAWS.random.words;

/**
 * What a rolled class is drawn from, in a few words: `habitable class`, `one of 5 classes`;
 * `capital` for where it starts a line.
 */
export function classDraw(pool: ClassPool, capital = false): string {
  switch (pool.kind) {
    case "random": {
      const draw = RANDOM_DRAWS[pool.draw] ?? RANDOM_DRAWS.random;
      return t(capital ? draw.capital : draw.words);
    }
    case "planet_list":
      return t(
        capital ? "details.spawn.draw_planet_list_capital" : "details.spawn.draw_planet_list",
        { classes: msg("counts.class", { n: pool.members.length }) },
      );
    case "star_list":
      return t(capital ? "details.spawn.draw_star_list_capital" : "details.spawn.draw_star_list");
  }
}

/** What a random draw's card says it rolls from. */
export function randomDrawHint(draw: string): string {
  return t((RANDOM_DRAWS[draw] ?? RANDOM_DRAWS.random).hint);
}

/** What an unknown value says, on a page and on a list row. */
export const CLASS_DECIDED: MessageKey = "details.spawn.class_decided";
export const CLASS_DECIDED_ROW: MessageKey = "details.spawn.class_decided_row";

export function unknownClassWhy(reason: UnknownClass, written: string): string {
  switch (reason) {
    case "ideal":
      return t("details.spawn.unknown_ideal");
    case "script":
      return t("details.spawn.unknown_script");
    case "undefined":
      return t("details.spawn.unknown_undefined", { written });
  }
}

/** What a row says of a ring the initializer leaves to the class's chance. */
export const RING_ROLLED: MessageKey = "details.spawn.ring_rolled";

/** What a value the class a body gets decides says beside its die, and its card. */
export const CLASS_SUITED: MessageKey = "details.spawn.class_suited";

/** What a row's card says of a value the block states and the initializer's effect changes. */
export const CHANGED_BY_EFFECT: MessageKey = "details.spawn.changed_by_effect";
export function classSuitedHint(noun: BodyNoun): string {
  return t(NOUN_MESSAGES.classSuited[noun]);
}

/** The Ring row's words: stated, a chance, or left to a class the game decides. */
export function ringWords(ring: SpawnRing): string {
  switch (ring.state) {
    case "fixed":
      return t(ring.ring ? "details.spawn.ring_yes" : "details.spawn.ring_no");
    case "rolled":
      return ring.chance === null
        ? t(RING_ROLLED)
        : t("details.spawn.ring_chance", { chance: percent(ring.chance) });
    case "unknown":
      return t(CLASS_SUITED);
  }
}
/** What the Name row says where the game picks a name at random, and its card. */
export const NAME_RANDOM: MessageKey = "details.spawn.name_random";
export const NAME_RANDOM_WHY: MessageKey = "details.spawn.name_random_why";

/** The line a body's page shows of its place among its block's copies, and its card's sentence. */
export interface CopyFacts {
  line: string;
  hint: string;
}

/** The range a block's count says, with the number its sentence's plural is chosen on: never one. */
function rangeArgs(count: CountRange): { bounds: string; n: number } {
  return { bounds: boundsText(count), n: Math.max(count.max, 2) };
}

/** `The game places 2 to 4 planets like this one.`, on a block's row and a copy's page alike. */
export function placedWords(count: CountRange, noun: BodyNoun, moon: boolean): string {
  if (!moon) return t(NOUN_MESSAGES.placed[noun], rangeArgs(count));
  return t(
    noun === "asteroid" ? "details.spawn.placed_moon.asteroid" : "details.spawn.placed_moon.moon",
    rangeArgs(count),
  );
}

/**
 * What a body's page says of its place among the bodies its block places: a short line, such as
 * `3rd of 2 to 4 planets like this one · not in every game`, and the full sentence for its card.
 * `noun` is `planet`, `moon` or `asteroid`. `null` for a body placed once that every game has.
 */
export function copyFacts(spawn: BodySpawn, noun: BodyNoun): CopyFacts | null {
  const { count, copy, always } = spawn;
  const some = t(NOUN_MESSAGES.someGames[noun]);
  const orbit = spawn.orbit_fit === "sometimes" ? t(NOUN_MESSAGES.orbitMayLeaveOut[noun]) : null;
  if (count.max <= 1) {
    if (always && orbit === null) return null;
    return { line: t("details.spawn.not_in_every_game"), hint: orbit ?? some };
  }
  const placed = placedWords(count, noun, noun === "moon");
  const place = { n: copy, bounds: boundsText(count) };
  const notEvery = t(NOUN_MESSAGES.copyLineNotEvery[noun], place);
  if (isRanged(count) && copy > count.min) {
    return { line: notEvery, hint: t(NOUN_MESSAGES.copyRanged[noun], { placed, n: copy, copy }) };
  }
  if (orbit !== null) {
    return { line: notEvery, hint: t(NOUN_MESSAGES.copyOrbit[noun], { placed, n: copy, orbit }) };
  }
  return always
    ? {
        line: t(NOUN_MESSAGES.copyLine[noun], place),
        hint: t(NOUN_MESSAGES.copyAlways[noun], { placed, n: copy }),
      }
    : { line: notEvery, hint: t(NOUN_MESSAGES.copySome[noun], { placed, n: copy, some }) };
}

/** Whether the game never places the body: no class it can roll fits any orbit it can land at. */
export function neverSpawns(spawn: BodySpawn | undefined): boolean {
  return spawn?.orbit_fit === "never";
}

/** Whether some games lack the body, for its count or for its orbit. */
export function maySpawn(spawn: BodySpawn | undefined): boolean {
  return spawn !== undefined && (!spawn.always || spawn.orbit_fit === "sometimes");
}

/** What the Inner radius row says where the initializer also writes an offset the range leaves out. */
export function innerOffsetHint(offset: number): string {
  return t("details.spawn.inner_offset_hint", { offset: String(offset) });
}

/** The mark a row and a page head show on a body the game never places. */
export const NEVER_PLACED: MessageKey = "details.spawn.never_placed";

/**
 * What a body's page says of a body the game never places, and why: no class it can roll fits its
 * orbit, or the body it orbits is never placed.
 */
export function neverLine(noun: BodyNoun, parentNever: boolean): string {
  return t(NOUN_MESSAGES[parentNever ? "neverForParent" : "neverForOrbit"][noun]);
}

/** What a body's page calls it in a sentence: asteroid, star, moon or planet. */
export function bodyNoun(
  summary: Pick<PlanetSummary, "class" | "moon" | "star_class">,
  planetClasses: ReadonlyMap<string, PlanetClassView>,
): BodyNoun {
  if (isAsteroidClass(summary.class, planetClasses)) return "asteroid";
  if (summary.star_class !== undefined) return "star";
  return summary.moon ? "moon" : "planet";
}

/** What the Deposits section says beside the deposits it lists. */
export interface DepositLines {
  /** Under the rows: what the initializer clears and what a set deposit replaces. */
  notes: string[];
  /** Under the Blockers head; null where the initializer clears none. */
  blockers: string | null;
}

/** `deposit_cat_rare_resources` → `rare resources`: a deposit category the game data doesn't name. */
export function categoryWords(category: string): string {
  return category.replace(/^(deposit_)?cat(egory)?_/, "").replace(/_/g, " ");
}

/** How a deposit's and a category's names are read, for `depositLines`. */
export interface DepositNames {
  deposit: (key: string) => string;
  category: (key: string) => string;
}

/**
 * The lines the initializer's deposit statements add to its Deposits section, on a body that lists
 * `listed` deposits. A `set_deposit` whose replacement the install doesn't say
 * is listed with the rest and adds no line.
 */
export function depositLines(
  steps: readonly DepositStep[],
  listed: number,
  names: DepositNames,
): DepositLines {
  const notes: string[] = [];
  let blockers: string | null = null;
  for (const step of steps) {
    switch (step.kind) {
      case "clear":
        if (step.category !== null) {
          notes.push(
            t("details.spawn.deposits_clear_category", { category: names.category(step.category) }),
          );
        } else if (listed > 0) {
          notes.push(t("details.spawn.deposits_only_these"));
        } else {
          notes.push(t("details.spawn.deposits_none"));
        }
        break;
      case "set": {
        const note = setNote(step.deposit, step.category, step.replaces, names);
        if (note !== null) notes.push(note);
        break;
      }
      case "clear_blockers":
        blockers ??= t("details.spawn.blockers_cleared");
        break;
      case "add":
      case "add_blocker":
        break;
    }
  }
  return { notes, blockers };
}

function setNote(
  deposit: string,
  category: string | null,
  replaces: Extract<DepositStep, { kind: "set" }>["replaces"],
  names: DepositNames,
): string | null {
  const named = names.deposit(deposit);
  switch (replaces) {
    case "all":
      return t("details.spawn.set_all", { name: named });
    case "category":
      return category === null
        ? t("details.spawn.set_kind", { name: named })
        : t("details.spawn.set_category", { name: named, category: names.category(category) });
    case "unknown":
      return null;
  }
}

/** The deposit categories the initializer's deposit statements name, for their names to be read. */
export function depositCategories(steps: readonly DepositStep[]): string[] {
  return steps.flatMap((step) =>
    (step.kind === "clear" || step.kind === "set") && step.category !== null ? [step.category] : [],
  );
}

/** One thing a body's roll can give it, with the chance one roll gives it where that is known. */
export interface PoolPick {
  key: string;
  chance: number | null;
}

/** A pool's entries, likeliest first, the install's order kept among equals and unknown chances last. */
export function poolPicks(pool: Extract<SpawnPool, { state: "rolled" }>): PoolPick[] {
  return likeliestFirst(pool.entries, (entry) => entry.chance).map((entry) => ({
    key: entry.key,
    chance: entry.chance,
  }));
}

/** A pool's picks, or none where the install can't tell them. */
export function picksOf(pool: SpawnPool | undefined): PoolPick[] {
  return pool?.state === "rolled" ? poolPicks(pool) : [];
}

/** Whether a pool holds nothing the roll can give, so a body has no row for it. */
export function emptyPool(pool: SpawnPool | undefined): boolean {
  return pool?.state === "rolled" && pool.entries.length === 0;
}

/** The keys a pool can give, for their names to be read. */
export function poolKeys(pool: SpawnPool | undefined): string[] {
  return pool?.state === "rolled" ? pool.entries.map((e) => e.key) : [];
}

/** `Can roll · 9` or `Can also roll · 3`: the line over a pool, after the stated rows when there are some. */
export function poolTitle(stated: number, tail: string): string {
  return t(stated > 0 ? "details.spawn.can_also_roll" : "details.spawn.can_roll", { tail });
}

/** `3 planet features`: what a planet features pool's line counts, each name once. */
export function featuresTail(count: number): string {
  return t("counts.planet_feature", { n: count });
}

/** The planet features and modifiers an initializer states, as the Modifiers section lists them. */
export function statedModifierRows(
  features: StatedFeatures,
  views: ReadonlyMap<string, ModifierView>,
): ModifierRow[] {
  const rows: ModifierRow[] = [];
  if (features.modifier !== null) {
    const key = features.modifier;
    const view = views.get(key);
    rows.push({
      key,
      modifier: view?.static_modifier ?? key.replace(/^pm_/, ""),
      feature: true,
      days: null,
      view,
    });
  }
  for (const added of features.added) {
    rows.push({
      key: added.modifier,
      modifier: added.modifier,
      feature: false,
      days: added.days,
      view: views.get(added.modifier),
      stated: true,
    });
  }
  return rows;
}

/** The modifier keys a body's page reads names and effects for. */
export function statedModifierKeys(features: StatedFeatures): string[] {
  return [
    ...(features.modifier === null ? [] : [features.modifier]),
    ...features.added.map((a) => a.modifier),
  ];
}

/**
 * What the Modifiers section says of what the initializer stops or clears, on a body that lists
 * `listed` modifiers; null for neither, and where the Stopped row says it.
 */
export function modifierLine(
  features: StatedFeatures,
  noun: BodyNoun,
  listed: number,
): string | null {
  if (features.none) {
    return listed > 0 ? t(NOUN_MESSAGES.noOtherFeatures[noun]) : null;
  }
  if (features.cleared) return t("details.spawn.features_cleared");
  return null;
}

/** What the Anomaly section says under any anomaly the initializer places. */
export function placedAnomaly(noun: BodyNoun): string {
  return t(NOUN_MESSAGES.placedAnomaly[noun]);
}

/** Something the initializer stops on a body: its tag in the Stopped row, and what the card says. */
export interface StoppedFact {
  tag: string;
  line: string;
}

/**
 * What the initializer stops on a body that lists `modifiers` modifiers, each a tag of the Stopped
 * row in place of a section that would only say so.
 */
export function stoppedFacts(spawn: BodySpawn, modifiers: number, noun: BodyNoun): StoppedFact[] {
  const facts: StoppedFact[] = [];
  if (spawn.no_blockers) {
    facts.push({
      tag: t("details.spawn.stopped_blockers_tag"),
      line: t(NOUN_MESSAGES.noBlockers[noun]),
    });
  }
  if (spawn.features.none && modifiers === 0) {
    facts.push({
      tag: t("details.spawn.stopped_features_tag"),
      line: t(NOUN_MESSAGES.noFeatures[noun]),
    });
  }
  const anomalies = spawn.anomalies;
  if (anomalies.categories.length === 0 && anomalies.prevented !== null) {
    facts.push({
      tag: t("details.spawn.stopped_anomaly_tag"),
      line:
        anomalies.prevented === "body"
          ? t(NOUN_MESSAGES.noAnomaly[noun])
          : t("details.spawn.stopped_anomaly_system"),
    });
  }
  return facts;
}

/**
 * Whether the class a body rolls decides what a pool gives it: the install can't tell what the
 * pool holds, or the chance of anything in it.
 */
function suitsClass(pool: SpawnPool | undefined): boolean {
  if (pool === undefined || pool.state === "fixed") return false;
  return pool.state === "unknown" || pool.entries.every((entry) => entry.chance === null);
}

/**
 * Whether a body's deposits show as a row rolled to suit its class, in place of a section: it
 * states none, its class decides what it rolls, and no class is `picked` on its page.
 */
export function depositsWithClass(spawn: BodySpawn, listed: number, picked: boolean): boolean {
  return (
    !picked && suitsClass(spawn.rolled_deposits) && listed === 0 && spawn.deposits.length === 0
  );
}

/**
 * Whether a body's planet features show as a row rolled to suit its class, in place of a section;
 * never while a class is `picked` on its page.
 */
export function featuresWithClass(spawn: BodySpawn, listed: number, picked: boolean): boolean {
  const { features } = spawn;
  return (
    !picked &&
    suitsClass(spawn.rolled_features) &&
    listed === 0 &&
    !features.none &&
    !features.cleared
  );
}

/** What a list says where the class a body gets decides the odds, which Galaxy Forge can't tell. */
export const DEPENDS_ON_CLASS: MessageKey = "details.spawn.depends_on_class";

/** The heading over what a row rolled to suit its class can give, folded until opened. */
export const CAN_ROLL_TITLE: MessageKey = "details.spawn.can_roll_title";

/** The first choice of a body's class picker, which shows what every class it can roll gives. */
export const ANY_CLASS: MessageKey = "details.spawn.any_class";

/** The line under a body's class picker while one class is picked, named as the list names it. */
export function ifItRolls(name: string): string {
  return t("details.spawn.if_it_rolls", { name });
}

/** What shows under a body's class picker where `error` stopped the read of what it rolls as `name`. */
export function classRollsFailed(name: string, error: string): string {
  return t("details.spawn.class_rolls_unreadable", { name, error });
}

/**
 * The class each row of a class picker asks for, given the classes each row shows: its one class,
 * or null where it shows several or an earlier row asks for the same one.
 */
export function rowAsks(rows: readonly (readonly string[])[]): (string | null)[] {
  const asked = new Set<string>();
  return rows.map((classes) => {
    const distinct = new Set(classes);
    if (distinct.size !== 1) return null;
    const [only] = distinct;
    if (asked.has(only)) return null;
    asked.add(only);
    return only;
  });
}

/** The classes a picker over rows asking `asks` offers: each once, and none unless there are two. */
export function offeredAsks(asks: readonly (string | null)[]): string[] {
  const offered = [...new Set(asks.filter((ask) => ask !== null))];
  return offered.length > 1 ? offered : [];
}

/** The lines that name the blockers and the other deposits a roll can give, by their count. */
export const BLOCKERS_LABEL: MessageKey = "details.spawn.blockers_label";
export const OTHER_DEPOSITS_LABEL: MessageKey = "details.spawn.other_deposits_label";

/** Picks shown under one name: the first one's key, every key under the name, their chances added. */
export interface NamedPick extends PoolPick {
  name: string;
  keys: string[];
}

/**
 * Picks that show under one name as one, their chances added, null where any is unknown;
 * likeliest first, and in the order each name first comes among equals.
 */
export function mergedByName(
  picks: readonly PoolPick[],
  name: (key: string) => string,
): NamedPick[] {
  const merged = new Map<string, NamedPick>();
  for (const pick of picks) {
    const shown = name(pick.key);
    const known = merged.get(shown);
    if (known === undefined) {
      merged.set(shown, { ...pick, name: shown, keys: [pick.key] });
      continue;
    }
    known.keys.push(pick.key);
    known.chance =
      known.chance === null || pick.chance === null ? null : known.chance + pick.chance;
  }
  return likeliestFirst([...merged.values()], (pick) => pick.chance);
}

/** What the Stopped row's card heads its lines with. */
export const STOPPED_LABEL: MessageKey = "details.spawn.stopped_label";

/** The keys whose `@variable` the Size row's card names, and those the Orbit step row's card names. */
const SIZE_KEYS = new Set(["size", "size.min", "size.max"]);
const ORBIT_STEP_KEYS = new Set(["change_orbit", "orbit_distance"]);

/**
 * Whether a value an `@variable` sets is named in the card of the row that shows it: the Size row,
 * or the Orbit step row where the body has one.
 */
export function shownWithItsRow(key: string, orbitStep: boolean): boolean {
  return SIZE_KEYS.has(key) || (orbitStep && ORBIT_STEP_KEYS.has(key));
}

/** Whether an `@variable` sets part of a body's size. */
export function setsSize(key: string): boolean {
  return SIZE_KEYS.has(key);
}

/** Whether an `@variable` sets how far out a body is stepped. */
export function setsOrbitStep(key: string): boolean {
  return ORBIT_STEP_KEYS.has(key);
}

/** Statements as the file writes them, one after another. */
export function rawText(statements: readonly RawStatement[]): string {
  return statements.map((s) => dedent(s.text)).join("\n");
}

/** How many lines statements take as written. */
export function lineCount(statements: readonly RawStatement[]): number {
  return rawText(statements).split("\n").length;
}

/** The heading over the lines an initializer runs, which Galaxy Forge shows but doesn't read, and its card. */
export const SCRIPT_TITLE: MessageKey = "details.spawn.script_title";
export const SCRIPT_HINT: MessageKey = "details.spawn.script_hint";

/** What a script's section warns of where it looks for a neighbouring system. */
export const NEIGHBOUR_LOOKUP_WARNING: MessageKey = "details.spawn.neighbour_lookup_warning";

/** A key of a scope that looks for a system one hyperlane away. */
const NEIGHBOUR_LOOKUP = /^(every|random|any|count)_neighbor_system$/;

/** The heading over the initializer's lines Galaxy Forge keeps as written, and its card. */
export const OTHER_KEYS_TITLE: MessageKey = "details.spawn.other_keys_title";
export const OTHER_KEYS_HINT: MessageKey = "details.spawn.other_keys_hint";

/** The titles the start planet and home planet chips show. */
export const START_PLANET_TITLE: MessageKey = "details.spawn.start_planet_title";
export const HOME_PLANET_TITLE: MessageKey = "details.spawn.home_planet_title";

/** Whether the initializer says anything only a random galaxy uses. */
export function hasRandomOnly(spawn: SystemSpawn): boolean {
  return (
    spawn.usage !== null ||
    spawn.usage_odds !== null ||
    spawn.spawn_chance !== null ||
    spawn.scaled_spawn_chance !== null ||
    spawn.neighbors.length > 0
  );
}

/** The heading over what only a random galaxy reads, the note beside it, and why it does nothing here. */
export const RANDOM_SETTINGS_TITLE: MessageKey = "details.spawn.random_settings_title";
export const RANDOM_SETTINGS_TAIL: MessageKey = "details.spawn.random_settings_tail";
export const RANDOM_SETTINGS_HINT: MessageKey = "details.spawn.random_settings_hint";

/** What the Spawn chance and Scaled chance rows say in their cards, as the game's example initializer explains them. */
export const SPAWN_CHANCE_HINT: MessageKey = "details.spawn.spawn_chance_hint";
export const SCALED_CHANCE_HINT: MessageKey = "details.spawn.scaled_chance_hint";

/** The How often row of a `usage_odds` written as a number. */
export function usageWeight(weight: number): string {
  return t("details.spawn.usage_weight", { weight: String(weight) });
}

/** The How often row of `usage_odds` written as conditions: the number they start at, and its card. */
export function usageOddsText(base: number | null): string {
  return base === null
    ? t("details.spawn.usage_odds_conditions")
    : t("details.spawn.usage_odds_starts", { base: String(base) });
}
export function usageOddsHint(base: number | null): string {
  return t(
    base === null ? "details.spawn.usage_odds_hint_set" : "details.spawn.usage_odds_hint_change",
  );
}

/** The `usage` keys the game's own initializers use, in the words the Used as row shows. */
const USAGES: Record<string, MessageKey> = {
  misc_system_init: "details.spawn.usage_misc_system_init",
  empire_init: "details.spawn.usage_empire_init",
  fallen_empire_init: "details.spawn.usage_fallen_empire_init",
  nomad_init: "details.spawn.usage_nomad_init",
  custom_empire: "details.spawn.usage_custom_empire",
  origin: "details.spawn.usage_origin",
};

/** What the Used as row shows for a `usage` key: its words, or the key where it has none. */
export function usageWords(usage: string): string {
  const words = USAGES[usage];
  return words === undefined ? usage : t(words);
}

/** What the Neighbours row says under its list. */
export const NEIGHBOURS_WHY: MessageKey = "details.spawn.neighbours_why";

/** `sol_neighbor_t1 · 1 to 3 jumps`: a neighbour and how far away it is placed. */
export function neighbourText(neighbor: NeighborSystem): string {
  const reach: string[] = [];
  if (neighbor.hyperlane_jumps !== null) {
    const jumps = neighbor.hyperlane_jumps;
    reach.push(
      t("details.spawn.neighbour_jumps", { bounds: boundsText(jumps), n: Math.round(jumps.max) }),
    );
  }
  if (neighbor.distance !== null) {
    reach.push(t("details.spawn.neighbour_distance", { bounds: boundsText(neighbor.distance) }));
  }
  return [neighbor.initializer, ...reach].join(" · ");
}

/** The Per galaxy row: the most systems a galaxy makes from the initializer. */
export function perGalaxyText(max: number): string {
  return t("details.spawn.per_galaxy_text", { max: String(max) });
}

/** What the Per galaxy row says under it: systems on the map count towards the most. */
export function perGalaxyHint(max: number): string {
  return t(max === 1 ? "details.spawn.per_galaxy_hint_one" : "details.spawn.per_galaxy_hint_many");
}

/**
 * Whether the initializer states how many a galaxy holds, that it is pre-FTL or its name list, or
 * takes a value from an inline script or an `@variable`.
 */
export function hasStatedRows(spawn: SystemSpawn): boolean {
  return (
    spawn.max_instances !== null ||
    spawn.primitive_system ||
    spawn.namelist !== null ||
    spawn.inline_scripts.length > 0 ||
    spawn.variables.length > 0
  );
}

/** The Pre-FTL row's hint. */
export const PRIMITIVE_HINT: MessageKey = "details.spawn.primitive_hint";

/** A value an inline script or an `@variable` gives: its row's label, and what sets it. */
export interface ValueSource {
  label: string;
  via: "inline_script" | "variable";
  name: string;
}

const VALUE_LABELS: Record<string, MessageKey> = {
  size: "details.spawn.value_size",
  "size.min": "details.spawn.value_size_min",
  "size.max": "details.spawn.value_size_max",
  orbit_distance: "details.spawn.value_orbit_distance",
  orbit_angle: "details.spawn.value_orbit_angle",
  change_orbit: "details.spawn.value_change_orbit",
  class: "details.spawn.value_class",
  planet: "details.spawn.value_planet",
  moon: "details.spawn.value_moon",
  count: "details.spawn.value_count",
  entity: "details.spawn.value_entity",
  has_ring: "details.spawn.value_has_ring",
  spawn_chance: "details.spawn.value_spawn_chance",
  scaled_spawn_chance: "details.spawn.value_scaled_spawn_chance",
  usage_odds: "details.spawn.value_usage_odds",
  max_instances: "details.spawn.value_max_instances",
  neighbor_system: "details.spawn.value_neighbor_system",
  init_effect: SCRIPT_TITLE,
};

/** A key's label in a Set by row; on a moon `change_orbit` is its distance from its planet. */
function valueLabel(key: string, moon: boolean): string {
  if (key === "change_orbit" && moon) return t("details.spawn.value_moon_distance");
  const label = VALUE_LABELS[key];
  return label === undefined ? keyWords(key) : t(label);
}

/** The values an inline script or an `@variable` gives, each with what sets it. */
export function valueSources(
  spawn: Pick<SystemSpawn, "inline_scripts" | "variables">,
  moon = false,
): ValueSource[] {
  return [
    ...spawn.inline_scripts.flatMap((use) =>
      (use.keys.length === 0 ? ["other_values"] : use.keys).map((key): ValueSource => ({
        label: key === "other_values" ? t("details.spawn.value_other") : valueLabel(key, moon),
        via: "inline_script",
        name: use.script,
      })),
    ),
    ...spawn.variables.map((use): ValueSource => ({
      label: valueLabel(use.key, moon),
      via: "variable",
      name: use.variable,
    })),
  ];
}

/** The line under a list every body of which a shared script gives, and the line under a body's head. */
export const EVERY_BODY_FROM: MessageKey = "details.spawn.every_body_from";
export function bodyFrom(noun: BodyNoun): string {
  return t(NOUN_MESSAGES.fromScript[noun]);
}

/** What a shared script's card names. */
export function sharedScriptHint(script: string): string {
  return t("details.spawn.shared_script_hint", { script });
}

/** What a value the game files define once says in its card. */
export const SHARED_VALUE_HINT: MessageKey = "details.spawn.shared_value_hint";

/** Whether script text looks for a system one hyperlane away: a key that opens such a scope. */
export function looksForNeighbours(text: string): boolean {
  return scriptTokens(text).some((t) => t.kind === "key" && NEIGHBOUR_LOOKUP.test(t.text));
}

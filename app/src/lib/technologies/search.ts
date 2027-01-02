/**
 * The search of the technologies window. It reads names, what each technology unlocks and
 * improves, its key and its description, forgives a slip of the fingers, and knows what players
 * call things. What holds the words searched for always stands before what is only related.
 */
import type { TechnologyView } from "../../generated/TechnologyView";
import { IDEAS, IDLE_WORDS, LOOSE_WORDS } from "./ideas";
import { slips, stem, wordsOf } from "./words";

/** What of a technology a search found it by. */
export type FoundBy = "name" | "other_name" | "unlock" | "key" | "effect" | "category" | "text";

/** Why a technology is among the results, the nearest first. */
export type FoundAs = "match" | "related" | "close" | "described" | "nearest";

export interface Found {
  /** Its place in the catalogue. */
  at: number;
  as: FoundAs;
  by: FoundBy;
  /** The text it was found by. */
  text: string;
}

interface Field {
  by: FoundBy;
  text: string;
  /** Its words with a space between them. */
  line: string;
  /** How much a word found in it counts for. */
  weight: number;
}

interface Place {
  at: number;
  field: number;
}

export interface SearchIndex {
  fields: readonly (readonly Field[])[];
  /** Every word, with where it stands. */
  words: ReadonlyMap<string, readonly Place[]>;
}

const WEIGHTS: Record<FoundBy, number> = {
  name: 10,
  other_name: 9,
  key: 7.2,
  unlock: 7,
  effect: 4.5,
  category: 2.5,
  text: 1.6,
};

const wordSet = (words: string) => new Set(words.trim().split(/\s+/));
/** Words that say nothing of which technology is meant. */
const IDLE = wordSet(IDLE_WORDS);
/** Everyday words that count for half in an idea. */
const LOOSE = wordSet(LOOSE_WORDS);

const MORE = { prefix: 0.82, inside: 0.55, slip: 0.49, slips: 0.38 };
/** Below this a word was only nearly found. */
const SURE = 0.5;
/** How much of a search must be found, by weight, where no technology holds all of it. */
const ENOUGH = 0.45;
const CHINESE_OR_KOREAN = /\p{sc=Han}|\p{sc=Hiragana}|\p{sc=Katakana}|\p{sc=Hangul}/u;

/** The places of everything a search can find, made once for a catalogue. */
export function searchIndex(catalogue: readonly TechnologyView[]): SearchIndex {
  const words = new Map<string, Place[]>();
  const fields = catalogue.map((each, at) => {
    const field = (by: FoundBy, text: string): Field => ({
      by,
      text,
      line: wordsOf(text).join(" "),
      weight: WEIGHTS[by],
    });
    const all = [
      field("name", each.name),
      ...each.other_names.map((name) => field("other_name", name)),
      ...each.unlocks.map(({ name }) => field("unlock", name)),
      ...each.effects.map(({ name }) => field("effect", name)),
      field("category", each.category),
      field("key", each.key.replace(/^.*?tech_/, "").replace(/_/g, " ")),
      ...(each.description === null ? [] : [field("text", each.description)]),
    ];
    all.forEach(({ line, weight }, place) => {
      const held = line.split(" ").filter((word) => word !== "");
      const short = weight >= WEIGHTS.unlock && held.length > 1 && held.length < 4;
      for (const word of new Set(short ? [...held, held.join("")] : held)) {
        const places = words.get(word);
        if (places === undefined) words.set(word, [{ at, field: place }]);
        else places.push({ at, field: place });
      }
    });
    return all;
  });
  return { fields, words };
}

interface Hit {
  score: number;
  field: number;
  slipped: boolean;
}

/** The technologies with `word`, each where it counts most, and how telling the word is. */
function wordHits({ fields, words }: SearchIndex, word: string) {
  const hits = new Map<number, Hit>();
  const add = (places: readonly Place[], share: number) => {
    for (const { at, field } of places) {
      const score = share * fields[at][field].weight;
      const held = hits.get(at);
      if (held === undefined || held.score < score) {
        hits.set(at, { score, field, slipped: share < SURE });
      }
    }
  };
  const reachesIn = word.length > 3 || CHINESE_OR_KOREAN.test(word);
  let sure = false;
  for (const [held, places] of words) {
    const share =
      held === word
        ? 1
        : held.startsWith(word) && (word.length > 1 || reachesIn)
          ? MORE.prefix
          : reachesIn && held.includes(word)
            ? MORE.inside
            : 0;
    if (share === 0) continue;
    sure = true;
    add(places, share);
  }
  if (!sure && word.length > 3) {
    const most = word.length > 6 ? 2 : 1;
    for (const [held, places] of words) {
      if (held.length < 4) continue;
      const begun = held.length > word.length ? held.slice(0, word.length) : held;
      const off = Math.min(slips(word, held, most), slips(word, begun, most));
      if (off <= most) add(places, off <= 1 ? MORE.slip : MORE.slips);
    }
  }
  const telling = Math.log(1 + fields.length / (hits.size || fields.length));
  return { hits, telling };
}

interface Scored {
  at: number;
  score: number;
  field: number;
  /** Every word stands in it, in more than its category or description. */
  firm: boolean;
  /** Every word stands in it. */
  whole: boolean;
  /** How much of the search it holds, from 0 to 1. */
  share: number;
  slipped: boolean;
}

/** Every technology with words of `query`, best first. */
function scored(index: SearchIndex, query: string): Scored[] {
  const typed = wordsOf(query);
  const telling = typed.filter((word) => !IDLE.has(word));
  const sought = [...new Set(telling.length > 0 ? telling : typed)];
  if (sought.length === 0) return [];
  const per = sought.map((word) => wordHits(index, word));
  const total = per.reduce((sum, each) => sum + each.telling, 0) || 1;
  const lines = [typed.join(" "), sought.join(" ")];
  const out: Scored[] = [];
  for (const [at, fields] of index.fields.entries()) {
    const counts = new Map<number, number>();
    const count = (field: number, score: number) =>
      counts.set(field, (counts.get(field) ?? 0) + score);
    let found = 0;
    let share = 0;
    let score = 0;
    let slipped = false;
    let firm = true;
    for (const { hits, telling: weight } of per) {
      const hit = hits.get(at);
      if (hit === undefined) continue;
      found += 1;
      share += weight / total;
      score += hit.score * weight;
      slipped ||= hit.slipped;
      if (hit.slipped || fields[hit.field].weight < WEIGHTS.effect) firm = false;
      count(hit.field, hit.score * weight);
    }
    if (found === 0) continue;
    const named = fields.findIndex(
      ({ by, line }) => (by === "name" || by === "other_name") && lines.includes(line),
    );
    const unlocked = fields.findIndex(({ by, line }) => by === "unlock" && lines.includes(line));
    if (named >= 0) {
      score += 60 * total;
      count(named, 4e4);
    } else if (unlocked >= 0) {
      score += 40 * total;
      count(unlocked, 3e4);
    } else if (fields[0].line.startsWith(lines[1])) {
      score += 8 * total;
    }
    const phrase = (line: string) =>
      fields.findIndex((field) => field.weight >= WEIGHTS.effect && field.line.includes(line));
    if (typed.length > sought.length && phrase(lines[0]) >= 0) {
      score += 14 * total;
      count(phrase(lines[0]), 2e4);
    }
    if (sought.length > 1 && phrase(lines[1]) >= 0) {
      score += fields[phrase(lines[1])].weight * total;
      count(phrase(lines[1]), 1e4);
    }
    const whole = found === sought.length;
    const [field] = [...counts].reduce((best, each) => (each[1] > best[1] ? each : best));
    out.push({ at, score: score * share, field, firm: firm && whole, whole, share, slipped });
  }
  const whole = out.filter((each) => each.whole);
  return (whole.length > 0 ? whole : out.filter((each) => each.share >= ENOUGH)).sort(
    (a, b) => b.score - a.score || a.at - b.at,
  );
}

interface Idea {
  groups: string[][];
  names: string[];
}

const IDEA_LIST: readonly Idea[] = IDEAS.trim()
  .split("\n")
  .map((line) => {
    const [said, meant] = line.split(" => ");
    return {
      groups: said.split(" & ").map((group) => group.split(" ").map(stem)),
      names: meant.split(";").map((name) => name.trim()),
    };
  });

/** Whether `typed` is the idea's `word`, or a form or a slip of it. */
function says(typed: string, word: string): boolean {
  if (typed === word) return true;
  if (word.length > 3 && typed.startsWith(word) && typed.length - word.length < 4) return true;
  if (word.length > 2) {
    const doubled = word + word.slice(-1);
    if ([`${word}er`, `${word}est`, `${doubled}er`, `${doubled}est`].includes(typed)) return true;
  }
  return (
    word.length > 5 &&
    typed.length > 5 &&
    typed[0] === word[0] &&
    !IDLE.has(typed) &&
    slips(typed, word, 1) < 2
  );
}

/** How well `typed` says every group, each by a word of its own; -1 where it leaves one out. */
function said(groups: readonly string[][], typed: readonly string[], used: readonly number[] = []) {
  if (used.length === groups.length) return 0;
  const group = groups[used.length];
  let best = -1;
  for (const [i, word] of typed.entries()) {
    if (used.includes(i) || !group.some((each) => says(word, each))) continue;
    const rest: number = said(groups, typed, [...used, i]);
    if (rest >= 0) best = Math.max(best, rest + (LOOSE.has(word) ? 0.5 : 1));
  }
  return best;
}

/** What the ideas that `query` says are after, best first. */
function related(index: SearchIndex, query: string): Scored[] {
  const typed = wordsOf(query);
  const ideas = IDEA_LIST.map(({ groups, names }) => ({ fit: said(groups, typed), names }))
    .filter(({ fit }) => fit > 0)
    .sort((a, b) => b.fit - a.fit)
    .slice(0, 3);
  const best = new Map<number, Scored>();
  ideas.forEach(({ fit, names }, idea) =>
    names.forEach((name, place) =>
      scored(index, name)
        .filter((each) => each.firm)
        .slice(0, place < 2 ? 3 : 2)
        .forEach((each, rank) => {
          const score = 100 * fit - idea * 12 - place * 6 - rank * 9;
          if ((best.get(each.at)?.score ?? -Infinity) < score)
            best.set(each.at, { ...each, score });
        }),
    ),
  );
  return [...best.values()].sort((a, b) => b.score - a.score);
}

/** How many of the nearest a search that finds nothing else shows. */
const NEAREST = 6;

/**
 * The technologies `query` finds, each once: first those with its words, then what it is likely
 * after, then those a slip away, then those whose description alone has them. Where there are none
 * of these, the few that hold most of it.
 */
export function search(index: SearchIndex, query: string): Found[] {
  const seen = new Set<number>();
  const found: Found[] = [];
  const put = (each: readonly Scored[], as: FoundAs) => {
    for (const { at, field } of each) {
      if (seen.has(at)) continue;
      seen.add(at);
      const { by, text } = index.fields[at][field];
      found.push({ at, as, by, text });
    }
  };
  const all = scored(index, query);
  const part = all.length > 0 && !all.some((each) => each.whole);
  put(
    all.filter((each) => each.firm),
    "match",
  );
  put(related(index, query), "related");
  if (!part) {
    put(
      all.filter((each) => each.slipped),
      "close",
    );
  }
  if (!part) put(all, "described");
  else if (found.length === 0) put(all.slice(0, NEAREST), "nearest");
  return found;
}

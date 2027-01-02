/** The parts of an empire the search finds by what they are called. */
import { t, type MessageKey } from "../i18n";
import { searchText } from "../text";

export type SearchedPart = "technologies" | "leaders" | "relics";

/** Each part's name, and the English words that find it in every language. */
export const SEARCHED_PARTS: Record<SearchedPart, { name: MessageKey; words: string[] }> = {
  technologies: {
    name: "browser.search.part_technologies",
    words: ["technologies", "technology", "research"],
  },
  leaders: { name: "entity.leaders.heading", words: ["leaders"] },
  relics: { name: "entity.relics.title", words: ["relics"] },
};

/** How many empires a part's name alone lists; naming an empire finds any other. */
const EMPIRES_LISTED = 5;
/** How much of a word finds a part, so a shorter search is left to the systems. */
const MIN_SEARCH = 4;

/** One way to a part of an empire. */
export interface PartHit {
  part: SearchedPart;
  country: number;
  /** What the empire is called. */
  empire: string;
}

/** The part a typed word names, and null for a word that names none. */
function partOf(word: string): SearchedPart | null {
  const parts = Object.keys(SEARCHED_PARTS) as SearchedPart[];
  const names = (part: SearchedPart) => {
    const { name, words } = SEARCHED_PARTS[part];
    return [searchText(t(name)), ...words];
  };
  return (
    parts.find((part) =>
      names(part).some(
        (name) => name === word || (word.length >= MIN_SEARCH && name.startsWith(word)),
      ),
    ) ?? null
  );
}

/** Whether `text` names a part, alone or beside an empire's name. */
export function searchesPart(text: string): boolean {
  return searchText(text)
    .split(/\s+/)
    .some((word) => partOf(word) !== null);
}

/**
 * The ways to the part `text` names, for the empires whose name has the rest of its words, or for
 * the first few of `empires` when it names no empire.
 */
export function partHits(
  text: string,
  empires: readonly { id: number; name: string }[],
): PartHit[] {
  const words = searchText(text).trim().split(/\s+/);
  const at = words.findIndex((word) => partOf(word) !== null);
  const part = at < 0 ? null : partOf(words[at]);
  if (part === null) return [];
  const rest = words.filter((_, i) => i !== at);
  return empires
    .filter(({ name }) => rest.every((word) => searchText(name).includes(word)))
    .slice(0, EMPIRES_LISTED)
    .map(({ id, name }) => ({ part, country: id, empire: name }));
}

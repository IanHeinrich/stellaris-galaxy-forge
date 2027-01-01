import type { RelicsView } from "../../generated/RelicsView";
import type { RelicView } from "../../generated/RelicView";
import { byLabel, searchText } from "../details/picker";
import { keyWords } from "../text";

type Definitions = ReadonlyMap<string, RelicView>;

/** What a relic is called where the game data lacks it: its key made readable. */
export function relicLabel(key: string): string {
  return keyWords(key.replace(/^r_/, ""));
}

/** One line of what a relic does, with its amount apart from what it changes where it starts or ends with one. */
export interface RelicEffect {
  name: string;
  amount: string | null;
}

/** What having `relic` does for the empire of `view`, a line each. */
export function relicEffects(view: RelicsView, relic: string): RelicEffect[] {
  const lines = view.effects.find((each) => each.relic === relic)?.lines ?? [];
  return lines.map((line) => {
    const first = /^([+\-−]\d\S*) (.+)$/.exec(line);
    if (first !== null) return { name: first[2], amount: first[1] };
    const last = /^(.+): ([+\-−]\d\S*)$/.exec(line);
    if (last !== null) return { name: last[1], amount: last[2] };
    return { name: line, amount: null };
  });
}

/** A relic as the window on an empire's relics shows it. */
export interface RelicTile {
  key: string;
  label: string;
  /** What the game data says of it; `null` where that lacks it. */
  def: RelicView | null;
  /** The empire has it. */
  held: boolean;
  /** The other empires that have it, by id. */
  holders: { country: number; name: string }[];
  usual: boolean;
  search: string;
}

function tile(
  view: RelicsView,
  key: string,
  def: RelicView | null,
  empireName: (country: number) => string,
): RelicTile {
  const label = def?.name ?? relicLabel(key);
  const holders = view.elsewhere
    .filter(({ relics }) => relics.includes(key))
    .map(({ country }) => ({ country, name: empireName(country) }));
  return {
    key,
    label,
    def,
    held: view.held.includes(key),
    holders,
    usual: def === null || def.source === null,
    search: searchText([label, key, def?.source ?? ""]),
  };
}

/** The relics the empire has, in the order it got them. */
export function heldRelics(
  view: RelicsView,
  defs: Definitions,
  empireName: (country: number) => string,
): RelicTile[] {
  return view.held.map((key) => tile(view, key, defs.get(key) ?? null, empireName));
}

/** Every relic of the game data once, by name, which a search finds by the empires that have it too. */
export function everyRelic(
  view: RelicsView,
  defs: Definitions,
  empireName: (country: number) => string,
): RelicTile[] {
  return byLabel([...defs.values()].map((def) => tile(view, def.key, def, empireName))).map(
    (each) => ({
      ...each,
      search: searchText([each.search, ...each.holders.map(({ name }) => name)]),
    }),
  );
}

/** The relics `query` leaves. */
export function matchingRelics(relics: readonly RelicTile[], query: string): RelicTile[] {
  const words = searchText(query.trim());
  return relics.filter(({ search }) => search.includes(words));
}

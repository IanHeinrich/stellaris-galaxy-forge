import { create } from "zustand";
import * as ipc from "../../api/ipc";
import type { Arrangement } from "../../generated/Arrangement";
import type { PlacedSystem } from "../../generated/PlacedSystem";
import type { StarClassView } from "../../generated/StarClassView";
import type { StarType } from "../../generated/StarType";
import type { SystemPick } from "../../generated/SystemPick";
import { builderSlots, ordinaryStars, starsTouch } from "../../lib/arrangements";
import { detailNameKeys } from "../../lib/details/labels";
import type { Pt } from "../../lib/geometry/pt";
import { arrangementOf, arrangementsOf, fitSlots } from "../../lib/multiStar";
import { newSeed } from "../../lib/random";
import { valueOf } from "../../lib/read";
import { bodyScalesOf, hasGameData, loadedNow, useGameDataStore } from "../gameDataStore";
import { useGeneratorStore } from "../gameData/generatorStore";
import { PREF_KEYS } from "../app/prefKeys";
import { isBoolean, prefField } from "../app/prefs";
import { latest } from "../reads";
import { useAddSystemStore } from "./addSystemStore";
import { addBuiltSystemAt } from "../editor/systemAddEdits";
import { restedRoll } from "./restedRoll";

/** The arrangement and stars the builder was left with. */
interface LastBuilt {
  layout: string;
  stars: string[];
}

function isLastBuilt(value: unknown): value is LastBuilt {
  if (typeof value !== "object" || value === null) return false;
  const { layout, stars } = value as Partial<LastBuilt>;
  return (
    typeof layout === "string" && Array.isArray(stars) && stars.every((s) => typeof s === "string")
  );
}

const LAST = prefField<LastBuilt | null>(
  PREF_KEYS.starBuilderLast,
  null,
  (value): value is LastBuilt | null => value === null || isLastBuilt(value),
);
const NO_PLANETS = prefField(PREF_KEYS.starBuilderNoPlanets, false, isBoolean);

/** How many seeds are tried for a system whose stars don't overlap, as the game's own can. */
const TRIES = 8;

/** The system the builder would add, as it would stand once added. */
export interface ShownBuild {
  /** What it was rolled from. */
  key: string;
  seed: number;
  gameData: string;
  system: PlacedSystem;
}

/** The builder: a binary or trinary of the player's own stars, placed at a right-clicked point. */
export interface StarBuilderState {
  /** Where the system goes; null while the builder is closed. */
  point: Pt | null;
  /** The arrangement chosen; the first one offered while none is, or it is gone. Remembered. */
  layout: string | null;
  /**
   * The stars chosen, in slot order, with any past the arrangement's slots kept so a trio's third
   * star comes back after a pair; `builtStars` fits them to the arrangement. Remembered.
   */
  stars: string[];
  /**
   * The class the player chose for the galaxy map, or null for the automatic one, as
   * `chosenClass` gives it where the game data no longer has the one chosen.
   */
  starClass: string | null;
  /** Whether the stars are added alone, with no planets, moons or belts; remembered. */
  noPlanets: boolean;
  /** What the shown system is rolled from, and the placed one: a new one on opening and on Shuffle. */
  seed: number;
  /** The system last rolled, which stays until the next one is here. */
  shown: ShownBuild | null;
  /** Why the system chosen can't be made, as rolled from `seed`. */
  failed: string | null;

  openAt(at: Pt): void;
  close(): void;
  /** The game data changed: an open builder keeps its choices, and closes where there is none left. */
  noteGameData(): void;
  setLayout(layout: string): void;
  /** Shows the first arrangement of `count` stars, unless the one chosen has as many. */
  setCount(count: number): void;
  /** Puts `star` in slot `index`. */
  setStar(index: number, star: string): void;
  /** Fills the slots with `stars` in order, as a chip of the game's own sets does. */
  fillStars(stars: readonly string[]): void;
  setStarClass(starClass: string | null): void;
  setNoPlanets(noPlanets: boolean): void;
  /** Rolls the system again from a new seed. */
  shuffle(): void;
  /**
   * Adds the system at the point as it is shown, and closes; false when nothing was added. With its
   * roll still on the way, it is added once that is shown, unless the player changes a choice or
   * closes the builder first.
   */
  place(): Promise<boolean>;
}

/** The builder's arrangement and slots, fitted to what the install offers. */
export interface BuiltView {
  arrangement: Arrangement | null;
  slots: string[];
}

/** The star slots a system's page always shows, so its rows are as tall for a pair as for a trio. */
const SHOWN_SLOTS = 3;

/**
 * The star a pair's unused third slot shows: the third star `stars` still holds, else the first
 * star's type, as a trio would start with. Null for a trio, which has no unused slot.
 */
export function spareStar(
  stars: readonly string[],
  count: number,
  starTypes: readonly StarType[] | null,
): string | null {
  return count >= SHOWN_SLOTS ? null : fitSlots(stars, SHOWN_SLOTS, starTypes)[SHOWN_SLOTS - 1];
}

/** The arrangement `layout` names, or the first offered, and `stars` fitted to its slots. */
export function builtStars(
  layout: string | null,
  stars: readonly string[],
  arrangements: readonly Arrangement[] | null,
  starTypes: readonly StarType[] | null,
  starClasses: ReadonlyMap<string, StarClassView>,
): BuiltView {
  const offered = arrangements ?? [];
  const arrangement =
    (layout === null ? null : arrangementOf(offered, layout)) ?? offered[0] ?? null;
  if (arrangement === null) return { arrangement, slots: [...stars] };
  const ordinary = ordinaryStars(starTypes ?? [], starClasses);
  return { arrangement, slots: builderSlots(stars, arrangement.stars, starTypes, ordinary) };
}

/** The class chosen for the galaxy map, or null for the automatic one, as for one that is gone. */
export function chosenClass(
  starClass: string | null,
  starClasses: ReadonlyMap<string, unknown>,
): string | null {
  return starClass !== null && starClasses.has(starClass) ? starClass : null;
}

type BuiltPick = Extract<SystemPick, { kind: "built" }>;

/** What `state` asks for as the generator's lists stand now, or null before they are read. */
function pickOf(state: StarBuilderState): BuiltPick | null {
  const { arrangements, starTypes, starClasses } = useGameDataStore.getState();
  const { arrangement, slots } = builtStars(
    state.layout,
    state.stars,
    valueOf(arrangements),
    valueOf(starTypes),
    starClasses,
  );
  if (arrangement === null || slots.length !== arrangement.stars) return null;
  return {
    kind: "built",
    layout: arrangement.layout,
    stars: slots,
    star_class: chosenClass(state.starClass, starClasses),
    planets: !state.noPlanets,
  };
}

/** The system shown, where it is the one asked for now and not the last one asked for. */
export function builtNow(state: StarBuilderState): ShownBuild | null {
  const { shown, seed } = state;
  if (shown === null || shown.seed !== seed || shown.gameData !== loadedNow()) return null;
  return shown.key === JSON.stringify(pickOf(state)) ? shown : null;
}

export const useStarBuilderStore = create<StarBuilderState>((set, get) => {
  const rolls = restedRoll(roll);
  const wanted = latest();
  /** The opening of the builder whose system is being added. */
  let adding: Pt | null = null;
  /** Stops following the lists an open builder is built from. */
  let unfollow: (() => void) | null = null;

  /** The builder's arrangement and slots as the generator's lists stand now. */
  function viewNow(layout = get().layout, stars: readonly string[] = get().stars): BuiltView {
    const { arrangements, starTypes, starClasses } = useGameDataStore.getState();
    return builtStars(layout, stars, valueOf(arrangements), valueOf(starTypes), starClasses);
  }

  /** Rolls what is chosen now, once it has rested. */
  function rest() {
    if (get().point === null) return;
    wanted.next();
    set({ failed: null });
    rolls.rest();
  }

  /**
   * Rolls what is chosen at the point. A pair can be rolled one over the other, as in the game, so
   * such a roll is passed over for another seed's, which is then the one placed.
   */
  async function roll(asked: () => boolean) {
    const { point } = get();
    const pick = pickOf(get());
    if (point === null || pick === null) return;
    const gameData = loadedNow();
    let { seed } = get();
    try {
      for (let left = TRIES - 1; ; left--) {
        const placing = { kind: "system", pick } as const;
        const [system] = await ipc.showNewSystems(seed, point.x, point.y, placing, false);
        if (!asked()) return;
        const data = useGameDataStore.getState();
        if (left > 0 && starsTouch(system, data.planetClasses, bodyScalesOf(data))) {
          seed = newSeed();
          continue;
        }
        set({ seed, shown: { key: JSON.stringify(pick), seed, gameData, system }, failed: null });
        const { node, details } = system;
        const named = node.name.literal ? [] : [node.name.key];
        void data.fetchNames([...named, ...detailNameKeys(details)]);
        return;
      }
    } catch (e) {
      if (asked()) set({ shown: null, failed: ipc.errorMessage(e) });
    }
  }

  /**
   * Keeps `layout` and `stars`, with the stars held past its slots, remembers them, asks how the
   * slots are filed and rolls them.
   */
  function choose(layout: string | null, stars: readonly string[]) {
    const { arrangement, slots } = viewNow(layout, stars);
    const kept = arrangement === null ? slots : [...slots, ...get().stars.slice(slots.length)];
    set({ layout: arrangement?.layout ?? layout, stars: kept });
    if (arrangement !== null) LAST.save({ layout: arrangement.layout, stars: kept });
    useGeneratorStore.getState().fileStars(slots);
    rest();
  }

  const last = LAST.read();
  return {
    point: null,
    layout: last?.layout ?? null,
    stars: last?.stars ?? [],
    starClass: null,
    noPlanets: NO_PLANETS.read(),
    seed: 0,
    shown: null,
    failed: null,

    openAt({ x, y }) {
      set({ point: { x, y }, starClass: null, seed: newSeed(), shown: null });
      unfollow?.();
      unfollow = useGameDataStore.subscribe((now, before) => {
        const read =
          now.arrangements !== before.arrangements ||
          now.starTypes !== before.starTypes ||
          now.starClasses !== before.starClasses;
        if (read && builtNow(get()) === null) rest();
      });
      rest();
    },

    close() {
      unfollow?.();
      unfollow = null;
      rolls.drop();
      wanted.next();
      set({ point: null, shown: null, failed: null });
    },

    noteGameData() {
      if (get().point === null) return;
      if (hasGameData(useGameDataStore.getState())) rest();
      else get().close();
    },

    setLayout(layout) {
      choose(layout, get().stars);
    },

    setCount(count) {
      if (viewNow().arrangement?.stars === count) return;
      const [first] = arrangementsOf(
        valueOf(useGameDataStore.getState().arrangements) ?? [],
        count,
      );
      if (first !== undefined) choose(first.layout, get().stars);
    },

    setStar(index, star) {
      const slots = [...viewNow().slots];
      if (index < 0 || index >= slots.length) return;
      slots[index] = star;
      choose(get().layout, slots);
    },

    fillStars(stars) {
      const { slots } = viewNow();
      choose(
        get().layout,
        slots.map((star, i) => stars[i] ?? star),
      );
    },

    setStarClass(starClass) {
      set({ starClass });
      rest();
    },

    setNoPlanets(noPlanets) {
      set({ noPlanets });
      NO_PLANETS.save(noPlanets);
      rest();
    },

    shuffle() {
      set({ seed: newSeed() });
      rest();
      void rolls.now();
    },

    async place() {
      const { point, failed } = get();
      if (point === null || failed !== null || adding === point) return false;
      const want = wanted.next();
      if (builtNow(get()) === null) await rolls.land();
      const pick = pickOf(get());
      const shown = builtNow(get());
      if (!wanted.is(want) || pick === null || shown === null) return false;
      const { layout, stars, star_class: starClass, planets } = pick;
      const { join } = useAddSystemStore.getState();
      adding = point;
      try {
        const built = { layout, stars, starClass, planets };
        if (!(await addBuiltSystemAt(shown.seed, point.x, point.y, built, join))) return false;
      } finally {
        adding = null;
      }
      if (get().point === point) get().close();
      return true;
    },
  };
});

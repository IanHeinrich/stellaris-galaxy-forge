import { create } from "zustand";
import type { Arrangement } from "../../generated/Arrangement";
import type { StarType } from "../../generated/StarType";
import type { Pt } from "../../lib/geometry/pt";
import { arrangementOf, fitSlots } from "../../lib/multiStar";
import { valueOf } from "../../lib/read";
import { hasGameData, useGameDataStore } from "../gameDataStore";
import { useGeneratorStore } from "../gameData/generatorStore";
import { PREF_KEYS } from "../app/prefKeys";
import { isBoolean, prefField } from "../app/prefs";
import { placePoint, type PlacePoint } from "./placePoint";
import { useSpecialPickerStore } from "./specialPickerStore";
import { addBuiltSystemAt } from "../editor/systemAddEdits";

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

/** The builder: a binary or trinary of the player's own stars, placed beside a right-clicked point. */
export interface StarBuilderState {
  /** Where the system goes; null while the builder is closed. */
  point: PlacePoint | null;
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

  openAt(at: Pt, anchor: Pt, perUnit?: Pt): void;
  close(): void;
  /** The game data changed: an open builder keeps its choices, and closes where there is none left. */
  noteGameData(): void;
  setLayout(layout: string): void;
  /** Puts `star` in slot `index`. */
  setStar(index: number, star: string): void;
  /** Fills the slots with `stars` in order, as a chip of the game's own sets does. */
  fillStars(stars: readonly string[]): void;
  setStarClass(starClass: string | null): void;
  setNoPlanets(noPlanets: boolean): void;
  /** Adds the system at the point and closes; false when nothing was added. */
  place(): Promise<boolean>;
}

/** The builder's arrangement and slots, fitted to what the install offers. */
export interface BuiltView {
  arrangement: Arrangement | null;
  slots: string[];
  /** The star the unused last slot of a pair shows, greyed; null where every slot is in use. */
  spare: string | null;
}

/** The slots the builder always shows, so its panel is as tall for a pair as for a trio. */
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
): BuiltView {
  const offered = arrangements ?? [];
  const arrangement =
    (layout === null ? null : arrangementOf(offered, layout)) ?? offered[0] ?? null;
  if (arrangement === null) return { arrangement, slots: [...stars], spare: null };
  return {
    arrangement,
    slots: fitSlots(stars, arrangement.stars, starTypes),
    spare: spareStar(stars, arrangement.stars, starTypes),
  };
}

/** The class chosen for the galaxy map, or null for the automatic one, as for one that is gone. */
export function chosenClass(
  starClass: string | null,
  starClasses: ReadonlyMap<string, unknown>,
): string | null {
  return starClass !== null && starClasses.has(starClass) ? starClass : null;
}

export const useStarBuilderStore = create<StarBuilderState>((set, get) => {
  /** The builder's arrangement and slots as the generator's lists stand now. */
  function viewNow(layout = get().layout, stars: readonly string[] = get().stars): BuiltView {
    const { arrangements, starTypes } = useGameDataStore.getState();
    return builtStars(layout, stars, valueOf(arrangements), valueOf(starTypes));
  }

  /**
   * Keeps `layout` and `stars`, with the stars held past its slots, remembers them and asks how
   * the slots are filed.
   */
  function choose(layout: string | null, stars: readonly string[]) {
    const { arrangement, slots } = viewNow(layout, stars);
    const kept = arrangement === null ? slots : [...slots, ...get().stars.slice(slots.length)];
    set({ layout: arrangement?.layout ?? layout, stars: kept });
    if (arrangement !== null) LAST.save({ layout: arrangement.layout, stars: kept });
    useGeneratorStore.getState().fileStars(slots);
  }

  const last = LAST.read();
  return {
    point: null,
    layout: last?.layout ?? null,
    stars: last?.stars ?? [],
    starClass: null,
    noPlanets: NO_PLANETS.read(),

    openAt(at, anchor, perUnit) {
      set({ point: placePoint(at, anchor, perUnit), starClass: null });
    },

    close() {
      set({ point: null });
    },

    noteGameData() {
      if (get().point !== null && !hasGameData(useGameDataStore.getState())) get().close();
    },

    setLayout(layout) {
      choose(layout, get().stars);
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
    },

    setNoPlanets(noPlanets) {
      set({ noPlanets });
      NO_PLANETS.save(noPlanets);
    },

    async place() {
      const { point, noPlanets } = get();
      const starClass = chosenClass(get().starClass, useGameDataStore.getState().starClasses);
      const { arrangement, slots } = viewNow();
      if (point === null || arrangement === null || slots.length !== arrangement.stars) {
        return false;
      }
      const join = useSpecialPickerStore.getState().join;
      const added = await addBuiltSystemAt(
        point.at.x,
        point.at.y,
        { layout: arrangement.layout, stars: slots, starClass, planets: !noPlanets },
        join,
      );
      if (!added) return false;
      get().close();
      return true;
    },
  };
});

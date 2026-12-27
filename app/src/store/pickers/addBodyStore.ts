import { create } from "zustand";
import type { BodyAsk } from "../../api/bodies";
import * as ipc from "../../api/ipc";
import type { BodyClassPick } from "../../generated/BodyClassPick";
import type { OrbitPlacement } from "../../generated/OrbitPlacement";
import type { PlacedBody } from "../../generated/PlacedBody";
import type { PlanetSummary } from "../../generated/PlanetSummary";
import type { SystemDetails } from "../../generated/SystemDetails";
import { moonHosts } from "../../lib/addBody";
import { RANDOM_ROW } from "../../lib/addBodyRows";
import { notedRecent } from "../../lib/browsePicks";
import { detailNameKeys } from "../../lib/details/labels";
import { nextMoonRing, nextStarRing } from "../../lib/details/orbitReach";
import type { PlanetLook } from "../../lib/details/picker";
import { newSeed } from "../../lib/random";
import { valueOf } from "../../lib/read";
import { PREF_KEYS } from "../app/prefKeys";
import { isStringArray, prefField } from "../app/prefs";
import { addBody } from "../bodies/bodyEdits";
import { useDetailsStore } from "../detailsStore";
import { systemGeometry } from "../galaxy/systemGeometry";
import { useGalaxyStore } from "../galaxyStore";
import { hasGameData, loadedNow, useGameDataStore } from "../gameDataStore";
import { latest } from "../reads";
import { restedRoll } from "./restedRoll";

/** The model and the landscape chosen for a new body; null for a random model and the class's own landscape. */
export type ChosenLook = Pick<PlanetLook, "model" | "landscape">;

const RANDOM_LOOK: ChosenLook = Object.freeze({ model: null, landscape: null });

/** The system as it would stand with the body `ask` adds. */
export interface ShownBody {
  ask: BodyAsk;
  /** What else it was rolled from. */
  gameData: string;
  details: SystemDetails | undefined;
  placed: PlacedBody;
}

/** The window that adds a planet or a moon, whose `highlighted` is a class or `RANDOM_ROW`. */
export interface AddBodyState {
  /** The system it goes into; null while the window is closed. */
  system: number | null;
  /** Where a planet goes about the star. */
  spot: OrbitPlacement;
  /** The planet a moon goes round; null for a planet. */
  around: number | null;
  /** Where it goes about what it orbits. */
  at: OrbitPlacement;
  query: string;
  /** The group being listed, null for all of them. */
  group: string | null;
  highlighted: string;
  /** The classes last added, the newest first; remembered. */
  recent: string[];
  /** The size asked for, taken to the nearest its class comes in; null for a random one. */
  size: number | null;
  /** Whether it has a ring; null for the class's chance of one. */
  ring: boolean | null;
  look: ChosenLook;
  /** What the "Choose a look" page has chosen, which the body is shown with; null while it is closed. */
  draft: ChosenLook | null;
  /** What the shown body is rolled from, and the placed one: a new one on opening and on Shuffle. */
  seed: number;
  /** The body last rolled, which stays until the next one is here. */
  shown: ShownBody | null;
  /** Why the highlighted row can't be added. */
  failed: string | null;

  /**
   * Opens the window for system `system`: for a moon of `around`, or for a planet at `at` about the
   * star, or on the next free orbit where none is given.
   */
  openAt(system: number, where?: { at?: OrbitPlacement; around?: number }): void;
  close(): void;
  setQuery(query: string): void;
  setGroup(group: string | null): void;
  /** Takes the row `key`, with a random look: a model or a landscape is chosen for one class. */
  highlight(key: string | null): void;
  /** Puts it round the planet `around`, or the star for null. */
  setAround(around: number | null): void;
  setSize(size: number): void;
  setRing(ring: boolean): void;
  openLook(): void;
  setDraft(part: Partial<ChosenLook>): void;
  /** Closes the "Choose a look" page, keeping what it chose or dropping it. */
  closeLook(keep: boolean): void;
  /** Rolls it again from a new seed. */
  shuffle(): void;
  /** Its system was edited: rolls it again in the system as it is now, and closes where that is gone. */
  noteSystem(): void;
  /** The game data changed: an open window rolls it again, and closes where there is none left. */
  noteGameData(): void;
  /** Notes `key` as the class last added. */
  noteRecent(key: string): void;
  /**
   * Adds the body as it is shown, and closes; false when nothing was added. With its roll still on
   * the way, it is added once that is shown, unless the player asks for another first.
   */
  place(): Promise<boolean>;
}

const RECENT = prefField(PREF_KEYS.addBodyRecent, [], isStringArray);
const NO_SPOT: OrbitPlacement = Object.freeze({ radius: 0, angle: 0 });

const detailsOf = (system: number) => useDetailsStore.getState().details.get(system);

/** `size` as near as `pick` comes to it. */
export function sizeWithin({ min_size, max_size }: BodyClassPick, size: number): number {
  return Math.min(Math.max(Math.round(size), min_size), max_size);
}

/** Whether a body of `planetClass` round `around` can have a ring: a planet, but not an asteroid. */
export function takesRing(planetClass: string, around: number | null): boolean {
  const view = useGameDataStore.getState().planetClasses.get(planetClass);
  return around === null && view?.asteroid !== true;
}

/** What `state` asks for; null while the window is closed. */
function askOf(state: AddBodyState): BodyAsk | null {
  const { system, around, at, highlighted, size, ring, seed } = state;
  const look = state.draft ?? state.look;
  if (system === null) return null;
  const { addedMoonClasses, addedPlanetClasses } = useGameDataStore.getState();
  const picks = valueOf(around === null ? addedPlanetClasses : addedMoonClasses);
  const pick = picks?.find((p) => p.key === highlighted);
  const random = highlighted === RANDOM_ROW;
  return {
    system,
    parent: around,
    class: random ? null : highlighted,
    size: size === null || pick === undefined ? null : sizeWithin(pick, size),
    radius: at.radius,
    angle: at.angle,
    seed,
    look: { ...look, ring: random || !takesRing(highlighted, around) ? null : ring },
  };
}

/** The body shown, where it is the one asked for now and not the last one asked for. */
export function shownNow(state: AddBodyState): ShownBody | null {
  const { shown, system } = state;
  return shown !== null &&
    system !== null &&
    JSON.stringify(shown.ask) === JSON.stringify(askOf(state)) &&
    shown.gameData === loadedNow() &&
    shown.details === detailsOf(system)
    ? shown
    : null;
}

/** The body itself among those of the system it is shown in. */
export function shownPlanet({ placed }: ShownBody): PlanetSummary | undefined {
  return placed.system.details.planets.find((planet) => planet.id === placed.body);
}

export const useAddBodyStore = create<AddBodyState>((set, get) => {
  const rolls = restedRoll(roll);
  const wanted = latest();
  /** The opening of the window whose body is being added. */
  let adding: OrbitPlacement | null = null;

  /** Takes `choice` as what to roll, once it has rested. */
  function rest(choice: Partial<AddBodyState>) {
    rolls.drop();
    wanted.next();
    set({ ...choice, failed: null });
    if (get().system !== null) rolls.rest();
  }

  async function roll(asked: () => boolean) {
    const ask = askOf(get());
    if (ask === null) return;
    const gameData = loadedNow();
    const details = detailsOf(ask.system);
    try {
      const placed = await ipc.showNewBody(ask);
      if (!asked()) return;
      set({ shown: { ask, gameData, details, placed }, failed: null });
      void useGameDataStore.getState().fetchNames(detailNameKeys(placed.system.details));
    } catch (e) {
      if (!asked()) return;
      set({ shown: null, failed: ipc.errorMessage(e) });
    }
  }

  /** Where a new body goes about `around` in system `system`, or about the star at `spot`. */
  const placeAbout = (system: number, around: number | null, spot: OrbitPlacement) =>
    around === null
      ? spot
      : { radius: nextMoonRing(systemGeometry(system).frame, around), angle: 0 };

  return {
    system: null,
    spot: NO_SPOT,
    around: null,
    at: NO_SPOT,
    query: "",
    group: null,
    highlighted: RANDOM_ROW,
    recent: RECENT.read(),
    size: null,
    ring: null,
    look: RANDOM_LOOK,
    draft: null,
    seed: 0,
    shown: null,
    failed: null,

    openAt(system, where = {}) {
      const around = where.around ?? null;
      const { frame } = systemGeometry(system);
      const spot = { ...(where.at ?? { radius: nextStarRing(frame, null), angle: 0 }) };
      rest({
        system,
        spot,
        around,
        at: placeAbout(system, around, spot),
        query: "",
        group: null,
        highlighted: RANDOM_ROW,
        size: null,
        ring: null,
        look: RANDOM_LOOK,
        draft: null,
        seed: newSeed(),
        shown: null,
      });
    },

    close() {
      rolls.drop();
      wanted.next();
      set({ system: null, draft: null, shown: null, failed: null });
    },

    setQuery: (query) => set({ query }),
    setGroup: (group) => set({ group }),

    highlight(key) {
      if (key === null || key === get().highlighted) return;
      rest({ highlighted: key, look: RANDOM_LOOK });
    },

    setAround(around) {
      const { system, spot, highlighted } = get();
      if (system === null || around === get().around) return;
      const { addedMoonClasses, addedPlanetClasses } = useGameDataStore.getState();
      const picks = valueOf(around === null ? addedPlanetClasses : addedMoonClasses);
      const kept =
        highlighted === RANDOM_ROW || picks?.some((p) => p.key === highlighted) !== false;
      rest({
        around,
        at: placeAbout(system, around, spot),
        ...(kept ? {} : { highlighted: RANDOM_ROW, look: RANDOM_LOOK }),
      });
    },

    setSize: (size) => rest({ size }),
    setRing: (ring) => rest({ ring }),

    openLook: () => set({ draft: get().look }),
    setDraft(part) {
      const { draft } = get();
      if (draft !== null) rest({ draft: { ...draft, ...part } });
    },
    closeLook(keep) {
      const { draft, look } = get();
      if (draft !== null) rest({ look: keep ? draft : look, draft: null });
    },

    shuffle() {
      rest({ seed: newSeed() });
      void rolls.now();
    },

    noteSystem() {
      const { system, around, spot, shown, close } = get();
      if (system === null) return;
      if (!useGalaxyStore.getState().systems.has(system)) {
        close();
        return;
      }
      const details = detailsOf(system);
      if (details === undefined || shown?.details === details) return;
      const hosts = moonHosts(details.planets, useGameDataStore.getState());
      if (around !== null && !hosts.some((host) => host.id === around)) get().setAround(null);
      else rest({ at: placeAbout(system, around, spot) });
    },

    noteGameData() {
      if (get().system === null) return;
      if (hasGameData(useGameDataStore.getState())) rest({});
      else get().close();
    },

    noteRecent(key) {
      const recent = notedRecent(get().recent, key);
      set({ recent });
      RECENT.save(recent);
    },

    async place() {
      const { system, spot, failed } = get();
      if (system === null || failed !== null || adding === spot) return false;
      const want = wanted.next();
      if (shownNow(get()) === null) await rolls.land();
      const shown = shownNow(get());
      if (!wanted.is(want) || shown === null) return false;
      adding = spot;
      try {
        if (!(await addBody(shown.ask))) return false;
      } finally {
        adding = null;
      }
      if (shown.ask.class !== null) get().noteRecent(shown.ask.class);
      if (get().spot === spot) get().close();
      return true;
    },
  };
});

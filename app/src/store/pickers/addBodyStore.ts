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
import { hasRingCheckbox } from "../../lib/details/ring";
import { nextMoonPlace, nextStarRing } from "../../lib/details/orbitReach";
import type { PlanetLook } from "../../lib/details/picker";
import { newSeed } from "../../lib/random";
import { valueOf } from "../../lib/read";
import { PREF_KEYS } from "../app/prefKeys";
import { isStringArray, prefField } from "../app/prefs";
import { addBody } from "../bodies/bodyEdits";
import { useDetailsStore } from "../detailsStore";
import { systemGeometry } from "../galaxy/systemGeometry";
import { useGalaxyStore } from "../galaxyStore";
import { registry, requestRegistry } from "../gameData/registryReads";
import { hasGameData, loadedNow, useGameDataStore } from "../gameDataStore";
import { latest } from "../reads";
import { sceneSystem, useSceneStore } from "../sceneStore";
import { restedRoll } from "./restedRoll";

/** The model and the landscape chosen for a new body; null for a random model and the class's own landscape. */
export type ChosenLook = Pick<PlanetLook, "model" | "landscape">;

const RANDOM_LOOK: ChosenLook = Object.freeze({ model: null, landscape: null });
/** A random body, which has no look to choose. */
const RANDOM = Object.freeze({ highlighted: RANDOM_ROW, look: RANDOM_LOOK, draft: null });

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
  /** Where a planet goes about the star; null where a click on the map is to say, once it is placed. */
  spot: OrbitPlacement | null;
  /** The planet a moon goes round; null for a planet. */
  around: number | null;
  /** Where it is rolled for about what it orbits, which is where it goes but for a planet with no `spot`. */
  at: OrbitPlacement;
  query: string;
  /** The group being listed, null for all of them. */
  group: string | null;
  highlighted: string;
  /** The classes last added, the newest first; remembered. */
  recent: string[];
  /**
   * The size asked for and the class it was asked for: that class takes it whatever it is, another
   * the nearest the game gives it. Null for a random one.
   */
  size: { value: number; class: string } | null;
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
  /** The planet a click on the map is to place, once the window has closed on it. */
  waiting: ShownBody | null;
  /** The last click for it was at the system's centre, where nothing can orbit. */
  centreClicked: boolean;

  /**
   * Opens the window for system `system`: for a moon of `around`, or for a planet at `at` about the
   * star, or where a click on the map says when neither is given.
   */
  openAt(system: number, where?: { at?: OrbitPlacement; around?: number }): void;
  close(): void;
  setQuery(query: string): void;
  setGroup(group: string | null): void;
  /** Takes the row `key`, with a random look: a model or a landscape is chosen for one class. */
  highlight(key: string | null): void;
  /** Puts it round the planet `around`, or the star for null. */
  setAround(around: number | null): void;
  /** Asks for `size` in the class highlighted, or for a random one again. */
  setSize(size: number | null): void;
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
  /** Reads the classes the window lists again, where they couldn't be read, and rolls one. */
  readClasses(): void;
  /** The map shows something else: a planet waiting to be placed in the system it showed is dropped. */
  noteScene(): void;
  /** Notes `key` as the class last added. */
  noteRecent(key: string): void;
  /**
   * Adds the body as it is shown, and closes; false when nothing was added. With its roll still on
   * the way, it is added once that is shown, unless the player asks for another first. A planet
   * with no `spot` waits for a click in the system's view instead, which opens.
   */
  place(): Promise<boolean>;
  /** Adds the planet waiting for a click on the map at `at` about the star. It waits on if refused. */
  placeAt(at: OrbitPlacement): Promise<boolean>;
  /** Drops the planet waiting for a click on the map, and says whether there was one. */
  dropWaiting(): boolean;
}

const RECENT = prefField(PREF_KEYS.addBodyRecent, [], isStringArray);
const NOWHERE: OrbitPlacement = Object.freeze({ radius: 0, angle: 0 });
const CLOSED = {
  system: null,
  draft: null,
  shown: null,
  failed: null,
  waiting: null,
  centreClicked: false,
} as const;

const detailsOf = (system: number) => useDetailsStore.getState().details.get(system);

/** The size `size` asks for in a body of `pick`'s class. */
export function sizeOf(pick: BodyClassPick, size: AddBodyState["size"]): number | null {
  if (size === null) return null;
  const { min_size: min, max_size: max, key } = pick;
  return size.class === key ? size.value : Math.min(Math.max(size.value, min), max);
}

/** The list of classes a body round `around`, or round the star for null, can be. */
export const classesRound = (around: number | null) =>
  around === null ? "addedPlanetClasses" : "addedMoonClasses";

/** The classes a body round `around` can be, once they are read. */
const picksRound = (around: number | null) =>
  valueOf(useGameDataStore.getState()[classesRound(around)]);

const isAmong = (picks: readonly BodyClassPick[], highlighted: string) =>
  highlighted === RANDOM_ROW || picks.some((pick) => pick.key === highlighted);

/** Whether a new body of `planetClass` round `around` can be given a ring. */
export function takesRing(planetClass: string, around: number | null): boolean {
  const { planetClasses, starClasses } = useGameDataStore.getState();
  const body = { class: planetClass, moon: around !== null, ring: false };
  return hasRingCheckbox(body, planetClasses, starClasses);
}

/** Whether a planet round the star is still to be given its place, by a click on the map. */
export const placedLater = ({ around, spot }: Pick<AddBodyState, "around" | "spot">): boolean =>
  around === null && spot === null;

/** What `state` asks for; null while the window is closed or the classes are still to be read. */
function askOf(state: AddBodyState): BodyAsk | null {
  const { system, around, at, highlighted, size, ring, seed } = state;
  const look = state.draft ?? state.look;
  const picks = picksRound(around);
  if (system === null || picks === null) return null;
  const pick = picks.find((p) => p.key === highlighted);
  const random = highlighted === RANDOM_ROW;
  return {
    system,
    parent: around,
    class: random ? null : highlighted,
    size: pick === undefined ? null : sizeOf(pick, size),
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

/** What adds the body shown at `at`: a class drawn for one orbit would be another's at the next. */
function askedAt(shown: ShownBody, at: OrbitPlacement): BodyAsk {
  const drawn = shown.ask.class === null ? shownPlanet(shown) : undefined;
  return {
    ...shown.ask,
    ...(drawn && { class: drawn.class, size: drawn.size }),
    radius: at.radius,
    angle: at.angle,
  };
}

export const useAddBodyStore = create<AddBodyState>((set, get) => {
  const rolls = restedRoll(roll);
  const wanted = latest();
  /** Counts the openings of the window. */
  let opening = 0;
  /** The opening whose body is being added. */
  let adding: number | null = null;

  /** Takes `choice` as what to roll, once it has rested. */
  function rest(choice: Partial<AddBodyState>) {
    rolls.drop();
    wanted.next();
    set({ ...choice, failed: null });
    if (get().system !== null) rolls.rest();
  }

  async function roll(asked: () => boolean) {
    const classes = classesRound(get().around);
    // Where the list couldn't be read the window says why, with a way to read it again.
    if (useGameDataStore.getState()[classes].kind === "failed") return;
    const picks = await registry(classes).catch(() => null);
    if (!asked() || picks === null) return;
    if (!isAmong(picks, get().highlighted)) set(RANDOM);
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

  /**
   * Where a new body goes about `around` in system `system`, or about the star at `spot`: on the
   * next free orbit where no place is given.
   */
  function placeAbout(system: number, around: number | null, spot: OrbitPlacement | null) {
    if (around === null && spot !== null) return spot;
    const { frame } = systemGeometry(system);
    if (around !== null) return nextMoonPlace(frame, around);
    return { radius: nextStarRing(frame, null), angle: 0 };
  }

  /** Adds `ask`'s body for the window's `mine`th opening, once at a time, noting its `picked` class. */
  async function add(mine: number, ask: BodyAsk, picked: string | null): Promise<boolean> {
    adding = mine;
    try {
      if (!(await addBody(ask))) return false;
    } finally {
      if (adding === mine) adding = null;
    }
    if (picked !== null) get().noteRecent(picked);
    if (opening === mine) get().close();
    return true;
  }

  return {
    ...CLOSED,
    spot: null,
    around: null,
    at: NOWHERE,
    query: "",
    group: null,
    highlighted: RANDOM_ROW,
    recent: RECENT.read(),
    size: null,
    ring: null,
    look: RANDOM_LOOK,
    seed: 0,

    openAt(system, where = {}) {
      const { around = null, at: spot = null } = where;
      opening += 1;
      requestRegistry("addedPlanetClasses");
      requestRegistry("addedMoonClasses");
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
        waiting: null,
        centreClicked: false,
      });
    },

    close() {
      rolls.drop();
      wanted.next();
      set(CLOSED);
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
      const picks = picksRound(around);
      rest({
        around,
        at: placeAbout(system, around, spot),
        ...(picks !== null && !isAmong(picks, highlighted) && RANDOM),
      });
    },

    setSize(size) {
      const { highlighted } = get();
      rest({
        size: size === null ? null : { value: Math.max(1, Math.round(size)), class: highlighted },
      });
    },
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
      get().dropWaiting();
      if (get().system === null) return;
      if (hasGameData(useGameDataStore.getState())) rest({});
      else get().close();
    },

    readClasses() {
      requestRegistry(classesRound(get().around));
      rest({});
    },

    noteScene() {
      const { waiting } = get();
      if (waiting !== null && sceneSystem() !== waiting.ask.system) get().dropWaiting();
    },

    noteRecent(key) {
      const recent = notedRecent(get().recent, key);
      set({ recent });
      RECENT.save(recent);
    },

    async place() {
      const { system, failed } = get();
      if (system === null || failed !== null || adding === opening) return false;
      const want = wanted.next();
      if (shownNow(get()) === null) await rolls.land();
      const shown = shownNow(get());
      if (!wanted.is(want) || shown === null) return false;
      if (!placedLater(get())) return add(opening, shown.ask, shown.ask.class);
      if (sceneSystem() !== system) useSceneStore.getState().enterSystem(system);
      get().close();
      set({ waiting: shown });
      return true;
    },

    async placeAt(at) {
      const { waiting } = get();
      if (waiting === null || adding === opening) return false;
      set({ centreClicked: at.radius <= 0 });
      if (at.radius <= 0) return false;
      return add(opening, askedAt(waiting, at), waiting.ask.class);
    },

    dropWaiting() {
      if (get().waiting === null) return false;
      set({ waiting: null, centreClicked: false });
      return true;
    },
  };
});

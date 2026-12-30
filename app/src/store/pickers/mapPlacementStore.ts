/**
 * The one click in the system's view that says where something goes: what waits for it, and what
 * the click does. A planet, a belt, a megastructure and an ambient object all wait here.
 */
import { create } from "zustand";
import { placementAt } from "../../lib/planetMove";
import { sceneSystem, useSceneStore } from "../sceneStore";

/** What waits for a click to say where it goes. */
export interface Placing {
  system: number;
  /** Its name, as the names read by now give it. */
  name(): string;
  /** The kind of a belt, which is drawn round the centre at the pointer; null for a thing at a point. */
  belt: string | null;
  /** Adds it at the point (x, y) about the system's centre; false when nothing was added. */
  place(x: number, y: number): Promise<boolean>;
}

interface MapPlacementState {
  waiting: Placing | null;
  /** The last click for it was at the system's centre, where nothing can go. */
  centreClicked: boolean;
  /** Waits for a click to place `placing`, in its system's view, which opens. */
  wait(placing: Placing): void;
  /** Adds what waits at the point (x, y) about the centre. It waits on if refused. */
  placeAt(x: number, y: number): Promise<boolean>;
  /** Drops what waits, and says whether there was anything. */
  drop(): boolean;
  /** The map shows something else: what waited for a click in the system it showed is dropped. */
  noteScene(): void;
}

export const useMapPlacementStore = create<MapPlacementState>((set, get) => {
  /** What is being added, so that a second click adds nothing. */
  let adding: Placing | null = null;

  return {
    waiting: null,
    centreClicked: false,

    wait(placing) {
      if (sceneSystem() !== placing.system) useSceneStore.getState().enterSystem(placing.system);
      set({ waiting: placing, centreClicked: false });
    },

    async placeAt(x, y) {
      const { waiting } = get();
      if (waiting === null || waiting === adding) return false;
      const centreClicked = placementAt(x, y).radius <= 0;
      set({ centreClicked });
      if (centreClicked) return false;
      adding = waiting;
      try {
        if (!(await waiting.place(x, y))) return false;
      } finally {
        if (adding === waiting) adding = null;
      }
      if (get().waiting === waiting) get().drop();
      return true;
    },

    drop() {
      if (get().waiting === null) return false;
      set({ waiting: null, centreClicked: false });
      return true;
    },

    noteScene() {
      const { waiting } = get();
      if (waiting !== null && sceneSystem() !== waiting.system) get().drop();
    },
  };
});

/**
 * The Add ambient object browser: where in the system view it was opened, and the add, which
 * opens the new object's page once the edit lands.
 */
import { create } from "zustand";
import * as ipc from "../../api/ipc";
import {
  ambientObjectName,
  AMBIENT_OBJECTS_NEED_GAME_DATA,
} from "../../lib/megastructures/ambientObjectAdd";
import { t } from "../../lib/i18n/index";
import { aboutMainStar, mainStarPoint } from "../../lib/megastructures/ambientObjects";
import type { Pt } from "../../lib/geometry/pt";
import { valueOf } from "../../lib/read";
import { runAnswered } from "../editor/editorEdits";
import { useFileSessionStore } from "../fileSessionStore";
import { useGameDataStore } from "../gameDataStore";
import { ambientObjectEntry, useInspectorStore } from "../inspectorStore";
import { useMapChromeStore } from "../mapChromeStore";
import { systemGeometry } from "../galaxy/systemGeometry";
import { useMapPlacementStore } from "../pickers/mapPlacementStore";

/**
 * Where the browser adds: a point of system `system`'s view, about its centre, or, for null, where
 * a click there says once an object is picked.
 */
export interface AmbientObjectAddPrompt {
  system: number;
  at: Pt | null;
}

interface AmbientObjectAddState {
  prompt: AmbientObjectAddPrompt | null;
  /** The type added last, which the browser opens on next. */
  last: string | null;
  /** Opens the browser for system `system`, at a point of it or for null anywhere; without game data, says why not instead. */
  open(system: number, at: Pt | null): boolean;
  cancel(): void;
  /**
   * Closes the browser and adds an ambient object of type `kind` at its point, measured from the
   * system's main star as the game places it, in one edit. The new object's page opens, and the
   * Megastructures and starbases layer, which shows it, turns on. Without a point it waits for a
   * click in the system's view instead.
   */
  add(kind: string): Promise<boolean>;
}

export const useAmbientObjectAddStore = create<AmbientObjectAddState>((set, get) => ({
  prompt: null,
  last: null,

  open(system, at) {
    const data = useGameDataStore.getState();
    if (data.status !== "ready") {
      useFileSessionStore.getState().setError(t(AMBIENT_OBJECTS_NEED_GAME_DATA));
      return false;
    }
    useMapPlacementStore.getState().drop();
    set({ prompt: { system, at } });
    return true;
  },

  cancel() {
    if (get().prompt !== null) set({ prompt: null });
  },

  async add(kind) {
    const { prompt } = get();
    if (prompt === null) return false;
    set({ prompt: null });
    const { system, at } = prompt;
    const nameNow = () =>
      ambientObjectName(kind, valueOf(useGameDataStore.getState().ambientObjects)?.get(kind));
    const addAt = async (point: Pt): Promise<boolean> => {
      const added = await runAnswered(() => {
        const { frame } = systemGeometry(system);
        const { x, y } = aboutMainStar(point, mainStarPoint(frame.layout, frame.details));
        return ipc.addAmbientObject(system, kind, x, y);
      });
      if (added === null || added.ambient_objects.length === 0) return false;
      const [id] = added.ambient_objects;
      set({ last: kind });
      useMapChromeStore.getState().showSceneLayer("megastructures");
      useInspectorStore.getState().openFromMap(ambientObjectEntry(system, id, nameNow()));
      return true;
    };
    if (at !== null) return addAt(at);
    const place = (x: number, y: number) => addAt({ x, y });
    useMapPlacementStore.getState().wait({ system, name: nameNow, belt: null, place });
    return true;
  },
}));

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
import { valueOf } from "../../lib/read";
import { runAnswered } from "../editor/editorEdits";
import { useFileSessionStore } from "../fileSessionStore";
import { useGameDataStore } from "../gameDataStore";
import { ambientObjectEntry, useInspectorStore } from "../inspectorStore";
import { useMapChromeStore } from "../mapChromeStore";
import { systemGeometry } from "../galaxy/systemGeometry";

/** Where the browser adds: a point of system `system`'s view, about its centre. */
export interface AmbientObjectAddPrompt {
  system: number;
  x: number;
  y: number;
}

interface AmbientObjectAddState {
  prompt: AmbientObjectAddPrompt | null;
  /** The type added last, which the browser opens on next. */
  last: string | null;
  /** Opens the browser at point (`x`, `y`) of system `system`; without game data, says why not instead. */
  open(system: number, x: number, y: number): boolean;
  cancel(): void;
  /**
   * Closes the browser and adds an ambient object of type `kind` at its point, measured from the
   * system's main star as the game places it, in one edit. The new object's page opens, and the
   * Megastructures and starbases layer, which shows it, turns on.
   */
  add(kind: string): Promise<boolean>;
}

export const useAmbientObjectAddStore = create<AmbientObjectAddState>((set, get) => ({
  prompt: null,
  last: null,

  open(system, x, y) {
    const data = useGameDataStore.getState();
    if (data.status !== "ready") {
      useFileSessionStore.getState().setError(t(AMBIENT_OBJECTS_NEED_GAME_DATA));
      return false;
    }
    set({ prompt: { system, x, y } });
    return true;
  },

  cancel() {
    if (get().prompt !== null) set({ prompt: null });
  },

  async add(kind) {
    const { prompt } = get();
    if (prompt === null) return false;
    set({ prompt: null });
    const { system } = prompt;
    const added = await runAnswered(() => {
      const { frame } = systemGeometry(system);
      const at = aboutMainStar(prompt, mainStarPoint(frame.layout, frame.details));
      return ipc.addAmbientObject(system, kind, at.x, at.y);
    });
    if (added === null || added.ambient_objects.length === 0) return false;
    const [id] = added.ambient_objects;
    set({ last: kind });
    useMapChromeStore.getState().showSceneLayer("megastructures");
    const views = valueOf(useGameDataStore.getState().ambientObjects);
    const name = ambientObjectName(kind, views?.get(kind));
    useInspectorStore.getState().openFromMap(ambientObjectEntry(system, id, name));
    return true;
  },
}));

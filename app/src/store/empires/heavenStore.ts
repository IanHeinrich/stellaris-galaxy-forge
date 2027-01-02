/** The window that sets up a War in Heaven, and the edit it makes. */
import { create } from "zustand";
import { applyOp } from "../editor/editorEdits";

interface HeavenState {
  shown: boolean;
  open(): void;
  close(): void;
}

export const useHeavenStore = create<HeavenState>((set) => ({
  shown: false,
  open: () => set({ shown: true }),
  close: () => set({ shown: false }),
}));

/** Sets the war up between `first` and `rival`, and closes the window once it is in the save. */
export async function startWarInHeaven(first: number, rival: number): Promise<boolean> {
  const done = await applyOp({ type: "AddWarInHeaven", first, rival });
  if (done) useHeavenStore.getState().close();
  return done;
}

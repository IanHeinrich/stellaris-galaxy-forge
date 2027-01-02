import { create } from "zustand";
import * as ipc from "../../api/ipc";
import { latest } from "../reads";

export interface UnfamiliarSaveState {
  /** Whether to say that the open save has parts the editor doesn't know. */
  shown: boolean;
  /** Asks the core about the open document. */
  read(): Promise<void>;
  dismiss(): void;
  /** Forgets the open document's answer, as for a new document. */
  reset(): void;
}

const reads = latest();

export const useUnfamiliarSaveStore = create<UnfamiliarSaveState>((set) => ({
  shown: false,

  async read() {
    const mine = reads.next();
    try {
      const shown = await ipc.saveIsUnfamiliar();
      if (reads.is(mine)) set({ shown });
    } catch {
      // The document opened, so the player goes on without the notice.
    }
  },

  dismiss() {
    set({ shown: false });
  },

  reset() {
    reads.next();
    set({ shown: false });
  },
}));

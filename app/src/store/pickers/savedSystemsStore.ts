import { create } from "zustand";
import * as ipc from "../../api/ipc";
import type { MessageRef } from "../../generated/MessageRef";
import type { SavedSystemPick } from "../../generated/SavedSystemPick";
import { WAITING, type Read } from "../../lib/read";
import { latest } from "../reads";
import { heldRead } from "./heldRead";

/** One saved system being renamed, and why its new name wasn't taken. */
export interface Renaming {
  id: string;
  name: string;
  failed: string | null;
}

/** My systems, as the "Add a system" window and the save dialog list them. */
export interface SavedSystemsState {
  list: Read<SavedSystemPick[]>;
  /** What couldn't be imported, exported or deleted, until it is dismissed or files are imported again. */
  problems: readonly MessageRef[];
  /** The system whose name the rename dialog asks for; null while that is closed. */
  renaming: Renaming | null;

  /** Reads the list again, the old one staying meanwhile; resolves once it has landed. */
  read(): Promise<void>;
  /** Drops the list, for the next reader to wait for its own. */
  clear(): void;
  setProblems(problems: readonly MessageRef[]): void;
  startRename(id: string, name: string): void;
  cancelRename(): void;
  /** Names the system being renamed `name`, closing the dialog once it has it. */
  rename(name: string): Promise<void>;
}

export const useSavedSystemsStore = create<SavedSystemsState>((set, get) => {
  const list = heldRead<number, SavedSystemPick[]>(
    () => ipc.getSavedSystems(),
    String,
    (list) => set({ list }),
  );
  const reads = latest();
  let sending = false;

  return {
    list: WAITING,
    problems: [],
    renaming: null,

    read: () => list.read(reads.next(), true),
    clear: () => list.clear(),
    setProblems: (problems) => set({ problems }),

    startRename(id, name) {
      set({ renaming: { id, name, failed: null } });
    },

    cancelRename() {
      if (get().renaming !== null) set({ renaming: null });
    },

    async rename(name) {
      const { renaming } = get();
      if (renaming === null || sending) return;
      const text = name.trim();
      if (text === renaming.name) {
        get().cancelRename();
        return;
      }
      sending = true;
      try {
        await ipc.renameSavedSystem(renaming.id, text);
      } catch (e) {
        if (get().renaming === renaming) {
          set({ renaming: { ...renaming, failed: ipc.errorMessage(e) } });
        }
        return;
      } finally {
        sending = false;
      }
      await get().read();
      if (get().renaming === renaming) set({ renaming: null });
    },
  };
});

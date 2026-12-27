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
  setProblems(problems: readonly MessageRef[]): void;
  startRename(id: string, name: string): void;
  cancelRename(): void;
  /** Why the system `renaming` asks for kept its name, while the dialog still asks. */
  refuseRename(renaming: Renaming, failed: string): void;
}

export const useSavedSystemsStore = create<SavedSystemsState>((set, get) => {
  const list = heldRead<number, SavedSystemPick[]>(
    () => ipc.getSavedSystems(),
    String,
    (list) => set({ list }),
  );
  const reads = latest();

  return {
    list: WAITING,
    problems: [],
    renaming: null,

    read: () => list.read(reads.next(), true),
    setProblems: (problems) => set({ problems }),

    startRename(id, name) {
      set({ renaming: { id, name, failed: null } });
    },

    cancelRename() {
      if (get().renaming !== null) set({ renaming: null });
    },

    refuseRename(renaming, failed) {
      if (get().renaming === renaming) set({ renaming: { ...renaming, failed } });
    },
  };
});

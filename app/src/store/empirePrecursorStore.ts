/**
 * The precursor each human empire of the open save holds, read once per edit to an empire, and
 * the edits that give one and take it back. Every place that leads to the empire page's
 * Precursor block opens it through `openBlock`.
 */
import { useEffect } from "react";
import { create } from "zustand";
import * as ipc from "../api/ipc";
import type { EditResult } from "../generated/EditResult";
import type { EmpirePrecursors } from "../generated/EmpirePrecursors";
import type { HeldPrecursor } from "../generated/HeldPrecursor";
import { heldKey } from "../lib/empirePrecursors";
import { useEditorStore } from "./editorStore";
import { useGameDataStore } from "./gameDataStore";
import { useInspectorStore } from "./inspectorStore";
import { keyedReads } from "./reads";

/** The one read this store holds. */
const EMPIRES = "empires";

/** A request to show an empire's Precursor block, with a precursor waiting on one confirm click. */
export interface PrecursorFocus {
  country: number;
  /** The precursor a link chose, which the block applies only once the player confirms it. */
  chosen: string | null;
  /** Bumped on every request, so a second click on the same link scrolls the block again. */
  nonce: number;
}

export interface EmpirePrecursorState {
  /** What the save's human empires hold; null until read. */
  read: EmpirePrecursors | null;
  /** Whether an edit to an empire has made `read` stale; it is kept until the fresh read lands. */
  stale: boolean;
  focus: PrecursorFocus | null;
  /** Reads what the human empires hold, unless a fresh read or one in flight answers already. */
  request(): void;
  /** Marks the read stale when an applied edit, undo or redo touched an empire. */
  noteEdit(result: EditResult): void;
  /**
   * Opens country `country`'s page at its Precursor block, from outside the inspector; with
   * `chosen`, that precursor waits in the block for one confirm click.
   */
  openBlock(country: number, label: string, chosen?: string | null): void;
  /** Forgets the request once the block has shown it, or the player has answered it. */
  settle(): void;
  clear(): void;
}

const NO_EMPIRES: EmpirePrecursors = { empires: [], offers: [] };

const reads = keyedReads(async () => ipc.getEmpirePrecursors(), {
  scope: () => useGameDataStore.getState().version,
  batch: 1,
  answered: (_, read) => useEmpirePrecursorStore.setState({ read, stale: false }),
  failed: () => useEmpirePrecursorStore.setState({ read: NO_EMPIRES, stale: false }),
});

export const useEmpirePrecursorStore = create<EmpirePrecursorState>((set, get) => ({
  read: null,
  stale: false,
  focus: null,

  request() {
    const { read, stale } = get();
    if ((read !== null && !stale) || reads.asked(EMPIRES)) return;
    void reads.read([EMPIRES]);
  },

  noteEdit(result) {
    if (!result.touched_entities.some((addr) => addr.kind === "country")) return;
    // A read already out would land on the pre-edit bytes: it is dropped, not kept.
    reads.drop([EMPIRES]);
    if (get().read !== null) set({ stale: true });
  },

  openBlock(country, label, chosen = null) {
    useInspectorStore.getState().openPage({ ref: { kind: "country", id: country }, label });
    set({ focus: { country, chosen, nonce: (get().focus?.nonce ?? 0) + 1 } });
  },

  settle() {
    if (get().focus !== null) set({ focus: null });
  },

  clear() {
    reads.clear();
    set({ read: null, stale: false, focus: null });
  },
}));

/**
 * What the save's human empires hold, read when first `wanted` and again after an edit to one;
 * unwanted, whatever was read last.
 */
export function useEmpirePrecursors(wanted = true): EmpirePrecursors | null {
  const read = useEmpirePrecursorStore((s) => s.read);
  const stale = useEmpirePrecursorStore((s) => s.stale);
  const version = useGameDataStore((s) => s.version);
  const request = useEmpirePrecursorStore((s) => s.request);
  useEffect(() => {
    if (wanted) request();
  }, [request, wanted, stale, version]);
  return read;
}

/**
 * Gives country `country` precursor `precursor`, or with null takes away the one it was given;
 * one that holds another given precursor changes to it in one edit. Resolves whether it applied.
 */
export function choosePrecursor(
  country: number,
  held: HeldPrecursor,
  precursor: string | null,
  describe: (from: string, to: string) => string,
): Promise<boolean> {
  const given = held.kind === "given" ? heldKey(held) : null;
  const editor = useEditorStore.getState();
  if (precursor === given) return Promise.resolve(false);
  if (given === null) {
    if (precursor === null || held.kind !== "none") return Promise.resolve(false);
    return editor.applyOp(() => ipc.addPrecursorOp(country, precursor));
  }
  if (precursor === null) return editor.applyOp(() => ipc.removePrecursorOp(country, given));
  return editor.applyOp(async () => ({
    type: "Batch",
    description: describe(given, precursor),
    ops: [
      await ipc.removePrecursorOp(country, given),
      await ipc.addPrecursorOp(country, precursor),
    ],
  }));
}

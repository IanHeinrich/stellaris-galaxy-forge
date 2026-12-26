import { create } from "zustand";
import * as ipc from "../api/ipc";
import type { HistoryEntry } from "../generated/HistoryEntry";
import type { HistoryView } from "../generated/HistoryView";
import type { SearchHit } from "../generated/SearchHit";
import type { SearchResult } from "../generated/SearchResult";
import type { SystemDetail } from "../generated/SystemDetail";
import type { Pt } from "../lib/geometry/pt";
import { redoStep, redoStepsTo, undoStep, undoStepsTo } from "./editor/editorEdits";
import { searchActions } from "./editor/editorStore.search";
import { useFileSessionStore } from "./fileSessionStore";
import { useGalaxyStore } from "./galaxyStore";
import { useLayoutStore } from "./app/layoutStore";

export interface Focus {
  id: number;
  nonce: number;
}

/** A world point the map eases to; the nonce repeats a pan to the same place. */
export interface Pan {
  x: number;
  y: number;
  nonce: number;
}

/** Systems the map frames together; the nonce repeats a frame of the same systems. */
export interface Framed {
  ids: number[];
  nonce: number;
}

/** How many search hits the palette offers again on an empty query. */
export const RECENT_HITS = 8;

/** An undirected lane by its endpoints, `a < b`. */
export interface LaneRef {
  a: number;
  b: number;
}

export type SelectionMode = "replace" | "add";

export interface EditorState {
  /** Selected system ids in selection order, no duplicates; at most one of a non-empty `selection`, `selectedLane` and `selectedNebula` is set. */
  selection: number[];
  selectedLane: LaneRef | null;
  /** The selected nebula's file-order index, which is the only name a nebula has. */
  selectedNebula: number | null;
  hover: number | null;
  /** The system the inspector reads, fetched only while exactly one system is selected. */
  inspected: SystemDetail | null;
  /** Set by jumpTo; the map eases to the system whenever the nonce changes. */
  focus: Focus | null;
  /** Set by panTo; the map eases to the point whenever the nonce changes, keeping its zoom. */
  pan: Pan | null;
  /** The search hits taken this session, most recent first; the palette shows them on an empty query. */
  recentHits: SearchHit[];
  /** Every system the search palette's current query locates; the map rings them. */
  searchRings: number[];
  /** The systems of the star type last taken from the palette, ringed until the next search or a clear. */
  heldRings: number[];
  /** The palette's name for the held rings: `Class G Star`. */
  heldLabel: string;
  /** Set by ringSystems; the map frames the systems whenever the nonce changes. */
  framed: Framed | null;
  /** Bumped by requestFit; the map re-fits the galaxy whenever it changes. */
  fitNonce: number;
  /** Bumped by fitSelection; the map eases to the selected systems whenever it changes. */
  fitSelectionNonce: number;
  history: HistoryView;
  /** Where the player dragged the pivot; null turns the selection about its centroid. A new selection clears it. */
  rotatePivot: Pt | null;
  /** Whether a rotation carries the nebulae centred inside the selection's hull. */
  rotateNebulae: boolean;

  /** Replaces the selection with `id`, or clears it. */
  select(id: number | null): Promise<void>;
  /** What Esc does: nothing selected, no lane, and the dock back on the tab the selection interrupted. */
  clearSelection(): Promise<void>;
  /** Adds `id` to the selection, or removes it when already selected. */
  toggleSelect(id: number): Promise<void>;
  /** Replaces the selection with `ids`, or unions them into it in order. */
  setSelection(ids: number[], mode: SelectionMode): Promise<void>;
  selectAll(): Promise<void>;
  selectLane(lane: LaneRef | null): void;
  /** Selects the nebula at `index` (file order), or clears the nebula selection. */
  selectNebula(index: number | null): void;
  /** Selects system `id` with the map eased to it. */
  jumpTo(id: number): Promise<void>;
  /** Eases the map to system `id` without changing the selection. */
  focusOn(id: number): void;
  /** Eases the map to a world point without changing the selection. */
  panTo(x: number, y: number): void;
  /** Remembers a hit the search palette went to. */
  noteSearchHit(hit: SearchHit): void;
  /**
   * Searches for `text` and rings what the result locates. Resolves null when a later search or
   * a clear has overtaken it; a failure clears the rings and rejects.
   */
  runSearch(text: string, limit: number): Promise<SearchResult | null>;
  /** Drops the rings and whatever search is still on its way. */
  clearSearch(): void;
  /** Rings `ids`, named `label`, past the palette's close, until the next search comes back, and frames them. */
  ringSystems(ids: number[], label: string): void;
  /** Drops the held rings; false when there were none. */
  clearHeldRings(): boolean;
  setHover(id: number | null): void;
  requestFit(): void;
  /** Frames the selected systems, or the whole galaxy when nothing is selected. */
  fitSelection(): void;
  /** Moves the point the selection turns about, or puts it back on the selection's centroid with null. */
  setRotatePivot(pivot: Pt | null): void;
  setRotateNebulae(on: boolean): void;
  undo(): Promise<void>;
  redo(): Promise<void>;
  /** Undoes until the entry with `seq` is the last applied one. */
  undoTo(seq: number): Promise<void>;
  /** Redoes until the entry with `seq` is the last applied one. */
  redoTo(seq: number): Promise<void>;
  /** Forgets everything that belonged to the file that was open. */
  resetSession(): void;
}

const INITIAL = {
  selection: [] as number[],
  selectedLane: null as LaneRef | null,
  selectedNebula: null as number | null,
  hover: null as number | null,
  inspected: null as SystemDetail | null,
  focus: null as Focus | null,
  pan: null as Pan | null,
  recentHits: [] as SearchHit[],
  searchRings: [] as number[],
  heldRings: [] as number[],
  heldLabel: "",
  framed: null as Framed | null,
  history: { undo: [], redo: [] } as HistoryView,
  rotatePivot: null as Pt | null,
} satisfies Partial<EditorState>;

export const useEditorStore = create<EditorState>((set, get) => ({
  ...INITIAL,
  fitNonce: 0,
  fitSelectionNonce: 0,
  rotateNebulae: true,
  ...searchActions(set, get),

  async select(id) {
    await selectSystems(id === null ? [] : [id]);
  },

  async clearSelection() {
    await get().select(null);
    get().selectLane(null);
    useLayoutStore.getState().restoreTab();
  },

  async toggleSelect(id) {
    const { selection } = get();
    await selectSystems(
      selection.includes(id) ? selection.filter((s) => s !== id) : [...selection, id],
    );
  },

  async setSelection(ids, mode) {
    await selectSystems(unique(mode === "add" ? [...get().selection, ...ids] : ids));
  },

  async selectAll() {
    await selectSystems([...useGalaxyStore.getState().systems.keys()]);
  },

  async jumpTo(id) {
    get().focusOn(id);
    await get().select(id);
  },

  focusOn(id) {
    set({ focus: { id, nonce: (get().focus?.nonce ?? 0) + 1 } });
  },

  panTo(x, y) {
    set({ pan: { x, y, nonce: (get().pan?.nonce ?? 0) + 1 } });
  },

  noteSearchHit(hit) {
    const rest = get().recentHits.filter((h) => h.kind !== hit.kind || h.id !== hit.id);
    set({ recentHits: [hit, ...rest].slice(0, RECENT_HITS) });
  },

  selectLane(lane) {
    set({ selectedLane: lane, selection: [], selectedNebula: null, inspected: null });
  },

  selectNebula(index) {
    set({ selectedNebula: index, selection: [], selectedLane: null, inspected: null });
    if (index !== null) useLayoutStore.getState().revealInspector();
  },

  setHover(id) {
    if (get().hover !== id) set({ hover: id });
  },

  requestFit() {
    set({ fitNonce: get().fitNonce + 1 });
  },

  fitSelection() {
    set({ fitSelectionNonce: get().fitSelectionNonce + 1 });
  },

  setRotatePivot(pivot) {
    set({ rotatePivot: pivot });
  },

  setRotateNebulae(on) {
    set({ rotateNebulae: on });
  },

  undo: () => undoStep(),
  redo: () => redoStep(),
  undoTo: (seq) => undoStepsTo(seq),
  redoTo: (seq) => redoStepsTo(seq),

  resetSession() {
    set({ ...INITIAL });
  },
}));

/** The step Undo takes back; undefined with none. */
export function nextUndo(state: EditorState): HistoryEntry | undefined {
  return state.history.undo[state.history.undo.length - 1];
}

/** The step Redo puts back; undefined with none. */
export function nextRedo(state: EditorState): HistoryEntry | undefined {
  return state.history.redo[0];
}

function unique(ids: number[]): number[] {
  return [...new Set(ids)];
}

function sameIds(a: readonly number[], b: readonly number[]): boolean {
  if (a.length !== b.length) return false;
  const set = new Set(a);
  return b.every((id) => set.has(id));
}

function isSingle(selection: number[], id: number): boolean {
  return selection.length === 1 && selection[0] === id;
}

/** The one path every selection change takes: it owns `inspected` and clears the lane and nebula. */
export async function selectSystems(ids: number[], reveal = true): Promise<void> {
  const { setState, getState } = useEditorStore;
  const same = sameIds(getState().selection, ids);
  setState({
    selection: ids,
    rotatePivot: same ? getState().rotatePivot : null,
    selectedLane: null,
    selectedNebula: null,
    inspected: ids.length === 1 ? getState().inspected : null,
  });
  if (ids.length !== 1) return;
  if (reveal) useLayoutStore.getState().revealInspector();
  const id = ids[0];
  try {
    const inspected = await ipc.getSystem(id);
    if (isSingle(getState().selection, id)) setState({ inspected });
  } catch (e) {
    if (isSingle(getState().selection, id)) {
      setState({ selection: [], inspected: null });
      useFileSessionStore.getState().setError(ipc.errorMessage(e));
    }
  }
}

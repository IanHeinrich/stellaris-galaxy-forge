import { create } from "zustand";
import * as ipc from "../api/ipc";
import type { Added } from "../generated/Added";
import type { AddedMegastructure } from "../generated/AddedMegastructure";
import type { FeDirection } from "../generated/FeDirection";
import type { FeZone } from "../generated/FeZone";
import type { HistoryEntry } from "../generated/HistoryEntry";
import type { HistoryView } from "../generated/HistoryView";
import type { HostMoons } from "../generated/HostMoons";
import type { LeaderView } from "../generated/LeaderView";
import type { MegastructurePlace } from "../generated/MegastructurePlace";
import type { NewParagon } from "../generated/NewParagon";
import type { OrbitPlacement } from "../generated/OrbitPlacement";
import type { PrepareOptions } from "../generated/PrepareOptions";
import type { RingStage } from "../generated/RingStage";
import type { RowChoice } from "../generated/RowChoice";
import type { BuiltStars } from "../api/ipc";
import type { SystemPick } from "../generated/SystemPick";
import type { StarCount } from "../lib/multiStar";
import type { NewSystems } from "../lib/specialPicks";
import type { Pair } from "../lib/geometry/pairs";
import type { Pt } from "../lib/geometry/pt";
import type { HeightsOver } from "../lib/brush/heightBrush";
import type { MovesOver } from "../lib/brush/spread";
import type { Op } from "../generated/Op";
import type { SearchHit } from "../generated/SearchHit";
import type { SearchResult } from "../generated/SearchResult";
import type { SpawnScript } from "../generated/SpawnScript";
import type { SystemDetail } from "../generated/SystemDetail";
import type { SystemNode } from "../generated/SystemNode";
import {
  enabledScriptFor,
  nextSystemId,
  nextWormholePair,
  sharedWormholePair,
} from "../lib/scenario/paint";
import { rotationOp } from "../lib/rotation";
import { wormholePartnerOf } from "../lib/wormholes";
import { addSystemActions } from "./editorStore.addSystem";
import { editPipeline, runAdd, runAnswered, systems, type OpSource } from "./editorEdits";
import { brushActions } from "./editorStore.brush";
import { feZoneActions } from "./editorStore.feZones";
import { heightActions, type HeightChange } from "./editorStore.heights";
import { laneActions } from "./editorStore.lanes";
import { marauderActions } from "./editorStore.marauders";
import { nebulaActions } from "./editorStore.nebulae";
import { deletableSelection, removeActions } from "./editorStore.remove";
import { searchActions } from "./editorStore.search";
import { shapeActions } from "./editorStore.shape";
import { canEdit, getPaintLayer, useFileSessionStore } from "./fileSessionStore";
import { useGalaxyStore } from "./galaxyStore";
import { useLayoutStore } from "./layoutStore";
import { useMapChromeStore } from "./mapChromeStore";
import { symmetricOp } from "./symmetricEdits";

export { nearestSystem } from "./editorEdits";
export { addSystemRefusalAt, useAddSystemRefusal } from "./editorStore.addSystem";
export { canDelete, deletableSelection, deletableSystems } from "./editorStore.remove";
export { NEEDS_A_SYSTEM, NOTHING_TO_FIT } from "./editorStore.feZones";
export { CONNECT_ALL_MAX } from "./editorStore.lanes";
export { DEFAULT_NEBULA_RADIUS } from "./editorStore.nebulae";
export type { HeightChange } from "./editorStore.heights";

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

/**
 * What Delete removes: the selected nebula, the selected lane, the selected systems, the
 * systems of the selection a save added this session, or one system the save already had.
 */
export type Deletable =
  | { kind: "nebula"; index: number }
  | { kind: "lane"; lane: LaneRef }
  | { kind: "systems"; ids: number[] }
  | { kind: "added"; ids: number[] }
  | { kind: "held"; ids: number[] };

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
  /** The radius `addNebulaAt` reaches for, kept across sessions on this machine. */
  lastNebulaRadius: number;
  /** What the fit dialog is asked over: the mod's candidate rings and the automatic zones standing now. */
  feZoneFitPrompt: { candidates: number; automatic: number } | null;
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
  /** Removes what `deletableSelection` names, asking first for a nebula or systems. */
  deleteSelection(): Promise<void>;
  /** Moves every selected system by a world offset in one op. */
  nudgeSelection(dx: number, dy: number): Promise<void>;
  /** Moves the point the selection turns about, or puts it back on the selection's centroid with null. */
  setRotatePivot(pivot: Pt | null): void;
  setRotateNebulae(on: boolean): void;
  /**
   * Turns the selected systems by `degrees` about `rotatePivot`, else their centroid, clockwise
   * as the map shows it, and with `rotateNebulae` the nebulae inside them, in one edit. Symmetry
   * does not apply.
   */
  rotateSelection(degrees: number): Promise<boolean>;
  /** Sets system `id` to the height the editor shows, 0 on the game's default plane, in one op. */
  setSystemHeight(id: number, relative: number): Promise<boolean>;
  /**
   * Sets every selected system to the shown height `value`, or raises or lowers each one's own
   * by it, in one op; a system with no height starts from flat.
   */
  setSelectedHeights(change: HeightChange, value: number): Promise<boolean>;
  /** Puts every selected system that is not flat back on the game's default plane, in one op. */
  flattenSelected(): Promise<boolean>;
  /**
   * A height brush stroke as one op: `over` gives each system it moves a shown height, worked out
   * from the heights every edit queued before it has left.
   */
  sculptHeights(over: HeightsOver): Promise<boolean>;
  /** Moves the nebula at `index` (file order) to a world position. Nothing else moves. */
  moveNebula(index: number, x: number, y: number): Promise<void>;
  /**
   * Adds a nebula at a world point, named from the game's unused nebula names, remembers its
   * radius and selects it.
   */
  addNebulaAt(x: number, y: number, radius?: number): Promise<boolean>;
  /** Resizes the nebula at `index` about its centre; the members follow. */
  setNebulaRadius(index: number, radius: number): Promise<void>;
  /** Renames the nebula at `index`; the text is written as the file's own literal. */
  setNebulaName(index: number, name: string): Promise<void>;
  /** Makes every system of the nebula at `index` turbulent, or every one calm. */
  setNebulaTurbulent(index: number, turbulent: boolean): Promise<void>;
  /**
   * Removes the nebula at `index` once the user has agreed to the systems that leave it,
   * renumbering the ones after it, and deselects.
   */
  removeNebula(index: number): Promise<void>;
  /** Adds a system at a world point, with the initializer it spawns from, and selects it. */
  addSystemAt(
    x: number,
    y: number,
    initializer?: string | null,
    spawnWeight?: number | null,
  ): Promise<boolean>;
  /**
   * Rolls a system at a world point of the open save, around `starClass` when given, in one edit,
   * and selects it. A spot the core would refuse is reported without asking it.
   */
  addRandomSystemAt(x: number, y: number, starClass?: string | null): Promise<boolean>;
  /** Rolls a random binary (2) or trinary (3) at a world point, as `addRandomSystemAt` does. */
  addRandomStarsAt(x: number, y: number, count: StarCount): Promise<boolean>;
  /**
   * Builds a system of `built`'s stars at a world point of the open save in one edit, joined to the
   * systems near it when `join`, and selects it, as `addRandomSystemAt` does.
   */
  addBuiltSystemAt(x: number, y: number, built: BuiltStars, join: boolean): Promise<boolean>;
  /**
   * Builds a system of the special layout `layout` at a world point of the open document in one
   * edit, with its anomalies and dig sites when `extras`, joined to the systems near it when
   * `join`, and selects it, as `addRandomSystemAt` does.
   */
  addSpecialSystemAt(
    x: number,
    y: number,
    layout: string,
    extras: boolean,
    join: boolean,
  ): Promise<boolean>;
  /**
   * Adds the Special menu's cluster `cluster` with its home at a world point of the open document,
   * as rolled from `seed`, in one edit, and selects its home, as `addSpecialSystemAt` does. With
   * `join`, the cluster as rolled, its systems are joined to the systems near them.
   */
  addSpecialClusterAt(
    seed: number,
    x: number,
    y: number,
    cluster: string,
    extras: boolean,
    join: NewSystems | null,
  ): Promise<boolean>;
  /**
   * Rolls a body into system `system` of the open save in one edit, at `at` about what it orbits:
   * a moon of `parent`, or a planet for null, of `planetClass` or a class drawn at its orbit for
   * null. The new body is selected alone with its page open. Refused without game data.
   */
  addBodyAt(
    system: number,
    at: OrbitPlacement,
    parent?: number | null,
    planetClass?: string | null,
  ): Promise<boolean>;
  /**
   * Adds an ambient object of type `kind` to scenario system `system` in one edit, at the point
   * `at` answers about the system's main star, asked inside the edit queue. Answers the new
   * object's id, or null when the core refused the add.
   */
  addAmbientObject(system: number, kind: string, at: () => Pt): Promise<number | null>;
  /**
   * Adds a finished megastructure of type `kind` to system `system` of the open save in one
   * edit, at `at`, owned by the system's owner. The planet changes class or size as the type's
   * build changes it, unless `keepPlanet`, and the moons of the body it stands on go as its build
   * removes them when `moons` asks. Answers the new row and the construction effects the core left
   * out, or null when it refused the add.
   */
  addMegastructure(
    system: number,
    kind: string,
    at: MegastructurePlace,
    keepPlanet: boolean,
    moons: HostMoons,
  ): Promise<Omit<AddedMegastructure, "edit"> | null>;
  /**
   * Adds the habitat a megastructure of type `kind` finishes as round body `body` of system
   * `system` in one edit: a planet with no owner. Answers the new planet, or null when the core
   * refused the add.
   */
  addHabitat(system: number, body: number, kind: string): Promise<Omit<Added, "edit"> | null>;
  /**
   * Adds the ring world of type `kind`'s chain whole round the star of system `system` in one
   * edit, each quadrant at its stage in `stages`, owned by the system's owner; with `clear`, every
   * body that is not a star and every belt go first. Answers the new planets and rows, or null
   * when the core refused the add.
   */
  addRingWorld(
    system: number,
    kind: string,
    stages: readonly RingStage[],
    clear: boolean,
  ): Promise<Omit<Added, "edit"> | null>;
  /**
   * Rolls a level 1 leader of class `leaderClass` and adds them to the leaders of save country
   * `country`, in one edit. Answers their id and name, or null when the add was refused.
   */
  addLeader(country: number, leaderClass: string): Promise<Pick<LeaderView, "id" | "name"> | null>;
  /**
   * Adds `paragon` to the leaders of save country `country`. Answers their id and name, or null
   * when the add was refused.
   */
  addParagon(country: number, paragon: NewParagon): Promise<Pick<LeaderView, "id" | "name"> | null>;
  /**
   * Rolls a system added this session again in place: around `starClass`, a random class for
   * null. Left out, it is built again as it was built, which the core reads when the edit runs.
   * The id is followed through the edits queued before it.
   */
  rerollSystem(id: number, starClass?: string | null): Promise<boolean>;
  /** Builds a system added this session again in place as `pick` says, as `rerollSystem` follows the id. */
  rebuildSystem(id: number, pick: SystemPick): Promise<boolean>;
  /** Renames a system added this session; a blank name sends nothing. */
  renameAddedSystem(id: number, name: string): Promise<boolean>;
  /** Adds the next free marauder clan at a world point: its home there, two raid bases beside it. */
  addMarauderClanAt(point: { x: number; y: number }): Promise<boolean>;
  /** Makes `home` and the two `bases` hyperlaned to it the next free marauder clan, in one op. */
  makeMarauderClan(home: number, bases: [number, number]): Promise<boolean>;
  /** Sets every system of clan `clan` back to random, in one op. */
  removeMarauderClan(clan: number): Promise<boolean>;
  /** Adds the raid bases `home` is missing beside it, each hyperlaned to it. */
  addMarauderBases(home: number): Promise<boolean>;
  /** Renumbers the clan `home` heads, its bases with it, in one op; refused when `to` is in use. */
  renumberMarauderClan(home: number, to: number): Promise<boolean>;
  /**
   * Removes what `deletableSystems` takes of `ids` and every lane touching them in one edit, once
   * the user has confirmed: under the global symmetry their counterparts too, and on a save the
   * ones it added, which the core alone checks when the edit runs. One system a save already had
   * is asked about only once the core would delete it, and its refusal shown. The ids are
   * followed through the edits queued before it.
   */
  removeSystems(ids: readonly number[]): Promise<boolean>;
  /**
   * Deletes megastructure row `megastructure` of the open save, with what its type's dismantle
   * takes back as the loaded game data says. Resolves true when the edit applied.
   */
  deleteMegastructure(megastructure: number): Promise<boolean>;
  /**
   * Deletes every ring world of save system `system` whole: its segments, colonies first, and its
   * megastructures. Resolves true when the edit applied.
   */
  deleteRingWorld(system: number): Promise<boolean>;
  /**
   * Adds a paint stroke's systems at `points`, numbered from the next free id, and its lanes in
   * one edit; a pair's negative id -k names `points[k - 1]`.
   */
  paintStroke(points: readonly Pt[], pairs: readonly Pair[]): Promise<boolean>;
  /** Removes the systems an erase stroke swept, in one edit. */
  eraseStroke(ids: readonly number[]): Promise<boolean>;
  /** Cuts the lanes an erase or cut stroke swept, in one edit. */
  cutLanes(pairs: Pair[]): Promise<boolean>;
  /** Adds the lanes a connect stroke found between the systems it swept, in one edit. */
  connectStroke(pairs: readonly Pair[]): Promise<boolean>;
  /**
   * Moves the systems a spread stroke moves over the galaxy as it stands when the edit is
   * queued, symmetric images included, in one edit named for whether it spread them or, with
   * `gather`, gathered them.
   */
  spreadStroke(over: MovesOver, gather: boolean): Promise<boolean>;
  /**
   * Adds flag `name` to each of the systems `swept` that lacks it over the galaxy as it stands
   * when the edit is queued, or with `remove` takes it off each that has it, in one edit; nothing
   * is sent when none would change.
   */
  flagStroke(name: string, swept: readonly number[], remove: boolean): Promise<boolean>;
  /**
   * Links every separate cluster of systems into one with the shortest lanes that cross none,
   * in one edit; nothing is sent when the galaxy is already one piece.
   */
  joinIslands(): Promise<boolean>;
  /**
   * Places the pending shape's systems and lanes as one edit, built in the queue from the same
   * seed, and clears it. Resolves true when the edit applied.
   */
  placePendingShape(): Promise<boolean>;
  /** Writes the fallen empire zone `id` anchors, or removes it with null. */
  setFeZone(id: number, zone: FeZone | null): Promise<boolean>;
  /** Gives `id` a zone in the first clear direction at the default distance, and selects it. */
  addFeZone(id: number): Promise<boolean>;
  /** Anchors a zone on the system nearest a world point, its ring snapped to the point. */
  addFeZoneAt(point: { x: number; y: number }): Promise<boolean>;
  /** Moves the ring `id` anchors, keeping its kind; the zone becomes the user's own. */
  moveFeZone(id: number, direction: FeDirection, distance: number): Promise<boolean>;
  /** Asks how many automatic zones to fit; nothing is written yet. */
  promptFeZoneFit(): Promise<void>;
  cancelFeZoneFit(): void;
  /** Replaces the automatic zones with `count` of the mod's candidates, spread across the map. */
  fitFeZones(count: number): Promise<void>;
  /** Writes the empire-count header keys the mod's formulas give the scenario's seats. */
  updateEmpireCounts(): Promise<void>;
  /**
   * Writes the Prepare choices over the open scenario as one edit: its history line and how many
   * systems it changed, or null when nothing was written.
   */
  prepareForNewGame(
    choices: RowChoice[],
    options: PrepareOptions,
  ): Promise<{ seq: number; changes: number } | null>;
  /**
   * Makes `a` and `b` the two ends of a new wormhole pair: in a save a natural wormhole in each,
   * in a scenario a Paint a Galaxy pair numbered past every pair in use.
   */
  linkWormholePair(a: number, b: number): Promise<boolean>;
  /** Takes the pair `a` and `b` share away from both; nothing when they share none. */
  unlinkWormholePair(a: number, b: number): Promise<boolean>;
  /**
   * Writes the save's wormhole pair between `a` and `b` again at fresh ids, as one edit, for a pair
   * an editor before 0.27.4 numbered beside a bypass the game wrote.
   */
  renumberWormholePair(a: number, b: number): Promise<boolean>;
  /** Adds `system` to the systems the mod lays hyperlanes from into the zone `anchor` anchors. */
  linkToFeZone(anchor: number, system: number): Promise<boolean>;
  /**
   * Adds every one of `ids` that can be linked to the zone `anchor` anchors, in one edit; the
   * ones that cannot are left out, and only when none can is the first refusal reported.
   */
  linkToFeZoneAll(anchor: number, ids: number[]): Promise<boolean>;
  /** Takes `system` out of the systems linked to the zone `anchor` anchors. */
  unlinkFromFeZone(anchor: number, system: number): Promise<boolean>;
  /** Gives the zone `anchor` anchors back to the mod's own rule: no custom connections at all. */
  resetFeLinks(anchor: number): Promise<boolean>;
  /** Takes `system` off every connection id no zone anchor takes; its links to zones stay. */
  dropDanglingFeLinks(system: number): Promise<boolean>;
  /** Adds a lane between every unlinked pair of selected systems, up to `CONNECT_ALL_MAX` of them. */
  connectSelected(): Promise<void>;
  /** Adds the missing lanes of the mesh over the selected systems at the chrome's `laneDensity`. */
  connectSelectedMesh(): Promise<void>;
  /** Adds a lane from `target` to every selected system not yet linked to it. */
  connectSelectedTo(target: number): Promise<void>;
  /** Makes `system` and `other` trade places; each place keeps its hyperlanes. Symmetry does not widen it. */
  swapSystems(system: number, other: number): Promise<boolean>;
  /** Cuts every lane between two selected systems. */
  cutLanesBetweenSelected(): Promise<void>;
  /** Cuts every lane between `target` and a selected system. */
  cutLanesToSelected(target: number): Promise<void>;
  /**
   * Prevents a lane between each pair and, under the global symmetry, each counterpart pair, as
   * one edit; a lane standing between any of them is cut first.
   */
  preventLanes(pairs: readonly Pair[]): Promise<boolean>;
  /** Prevents a lane between `target` and every selected system not kept from it yet. */
  preventLanesToSelected(target: number): Promise<void>;
  /** Allows a lane again between `target` and every selected system kept from it. */
  allowLanesToSelected(target: number): Promise<void>;
  /** Cuts every lane of every selected system. */
  isolateSelected(): Promise<void>;
  /** Sets every lane touching a selected system to `floor(distance)` where it differs. */
  resetSelectedLaneLengths(): Promise<void>;
  /**
   * Resolves true when the edit applied; a refused op sets the session error and resolves false,
   * and so does a builder that sends nothing. A reclassification a later edit takes over may
   * still be settling when it resolves.
   */
  applyOp(op: OpSource): Promise<boolean>;
  /** Applies `op` and, under the global symmetry, the same edit to every counterpart, as one edit. */
  applySymmetric(op: OpSource): Promise<boolean>;
  /**
   * Sets the seat `seat` makes of system `id` and, under the global symmetry, the one it makes of
   * each counterpart, as one edit. `seat` leaves a system it returns undefined for as it is, and
   * a seat reserved for one empire goes on `id` alone.
   */
  setSeat(
    id: number,
    seat: (system: SystemNode) => SpawnScript | null | undefined,
  ): Promise<boolean>;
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
  feZoneFitPrompt: null as { candidates: number; automatic: number } | null,
  rotatePivot: null as Pt | null,
} satisfies Partial<EditorState>;

export const useEditorStore = create<EditorState>((set, get) => {
  const edits = editPipeline(set, get, (ids) => selectSystems(ids, false));
  return {
    ...INITIAL,
    fitNonce: 0,
    fitSelectionNonce: 0,
    rotateNebulae: true,
    ...edits.actions,
    ...nebulaActions(set, get, edits.runEdit),
    ...laneActions(set, get),
    ...feZoneActions(set, get, edits.runEdit),
    ...marauderActions(set, get),
    ...brushActions(set, get, edits.runEdit),
    ...shapeActions(set, get, edits.runEdit),
    ...searchActions(set, get),
    ...addSystemActions(set, get, edits.runEdit),
    ...removeActions(set, get, edits.runEdit),
    ...heightActions(get),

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

    async deleteSelection() {
      const target = deletableSelection(get());
      if (target === null) return;
      switch (target.kind) {
        case "nebula":
          await get().removeNebula(target.index);
          return;
        case "systems":
        case "added":
        case "held":
          await get().removeSystems(get().selection);
          return;
        case "lane": {
          const { a, b } = target.lane;
          if (await get().applySymmetric({ type: "RemoveLane", a, b })) set({ selectedLane: null });
        }
      }
    },

    async nudgeSelection(dx, dy) {
      if (get().selection.length === 0) return;
      await get().applySymmetric(() => {
        const moves = get().selection.flatMap((id) => {
          const s = systems().get(id);
          return s ? [{ system: id, x: s.x + dx, y: s.y + dy }] : [];
        });
        if (moves.length === 0) return null;
        return moves.length === 1
          ? { type: "MoveSystem", ...moves[0] }
          : { type: "MoveSystems", moves };
      });
    },

    setRotatePivot(pivot) {
      set({ rotatePivot: pivot });
    },

    setRotateNebulae(on) {
      set({ rotateNebulae: on });
    },

    async rotateSelection(degrees) {
      return get().applyOp(() => rotationOp(get(), useGalaxyStore.getState(), degrees));
    },

    async addSystemAt(x, y, initializer = null, spawnWeight = null) {
      // Under the Paint a Galaxy profile the weight is the site's script, keyed to the id the core will give.
      const paint = getPaintLayer() && spawnWeight !== null;
      const op = (): Op => ({
        type: "AddSystem",
        system: null,
        x,
        y,
        name: null,
        initializer,
        spawn_weight: paint ? null : spawnWeight,
        spawn_script: paint ? enabledScriptFor(nextSystemId(systems().values())) : null,
      });
      const outcome = await runAdd(edits.runEdit, x, y, () => ipc.applyOp(symmetricOp(op())));
      if (outcome === null) return false;
      if (outcome.added) await get().select(outcome.added.id);
      return true;
    },

    async prepareForNewGame(choices, options) {
      const prepared = await runAnswered(edits.runEdit, () => ipc.prepareApply(choices, options));
      return prepared && { seq: prepared.edit.entry.seq, changes: prepared.changes };
    },

    async updateEmpireCounts() {
      await edits.runEdit(async () => {
        const entries = await ipc.headerEmpireCounts();
        return ipc.applyOp({ type: "SetHeaderKeys", entries });
      });
    },

    async linkWormholePair(a, b) {
      if (canEdit("wormhole_pairs")) {
        const linked = await get().applyOp({ type: "AddWormholePair", a, b });
        if (linked) useMapChromeStore.getState().setLayerQuietly("bypasses", true);
        return linked;
      }
      const linked = await get().applyOp(() => ({
        type: "SetWormholePair",
        a,
        b,
        pair: nextWormholePair(systems().values()),
      }));
      if (linked) useMapChromeStore.getState().setLayerQuietly("day_one_bypasses", true);
      return linked;
    },

    async unlinkWormholePair(a, b) {
      if (canEdit("wormhole_pairs")) {
        if (wormholePartnerOf(useGalaxyStore.getState().bypasses, a) !== b) return false;
        return get().applyOp({ type: "RemoveWormholePair", a, b });
      }
      if (sharedWormholePair(systems(), a, b) === null) return false;
      return get().applyOp({ type: "SetWormholePair", a, b, pair: null });
    },

    async renumberWormholePair(a, b) {
      if (!canEdit("wormhole_pairs")) return false;
      return get().applyOp(() => ipc.renumberWormholeOp(a, b));
    },

    resetSession() {
      set({ ...INITIAL });
    },
  };
});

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

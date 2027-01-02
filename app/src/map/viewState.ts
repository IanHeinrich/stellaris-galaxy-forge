import type { GalaxyDelta } from "../generated/GalaxyDelta";
import type { PreparedMap } from "../generated/PreparedMap";
import type { SpecialKind } from "../generated/SpecialKind";
import { onTextChange } from "../lib/i18n";
import type { HeightPreview } from "../lib/height";
import type { AppIssue } from "../lib/issues";
import type { Outcome } from "../lib/scenario/prepareCopy";
import { documentCapabilities } from "../lib/capabilities";
import type { GalaxyLayers } from "../lib/visual/layerIds";
import { shownTilt } from "../lib/visual/tilt";
import { watchRings, type WatchRings } from "../lib/watchlist";
import { useDiplomacyMapStore } from "../store/empires/diplomacyMapStore";
import { lastAnswer, usePageStore } from "../store/pages/pageStore";
import { useDetailsStore } from "../store/detailsStore";
import { useEditorStore } from "../store/editorStore";
import { useFileSessionStore } from "../store/fileSessionStore";
import { useGalaxyStore } from "../store/galaxyStore";
import { useGameDataStore } from "../store/gameDataStore";
import { useHeightPreviewStore } from "../store/editor/heightPreviewStore";
import { useIssuesStore } from "../store/issuesStore";
import { useLGateStore } from "../store/galaxy/lgateStore";
import { useMapChromeStore } from "../store/mapChromeStore";
import { usePaintModStore } from "../store/file/paintModStore";
import { usePlanetMoveStore } from "../store/bodies/planetMoveStore";
import { mapDelta, mapIssues, projectionDelta } from "../store/preparedMap";
import {
  ringedSystems,
  shownProjection,
  systemOutcomes,
  usePrepareStore,
} from "../store/prepareStore";
import { useToolStore } from "../store/toolStore";
import { useWatchlistStore } from "../store/galaxy/watchlistStore";
import { bindAll, follows, type Binding, type Store } from "./follows";
import type { HighlightsLayer } from "./layers/HighlightsLayer";
import type { MapLayer } from "./layers/MapLayer";
import { layerShown } from "./layerVisibility";
import { guarded } from "./mapFailure";
import { matchingSystems } from "./matchingSystems";

const EMPTY_MATCH: ReadonlySet<number> = new Set();
const NO_OUTCOME: ReadonlyMap<number, Outcome> = new Map();

/** What a store change moves: the layers, and the camera and context work the controller owns. */
export interface MapView {
  readonly layers: readonly MapLayer[];
  readonly highlights: HighlightsLayer;
  /** Re-reads the stores into a new context and rebuilds every layer from it. */
  rebuild(): void;
  /** The same, unless nothing the layers draw moved. */
  refreshContext(): void;
  syncLayers(): void;
  fit(): void;
  fitSelection(): void;
  /** Frames the systems `ids` as `fitSelection` frames the selection. */
  frameSystems(ids: readonly number[]): void;
  focusOn(id: number): void;
  panTo(x: number, y: number): void;
  /** Leans the map `degrees` away from the viewer, or lays it flat at 0. */
  setTilt(degrees: number): void;
  /** Shows the heights the inspector previews, from the next frame. */
  previewHeights(preview: HeightPreview): void;
  /** Makes the next tick hand the camera to the layers again. */
  invalidate(): void;
}

/** When a binding applies besides a change: as the map binds, or as a new set of layers is made. */
type Applied = "bind" | "layers";

/** The store fields the map follows, and what each moves when it changes. */
const BINDINGS: Array<Binding<MapView, Applied>> = [
  watches(useGalaxyStore, (state, prev, view) => {
    if (state.galaxy !== prev.galaxy) {
      view.rebuild();
      if (state.framed) view.fit();
    } else if (state.version !== prev.version && state.lastDelta) {
      view.refreshContext();
      applyDelta(view, mapDelta(state.lastDelta));
    } else if (state.hiddenCountries !== prev.hiddenCountries) {
      view.refreshContext();
    }
  }),
  watches(useGameDataStore, (_state, _prev, view) => view.refreshContext()),
  follows(useDiplomacyMapStore, [(s) => s.shown, (s) => s.country], (_s, view) =>
    view.refreshContext(),
  ),
  follows(usePageStore, [(s) => lastAnswer(s.held, "standings", null)], (_s, view) =>
    view.refreshContext(),
  ),
  watches(useDetailsStore, (_state, _prev, view) => view.refreshContext()),
  {
    when: "change",
    subscribe: (view) =>
      onTextChange(() =>
        guarded(() => {
          view.refreshContext();
          view.invalidate();
        }),
      ),
  },

  follows(
    useEditorStore,
    [(s) => s.selection],
    (s, view) => view.highlights.setSelection(s.selection),
    "bind",
  ),
  follows(useEditorStore, [(s) => s.hover], (s, view) => view.highlights.setHover(s.hover), "bind"),
  follows(
    useEditorStore,
    [(s) => s.selection],
    (s, view) => pinLabels(view, s.selection),
    "layers",
  ),
  follows(useEditorStore, [(s) => s.hover], (s, view) => setHovered(view, s.hover), "layers"),
  follows(
    useEditorStore,
    [(s) => s.selection],
    (s, view) => setSelection(view, s.selection),
    "layers",
  ),
  follows(
    useEditorStore,
    [(s) => s.rotatePivot],
    (s, view) => view.highlights.setRotatePivot(s.rotatePivot),
    "bind",
  ),
  follows(
    useToolStore,
    [(s) => s.tool],
    (s, view) => view.highlights.setRotateShown(s.tool === "select"),
    "bind",
  ),
  follows(
    useEditorStore,
    [(s) => s.selectedLane],
    (s, view) => view.highlights.setSelectedLane(s.selectedLane),
    "bind",
  ),
  follows(
    useEditorStore,
    [(s) => s.selectedNebula],
    (s, view) => setSelectedNebula(view, s.selectedNebula),
    "layers",
  ),
  follows(
    useEditorStore,
    [(s) => s.searchRings, (s) => s.heldRings],
    (s, view) => view.highlights.setSearched(new Set([...s.searchRings, ...s.heldRings])),
    "bind",
  ),
  follows(useEditorStore, [(s) => s.framed], (s, view) => {
    if (s.framed) view.frameSystems(s.framed.ids);
  }),
  follows(useEditorStore, [(s) => s.focus], (s, view) => {
    if (s.focus) view.focusOn(s.focus.id);
  }),
  follows(useEditorStore, [(s) => s.pan], (s, view) => {
    if (s.pan) view.panTo(s.pan.x, s.pan.y);
  }),

  follows(
    useMapChromeStore,
    [(s) => s.layers],
    (s, view) => applyLayerVisibility(view, s.layers),
    "layers",
  ),
  follows(useMapChromeStore, [(s) => s.layers], (_s, view) => view.refreshContext()),
  follows(useToolStore, [(s) => s.tilt], (_s, view) => applyTilt(view), "bind"),
  follows(
    useHeightPreviewStore,
    [(s) => s.preview],
    (s, view) => view.previewHeights(s.preview),
    "bind",
  ),
  follows(
    useMapChromeStore,
    [(s) => s.lanePreview],
    (s, view) => view.highlights.setLanePreview(s.lanePreview),
    "bind",
  ),
  follows(
    useMapChromeStore,
    [(s) => s.addSystemPreview],
    (s, view) => view.highlights.setAddSystemPreview(s.addSystemPreview),
    "bind",
  ),
  follows(
    useMapChromeStore,
    [(s) => s.shownKinds],
    (s, view) => setShownKinds(view, s.shownKinds),
    "layers",
  ),
  follows(useMapChromeStore, [(s) => s.hiddenInitializers], (_s, view) => view.refreshContext()),
  follows(useMapChromeStore, [(s) => s.hiddenPrecursors], (_s, view) => view.refreshContext()),
  follows(
    useMapChromeStore,
    [(s) => s.soloPrecursor],
    (s, view) => {
      for (const layer of view.layers) layer.setSoloPrecursor?.(s.soloPrecursor);
    },
    "layers",
  ),
  follows(
    useMapChromeStore,
    [(s) => s.highlightInitializer],
    (s, view) => setMatched(view, s.highlightInitializer),
    "bind",
  ),

  follows(
    usePrepareStore,
    [(s) => s.hovered, (s) => s.preview],
    (s, view) =>
      view.highlights.setPrepared(new Set(ringedSystems(s)), s.hovered === "fallen_empires"),
    "bind",
  ),
  follows(
    usePrepareStore,
    [(s) => s.outcomeShown, (s) => s.preview, (s) => s.choices],
    (s, view) => setOutcome(view, s.outcomeShown ? systemOutcomes(s) : NO_OUTCOME),
    "layers",
  ),
  watches(usePrepareStore, (state, prev, view) => {
    const before = shownProjection(prev);
    const after = shownProjection(state);
    if (before !== after) showProjection(view, before, after);
  }),

  follows(
    useToolStore,
    [(s) => s.marks],
    (s, view) => {
      for (const layer of view.layers) layer.setTerritoryMarks?.(s.marks);
    },
    "layers",
  ),

  follows(
    usePlanetMoveStore,
    [(s) => s.cut],
    (s, view) => view.highlights.setCutSource(s.cut?.from ?? null),
    "bind",
  ),

  follows(useIssuesStore, [(s) => s.issues], (_s, view) => setIssues(view, mapIssues()), "layers"),
  follows(
    useWatchlistStore,
    [(s) => s.entries, (s) => s.results],
    (s, view) => setWatchlist(view, watchRings(s.entries, s.results)),
    "layers",
  ),
  follows(
    useLGateStore,
    [(s) => s.revealed],
    (s, view) => setLGateRevealed(view, s.revealed),
    "layers",
  ),
  follows(useFileSessionStore, [(s) => s.capabilities], (_s, view) => {
    view.syncLayers();
    applyTilt(view);
  }),
  follows(useFileSessionStore, [(s) => s.kind], (_s, view) => {
    view.refreshContext();
    applyLayerVisibility(view, useMapChromeStore.getState().layers);
  }),
  follows(
    useFileSessionStore,
    [(s) => s.painted, (s) => s.paintChosen, (s) => s.path, (s) => s.copy],
    (_s, view) => view.refreshContext(),
  ),
  follows(usePaintModStore, [(s) => s.paintMod], (_s, view) => view.refreshContext()),
];

/** Subscribes the map to every field it follows and applies the ones standing now. */
export function bindViewState(view: MapView): () => void {
  return bindAll(BINDINGS, view, (when) => when !== "change");
}

/** Hands a freshly made set of layers the view state the standing ones hold. */
export function dressLayers(view: MapView): void {
  for (const binding of BINDINGS) {
    if (binding.when === "layers") binding.apply?.(view);
  }
}

/** For a store whose fields are read together, such as the three shapes a galaxy change takes. */
function watches<S>(
  store: Store<S>,
  listen: (state: S, prev: S, view: MapView) => void,
): Binding<MapView, Applied> {
  return {
    when: "change",
    subscribe: (view) => store.subscribe((state, prev) => guarded(() => listen(state, prev, view))),
  };
}

function applyDelta(view: MapView, delta: GalaxyDelta): void {
  for (const layer of view.layers) layer.applyDelta(delta);
  view.invalidate();
}

function pinLabels(view: MapView, selection: number[]): void {
  for (const layer of view.layers) layer.setPinned?.(selection);
  view.invalidate();
}

function setHovered(view: MapView, id: number | null): void {
  for (const layer of view.layers) layer.setHovered?.(id);
}

function setSelection(view: MapView, ids: readonly number[]): void {
  for (const layer of view.layers) layer.setSelection?.(ids);
}

function setShownKinds(view: MapView, kinds: ReadonlySet<SpecialKind>): void {
  for (const layer of view.layers) layer.setShownKinds?.(kinds);
}

function setSelectedNebula(view: MapView, index: number | null): void {
  for (const layer of view.layers) layer.setSelectedNebula?.(index);
}

function setIssues(view: MapView, issues: readonly AppIssue[]): void {
  for (const layer of view.layers) layer.setIssues?.(issues);
}

/**
 * Swaps the map between the document and the map as Prepare's choices would leave it. The layers
 * that redraw one system at a time are handed each system either projection rewrites.
 */
function showProjection(
  view: MapView,
  before: PreparedMap | null,
  after: PreparedMap | null,
): void {
  view.refreshContext();
  applyDelta(view, projectionDelta(before, after));
  setIssues(view, mapIssues());
}

function setWatchlist(view: MapView, rings: readonly WatchRings[]): void {
  for (const layer of view.layers) layer.setWatchlist?.(rings);
  view.invalidate();
}

function setOutcome(view: MapView, outcomes: ReadonlyMap<number, Outcome>): void {
  for (const layer of view.layers) layer.setOutcome?.(outcomes);
  view.invalidate();
}

function setLGateRevealed(view: MapView, revealed: boolean): void {
  for (const layer of view.layers) layer.setLGateRevealed?.(revealed);
  view.invalidate();
}

function setMatched(view: MapView, key: string | null): void {
  const ids = key === null ? EMPTY_MATCH : matchingSystems(useGalaxyStore.getState().systems, key);
  view.highlights.setMatched(ids);
}

function applyLayerVisibility(view: MapView, layers: GalaxyLayers): void {
  const capabilities = documentCapabilities(useFileSessionStore.getState());
  for (const layer of view.layers) {
    layer.setVisible(layerShown(layer.id, layers, capabilities));
    layer.setDetailsShown?.(layers.details ?? true);
    layer.setClansShown?.(layers.marauders ?? true);
  }
  view.invalidate();
}

/** The tilt the slider asks for, where the open document lets the map lean. */
function applyTilt(view: MapView): void {
  const capabilities = documentCapabilities(useFileSessionStore.getState());
  view.setTilt(shownTilt(useToolStore.getState().tilt, capabilities));
}

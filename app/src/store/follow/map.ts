/** The map's layers, tool and scene, which follow the document, the selection and the dock. */
import { SOURCES, groupState, sectionIdsOf, splitsBySource } from "../../lib/visual/layerGroups";
import { GalaxyLayerId } from "../../lib/visual/layerIds";
import { renumbering } from "../../lib/renumber";
import { useDetailsStore } from "../detailsStore";
import { useEditorStore } from "../editorStore";
import { useFileSessionStore } from "../fileSessionStore";
import { useGalaxyStore } from "../galaxyStore";
import { useGameDataStore } from "../gameDataStore";
import { settleSoon } from "../editor/settleSeats";
import { useHeightPreviewStore } from "../editor/heightPreviewStore";
import { useInspectorStore } from "../inspectorStore";
import { useLayoutStore } from "../app/layoutStore";
import { useMapChromeStore } from "../mapChromeStore";
import { usePlanetMoveStore } from "../bodies/planetMoveStore";
import { useMapPlacementStore } from "../pickers/mapPlacementStore";
import { currentBarMode, sceneSystem, pickedIn, useSceneStore } from "../sceneStore";
import { flagBrushPaintsRegion, toolAllowed, useToolStore } from "../toolStore";

// A derived section is closed by default while nothing of its source draws, so a group crossing
// that line drops the overrides that would otherwise fight the new default.
export function followGroups(): void {
  useMapChromeStore.subscribe((state, previous) => {
    if (state.layers === previous.layers && state.shownKinds === previous.shownKinds) return;
    const kind = useFileSessionStore.getState().kind;
    if (!splitsBySource(kind)) return;
    const crossed = SOURCES.filter(
      (source) =>
        (groupState(state, kind, source) === "off") !==
        (groupState(previous, kind, source) === "off"),
    );
    if (crossed.length === 0) return;
    useInspectorStore.getState().resetSections(crossed.flatMap(sectionIdsOf));
  });
}

/**
 * A layer the app shows for a while and then hides again, through `setLayerQuietly` so the borrow
 * itself never reaches the user's preferences; layer visibility set by hand does. A layer already
 * on is not borrowed, and `borrow` again while borrowed changes nothing.
 */
function layerBorrow(id: GalaxyLayerId): { borrow(): void; giveBack(): void } {
  /** Unsubscribes the watch on the layer, and is null whenever the layer is not borrowed. */
  let watching: (() => void) | null = null;

  // Touching the layer by hand, or a reset, takes it back: from then on it is the user's.
  const release = () => {
    watching?.();
    watching = null;
  };
  return {
    borrow() {
      const chrome = useMapChromeStore.getState();
      if (chrome.layers[id]) return;
      chrome.setLayerQuietly(id, true);
      watching = useMapChromeStore.subscribe((state, previous) => {
        if (state.layers[id] !== previous.layers[id]) release();
      });
    },
    giveBack() {
      if (watching === null) return;
      release();
      useMapChromeStore.getState().setLayerQuietly(id, false);
    },
  };
}

// The Issues tab borrows the issue highlights while it is open.
export function followIssuesTab(): void {
  const layer = layerBorrow("issues");
  useLayoutStore.subscribe(({ tab }, previous) => {
    if (tab === previous.tab) return;
    if (tab === "issues") layer.borrow();
    else layer.giveBack();
  });
}

// The Flag brush borrows the Precursors layer while it paints a precursor's region (D6), which
// game data or a galaxy landing after the brush was picked can make it start or stop doing.
export function followFlagBrush(): void {
  const layer = layerBorrow("precursors");
  const follow = () => (flagBrushPaintsRegion() ? layer.borrow() : layer.giveBack());
  useToolStore.subscribe((state, previous) => {
    if (state.tool !== previous.tool || state.flagName !== previous.flagName) follow();
  });
  useGameDataStore.subscribe((state, previous) => {
    if (state.precursors !== previous.precursors) follow();
  });
  useGalaxyStore.subscribe((state, previous) => {
    if (state.galaxy !== previous.galaxy) follow();
  });
}

// A tool the document in hand or the scene on show cannot take, or any tool once the document
// goes, falls back to Select.
export function followTool(): void {
  useFileSessionStore.subscribe((state, previous) => {
    if (state.status === previous.status && state.capabilities === previous.capabilities) return;
    const { tool } = useToolStore.getState();
    if (tool === "select") return;
    if (state.status !== "ready" || !toolAllowed(tool, currentBarMode())) {
      useToolStore.getState().setTool("select");
    }
  });
  useSceneStore.subscribe((state, previous) => {
    if (state.scene === previous.scene) return;
    const { tool } = useToolStore.getState();
    if (tool !== "select" && !toolAllowed(tool, currentBarMode())) {
      useToolStore.getState().setTool("select");
    }
  });
}

// The marks follow every edit, undo and redo, which can settle one, remove its system or renumber
// it. The tool needs to know which systems hold a colony, so while it is up the details of every
// colonised empire's systems are read, once and again after an edit there.
export function followTerritory(): void {
  const readColonies = () => {
    if (useToolStore.getState().tool !== "territory") return;
    const { systems, countries } = useGalaxyStore.getState();
    const colonised = [...systems.values()].filter(
      ({ owner }) => owner !== null && (countries.get(owner)?.colony_count ?? 0) > 0,
    );
    useDetailsStore.getState().request(colonised.map(({ id }) => id));
  };
  useToolStore.subscribe((state, previous) => {
    if (state.tool !== previous.tool) readColonies();
  });
  useGalaxyStore.subscribe((state, previous) => {
    if (state.systems === previous.systems && state.countries === previous.countries) return;
    const { lastDelta } = state;
    const edited = lastDelta !== null && lastDelta !== previous.lastDelta;
    useToolStore.getState().followMarks(edited ? renumbering(lastDelta) : []);
  });
  useDetailsStore.subscribe((state, previous) => {
    if (state.version === previous.version) return;
    useToolStore.getState().followMarks([]);
    readColonies();
  });
}

// A system scene stays up only while its system is the one selection. A focus on another system
// leaves it too, since the camera heads there; a pan keeps it.
export function followScene(): void {
  useEditorStore.subscribe((state, previous) => {
    const shown = sceneSystem();
    if (shown === null) return;
    const { selection, focus } = state;
    const deselected =
      selection !== previous.selection && (selection.length !== 1 || selection[0] !== shown);
    const focusedAway = focus !== previous.focus && focus !== null && focus.id !== shown;
    if (deselected || focusedAway) useSceneStore.getState().exitScene();
  });
  useSceneStore.subscribe((state, previous) => {
    if (state.visit !== previous.visit) enteredSystem();
    else if (state.scene.kind === "galaxy" && previous.scene.kind === "system") exitedSystem();
    if (state.scene !== previous.scene) useMapPlacementStore.getState().noteScene();
  });
}

// Entering a system selects it, with the galaxy's menu, tooltip, hover and overlays gone; the
// tool is `followTool`'s to put back. The scene is already up, so the selection following it sees the system as shown.
function enteredSystem(): void {
  const shown = sceneSystem();
  if (shown === null) return;
  const editor = useEditorStore.getState();
  const { selection } = editor;
  if (selection.length !== 1 || selection[0] !== shown) void editor.select(shown);
  const chrome = useMapChromeStore.getState();
  chrome.closeContextMenu();
  chrome.hideTooltip();
  editor.setHover(null);
  // Not `clearOverlays`: the hidden initializers belong to the document.
  chrome.setLanePreview(null);
  chrome.setHighlightInitializer(null);
  chrome.setGesture(null);
  chrome.setSceneHint(null);
}

// Leaving a system, however it goes, drops what the scene said in the status bar.
function exitedSystem(): void {
  useMapChromeStore.getState().setSceneHint(null);
}

// A lock names a body by id, and an edit that renumbers no system can still take the body away and
// free its id for a new one, so a lock goes once the details that held its body refresh without it.
export function followLocks(): void {
  useDetailsStore.subscribe((state, previous) => {
    if (state.details === previous.details) return;
    const scene = useSceneStore.getState();
    if (scene.lockedBodies.size === 0) return;
    for (const [id, before] of previous.details) {
      const after = state.details.get(id);
      if (after === before) continue;
      const kept = new Set(after?.planets.map((p) => p.id));
      for (const { id: body } of before.planets) {
        if (!kept.has(body)) scene.unlockBody(body);
      }
    }
  });
}

// An Arrange's linked systems settle once what its preview is drawn from stops changing.
export function followArrange(): void {
  useToolStore.subscribe((state, previous) => {
    if (state.pendingShape !== previous.pendingShape || state.symmetry !== previous.symmetry) {
      settleSoon();
    }
  });
  useGalaxyStore.subscribe((state, previous) => {
    if (state.systems !== previous.systems) settleSoon();
  });
}

// A height preview belongs to the system the inspector shows and to the document as it stands:
// another selection, an edit, undo or redo drops it, and so does another document (`DOCUMENT_SCOPED`).
export function followHeightPreview(): void {
  const clear = () => useHeightPreviewStore.getState().clear();
  useEditorStore.subscribe((state, previous) => {
    if (state.selection !== previous.selection) clear();
  });
  useGalaxyStore.subscribe((state, previous) => {
    if (state.version !== previous.version || state.galaxy !== previous.galaxy) clear();
  });
}

// A selection of bodies or fleets and a cut belong to the open document (`DOCUMENT_SCOPED`). The selection belongs to one system,
// so entering another clears it, and what the details no longer hold there leaves it. A
// selection of one body follows the inspector's page. An edit, undo or redo can change where
// planets may go, so the targets are read again.
export function followPlanetMove(): void {
  const moves = () => usePlanetMoveStore.getState();
  const scene = () => useSceneStore.getState();
  useEditorStore.subscribe((state, previous) => {
    if (state.history === previous.history) return;
    if (useFileSessionStore.getState().status === "ready") moves().refresh();
  });
  useSceneStore.subscribe((state, previous) => {
    if (state.bodySelection !== previous.bodySelection) moves().followSelection();
    if (state.scene === previous.scene && state.visit === previous.visit) return;
    const selection = pickedIn(state);
    const entered = state.visit !== previous.visit;
    if (entered && selection !== null && selection.system !== sceneSystem()) scene().clearPicked();
    scene().followInspector();
  });
  useInspectorStore.subscribe((state, previous) => {
    if (state.stack !== previous.stack) scene().followInspector();
  });
  useDetailsStore.subscribe((state, previous) => {
    if (state.details === previous.details) return;
    const selection = pickedIn(scene());
    const after = selection === null ? undefined : state.details.get(selection.system);
    if (after !== undefined && after !== previous.details.get(after.id)) {
      const bodies = new Set(after.planets.map((p) => p.id));
      const fleets = new Set(after.fleets_present.map((f) => f.id));
      scene().keepPicked("body", (id) => bodies.has(id));
      scene().keepPicked("fleet", (id) => fleets.has(id));
    }
    scene().followInspector();
  });
}

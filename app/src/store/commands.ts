/** The app's commands over the stores: what a key press does, apart from the key it was pressed. */
import type { DocumentKind } from "../generated/DocumentKind";
import { documentCapabilities } from "../lib/capabilities";
import {
  isToolAction,
  keyAction,
  layerKeyOf,
  modalDialogOpen,
  nudgeOf,
  orbitNudge,
  radiusStepOf,
  takesKey,
  toolOfAction,
  type KeyAction,
  type KeyLike,
  type Nudge,
} from "../lib/keys";
import { groupsFor, type Source } from "../lib/visual/layerGroups";
import {
  barShows,
  barShowsLayer,
  barTakes,
  layerAtKey,
  onSceneSwitch,
  type BarCommand,
} from "../lib/visual/barMode";
import { useEditorStore } from "./editorStore";
import { useFileSessionStore } from "./fileSessionStore";
import { useGalaxyStore } from "./galaxyStore";
import { useGameDataStore } from "./gameDataStore";
import { useMapPlacementStore } from "./pickers/mapPlacementStore";
import { useInitializerBrowserStore } from "./pickers/initializerBrowserStore";
import { refKey, useInspectorStore, type Entry } from "./inspectorStore";
import { useLayoutStore } from "./app/layoutStore";
import { useMapChromeStore } from "./mapChromeStore";
import { moveNebula, setNebulaRadius } from "./editor/nebulaEdits";
import { showOpenScreen, useOpenScreenStore } from "./file/openScreenStore";
import {
  bodiesCanCopy,
  pastesInto,
  pointerPlacement,
  usePlanetMoveStore,
} from "./bodies/planetMoveStore";
import { nudgeSelection } from "./editor/positionEdits";
import { deleteSelection } from "./editor/removalEdits";
import { canEnterSystem, currentBarMode, sceneSystem, pickedIn, useSceneStore } from "./sceneStore";
import { placePendingShape } from "./editor/shapeEdits";
import { nudgeBody } from "./galaxy/systemGeometry";
import { giveMarkedSystems } from "./empires/systemHandover";
import { toolAllowed, useToolStore } from "./toolStore";

export interface CommandEffects {
  focusSearch(): void;
  browseInitializers(targets: readonly number[]): void;
}

function hasCrumb(): boolean {
  return useInspectorStore.getState().stack.length > 1;
}

/** Whether Backspace and Alt+← have somewhere to go back to: a crumb, or out of a system. */
export function canGoBack(): boolean {
  return hasCrumb() || sceneSystem() !== null;
}

/** Pops a crumb, or with none to pop leaves the system shown. */
function goBack(): void {
  if (hasCrumb()) useInspectorStore.getState().back();
  else backToGalaxy();
}

/** Back to galaxy, as Esc, the crumb and the menus ask for it: the inspector goes back to its root. */
export function backToGalaxy(): void {
  if (sceneSystem() === null) return;
  useInspectorStore.getState().popTo(0);
  useSceneStore.getState().exitScene();
}

/**
 * Goes to system `id`'s page, back down the stack when the page is on it, else by selecting
 * the system, and eases the map to it either way.
 */
export function openSystem(id: number): void {
  const inspector = useInspectorStore.getState();
  const key = refKey({ kind: "system", id });
  const at = inspector.stack.findIndex((entry) => refKey(entry.ref) === key);
  if (at < 0) {
    void useEditorStore.getState().jumpTo(id);
    return;
  }
  inspector.popTo(at);
  useEditorStore.getState().focusOn(id);
}

/** Goes to country `id`'s page, back down the stack when the page is on it, else above the page on top. */
export function openCountry(id: number, label: string): void {
  const inspector = useInspectorStore.getState();
  const entry: Entry = { ref: { kind: "country", id }, label };
  const at = inspector.stack.findIndex((page) => refKey(page.ref) === refKey(entry.ref));
  if (at < 0) inspector.open(entry);
  else inspector.popTo(at);
}

/** Enter: shows the one selected system, with nothing but the map focused. True when it did. */
function enterSelectedSystem(): boolean {
  const { selection } = useEditorStore.getState();
  if (selection.length !== 1 || sceneSystem() !== null || !canEnterSystem() || !mapHasFocus()) {
    return false;
  }
  useSceneStore.getState().enterSystem(selection[0]);
  return sceneSystem() === selection[0];
}

/**
 * Enter in the Shape tool: places the pending shape while the map or the shape's options have
 * focus, so Enter after Shuffle still places. True when it did.
 */
function placeShape(): boolean {
  if (useToolStore.getState().pendingShape === null) return false;
  if (!mapHasFocus() && !shapeOptionsHaveFocus()) return false;
  void placePendingShape();
  return true;
}

/** Enter in the Territory tool: gives the marked systems, with nothing but the map focused. */
function confirmMarks(): boolean {
  if (useToolStore.getState().marks.size === 0 || !mapHasFocus()) return false;
  void giveMarkedSystems();
  return true;
}

/** M: shows the one selected system, or leaves the system shown. True when it did either. */
export function toggleSystemView(): boolean {
  if (sceneSystem() !== null) {
    backToGalaxy();
    return true;
  }
  const { selection } = useEditorStore.getState();
  if (selection.length !== 1 || !canEnterSystem()) return false;
  useSceneStore.getState().enterSystem(selection[0]);
  return sceneSystem() === selection[0];
}

/** `[` / `]` shrink or grow the active brush. True when a brush took the press. */
export function resizeBrush(step: number): boolean {
  const tools = useToolStore.getState();
  if (tools.tool === "select") return false;
  tools.stepSize(step < 0 ? -1 : 1);
  return true;
}

/** `[` / `]` resize the selected nebula, one op per press. True when the press was the nebula's. */
export function resizeNebula(step: number): boolean {
  const editor = useEditorStore.getState();
  const index = editor.selectedNebula;
  if (index === null) return false;
  const nebula = useGalaxyStore.getState().nebulae[index];
  if (nebula && nebula.radius + step > 0) void setNebulaRadius(index, nebula.radius + step);
  return true;
}

/**
 * Whether Shift+Arrow has something to move now: the body the inspector shows in a system view,
 * else the galaxy's selected nebula or systems. Without one, Shift+Arrow pans the map fast.
 */
export function nudgeHasTarget(): boolean {
  if (!barTakesNow("nudge")) return false;
  if (currentBarMode() === "system") {
    const stack = useInspectorStore.getState().stack;
    const ref = stack[stack.length - 1]?.ref;
    return ref?.kind === "body" && ref.system === sceneSystem();
  }
  const editor = useEditorStore.getState();
  const index = editor.selectedNebula;
  if (index !== null) return useGalaxyStore.getState().nebulae[index] !== undefined;
  return editor.selection.length > 0;
}

/** Shift+Arrow: moves the body the inspector shows in a system view, else the galaxy's selection. */
export function nudgeSelected(nudge: Nudge): void {
  if (!nudgeHasTarget()) return;
  if (currentBarMode() === "system") {
    void nudgeBody(orbitNudge(nudge));
    return;
  }
  const { dx, dy } = nudge;
  const editor = useEditorStore.getState();
  const index = editor.selectedNebula;
  if (index === null) {
    void nudgeSelection(dx, dy);
    return;
  }
  const nebula = useGalaxyStore.getState().nebulae[index];
  if (nebula) void moveNebula(index, nebula.x + dx, nebula.y + dy);
}

/** A number key: the layer it switches in the bar shown, on the switch that bar's map reads. */
export function toggleLayerKey(index: number): void {
  const mode = currentBarMode();
  const layer = layerAtKey(index, mode);
  const capabilities = documentCapabilities(useFileSessionStore.getState());
  if (layer === null || !barShowsLayer(mode, layer, capabilities)) return;
  const chrome = useMapChromeStore.getState();
  if (onSceneSwitch(mode, layer)) chrome.toggleSceneLayer(layer);
  else chrome.toggleLayerKey(index);
}

/** Removes whatever Delete names for the selection, asking first where the store does. */
export function deleteSelected(): void {
  if (barTakesNow("deleteSelection")) void deleteSelection();
}

export function selectAll(): void {
  if (barTakesNow("selectAll")) void useEditorStore.getState().selectAll();
}

/** Whether the bar shown takes `command`; the menus and arrow keys reach these past `run`. */
function barTakesNow(command: BarCommand): boolean {
  return barTakes(currentBarMode(), command);
}

/** Draws the scenario system shown as another roll of its initializer. */
export function rollAgain(): void {
  useSceneStore.getState().rollAgain();
}

export function fitAll(): void {
  useEditorStore.getState().requestFit();
}

/** Frames the selected systems or nebula, or the whole galaxy when nothing is selected. */
export function fitSelected(): void {
  const editor = useEditorStore.getState();
  if (editor.selection.length === 0 && editor.selectedNebula === null) editor.requestFit();
  else editor.fitSelection();
}

export function undo(): void {
  void useEditorStore.getState().undo();
}

export function redo(): void {
  void useEditorStore.getState().redo();
}

export function save(): void {
  void useFileSessionStore.getState().save();
}

export function saveAs(): void {
  void useFileSessionStore.getState().saveAs();
}

/** Closes the open document, once any unsaved changes are agreed to go. */
export function closeDocument(): void {
  const session = useFileSessionStore.getState();
  if (session.status === "ready") void session.close();
}

/** Clears two or more bodies or fleets selected in the system shown, with the inspector back on the system. */
function clearShownBodies(): boolean {
  const selection = pickedIn(useSceneStore.getState());
  if (selection === null || selection.ids.length < 2 || selection.system !== sceneSystem()) {
    return false;
  }
  useSceneStore.getState().clearPicked();
  useInspectorStore.getState().popTo(0);
  return true;
}

/** Whether planets are selected in the system shown. */
function shownPlanetsSelected(): boolean {
  const shown = sceneSystem();
  return shown !== null && useSceneStore.getState().bodySelection?.system === shown;
}

/** Whether the user has text selected, which Ctrl+C copies rather than the planets. */
function textSelected(): boolean {
  const text = globalThis.getSelection?.();
  return text != null && !text.isCollapsed;
}

/** Ctrl+X: cuts the planets selected in the system shown. True when it did. */
function cutShownPlanets(): boolean {
  return shownPlanetsSelected() && usePlanetMoveStore.getState().cutSelection();
}

/** Ctrl+C: copies the planets selected in the system shown. True when it asked the core to. */
function copyShownPlanets(): boolean {
  if (!shownPlanetsSelected() || !bodiesCanCopy() || textSelected()) return false;
  void usePlanetMoveStore.getState().copySelection();
  return true;
}

/**
 * Ctrl+V: pastes the cut or copied planets into the system shown, a lone one at the pointer, or
 * on the galaxy map into the one selected system. True when it did.
 */
function pasteHere(): boolean {
  const shown = sceneSystem();
  const { selection } = useEditorStore.getState();
  const to = shown ?? (selection.length === 1 ? selection[0] : null);
  const moves = usePlanetMoveStore.getState();
  if (to === null || !pastesInto(moves, to)) return false;
  // A copied group lines up at the pointer's angle; a cut goes there only when it is one planet.
  const placed = moves.cut !== null ? moves.cut.planets.length === 1 : moves.copy !== null;
  void moves.paste(to, shown !== null && placed ? pointerPlacement(to) : null);
  return true;
}

function escape(inInput: boolean): void {
  if (useInitializerBrowserStore.getState().open) {
    useInitializerBrowserStore.getState().close();
    return;
  }
  if (inInput) return;
  const layout = useLayoutStore.getState();
  const chrome = useMapChromeStore.getState();
  if (layout.openDialog) {
    layout.hideOpenDialog();
  } else if (chrome.contextMenu) {
    chrome.closeContextMenu();
  } else if (sceneSystem() === null && useEditorStore.getState().clearHeldRings()) {
    return;
  } else if (useToolStore.getState().dropShape()) {
    return;
  } else if (useToolStore.getState().clearMarks()) {
    return;
  } else if (useToolStore.getState().tool !== "select") {
    useToolStore.getState().setTool("select");
  } else if (useMapPlacementStore.getState().drop()) {
    return;
  } else if (usePlanetMoveStore.getState().clearClipboard()) {
    return;
  } else if (clearShownBodies()) {
    return;
  } else if (useInspectorStore.getState().escape()) {
    return;
  } else if (sceneSystem() !== null) {
    backToGalaxy();
  } else {
    void useEditorStore.getState().clearSelection();
  }
}

// Menus and dialogs render inside `.map-area` too, and Enter on one of them is its own.
function mapHasFocus(): boolean {
  const active = document.activeElement;
  if (active === null || active === document.body) return true;
  // A control over the map that went may have left the focus to what held it, which has no keys.
  if (active.hasAttribute("data-lent-focus"))
    return active.closest('.dock, [role="menu"]') === null;
  return active instanceof HTMLCanvasElement && active.closest(".map-host") !== null;
}

function shapeOptionsHaveFocus(): boolean {
  const active = document.activeElement;
  return active instanceof HTMLElement && active.closest(".shape-options") !== null;
}

/** Whether a document of `kind` has a master over `source`'s group for its key to switch. */
function hasMaster(kind: DocumentKind | null, source: Source): boolean {
  return groupsFor(kind).some((group) => group.master && group.source === source);
}

/** Runs one command, and says whether the key press was the app's to keep. */
export function run(action: KeyAction, inInput: boolean, effects: CommandEffects): boolean {
  if (!barTakesNow(action)) return true;
  if (isToolAction(action)) {
    const tool = toolOfAction(action);
    return toolAllowed(tool, currentBarMode()) && useToolStore.getState().setTool(tool);
  }
  const chrome = useMapChromeStore.getState();
  const session = useFileSessionStore.getState();
  const layout = useLayoutStore.getState();
  switch (action) {
    case "open":
      showOpenScreen();
      return true;
    case "browse":
      if (session.status !== "loading" && useGameDataStore.getState().startup !== "setup") {
        void session.pickAndOpen(undefined, undefined, useOpenScreenStore.getState().scenarios);
      }
      return true;
    case "close":
      closeDocument();
      return true;
    case "clearSelection":
      escape(inInput);
      return false;
    case "deleteSelection":
      void deleteSelection();
      return true;
    case "selectAll":
      void useEditorStore.getState().selectAll();
      return true;
    case "fit":
      fitAll();
      return true;
    case "fitSelection":
      fitSelected();
      return true;
    case "focusSearch":
      effects.focusSearch();
      return true;
    case "toggleDock":
      layout.toggleDock();
      return true;
    case "issuesTab":
      layout.setTab("issues");
      return true;
    case "inspectorBack":
      goBack();
      return true;
    case "enterSystem":
      return placeShape() || confirmMarks() || enterSelectedSystem();
    case "toggleSystemView":
      return toggleSystemView();
    case "undo":
      undo();
      return true;
    case "redo":
      redo();
      return true;
    case "cutPlanets":
      return cutShownPlanets();
    case "copyPlanets":
      return copyShownPlanets();
    case "pastePlanets":
      return pasteHere();
    case "save":
      save();
      return true;
    case "saveAs":
      saveAs();
      return true;
    case "browseInitializers":
      effects.browseInitializers(useEditorStore.getState().selection);
      return true;
    case "toggleScriptLayers":
    case "toggleInitializerLayers": {
      const source = action === "toggleScriptLayers" ? "scripts" : "initializers";
      if (
        !barShows(currentBarMode(), "masters") ||
        !hasMaster(session.kind, source) ||
        useGameDataStore.getState().status !== "ready"
      ) {
        return false;
      }
      chrome.toggleGroup(source);
      return true;
    }
    case "toggleSymmetry":
      if (!barShows(currentBarMode(), "symmetry")) return false;
      useToolStore.getState().toggleSymmetry();
      return true;
  }
}

/**
 * What a key press the window hears does: the brackets resize, Shift+arrows nudge, the number keys
 * toggle layers and the rest run their command. A modal dialog holds every key. Says whether the
 * press was the app's to keep.
 */
export function pressKey(
  e: KeyLike & { target: EventTarget | null; repeat?: boolean },
  effects: CommandEffects,
): boolean {
  if (modalDialogOpen()) return false;
  // Enter may be held since it closed a dialog, whose edit selects what it added.
  if (e.repeat && e.key === "Enter") return false;
  const inInput = takesKey(e.target, e);
  const step = radiusStepOf(e, inInput);
  if (step !== null && (resizeBrush(step) || resizeNebula(step))) return true;
  const nudge = nudgeOf(e, inInput);
  if (nudge && nudgeHasTarget()) {
    nudgeSelected(nudge);
    return true;
  }
  const layer = layerKeyOf(e, inInput);
  if (layer !== null) {
    toggleLayerKey(layer);
    return true;
  }
  const action = keyAction(e, inInput, canGoBack());
  return action !== null && run(action, inInput, effects);
}

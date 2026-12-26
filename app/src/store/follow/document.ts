/** What the open document decides for the stores that follow it. */
import { useEditorStore } from "../editorStore";
import { useFileSessionStore } from "../fileSessionStore";
import { useGalaxyStore } from "../galaxyStore";
import { useGameDataStore } from "../gameDataStore";
import {
  noteDuplicateNames,
  noteGalaxySize,
  noteInitializerLimits,
  noteReservedSpawns,
} from "../issueNotes";
import { useIssuesStore } from "../issuesStore";
import { useLayoutStore } from "../app/layoutStore";
import { useLGateStore } from "../galaxy/lgateStore";
import { useMapChromeStore } from "../mapChromeStore";
import { startOpenScreen } from "../file/openScreenStore";
import { DOCUMENT_SCOPED } from "../resetScopes";
import { useSceneStore } from "../sceneStore";
import { useWatchlistStore } from "../galaxy/watchlistStore";

/** How long after the last edit the watchlist runs its searches again. */
const WATCHLIST_SETTLE_MS = 400;

// Whatever belonged to the document that was open goes when another starts opening or none is
// left; the galaxy stays on screen under the loading overlay until the next one lands.
export function followSession(): void {
  useFileSessionStore.subscribe((state, previous) => {
    if (state.status === previous.status) return;
    for (const reset of DOCUMENT_SCOPED) reset();
    useSceneStore.getState().exitScene();
    useSceneStore.getState().clearLocks();
    if (state.status === "loading") useLGateStore.getState().hide();
    if (state.status === "empty" || state.status === "error") {
      useGalaxyStore.getState().clear();
      useGameDataStore.getState().onDocumentClosed();
    }
    if (state.status !== "ready") {
      useLayoutStore.getState().hideOpenDialog();
      useLayoutStore.getState().hideScenarioDialog();
    }
    if (state.status === "empty") startOpenScreen();
    useEditorStore.getState().resetSession();
    useMapChromeStore.getState().clearOverlays();
    if (state.status === "ready") {
      if (state.kind !== null) useMapChromeStore.getState().openedAs(state.kind);
    } else if (previous.status === "ready") useIssuesStore.getState().clear();
  });
}

// The galaxy the document holds decides the notes raised on it: a seat's kind or a system count
// can change with any edit, and a scenario's name is checked against its folder on open and save.
export function followNotes(): void {
  useGalaxyStore.subscribe((state, previous) => {
    if (state.version === previous.version) return;
    noteReservedSpawns();
    noteGalaxySize();
    noteInitializerLimits();
    if (state.galaxy !== previous.galaxy) void noteDuplicateNames();
  });
  useFileSessionStore.subscribe((state, previous) => {
    if (state.lastSave !== previous.lastSave && state.lastSave !== null) void noteDuplicateNames();
  });
}

// Game data loading, reloading or going away changes the largest galaxy size a scenario is held to.
export function followGalaxySize(): void {
  useGameDataStore.subscribe((state, previous) => {
    if (state.summary !== previous.summary || state.status !== previous.status) noteGalaxySize();
  });
}

// The watchlist answers for the open document: every entry runs when one opens, and again once
// edits or a fresh read of what the systems hold settle. Its answers go with the document.
export function followWatchlist(): void {
  let timer: ReturnType<typeof setTimeout> | null = null;
  const cancel = () => {
    if (timer !== null) clearTimeout(timer);
    timer = null;
  };
  const settle = () => {
    if (useFileSessionStore.getState().status !== "ready") return;
    cancel();
    timer = setTimeout(() => {
      timer = null;
      void useWatchlistStore.getState().refresh();
    }, WATCHLIST_SETTLE_MS);
  };
  useFileSessionStore.subscribe((state, previous) => {
    if (state.status === previous.status) return;
    cancel();
    if (state.status === "ready") void useWatchlistStore.getState().refresh();
    else useWatchlistStore.getState().clearResults();
  });
  useGalaxyStore.subscribe((state, previous) => {
    if (state.version !== previous.version && state.galaxy === previous.galaxy) settle();
  });
  useGameDataStore.subscribe((state, previous) => {
    if (state.special !== previous.special) settle();
  });
}

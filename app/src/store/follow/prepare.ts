import { useEditorStore } from "../editorStore";
import { useFileSessionStore } from "../fileSessionStore";
import { useInspectorStore } from "../inspectorStore";
import { useLayoutStore } from "../app/layoutStore";
import { outcomeInView, usePrepareStore } from "../prepareStore";
import { onGameData } from "./gameData";

/** How long after the last edit the Prepare preview is read again. */
export const PREPARE_SETTLE_MS = 300;

// The Prepare preview counts what its choices would change in the document as it stands. An edit,
// undo or redo marks it stale at once and reads it again once the edits settle, and another
// document or other game data reads it again, but only while the section can be seen: `showOutcome`
// reads it once it is opened. A save just taken into a scenario shows the Galaxy page with the
// section open.
export function followPrepare(): void {
  const prepare = () => usePrepareStore.getState();
  let timer: ReturnType<typeof setTimeout> | null = null;
  const cancel = () => {
    if (timer !== null) clearTimeout(timer);
    timer = null;
  };
  const refresh = () => {
    cancel();
    prepare().outdate();
    if (outcomeInView()) void prepare().refresh();
  };
  const settle = () => {
    cancel();
    timer = setTimeout(refresh, PREPARE_SETTLE_MS);
  };
  useFileSessionStore.subscribe((state, previous) => {
    if (state.status === previous.status) return;
    if (state.status === "ready" && state.fromSave) void prepare().reveal();
    refresh();
  });
  useEditorStore.subscribe((state, previous) => {
    if (state.history === previous.history) return;
    prepare().followHistory(state.history.undo);
    settle();
  });
  onGameData(refresh);
  followOutcome();
}

// The map marks what each system becomes while the section can be seen: open on the Galaxy page,
// or as the setup screen.
function followOutcome(): void {
  const sync = () => usePrepareStore.getState().showOutcome(outcomeInView());
  useFileSessionStore.subscribe((state, previous) => {
    if (
      state.status !== previous.status ||
      state.kind !== previous.kind ||
      state.fromSave !== previous.fromSave
    ) {
      sync();
    }
  });
  useInspectorStore.subscribe((state, previous) => {
    if (state.stack !== previous.stack || state.sections !== previous.sections) sync();
  });
  useLayoutStore.subscribe((state, previous) => {
    if (state.tab !== previous.tab || state.collapsed !== previous.collapsed) sync();
  });
  usePrepareStore.subscribe((state, previous) => {
    if (state.applied !== previous.applied || state.dismissed !== previous.dismissed) sync();
  });
}

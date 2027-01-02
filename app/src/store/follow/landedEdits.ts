/** Which edits bring something to the inspector's page. */
import { useDetailsStore } from "../detailsStore";
import { askedHere, replacesBodies } from "../editor/landing";
import { useEditorStore } from "../editorStore";
import { useInspectorStore } from "../inspectorStore";
import { useLandedEdits } from "../pages/landedEditsStore";
import { samePlace, shownPlace } from "../pages/pagePlace";
import { usePageStore } from "../pages/pageStore";
import { pickedIn, useSceneStore } from "../sceneStore";

/** What the last edit made here left stale and hasn't been answered since. */
interface Awaited {
  /** By page key. */
  pages: Set<string>;
  systems: Set<number>;
  /** The selected system's own read, as it was. */
  inspected: unknown;
}

const bring = () => useLandedEdits.setState(({ brought }) => ({ brought: brought + 1 }));

/** What was shown and is being read again. A first read is not the edit's. */
function readAgain(): Awaited {
  const pages = [...usePageStore.getState().held].filter(
    ([, { answer, at }]) => answer !== null && (at.kind === "stale" || at.kind === "reading"),
  );
  return {
    pages: new Set(pages.map(([key]) => key)),
    systems: new Set(useDetailsStore.getState().stale),
    inspected: useEditorStore.getState().inspected,
  };
}

// What an edit made on the page on top brings it is counted in `useLandedEdits`.
export function followLandedEdits(): void {
  let place = shownPlace();
  let awaited: Awaited | null = null;

  const follow = () => {
    const now = shownPlace();
    if (!samePlace(now, place)) awaited = null;
    place = now;
  };

  const landed = () => {
    awaited = null;
    if (!askedHere()) return;
    bring();
    // The history is set midway through landing an edit, before what it makes stale is marked.
    const mine: Awaited = { pages: new Set(), systems: new Set(), inspected: null };
    awaited = mine;
    queueMicrotask(() => {
      if (awaited === mine) awaited = readAgain();
    });
  };

  useInspectorStore.subscribe((state, before) => {
    if (state.stack !== before.stack) follow();
  });
  useSceneStore.subscribe((state, before) => {
    if (pickedIn(state) !== pickedIn(before)) follow();
  });
  useEditorStore.subscribe((state, before) => {
    if (state.selection !== before.selection) follow();
    if (state.history !== before.history) {
      if (askedHere() && replacesBodies()) {
        awaited = null;
        useLandedEdits.setState({ brought: 0 });
        return;
      }
      const { undo } = state.history;
      // An undo leaves fewer behind, and another document none.
      if (undo.length > 0 && undo.length >= before.history.undo.length) landed();
      else awaited = null;
    }
    const { inspected } = state;
    if (awaited === null || inspected === null || inspected === before.inspected) return;
    if (awaited.inspected === null || inspected === awaited.inspected) return;
    awaited.inspected = null;
    bring();
  });
  usePageStore.subscribe(({ held }, before) => {
    if (awaited === null || held === before.held) return;
    let answered = false;
    for (const key of awaited.pages) {
      const at = held.get(key)?.at.kind;
      if (at === "fresh") answered = true;
      if (at === "fresh" || at === undefined) awaited.pages.delete(key);
    }
    if (answered) bring();
  });
  useDetailsStore.subscribe(({ details, stale }, before) => {
    if (awaited === null || details === before.details) return;
    let answered = false;
    for (const id of awaited.systems) {
      if (stale.has(id)) continue;
      awaited.systems.delete(id);
      if (details.has(id)) answered = true;
    }
    if (answered) bring();
  });
}

import { create } from "zustand";
import { useDetailsStore } from "../../store/detailsStore";
import { editsSettled, editsWaiting } from "../../store/editor/editQueue";
import { useEditorStore } from "../../store/editorStore";
import { refKey, useInspectorStore, type EntityRef } from "../../store/inspectorStore";
import { usePageStore } from "../../store/pages/pageStore";
import { useSceneStore } from "../../store/sceneStore";

/**
 * How often an edit made on the page on top, with what is selected, has given the page something:
 * once as it lands, and once with each answer it had read again. A list whose items change as this
 * grows has them from the edit. A selection, a first read, a reload or an undo leaves it alone.
 */
export const useLandedEdits = create<{ brought: number }>(() => ({ brought: 0 }));

const NOTHING: readonly number[] = [];

/** Whether `a` and `b` select the same, in any order. */
export function sameIds(a: readonly number[], b: readonly number[]): boolean {
  if (a === b) return true;
  if (a.length !== b.length) return false;
  const held = new Set(a);
  return b.every((id) => held.has(id));
}

type Sources = {
  ref: EntityRef;
  systems: readonly number[];
  bodies: readonly number[] | undefined;
};

/** What a page about a selection is about; nothing for any other page. */
const selectedOn = ({ ref, systems, bodies }: Sources): readonly number[] =>
  ref.kind === "selection" ? systems : ref.kind === "bodies" ? (bodies ?? NOTHING) : NOTHING;

/** The ids selected on the page on top, where it is about a selection. */
export function useSelectedOnPage(): readonly number[] {
  const ref = useInspectorStore((s) => s.stack[s.stack.length - 1].ref);
  const systems = useEditorStore((s) => s.selection);
  const bodies = useSceneStore((s) => s.bodySelection?.ids);
  return selectedOn({ ref, systems, bodies });
}

/** The page on top and what is selected on it. */
function shownPlace() {
  const { stack } = useInspectorStore.getState();
  const { ref } = stack[stack.length - 1];
  const systems = useEditorStore.getState().selection;
  const bodies = useSceneStore.getState().bodySelection?.ids;
  return { page: refKey(ref), ids: selectedOn({ ref, systems, bodies }) };
}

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

/** Counts what edits bring in `useLandedEdits` while the inspector is up; answers how to stop. */
export function followLandedEdits(): () => void {
  let place = shownPlace();
  /** Edits on their way were made on another page or selection. */
  let elsewhere = false;
  let awaited: Awaited | null = null;

  const follow = () => {
    const now = shownPlace();
    const moved = now.page !== place.page || !sameIds(now.ids, place.ids);
    place = now;
    if (!moved) return;
    awaited = null;
    if (!editsWaiting()) return;
    elsewhere = true;
    void editsSettled().then(() => (elsewhere = false));
  };

  const landed = () => {
    awaited = null;
    if (elsewhere) return;
    bring();
    // The history is set midway through landing an edit, before what it makes stale is marked.
    const mine: Awaited = { pages: new Set(), systems: new Set(), inspected: null };
    awaited = mine;
    queueMicrotask(() => {
      if (awaited === mine) awaited = readAgain();
    });
  };

  const stops = [
    useInspectorStore.subscribe((state, before) => {
      if (state.stack !== before.stack) follow();
    }),
    useSceneStore.subscribe((state, before) => {
      if (state.bodySelection !== before.bodySelection) follow();
    }),
    useEditorStore.subscribe((state, before) => {
      if (state.selection !== before.selection) follow();
      if (state.history !== before.history) {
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
    }),
    usePageStore.subscribe(({ held }, before) => {
      if (awaited === null || held === before.held) return;
      let answered = false;
      for (const key of awaited.pages) {
        const at = held.get(key)?.at.kind;
        if (at === "fresh") answered = true;
        if (at === "fresh" || at === undefined) awaited.pages.delete(key);
      }
      if (answered) bring();
    }),
    useDetailsStore.subscribe(({ details, stale }, before) => {
      if (awaited === null || details === before.details) return;
      let answered = false;
      for (const id of awaited.systems) {
        if (stale.has(id)) continue;
        awaited.systems.delete(id);
        if (details.has(id)) answered = true;
      }
      if (answered) bring();
    }),
  ];
  return () => stops.forEach((stop) => stop());
}

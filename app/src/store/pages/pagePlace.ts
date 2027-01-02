import { sameIds } from "../../lib/ids";
import { useEditorStore } from "../editorStore";
import { refKey, useInspectorStore, type EntityRef } from "../inspectorStore";
import { pickedIn, useSceneStore } from "../sceneStore";

/** A page of the inspector, with what is selected on one that is about a selection. */
export interface PagePlace {
  /** The page's `refKey`. */
  page: string;
  selected: readonly number[];
}

const NOTHING: readonly number[] = [];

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
  const bodies = useSceneStore((s) => pickedIn(s)?.ids);
  return selectedOn({ ref, systems, bodies });
}

/** Where the inspector is: the page on top and what is selected on it. */
export function shownPlace(): PagePlace {
  const { stack } = useInspectorStore.getState();
  const { ref } = stack[stack.length - 1];
  const systems = useEditorStore.getState().selection;
  const bodies = pickedIn(useSceneStore.getState())?.ids;
  return { page: refKey(ref), selected: selectedOn({ ref, systems, bodies }) };
}

/** Whether `a` and `b` are the same page about the same selection. */
export function samePlace(a: PagePlace, b: PagePlace): boolean {
  return a.page === b.page && sameIds(a.selected, b.selected);
}

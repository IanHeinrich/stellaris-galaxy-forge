import { useEffect, useLayoutEffect, useRef, type RefObject } from "react";
import { refKey, useInspectorStore, type Entry } from "../../store/inspectorStore";

/** Where a page of the stack was scrolled to as another was opened from it. */
interface Kept {
  page: string;
  top: number;
}

/** The box `page` scrolls in, which is the dock's. */
const scrollerOf = (page: HTMLElement | null) => page?.closest(".dock-body") ?? null;
const topKey = (stack: readonly Entry[]) => refKey(stack[stack.length - 1].ref);

/**
 * Opens each page of the inspector at its top, and returns to where a page was on going back to
 * it. The ref goes on the inspector.
 */
export function useKeptScroll(): RefObject<HTMLDivElement | null> {
  const inspector = useRef<HTMLDivElement>(null);
  const stack = useInspectorStore((s) => s.stack);
  const kept = useRef<Kept[]>([]);
  const depth = useRef(0);
  // The store tells of the page that opens before it is drawn, while the old one still stands.
  useEffect(
    () =>
      useInspectorStore.subscribe((state, before) => {
        const scroller = scrollerOf(inspector.current);
        if (state.stack === before.stack || scroller === null) return;
        const page = { page: topKey(before.stack), top: scroller.scrollTop };
        kept.current[before.stack.length - 1] = page;
      }),
    [],
  );
  // Before what the page itself scrolls to.
  useLayoutEffect(() => {
    const from = depth.current;
    depth.current = stack.length;
    const scroller = scrollerOf(inspector.current);
    if (stack.length === from || scroller === null) return;
    const held = stack.length < from ? kept.current[stack.length - 1] : undefined;
    scroller.scrollTop = held?.page === topKey(stack) ? held.top : 0;
  }, [stack]);
  return inspector;
}

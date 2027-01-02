import { useLayoutEffect, useRef, useState } from "react";

/** A size on the page, in pixels. */
export interface PaneSize {
  width: number;
  height: number;
}

/** The size of the element `ref` is on, as it changes. */
export function usePaneSize() {
  const ref = useRef<HTMLDivElement>(null);
  const [size, setSize] = useState<PaneSize | null>(null);
  useLayoutEffect(() => {
    const pane = ref.current;
    if (pane === null) return;
    const measure = () => setSize({ width: pane.clientWidth, height: pane.clientHeight });
    measure();
    const watch = new ResizeObserver(measure);
    watch.observe(pane);
    return () => watch.disconnect();
  }, []);
  return [ref, size] as const;
}

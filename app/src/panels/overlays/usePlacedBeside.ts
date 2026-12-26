import { useLayoutEffect, useRef, useState, type RefObject } from "react";
import { placeBeside, type Placed, type Rect, type Side } from "../../lib/menuAim";

/** What a menu or card stands beside, in the window's pixels, and where its top would go. */
export interface Anchor {
  rect: Rect;
  top: number;
}

/**
 * Where the menu or card `box` goes in the window, by `placeBeside`: placed as `what` changes, and
 * again as the box or the window changes size or `scroller` scrolls. `what` is null while the box
 * is not up. Null until it has been measured, and once `what` is something else.
 */
export function usePlacedBeside(
  what: unknown,
  box: RefObject<HTMLElement | null>,
  anchor: () => Anchor | null,
  {
    overlap = 0,
    prefer = "right",
    scroller,
  }: { overlap?: number; prefer?: Side; scroller?: () => Element | null } = {},
): Placed | null {
  const [placed, setPlaced] = useState<{ what: unknown; at: Placed } | null>(null);
  const latest = useRef({ anchor, scroller });
  useLayoutEffect(() => {
    latest.current = { anchor, scroller };
  });
  useLayoutEffect(() => {
    const el = box.current;
    if (what === null || !el) return undefined;
    const place = () => {
      const from = latest.current.anchor();
      if (from === null) return;
      const at = placeBeside(
        from.rect,
        from.top,
        { width: el.offsetWidth, height: el.offsetHeight },
        { width: window.innerWidth, height: window.innerHeight },
        overlap,
        prefer,
      );
      setPlaced((was) =>
        was !== null &&
        was.what === what &&
        was.at.left === at.left &&
        was.at.top === at.top &&
        was.at.side === at.side
          ? was
          : { what, at },
      );
    };
    place();
    const resized = new ResizeObserver(place);
    resized.observe(el);
    const scrolls = latest.current.scroller?.();
    scrolls?.addEventListener("scroll", place);
    window.addEventListener("resize", place);
    return () => {
      resized.disconnect();
      scrolls?.removeEventListener("scroll", place);
      window.removeEventListener("resize", place);
    };
  }, [what, box, overlap, prefer]);
  return placed !== null && placed.what === what ? placed.at : null;
}

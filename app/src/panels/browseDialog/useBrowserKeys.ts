import { useRef, type KeyboardEvent } from "react";
import { takesKey } from "../../lib/keys";
import { listStep } from "../gridKeys";
import { ENTER } from "../keys";

/** How far PgUp and PgDn move. */
const PAGE = 10;

export interface BrowserKeys<K extends string> {
  /** The rows the list shows, in order. */
  keys: readonly K[];
  highlighted: K | null;
  onHighlight(key: K): void;
  /**
   * Enter picks the highlighted row, and Shift+Enter picks it and keeps the browser open. A held
   * key picks once.
   */
  onChoose(keepOpen: boolean): void;
  /** Left and Right step between the highlighted row's buttons, except in a search being typed. */
  onStep?(by: 1 | -1): void;
  /** Where an arrow lands from `key`, for rows that are tiles; null where it moves nothing. */
  tileStep?(key: K, arrow: string): K | null;
  /** Ctrl+D on the highlighted row, where the browser keeps pins. */
  onPin?(key: K): void;
}

/** Whether `target` is a button that takes Enter itself, as all do but the list's and the groups'. */
function pressesOnEnter(target: EventTarget): boolean {
  const button = (target as Partial<Element>).closest?.("button");
  return Boolean(button) && button?.closest(".browse-tree, .browse-list") === null;
}

/** Whether `target` is a field of one line, which has no use for Enter itself. */
const isField = (target: EventTarget | null) =>
  (target as Partial<Element> | null)?.tagName === "INPUT";

const vertical = (key: string) => key === "ArrowUp" || key === "ArrowDown";

/**
 * The keyboard of a browser dialog: the arrows, Home, End, PgUp and PgDn move the highlight, Enter
 * picks and Ctrl+D pins. Any control but the search keeps the keys `takesKey` gives it, save Enter
 * in a field of one line, and a button outside the list and the groups keeps Enter. The repeats of
 * an Enter held down press nothing, so it can't answer a question it opened.
 */
export function useBrowserKeys<K extends string>({
  keys,
  highlighted,
  onHighlight,
  onChoose,
  onStep,
  tileStep,
  onPin,
}: BrowserKeys<K>) {
  const search = useRef<HTMLInputElement>(null);

  const onKeyDown = (e: KeyboardEvent) => {
    const fromSearch = e.target === search.current;
    const picks = e.key === ENTER && isField(e.target);
    if (!fromSearch && !picks && takesKey(e.target, e)) return;
    if (e.ctrlKey || e.metaKey) {
      if (e.key.toLowerCase() !== "d") return;
      e.preventDefault();
      if (highlighted !== null) onPin?.(highlighted);
      return;
    }
    if (e.key === ENTER) {
      if (e.repeat) {
        e.preventDefault();
        return;
      }
      if (!fromSearch && pressesOnEnter(e.target)) return;
      e.preventDefault();
      onChoose(e.shiftKey);
      return;
    }
    if (onStep !== undefined && (e.key === "ArrowLeft" || e.key === "ArrowRight")) {
      if (fromSearch && search.current?.value) return;
      e.preventDefault();
      onStep(e.key === "ArrowLeft" ? -1 : 1);
      return;
    }
    // They select what is typed there.
    if (fromSearch && e.shiftKey && (e.key === "Home" || e.key === "End")) return;
    const at = highlighted === null ? -1 : keys.indexOf(highlighted);
    if (tileStep !== undefined && e.key.startsWith("Arrow") && keys.length > 0) {
      if (fromSearch && !vertical(e.key) && search.current?.value) return;
      const to = highlighted === null ? keys[0] : tileStep(highlighted, e.key);
      e.preventDefault();
      if (to !== null) onHighlight(to);
      return;
    }
    const to = listStep(e.key, at, keys.length, { page: PAGE });
    if (to === null) return;
    e.preventDefault();
    onHighlight(keys[to]);
  };

  return { search, onKeyDown };
}

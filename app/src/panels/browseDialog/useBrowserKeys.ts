import { useRef, type KeyboardEvent } from "react";
import { isEditableTarget } from "../../lib/keys";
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
   * Enter picks the highlighted row, and Shift+Enter picks it and keeps the browser open; `repeat`
   * for a held key's repeats.
   */
  onChoose(keepOpen: boolean, repeat: boolean): void;
  /** Left and Right step between the highlighted row's buttons, except in a search being typed. */
  onStep?(by: 1 | -1): void;
  /** Ctrl+D on the highlighted row, where the browser keeps pins. */
  onPin?(key: K): void;
}

/**
 * Whether a field leaves the list `key`: a checkbox every key, as only Space is its own, and a
 * radio button Enter, as the arrows are its own too.
 */
function leavesKey(target: EventTarget, key: string): boolean {
  const { type } = target as Partial<HTMLInputElement>;
  return type === "checkbox" || (type === "radio" && key === ENTER);
}

/** Whether `target` is a button that takes Enter itself, as all do but the list's and the groups'. */
function pressesOnEnter(target: EventTarget): boolean {
  const button = (target as Partial<Element>).closest?.("button");
  return Boolean(button) && button?.closest(".browse-tree, .browse-list") === null;
}

/**
 * The keyboard of a browser dialog: the arrows, Home, End, PgUp and PgDn move the highlight, Enter
 * picks and Ctrl+D pins. The search field keeps Home and End, any other field its keys, less what
 * `leavesKey` says, and a button outside the list and the groups Enter.
 */
export function useBrowserKeys<K extends string>({
  keys,
  highlighted,
  onHighlight,
  onChoose,
  onStep,
  onPin,
}: BrowserKeys<K>) {
  const search = useRef<HTMLInputElement>(null);

  const onKeyDown = (e: KeyboardEvent) => {
    const fromSearch = e.target === search.current;
    if (!fromSearch && isEditableTarget(e.target) && !leavesKey(e.target, e.key)) return;
    if (e.ctrlKey || e.metaKey) {
      if (e.key.toLowerCase() !== "d") return;
      e.preventDefault();
      if (highlighted !== null) onPin?.(highlighted);
      return;
    }
    if (e.key === ENTER) {
      if (!fromSearch && pressesOnEnter(e.target)) return;
      e.preventDefault();
      onChoose(e.shiftKey, e.repeat);
      return;
    }
    if (onStep !== undefined && (e.key === "ArrowLeft" || e.key === "ArrowRight")) {
      if (fromSearch && search.current?.value) return;
      e.preventDefault();
      onStep(e.key === "ArrowLeft" ? -1 : 1);
      return;
    }
    if (fromSearch && (e.key === "Home" || e.key === "End")) return;
    const at = highlighted === null ? -1 : keys.indexOf(highlighted);
    const to = listStep(e.key, at, keys.length, { page: PAGE });
    if (to === null) return;
    e.preventDefault();
    onHighlight(keys[to]);
  };

  return { search, onKeyDown };
}

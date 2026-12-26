import { useEffect, useRef, type FocusEvent, type RefObject } from "react";
import { focusLeft } from "../focusLeft";

/**
 * Keeps the focus in the dialog `inner` fills when the control that has it is taken away, as a
 * group and the list are while the rows are read again: its keys work only with the focus inside.
 * Returns what `inner` calls on focus.
 */
export function useKeptFocus(inner: RefObject<HTMLElement | null>): (e: FocusEvent) => void {
  const focused = useRef<Element | null>(null);
  // React tells no one of the blur of what it removes, so each render looks.
  useEffect(() => {
    if (inner.current === null || focused.current?.isConnected !== false) return;
    focused.current = null;
    focusLeft([inner.current]);
  });
  return (e) => {
    focused.current = e.target;
  };
}

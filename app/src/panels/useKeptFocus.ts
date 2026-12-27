import { useEffect, useLayoutEffect, useRef, type FocusEvent, type RefObject } from "react";
import { around, focusLeft } from "./focusLeft";

/**
 * Keeps the focus in the dialog `inner` when the control that has it is taken away, as a list is
 * while its rows are read again: its keys work only with the focus inside. Returns what `inner`
 * calls on focus.
 */
export function useKeptFocus(inner: RefObject<HTMLElement | null>): (e: FocusEvent) => void {
  const focused = useRef<Element | null>(null);
  // React tells no one of the blur of what it removes, so each render looks.
  useEffect(() => {
    if (inner.current === null || focused.current?.isConnected !== false) return;
    focused.current = null;
    focusLeft([{ el: inner.current }]);
  });
  return (e) => {
    focused.current = e.target;
  };
}

/**
 * Hands the focus of a pressed button on to what it stood in as the button is taken away, however
 * long after the press that is. `beyond` skips the nearest of those, which go with it. Returns the
 * button's ref, and what a press calls first.
 */
export function useFocusHandedOn(beyond = 0): [RefObject<HTMLButtonElement | null>, () => void] {
  const ref = useRef<HTMLButtonElement>(null);
  const pressed = useRef(false);
  useLayoutEffect(() => {
    const button = ref.current;
    return () => {
      if (button === null || !pressed.current || document.activeElement !== button) return;
      const places = around(button).slice(beyond);
      queueMicrotask(() => focusLeft(places));
    };
  }, [beyond]);
  return [ref, () => void (pressed.current = true)];
}

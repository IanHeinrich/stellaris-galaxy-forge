import { useEffect, type RefObject } from "react";
import { focusLeft, type Place } from "../focusLeft";
import { dropHeldKey } from "../keys";

/**
 * What took the focus last, until the player presses a key or the pointer anywhere else. A
 * control that is turned off, or lets go of the focus itself, has lost it by the time the
 * question it leads to opens.
 */
let last: HTMLElement | null = null;

/** The control that gets the focus once it is on again, and the window that has it meanwhile. */
let waiting: { opener: HTMLElement; holder: HTMLElement | null; stop(): void } | null = null;

let returning = false;

/** Whether the focus a control gets now is given back, not asked for by the player. */
export function focusReturning(): boolean {
  return returning;
}

/** Whether `target` is in `el`, or in the list it opens. */
function belongs(el: HTMLElement, target: Node): boolean {
  if (el.contains(target)) return true;
  const list = el.getAttribute("aria-controls");
  return list !== null && document.getElementById(list)?.contains(target) === true;
}

function stopWaiting(): void {
  waiting?.stop();
  waiting = null;
}

/** Follows where the focus is, for `openerNow` and `focusBack`; returns what stops it. */
export function followFocus(): () => void {
  const onFocus = (e: FocusEvent) => {
    last = e.target as HTMLElement;
    if (waiting !== null && last !== waiting.holder) stopWaiting();
  };
  const onPress = (e: Event) => {
    if ((e as KeyboardEvent).repeat) return;
    stopWaiting();
    if (last !== null && !belongs(last, e.target as Node)) last = null;
  };
  const listening = { capture: true };
  document.addEventListener("focusin", onFocus, listening);
  document.addEventListener("pointerdown", onPress, listening);
  document.addEventListener("keydown", onPress, listening);
  return () => {
    stopWaiting();
    last = null;
    document.removeEventListener("focusin", onFocus, listening);
    document.removeEventListener("pointerdown", onPress, listening);
    document.removeEventListener("keydown", onPress, listening);
  };
}

/** What a dialog opening now gives the focus back to; null where there is no page, as in the tests. */
export function openerNow(): HTMLElement | null {
  if (typeof document === "undefined") return null;
  if (waiting?.opener.isConnected) return waiting.opener;
  const active = document.activeElement as HTMLElement | null;
  return active === null || active === document.body ? last : active;
}

/** Whether `el` is turned off, which the page's `activeElement` hears of only later. */
const isOff = (el: HTMLElement) => (el as HTMLButtonElement).disabled === true;

/** Gives `el` the focus, and says whether it took it. */
function give(el: HTMLElement): boolean {
  returning = true;
  try {
    el.focus();
  } finally {
    returning = false;
  }
  return document.activeElement === el && !isOff(el);
}

/**
 * Keeps the focus of the control in `ref` through a spell of being `off`, as while the change it
 * made is worked out: it has it again once it is on, unless the player has gone elsewhere.
 */
export function useFocusThroughOff(ref: RefObject<HTMLElement | null>, off: boolean): void {
  useEffect(() => {
    if (off && ref.current !== null && last === ref.current) focusBack(ref.current);
  }, [ref, off]);
}

/**
 * Gives the focus back to `opener`. While that is turned off the window it is in has the focus,
 * so its keys work, and `opener` gets it once it is on, unless the player has gone elsewhere.
 * Where it has gone, what took its place in `places`, those it stood in, gets the focus.
 */
export function focusBack(opener: HTMLElement | null, places: readonly Place[] = []): void {
  stopWaiting();
  if (opener === null) return;
  if (!opener.isConnected) {
    focusLeft(places);
    return;
  }
  // The key that closed the dialog may still be down.
  dropHeldKey();
  if (give(opener)) return;
  const holder = opener.closest<HTMLElement>('[role="dialog"]');
  if (holder !== null) give(holder);
  const turnedOn = new MutationObserver(() => {
    if (give(opener)) stopWaiting();
  });
  turnedOn.observe(document.body, { subtree: true, attributeFilter: ["disabled"] });
  waiting = { opener, holder, stop: () => turnedOn.disconnect() };
}

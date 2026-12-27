import { dropHeldKey } from "./keys";
import { menuItems } from "./menuKeys";

/** What answers its keys only while it holds focus: a dialog, a menu, and a picker in its page. */
const HOLDS_KEYS = '[role="dialog"], [role="menu"], .dp';

/** An element a control stood in. */
export interface Place {
  el: HTMLElement;
  /** What of it held the control, and what stood before that, the nearest first. */
  held?: { by: HTMLElement; after: readonly Element[] };
}

/** Every element around `el`, the nearest first. */
export function around(el: HTMLElement): Place[] {
  const places: Place[] = [];
  let by = el;
  for (let up = el.parentElement; up !== null; up = up.parentElement) {
    const after: Element[] = [];
    for (let at = by.previousElementSibling; at !== null; at = at.previousElementSibling) {
      after.push(at);
    }
    places.push({ el: up, held: { by, after } });
    by = up;
  }
  return places;
}

/** Whether the player reaches `el` by Tab, as no element is that only holds others. */
const isControl = (el: HTMLElement) => el.tabIndex >= 0 && !el.hasAttribute("tabindex");

/** Gives `el` the focus, for as long as it has it where it takes none itself; says whether it took it. */
function give(el: HTMLElement): boolean {
  if (el.tabIndex >= 0 || el.hasAttribute("tabindex")) {
    el.focus({ preventScroll: true });
    return document.activeElement === el;
  }
  // The mark leaves it without an outline, as the player never moved to it.
  const marks = ["tabindex", "data-lent-focus"];
  const takeBack = () => marks.forEach((mark) => el.removeAttribute(mark));
  marks.forEach((mark) => el.setAttribute(mark, "-1"));
  el.focus({ preventScroll: true });
  const took = document.activeElement === el;
  if (took) el.addEventListener("blur", takeBack, { once: true });
  else takeBack();
  return took;
}

/**
 * Gives the focus to what now stands where the control was in `el`, such as the next row, so Tab
 * goes on from there; says whether anything took it. Nothing does where a control comes first in
 * `el`, which Tab reaches from `el` itself.
 */
function giveNext({ el, held }: Place): boolean {
  if (held === undefined || held.by.isConnected) return false;
  const before = held.after.find((each) => each.isConnected && each.parentElement === el);
  let next = before === undefined ? el.firstElementChild : before.nextElementSibling;
  for (; next !== null; next = next.nextElementSibling) {
    const at = next as HTMLElement;
    if (isControl(at)) {
      if (before === undefined) return false;
      // The key that took the control away may still be down.
      dropHeldKey();
    }
    if (give(at)) return true;
  }
  return false;
}

/**
 * Gives the focus a removed control had to what is left of `places`, those it stood in: the search
 * of the picker, dialog or menu there, else its first item or itself, and on a page what took its
 * place in the block, else the block. A place that can't take it, as one with `display: contents`
 * can't, leaves it to the next. What has the map in it doesn't take it: the page keeps the focus
 * there, as the map's keys work from the page.
 */
export function focusLeft(places: readonly Place[]): void {
  if (document.activeElement !== document.body) return;
  places.some((place) => {
    if (!place.el.isConnected) return false;
    if (place.el.querySelector(".map-host") !== null) return true;
    const holder = place.el.closest<HTMLElement>(HOLDS_KEYS);
    if (holder === null && giveNext(place)) return true;
    return give(
      holder === null
        ? place.el
        : (holder.querySelector<HTMLElement>('input[type="search"]') ??
            menuItems(holder)[0] ??
            holder),
    );
  });
}

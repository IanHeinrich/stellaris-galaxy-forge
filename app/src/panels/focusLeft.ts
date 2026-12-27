import { menuItems } from "./menuKeys";

/** What answers its keys only while it holds focus: a dialog, a menu, and a picker in its page. */
const HOLDS_KEYS = '[role="dialog"], [role="menu"], .dp';

/** Every element around `el`, the nearest first. */
export function around(el: HTMLElement): HTMLElement[] {
  const places: HTMLElement[] = [];
  for (let up = el.parentElement; up !== null; up = up.parentElement) places.push(up);
  return places;
}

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
 * Gives the focus a removed control had to what is left of `places`, those it stood in: the search
 * of the picker, dialog or menu there, else its first item or itself, and on a page the block. A
 * place that can't take it, as one with `display: contents` can't, leaves it to the next.
 */
export function focusLeft(places: readonly HTMLElement[]): void {
  if (document.activeElement !== document.body) return;
  places.some((place) => {
    if (!place.isConnected) return false;
    const holder = place.closest<HTMLElement>(HOLDS_KEYS);
    return give(
      holder === null
        ? place
        : (holder.querySelector<HTMLElement>('input[type="search"]') ??
            menuItems(holder)[0] ??
            holder),
    );
  });
}

import { menuItems } from "./menuKeys";

/** What answers its keys only while it holds focus: a dialog, a menu, and a picker in its page. */
const HOLDS_KEYS = '[role="dialog"], [role="menu"], .dp';

/** Every element around `el`, the nearest first. */
export function around(el: HTMLElement): HTMLElement[] {
  const places: HTMLElement[] = [];
  for (let up = el.parentElement; up !== null; up = up.parentElement) places.push(up);
  return places;
}

/**
 * Gives the focus a removed control had to what is left of `places`, those it stood in: the search
 * of the picker, dialog or menu there, else its first item or itself, and on a page the block.
 */
export function focusLeft(places: readonly HTMLElement[]): void {
  if (document.activeElement !== document.body) return;
  const place = places.find((el) => el.isConnected);
  if (place === undefined) return;
  const holder = place.closest<HTMLElement>(HOLDS_KEYS);
  const to =
    holder === null
      ? place
      : (holder.querySelector<HTMLElement>('input[type="search"]') ??
        menuItems(holder)[0] ??
        holder);
  if (to.tabIndex < 0 && !to.hasAttribute("tabindex")) {
    to.tabIndex = -1;
    to.addEventListener("blur", () => to.removeAttribute("tabindex"), { once: true });
  }
  to.focus({ preventScroll: true });
}

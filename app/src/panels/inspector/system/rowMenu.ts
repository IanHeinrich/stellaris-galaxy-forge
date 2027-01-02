import type { MouseEvent } from "react";
import { useMapChromeStore, type ContextTarget } from "../../../store/mapChromeStore";

/** Opens the menu of `target`'s row at the pointer, in the map area's pixels the menu is placed in. */
export function openRowMenu(
  e: MouseEvent,
  target: Extract<ContextTarget, { kind: "bodyRow" | "fleetRow" }>,
): void {
  e.preventDefault();
  openMenuAt(target, e.clientX, e.clientY);
}

/** How far below its button a menu opens. */
const GAP_PX = 4;

/** Opens the menu of `target` under the button that asks for it. */
export function openMenuBelow(
  button: HTMLElement,
  target: Extract<ContextTarget, { kind: "systemAdd" | "beltKinds" }>,
): void {
  // Not every browser gives a pressed button the focus, which the menu hands back as it closes.
  button.focus({ preventScroll: true });
  const { left, bottom } = button.getBoundingClientRect();
  openMenuAt(target, left, bottom + GAP_PX);
}

function openMenuAt(target: ContextTarget, left: number, top: number): void {
  const area = document.querySelector(".map-area")?.getBoundingClientRect();
  useMapChromeStore.getState().openContextMenu({
    target,
    x: left - (area?.left ?? 0),
    y: top - (area?.top ?? 0),
  });
}

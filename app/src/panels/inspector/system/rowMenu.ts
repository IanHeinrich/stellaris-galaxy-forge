import type { MouseEvent } from "react";
import { useMapChromeStore, type ContextTarget } from "../../../store/mapChromeStore";

/** Opens the menu of `target`'s row at the pointer, in the map area's pixels the menu is placed in. */
export function openRowMenu(
  e: MouseEvent,
  target: Extract<ContextTarget, { kind: "bodyRow" | "fleetRow" }>,
): void {
  e.preventDefault();
  const area = document.querySelector(".map-area")?.getBoundingClientRect();
  useMapChromeStore.getState().openContextMenu({
    target,
    x: e.clientX - (area?.left ?? 0),
    y: e.clientY - (area?.top ?? 0),
  });
}

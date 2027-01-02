import { getCurrentWindow } from "@tauri-apps/api/window";

/** How far the pointer moves with the button held before a press is a drag. */
const DRAG_PX = 4;

const onBar = (target: EventTarget | null) =>
  target instanceof Element && target.hasAttribute("data-tauri-drag-region");

/**
 * Makes a press on a maximised window's bar a drag only once the pointer moves. Tauri starts the
 * drag on the press itself, and Windows then takes the window out of maximised for a plain click,
 * so a double-click would maximise it again rather than restore it. Returns what stops it.
 */
export function dragMaximisedOnMove(): () => void {
  let pressed: { x: number; y: number } | null = null;
  const press = (e: MouseEvent) => {
    pressed = null;
    if (e.button !== 0 || e.detail !== 1 || !onBar(e.target)) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    pressed = { x: e.clientX, y: e.clientY };
  };
  const move = (e: MouseEvent) => {
    if (pressed === null) return;
    if ((e.buttons & 1) === 0) {
      pressed = null;
      return;
    }
    if (Math.hypot(e.clientX - pressed.x, e.clientY - pressed.y) < DRAG_PX) return;
    pressed = null;
    void getCurrentWindow().startDragging();
  };
  // Ahead of Tauri's own listener, which is on the document.
  window.addEventListener("mousedown", press, true);
  window.addEventListener("mousemove", move, true);
  return () => {
    window.removeEventListener("mousedown", press, true);
    window.removeEventListener("mousemove", move, true);
  };
}

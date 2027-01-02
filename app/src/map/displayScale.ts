import type { Application } from "pixi.js";

/** Above this a map costs far more to draw for a sharpness few can see. */
const SHARPEST = 2;

/** How many pixels the map draws for each one the page is laid out in, along one side. */
export function drawnScale(): number {
  return Math.min(SHARPEST, window.devicePixelRatio);
}

/**
 * Redraws the map at the display's scale when that changes, as it does when the window moves to
 * another screen. That needn't resize the page, so Pixi may not hear of it. Returns what stops it.
 */
export function followDisplayScale(app: Application, host: HTMLElement): () => void {
  let query: MediaQueryList;
  const watch = () => {
    query = window.matchMedia(`(resolution:${window.devicePixelRatio}dppx)`);
    query.addEventListener("change", change, { once: true });
  };
  const change = () => {
    app.renderer.resize(host.clientWidth, host.clientHeight, drawnScale());
    watch();
  };
  watch();
  return () => query.removeEventListener("change", change);
}

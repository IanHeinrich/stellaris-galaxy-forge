import { autoDetectRenderer, type Container, type Renderer } from "pixi.js";
// The app's CSP forbids eval; this swaps Pixi's generated shader code for precompiled paths.
import "pixi.js/unsafe-eval";
import type { Camera } from "../Camera";

/** Where a still is drawn, in CSS pixels. */
export interface StillFrame {
  readonly canvas: HTMLCanvasElement;
  readonly width: number;
  readonly height: number;
}

/** What draws one kind of still, one at a time, with the layers it keeps between them. */
export interface StillMount<T> {
  /** Draws `subject` into `frame`, and again as each piece of its art lands. */
  show(subject: T, frame: StillFrame): void;
  /** Lets go of what is drawn in `canvas`, unless another still has been drawn since. */
  leave(canvas: HTMLCanvasElement): void;
}

/** The one renderer every still is drawn with, once a still has been asked for. */
let kept: Promise<Renderer> | null = null;

/**
 * The renderer the stills in the windows are drawn with, made once and kept: a browser allows few
 * WebGL contexts, and making one takes far longer than drawing with it. One that couldn't be made
 * is tried again on the next ask.
 */
export function stillRenderer(): Promise<Renderer> {
  if (kept === null) {
    const made = autoDetectRenderer({
      width: 1,
      height: 1,
      resolution: window.devicePixelRatio,
      background: 0x05070d,
      antialias: true,
      preference: "webgl",
    });
    kept = made;
    made.catch(() => {
      if (kept === made) kept = null;
    });
  }
  return kept;
}

/** One mount of a kind, made with the kept renderer the first time it is asked for. */
export function keptMount<M>(make: (renderer: Renderer) => M): () => Promise<M> {
  let mount: M | null = null;
  return async () => {
    const renderer = await stillRenderer();
    mount ??= make(renderer);
    return mount;
  };
}

/** Stands `root`, which holds world units, where `cam` looks. */
export function lookThrough(root: Container, cam: Camera): void {
  const view = cam.worldTransform();
  root.position.set(view.x, view.y);
  root.scale.set(view.scaleX, view.scaleY);
}

/**
 * Draws `root` once into `frame`. The renderer's own canvas grows to the largest still and is never
 * shrunk, so stills of two sizes don't resize it in turn.
 */
export function drawStill(
  renderer: Renderer,
  root: Container,
  { canvas, width, height }: StillFrame,
): void {
  const { resolution } = renderer;
  const { width: held, height: tall } = renderer.screen;
  if (width > held || height > tall) {
    renderer.resize(Math.max(width, held), Math.max(height, tall), resolution);
  }
  renderer.render({ container: root });
  const w = Math.round(width * resolution);
  const h = Math.round(height * resolution);
  if (canvas.width !== w) canvas.width = w;
  if (canvas.height !== h) canvas.height = h;
  // Read back in the same task, since the next frame may clear what was drawn.
  canvas.getContext("2d")?.drawImage(renderer.canvas, 0, 0, w, h, 0, 0, w, h);
}

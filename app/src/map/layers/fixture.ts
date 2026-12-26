import { BitmapText, type Container, DOMAdapter, type Graphics, Texture } from "pixi.js";
import type { Pt } from "../../lib/geometry/pt";
import { Camera } from "../Camera";
import type { DragState } from "../drawnPositions";
import type { MoveGhost } from "../moveGhosts";
import { EMPTY_CONTEXT } from "../RenderContext";
import { hoverAnswer, type Tip } from "./hoverMarks";
import type { MapLayer } from "./MapLayer";

export { mapContext, mapNode } from "./contextFixture";

/** Drives one viewport pass at `scale`, centred on `at`, as the controller's ticker would. */
export function viewport(layer: MapLayer, scale: number, at = { x: 0, y: 0 }): void {
  const cam = new Camera();
  cam.setViewport(800, 600);
  cam.scale = scale;
  cam.x = at.x;
  cam.y = at.y;
  cam.rev++;
  layer.onViewport(cam, EMPTY_CONTEXT);
}

/** What `mark` says under the pointer, if anything. */
export function tipOf(mark: Container | undefined): Tip | null {
  return (mark && hoverAnswer(mark)?.tip()) ?? null;
}

/** A move drag of `ghosts`, for `DrawnPositions.setDrag`. */
export function dragOf(...ghosts: MoveGhost[]): DragState {
  return { ghosts, byId: new Map(ghosts.map((ghost) => [ghost.id, ghost])), turn: null };
}

/** One fill or stroke a graphics has recorded, read out of PixiJS's own instruction list. */
export interface DrawOp {
  action: string;
  color: number | undefined;
  alpha: number | undefined;
  /** A stroke's width in world units; a `pixelLine` stroke is one pixel whatever it says. */
  width: number | undefined;
  pixelLine: boolean | undefined;
  /** The path's steps in order: `"moveTo"`, `"circle"`, `"roundRect"`, … */
  steps: string[];
  /** One `[ax, ay, bx, by, …]` per straight the path lays down. */
  segments: number[][];
  /** Every point a straight runs to and every centre a circle or arc is drawn about. */
  points: Pt[];
}

interface PathStep {
  action: string;
  data: unknown[];
}

interface DrawData {
  style?: { color?: number; alpha?: number; width?: number; pixelLine?: boolean };
  path?: { instructions: PathStep[] };
}

/** The path steps whose first two numbers are a point. */
const POINTED = new Set(["moveTo", "lineTo", "circle", "arc"]);

/** What the graphics has been told to draw, in order. */
export function drawOps(graphics: Graphics): DrawOp[] {
  return graphics.context.instructions.map((instruction) => {
    const { style, path } = instruction.data as unknown as DrawData;
    const steps = path?.instructions ?? [];
    const segments: number[][] = [];
    for (const step of steps) {
      const numbers = step.data.filter((value): value is number => typeof value === "number");
      if (step.action === "moveTo" || segments.length === 0) segments.push(numbers);
      else segments[segments.length - 1].push(...numbers);
    }
    return {
      action: instruction.action,
      color: style?.color,
      alpha: style?.alpha,
      width: style?.width,
      pixelLine: style?.pixelLine,
      steps: steps.map((step) => step.action),
      segments,
      points: steps.flatMap(({ action, data: [x, y] }) =>
        POINTED.has(action) ? [{ x: x as number, y: y as number }] : [],
      ),
    };
  });
}

/** What the graphics has been told to stroke, one entry per stroked path. */
export function strokes(graphics: Graphics): DrawOp[] {
  return drawOps(graphics).filter((op) => op.action === "stroke");
}

/** The child container a layer draws one aspect into, by the label the layer gave it. */
export function childByLabel(container: Container, label: string): Container {
  const child = container.getChildByLabel(label);
  if (!child) throw new Error(`no child labelled ${label}`);
  return child;
}

/** Every label the layer is drawing, by text. */
export function drawnLabels(container: Container): BitmapText[] {
  return container.children.filter(
    (child): child is BitmapText => child instanceof BitmapText && child.visible,
  );
}

export function drawnText(container: Container): string[] {
  return drawnLabels(container)
    .map((label) => label.text)
    .sort();
}

/** Everything at or under `root` that draws from a texture, hidden or not: sprites, plates and meshes. */
export function textured(root: Container): (Container & { texture: Texture })[] {
  const own =
    "texture" in root && root.texture instanceof Texture
      ? [root as Container & { texture: Texture }]
      : [];
  return [...own, ...root.children.flatMap(textured)];
}

/** What at or under `root` would throw in PixiJS once drawn, its texture having been destroyed. */
export function dead(root: Container): string[] {
  return textured(root)
    .filter(
      ({ texture }) => texture.destroyed || texture.source === null || texture.source.destroyed,
    )
    .map((item) => item.label);
}

/** Width of one character in the stub's measurements; the tests care about layout, not metrics. */
const STUB_CHAR_PX = 6;

function stubContext(): CanvasRenderingContext2D {
  const props = new Map<string | symbol, unknown>();
  const noop = (): undefined => undefined;
  return new Proxy({} as CanvasRenderingContext2D, {
    get(_target, key) {
      if (key === "measureText") {
        return (text: string) => ({
          width: text.length * STUB_CHAR_PX,
          actualBoundingBoxAscent: 8,
          actualBoundingBoxDescent: 2,
          actualBoundingBoxLeft: 0,
          actualBoundingBoxRight: text.length * STUB_CHAR_PX,
        });
      }
      if (key === "getImageData") {
        return () => ({ data: new Uint8ClampedArray(4), width: 1, height: 1 });
      }
      return props.has(key) ? props.get(key) : noop;
    },
    set(_target, key, value) {
      props.set(key, value);
      return true;
    },
  });
}

function stubCanvas(): HTMLCanvasElement {
  const context = stubContext();
  return {
    width: 1,
    height: 1,
    style: {},
    getContext: () => context,
    addEventListener: () => undefined,
    removeEventListener: () => undefined,
  } as unknown as HTMLCanvasElement;
}

class StubContext2D {
  letterSpacing = "";
}

/**
 * Lets PixiJS measure `BitmapText` without a DOM, so a test can drive a layer that sizes a
 * plate to its label. Called once, before the layer under test is built.
 */
export function stubTextMeasurement(): void {
  DOMAdapter.set({
    ...DOMAdapter.get(),
    createCanvas: () => stubCanvas(),
    getCanvasRenderingContext2D: () => StubContext2D as never,
  });
}

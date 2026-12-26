import { type Container, RenderLayer } from "pixi.js";

/** The place of `c` among its parent's children, and of each of its parents, the outermost first. */
function pathOf(c: Container, places: Map<Container, number>): number[] {
  const path: number[] = [];
  for (let at = c; at.parent; at = at.parent) {
    if (!places.has(at)) {
      at.parent.children.forEach((child, i) => {
        if (!places.has(child)) places.set(child, i);
      });
    }
    path.unshift(places.get(at) ?? 0);
  }
  return path;
}

function comparePaths(a: readonly number[], b: readonly number[]): number {
  for (let i = 0; i < Math.min(a.length, b.length); i++) if (a[i] !== b[i]) return a[i] - b[i];
  return a.length - b.length;
}

/**
 * Draws what moves with a drag over everything that stands. A raised mark stays its own layer's
 * child, placed, scaled and shown with it; only when it is drawn changes. The raised marks keep
 * the order their layers draw them in.
 */
export class DragFront {
  /** Goes over the layers in the scene's root. */
  readonly layer = new RenderLayer();
  private unsorted = false;

  /** Draws `mark` in front, or in its usual place again. */
  put(mark: Container, raised: boolean): void {
    if (raised === (mark.parentRenderLayer === this.layer)) return;
    if (raised) this.layer.attach(mark);
    else this.layer.detach(mark);
    this.unsorted ||= raised;
  }

  /** Draws every raised mark in its usual place again. */
  clear(): void {
    const [first] = this.layer.renderLayerChildren;
    if (!first) return;
    // `detach` has PixiJS work the drawing order out again, which `detachAll` alone does not.
    this.layer.detach(first);
    this.layer.detachAll();
  }

  /**
   * Puts the marks raised since the last call in order: those under `lowest` first, then each
   * where the scene has it. Runs before a frame draws.
   */
  settle(lowest: Container): void {
    if (!this.unsorted) return;
    this.unsorted = false;
    const places = new Map<Container, number>([[lowest, -1]]);
    const paths = new Map(
      this.layer.renderLayerChildren.map((mark) => [mark, pathOf(mark, places)]),
    );
    this.layer.sortFunction = (a, b) => comparePaths(paths.get(a) ?? [], paths.get(b) ?? []);
    this.layer.sortRenderLayerChildren();
  }

  destroy(): void {
    this.clear();
    this.layer.destroy();
  }
}

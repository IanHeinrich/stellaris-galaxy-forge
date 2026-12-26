import { Container, Graphics } from "pixi.js";
import type { Pt } from "../../../lib/geometry/pt";
import { ACCENT_COLOR, HANDLE_COLOR } from "../../../lib/visual/style";
import type { Camera } from "../../Camera";
import type { DrawnPositions } from "../../drawnPositions";
import type { Systems } from "../../RenderContext";
import { rotateGizmo } from "../../rotateGizmo";
import { placeAt } from "./placeAt";

/** The pivot, a dark disc on a cross, and the handle, a solid knob on a stalk; in screen pixels. */
const ROTATE = { color: ACCENT_COLOR, fill: HANDLE_COLOR, discPx: 5, armPx: 9, knobPx: 5 };

function pivotMark(): Graphics {
  const g = new Graphics({ label: "rotatePivot" });
  const a = ROTATE.armPx;
  g.moveTo(-a, 0).lineTo(a, 0).moveTo(0, -a).lineTo(0, a);
  g.stroke({ color: ROTATE.color, width: 1.5, alpha: 0.9 });
  g.circle(0, 0, ROTATE.discPx)
    .fill({ color: ROTATE.fill, alpha: 0.9 })
    .stroke({ color: ROTATE.color, width: 1.5, alpha: 1 });
  g.visible = false;
  return g;
}

function rotateKnob(): Graphics {
  const g = new Graphics({ label: "rotateHandle" });
  g.circle(0, 0, ROTATE.knobPx)
    .fill({ color: ROTATE.color, alpha: 1 })
    .stroke({ color: ROTATE.fill, width: 1, alpha: 0.9 });
  g.visible = false;
  return g;
}

/**
 * The pivot, the stalk and the rotate handle of two or more selected systems, the handle turned
 * with a rotate drag; hidden under a move drag, whose ghosts leave them behind.
 */
export class RotateHandle {
  readonly container = new Container({ label: "rotate" });
  private readonly stalk = new Graphics({ label: "rotateStalk" });
  private readonly pivot = pivotMark();
  private readonly knob = rotateKnob();
  private selection: readonly number[] = [];
  /** The point the selection turns about, as the store holds it; null for its centroid. */
  private about: Pt | null = null;
  /** Whether the Select tool is out, which alone offers the pivot and rotate handle. */
  private offered = true;
  private readonly view = { scale: 1, squash: 1 };
  private readonly pixelScale = { x: 1, y: 1 };

  constructor(private readonly drawn: DrawnPositions) {
    this.container.addChild(this.stalk, this.pivot, this.knob);
  }

  setPivot(pivot: Pt | null, systems: Systems): void {
    this.about = pivot;
    this.place(systems);
  }

  setOffered(offered: boolean, systems: Systems): void {
    this.offered = offered;
    this.place(systems);
  }

  setSelection(ids: readonly number[]): void {
    this.selection = ids;
  }

  onViewport(cam: Camera, systems: Systems): void {
    cam.childScale(1, this.pixelScale);
    this.pivot.scale.set(this.pixelScale.x, this.pixelScale.y);
    this.knob.scale.set(this.pixelScale.x, this.pixelScale.y);
    if (cam.scale === this.view.scale && cam.squash === this.view.squash) return;
    this.view.scale = cam.scale;
    this.view.squash = cam.squash;
    this.place(systems);
  }

  place(systems: Systems): void {
    const { drag } = this.drawn;
    const moving = drag !== null && drag.turn === null;
    const gizmo =
      this.offered && !moving
        ? rotateGizmo(
            systems,
            { selection: this.selection, rotatePivot: this.about },
            this.view,
            this.drawn.restAt,
            drag?.turn ?? 0,
          )
        : null;
    const g = this.stalk;
    g.clear();
    placeAt(this.pivot, gizmo?.pivot);
    placeAt(this.knob, gizmo?.handle);
    if (!gizmo) return;
    const { base, handle } = gizmo;
    g.moveTo(base.x, base.y)
      .lineTo(handle.x, handle.y)
      .stroke({ color: ROTATE.color, alpha: 0.9, pixelLine: true });
  }
}

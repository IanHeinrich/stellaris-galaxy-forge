import { beltLabel } from "../../lib/details/labels";
import { DRAG_HINTS, type SceneEditing } from "../../lib/details/orbitIntent";
import { near, type SystemLayout } from "../../lib/details/orbits";
import { SAVE_X_SIGN, SAVE_Y_SIGN } from "../../lib/geometry/geometry";
import type { Pt } from "../../lib/geometry/pt";
import { t } from "../../lib/i18n";
import type { Tip } from "../layers/details/Hover";
import {
  change,
  nearestRing,
  NO_MARKS,
  SHARED_SNAP_PX,
  type Drag,
  type DragFrame,
  type DragMarks,
  type DragPointer,
  type DragStep,
  type HandleRef,
} from "./drag";

/**
 * One of the handles spaced evenly round a belt's circle or the inner radius's, from the top on
 * screen, any of which a drag moves. They show while the pointer is over the band they move.
 */
export interface SceneHandle {
  readonly ref: HandleRef;
  readonly radius: number;
  /** The belt's kind; null for the inner radius. */
  readonly beltKind: string | null;
  /** Where it is drawn, in world units. */
  readonly x: number;
  readonly y: number;
}

/** How many handles stand on a circle, evenly spaced clockwise on screen from its top. */
const HANDLES_PER_CIRCLE = 6;

/** Where each handle stands on a circle about the centre, as unit steps in world units. */
const HANDLE_SPOTS: readonly (readonly [number, number])[] = Array.from(
  { length: HANDLES_PER_CIRCLE },
  (_, i) => {
    const turn = (i / HANDLES_PER_CIRCLE) * 2 * Math.PI;
    return [SAVE_X_SIGN * Math.sin(turn), -SAVE_Y_SIGN * Math.cos(turn)];
  },
);

/** The handles on the circle of `radius` about the centre, as the camera draws them. */
function handlesAt(ref: HandleRef, radius: number, beltKind: string | null): SceneHandle[] {
  return HANDLE_SPOTS.map(([x, y]) => ({ ref, radius, beltKind, x: x * radius, y: y * radius }));
}

export function sceneHandles(layout: SystemLayout, editing: SceneEditing): SceneHandle[] {
  const belts = editing.belts
    ? layout.belts.flatMap((belt, index) =>
        handlesAt({ kind: "belt", index }, belt.radius, belt.kind),
      )
    : [];
  if (!editing.innerRadius) return belts;
  return [...belts, ...handlesAt({ kind: "innerRadius" }, layout.innerRadius, null)];
}

/** A handle's tooltip: the belt or the inner radius it moves, and the radius that has. */
export function handleTip({ radius: at, beltKind: kind }: SceneHandle): Tip {
  const radius = String(Math.round(at));
  return {
    title:
      kind === null
        ? t("map.system.handle_inner", { radius })
        : t("map.system.handle_belt", { kind: beltLabel(kind), radius }),
    lines: [],
  };
}

/** A belt's or the inner radius's handle dragged out or in about the centre, in whole units. */
export class HandleDrag implements Drag {
  private constructor(
    private readonly frame: DragFrame,
    private readonly system: number,
    private readonly handle: HandleRef,
    private readonly radius: number,
    /** From the pointer's distance to the handle's radius, as it was grabbed. */
    private readonly grab: number,
  ) {}

  /** The drag of `handle`, pressed at `from`, or null when it may not be edited. */
  static start(frame: DragFrame, handle: HandleRef, from: Pt): HandleDrag | null {
    const { editing, layout } = frame;
    if (frame.id === null) return null;
    let radius: number;
    if (handle.kind === "belt") {
      const belt = layout.belts[handle.index];
      if (!editing.belts || !belt) return null;
      radius = belt.radius;
    } else {
      if (!editing.innerRadius) return null;
      radius = layout.innerRadius;
    }
    const grab = radius - Math.hypot(from.x, from.y);
    return new HandleDrag(frame, frame.id, handle, radius, grab);
  }

  move(pointer: DragPointer): DragStep {
    const distance = Math.hypot(pointer.wx, pointer.wy) + this.grab;
    const marks: DragMarks = { ...NO_MARKS, handle: this.handle };
    const system = this.system;
    if (this.handle.kind === "innerRadius") {
      const radius = Math.max(this.frame.editing.innerFloor, Math.round(distance));
      return {
        intent: { kind: "innerRadius", system, radius },
        marks,
        readout: { text: t("map.drag.inner_radius", { radius: change(this.radius, radius) }) },
        hint: t(DRAG_HINTS.innerRadius),
        changed: !near(radius, this.radius),
      };
    }
    const index = this.handle.index;
    const rings = this.frame.layout.bodies.flatMap((b) =>
      b.ring && b.ring.cx === 0 && b.ring.cy === 0 ? [{ id: b.id, radius: b.ring.radius }] : [],
    );
    const shared = nearestRing(rings, distance, SHARED_SNAP_PX / pointer.scale);
    const radius = shared?.radius ?? Math.max(1, Math.round(distance));
    const kind = beltLabel(this.frame.layout.belts[index]?.kind ?? "");
    return {
      intent: { kind: "setBeltRadius", system, index, radius },
      marks: shared ? { ...marks, tone: "shared", other: shared.id } : marks,
      readout: {
        text: t("map.drag.belt", { kind, radius: change(this.radius, radius) }),
      },
      hint: t(DRAG_HINTS.belt),
      changed: !near(radius, this.radius),
    };
  }
}

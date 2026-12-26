import type { GeometryIntent } from "../../lib/details/orbitIntent";
import { near, polar, polarAbout, wrapDegrees } from "../../lib/details/orbits";
import { t, type MessageKey } from "../../lib/i18n";
import type { Pt } from "../../lib/geometry/pt";
import {
  change,
  degrees,
  ORIGIN,
  snapAngle,
  type Drag,
  type DragMarks,
  type DragPointer,
  type DragReadout,
  type DragStep,
  type Polar,
} from "./drag";

/** A thing held freely about the centre: its radius and angle, point, readout and whether it moved. */
export interface FreeStep extends Polar {
  readonly point: Pt;
  readonly readout: DragReadout;
  readonly changed: boolean;
}

/**
 * Where a thing held at `held` lands about `centre`, the system's centre unless given, freely: at a
 * whole radius of at least 1 and an angle in whole degrees or Shift's steps, read against where it
 * stood at `was`. Its point is about the system's centre.
 */
function freeStep(held: Pt, was: Pt, shift: boolean, centre: Pt = ORIGIN): FreeStep {
  const radius = Math.max(1, Math.round(Math.hypot(held.x - centre.x, held.y - centre.y)));
  const angle = snapAngle(polarAbout(held, centre).angle, shift);
  const from = polarAbout(was, centre);
  const same = near(radius, from.radius) && near(wrapDegrees(angle - from.angle + 180), 180);
  return {
    radius,
    angle,
    point: polar(centre.x, centre.y, radius, angle),
    readout: {
      text: t("map.drag.free_readout", {
        radius: change(from.radius, radius),
        angle: degrees(angle),
      }),
    },
    changed: !same,
  };
}

/** What a free drag moves: where it stands and is held, and what its drag marks, says and sends. */
export interface FreeThing {
  /** Where it stands, about the system's centre. */
  readonly at: Pt;
  /** From the pointer to its point; nothing for a thing held by its point. */
  readonly grab?: Pt;
  /** What its radius and angle are measured about; the system's centre unless given. */
  readonly centre?: Pt;
  readonly marks: DragMarks;
  readonly hint: MessageKey;
  intent(to: FreeStep): GeometryIntent;
}

/**
 * A thing at a point of its own dragged freely, in whole units and degrees or Shift's steps.
 * Nothing takes it and it takes nothing.
 */
export class FreeDrag implements Drag {
  constructor(private readonly thing: FreeThing) {}

  move(pointer: DragPointer): DragStep {
    const { at, grab = ORIGIN, centre, marks, hint } = this.thing;
    const held = { x: pointer.wx + grab.x, y: pointer.wy + grab.y };
    const to = freeStep(held, at, pointer.shift, centre);
    return {
      intent: this.thing.intent(to),
      marks,
      readout: to.readout,
      hint: t(hint),
      changed: to.changed,
    };
  }
}

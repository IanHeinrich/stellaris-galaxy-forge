import { mainStarPoint } from "../../lib/megastructures/ambientObjects";
import { beltLabel } from "../../lib/details/labels";
import { t } from "../../lib/i18n";
import type { MegastructurePlace } from "../../generated/MegastructurePlace";
import { targetRefusal, type MegastructureMove } from "../../lib/megastructures/megastructureMoves";
import { DRAG_HINTS, toStructureHint, type GeometryIntent } from "../../lib/details/orbitIntent";
import { near, polar, polarAbout } from "../../lib/details/orbits";
import type { Pt } from "../../lib/geometry/pt";
import {
  captureReach,
  change,
  degrees,
  freeStep,
  heldAbout,
  holdFrom,
  holdHint,
  nearestRing,
  nearestWithin,
  NO_MARKS,
  ORIGIN,
  SHARED_SNAP_PX,
  type Drag,
  type DragFrame,
  type DragMarks,
  type DragPointer,
  type DragStep,
  type HandleRef,
  type Hold,
  type Polar,
} from "./drag";
import type { SceneBody, SceneWormhole, SystemContext } from "./context";

/**
 * A natural wormhole dragged freely about the centre, in whole units and degrees, or Shift's steps.
 * Nothing takes it and it takes nothing.
 */
export class WormholeDrag implements Drag {
  private constructor(
    private readonly system: number,
    private readonly wormhole: SceneWormhole,
    /** From the pointer to the wormhole's point, as it was grabbed. */
    private readonly grab: Pt,
  ) {}

  /** The drag of wormhole `id`, pressed at `from`, or null when it may not move. */
  static start(frame: WormholeFrame, id: number, from: Pt): WormholeDrag | null {
    const wormhole = frame.wormholes.find((w) => w.id === id);
    if (frame.id === null || !wormhole?.movable) return null;
    return new WormholeDrag(frame.id, wormhole, { x: wormhole.x - from.x, y: wormhole.y - from.y });
  }

  move(pointer: DragPointer): DragStep {
    const held = { x: pointer.wx + this.grab.x, y: pointer.wy + this.grab.y };
    const { radius, angle, readout, changed } = freeStep(held, this.wormhole, pointer.shift);
    const id = this.wormhole.id;
    return {
      intent: { kind: "moveWormhole", system: this.system, wormhole: id, radius, angle },
      marks: { ...NO_MARKS, wormhole: id },
      readout,
      hint: t(DRAG_HINTS.wormhole),
      changed,
    };
  }
}

/** What a wormhole's drag reads of the scene as it starts. */
export type WormholeFrame = Pick<SystemContext, "id" | "wormholes">;

/**
 * An ambient object the system's own block places, dragged freely about the system's main star, as
 * the game places it, in whole units and degrees, or Shift's steps. Nothing takes it and it takes
 * nothing.
 */
export class AmbientObjectDrag implements Drag {
  private constructor(
    private readonly system: number,
    private readonly id: number,
    /** Where it stands, about the centre. */
    private readonly at: Pt,
    /** Where the main star stands, about the centre. */
    private readonly star: Pt,
    /** From the pointer to its point, as it was grabbed. */
    private readonly grab: Pt,
  ) {}

  /** The drag of ambient object `id`, pressed at `from`, or null when it may not move. */
  static start(frame: StructuresFrame, id: number, from: Pt): AmbientObjectDrag | null {
    const shown = frame.structures.find((s) => s.kind === "ambient_object" && s.id === id);
    if (frame.id === null || shown?.move?.place !== "free") return null;
    const at = { x: shown.x, y: shown.y };
    const star = mainStarPoint(frame.layout, frame.details);
    return new AmbientObjectDrag(frame.id, id, at, star, { x: at.x - from.x, y: at.y - from.y });
  }

  move(pointer: DragPointer): DragStep {
    const held = { x: pointer.wx + this.grab.x, y: pointer.wy + this.grab.y };
    const { point, readout, changed } = freeStep(held, this.at, pointer.shift, this.star);
    return {
      intent: { kind: "moveAmbientObject", system: this.system, ambientObject: this.id, ...point },
      marks: NO_MARKS,
      readout,
      hint: t(DRAG_HINTS.ambientObject),
      changed,
    };
  }
}

/**
 * A fleet dragged freely about the system's centre, in whole units and degrees, or Shift's steps.
 * Its icon stands beside others about its point, so it is held by its point, not where it was
 * grabbed. Nothing takes it and it takes nothing.
 */
export class FleetDrag implements Drag {
  private constructor(
    private readonly system: number,
    private readonly id: number,
    /** Where it stands, about the centre. */
    private readonly at: Pt,
  ) {}

  /** The drag of fleet `id`, or null when it may not move. */
  static start(frame: Pick<SystemContext, "id" | "structures">, id: number): FleetDrag | null {
    const shown = frame.structures.find((s) => s.kind === "fleet" && s.id === id);
    if (frame.id === null || shown?.move?.place !== "free") return null;
    return new FleetDrag(frame.id, id, { x: shown.x, y: shown.y });
  }

  move(pointer: DragPointer): DragStep {
    const held = { x: pointer.wx, y: pointer.wy };
    const { point, readout, changed } = freeStep(held, this.at, pointer.shift);
    return {
      intent: { kind: "moveFleet", system: this.system, fleet: this.id, ...point },
      marks: { ...NO_MARKS, fleet: this.id },
      readout,
      hint: t(DRAG_HINTS.fleet),
      changed,
    };
  }
}

/** What an ambient object's drag reads of the scene as it starts. */
export type StructuresFrame = Pick<SystemContext, "id" | "structures" | "layout" | "details">;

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

/** What a megastructure's drag reads of the scene as it starts. */
export type MegastructureFrame = Pick<SystemContext, "id" | "details" | "structures" | "bodies">;

type Moving = Exclude<MegastructureMove, { place: "fixed" }>;

/**
 * A megastructure dragged: one at a point of its own freely about the centre, in whole units and
 * degrees or Shift's steps; one tied to a body onto another body of the system, the bodies its
 * type may stand on ringed while it is held. Each follows the pointer. A tied one settles on a body
 * that takes it; released anywhere else, one the game draws at its own point stays there, still
 * tied to its body, as a moon does, and one the game draws on its body goes back to it.
 */
export class MegastructureDrag implements Drag {
  private constructor(
    private readonly system: number,
    private readonly id: number,
    private readonly name: string,
    private readonly how: Moving,
    /** Where the save puts it. */
    private readonly at: Pt,
    /** From the pointer to its point, as it was grabbed. */
    private readonly grab: Pt,
    private readonly bodies: readonly SceneBody[],
    /** Why each body that will not take it refuses, by id. */
    private readonly refusals: ReadonlyMap<number, string>,
    /** The bodies that will take it. */
    private readonly targets: readonly number[],
  ) {}

  /** Ctrl's hold on a floating structure, while Ctrl is down. */
  private hold: Hold | null = null;
  /** Where the last move put a floating structure about its body. */
  private last: Polar | null = null;

  /** The drag of megastructure `id`, pressed at `from`, or null when it may not move. */
  static start(frame: MegastructureFrame, id: number, from: Pt): MegastructureDrag | null {
    const shown = frame.structures.find((s) => s.kind === "megastructure" && s.id === id);
    const rows = frame.details?.megastructures ?? [];
    const row = rows.find((r) => r.id === id);
    const how = shown?.move;
    if (frame.id === null || !shown || !row || !how || how.place === "fixed") return null;
    const at = row.at ? { x: row.at[0], y: row.at[1] } : { x: shown.x, y: shown.y };
    const refusals = new Map<number, string>();
    const targets: number[] = [];
    if (how.place === "body") {
      for (const body of frame.bodies) {
        const { id: bodyId, star } = body.placement;
        if (bodyId === how.on) continue;
        const target = { id: bodyId, star, name: body.name };
        const why = targetRefusal(how, shown.name, target);
        if (why === null) targets.push(bodyId);
        else refusals.set(bodyId, why);
      }
    }
    const grab = { x: at.x - from.x, y: at.y - from.y };
    return new MegastructureDrag(
      frame.id,
      id,
      shown.name,
      how,
      at,
      grab,
      frame.bodies,
      refusals,
      targets,
    );
  }

  move(pointer: DragPointer): DragStep {
    const how = this.how;
    return how.place === "free" ? this.toPoint(pointer) : this.toBody(pointer, how.on, how.floats);
  }

  private intent(at: MegastructurePlace) {
    return {
      kind: "moveMegastructure" as const,
      system: this.system,
      megastructure: this.id,
      at,
    } satisfies GeometryIntent;
  }

  private toPoint(pointer: DragPointer): DragStep {
    const held = { x: pointer.wx + this.grab.x, y: pointer.wy + this.grab.y };
    const { point, readout, changed } = freeStep(held, this.at, pointer.shift);
    return {
      intent: this.intent({ place: "free", x: point.x, y: point.y }),
      marks: { ...NO_MARKS, megastructure: this.id },
      readout,
      hint: t(DRAG_HINTS.megastructure),
      changed,
    };
  }

  private toBody(pointer: DragPointer, on: number, floats: boolean): DragStep {
    const marks = { ...NO_MARKS, megastructure: this.id, targets: this.targets };
    const held = { x: pointer.wx + this.grab.x, y: pointer.wy + this.grab.y };
    const stay = { ...this.intent({ place: "body", body: on }), shown: held };
    this.hold = floats && pointer.ctrl ? this.holdAbout(on, held) : null;
    const over = this.hold === null ? this.over(pointer) : null;
    if (over === null || over.placement.id === on) {
      if (floats) return this.beside(on, held, pointer, marks);
      const readout = { text: this.name };
      return { intent: stay, marks, readout, hint: t(DRAG_HINTS.toBody), changed: false };
    }
    const id = over.placement.id;
    const why = this.refusals.get(id);
    if (why !== undefined) {
      return {
        intent: stay,
        marks: { ...marks, tone: "refused", other: id },
        readout: { text: why, tone: "warn" },
        hint: why,
        refused: why,
        changed: false,
      };
    }
    return {
      intent: this.intent({ place: "body", body: id }),
      marks: { ...marks, host: id },
      readout: { text: t("map.drag.structure_to_body", { name: this.name, body: over.name }) },
      hint: toStructureHint(over.name),
      changed: true,
    };
  }

  /** Body `on`'s point, about which a floating structure moves as a moon about its planet. */
  private homeOf(on: number): Pt {
    const home = this.bodies.find((b) => b.placement.id === on)?.placement;
    return home ? { x: home.x, y: home.y } : ORIGIN;
  }

  /** Ctrl's hold about body `on`, taken from where the last move put the structure. */
  private holdAbout(on: number, held: Pt): Hold {
    if (this.hold !== null) return this.hold;
    const last = this.last ?? polarAbout(this.at, this.homeOf(on));
    return holdFrom(last, this.at, held);
  }

  /**
   * Where a floating structure stands while it stays tied to body `on`, moved as a moon about its
   * planet: in whole units and degrees about the body, Shift's steps, or Ctrl's axis.
   */
  private beside(on: number, held: Pt, pointer: DragPointer, marks: DragMarks): DragStep {
    const home = this.homeOf(on);
    const radiusOf = () => ({
      radius: Math.max(1, Math.round(Math.hypot(held.x - home.x, held.y - home.y))),
      shared: null,
    });
    const { radius, angle } = heldAbout(held, home, this.hold, pointer.shift, radiusOf);
    this.last = { radius, angle };
    const was = polarAbout(this.at, home);
    const { x, y } = polar(home.x, home.y, radius, angle);
    const name = this.bodies.find((b) => b.placement.id === on)?.name ?? `#${on}`;
    return {
      intent: this.intent({ place: "beside", body: on, x, y }),
      marks,
      readout: {
        text: t("map.drag.beside", {
          radius: change(was.radius, radius),
          angle: degrees(angle),
          name,
        }),
      },
      hint: holdHint(this.hold, DRAG_HINTS.floating),
      changed: !(near(x, this.at.x) && near(y, this.at.y)),
    };
  }

  /** The body the pointer is within reach of, nearest first, or null. */
  private over(pointer: DragPointer): SceneBody | null {
    return nearestWithin(
      this.bodies,
      pointer,
      (body) => body.placement,
      ({ placement, look }) => captureReach(placement.disc, look, pointer.scale),
    );
  }
}

import type { MegastructurePlace } from "../../../generated/MegastructurePlace";
import type { MegastructureSummary } from "../../../generated/MegastructureSummary";
import type { MegastructureView } from "../../../generated/MegastructureView";
import type { SystemRoll } from "../../../generated/SystemRoll";
import { MEGASTRUCTURE_ICON_KEY } from "../../../lib/details/icons";
import { DRAG_HINTS, toStructureHint, type GeometryIntent } from "../../../lib/details/orbitIntent";
import { near, polar, polarAbout, type BodyPlacement } from "../../../lib/details/orbits";
import { producedRows, type ResourceRow } from "../../../lib/details/resources";
import type { Pt } from "../../../lib/geometry/pt";
import { t } from "../../../lib/i18n";
import {
  megastructureName,
  randomlyPlacedLabel,
} from "../../../lib/megastructures/megastructureLabels";
import {
  floatsFree,
  megastructureMove,
  targetRefusal,
  type MegastructureMove,
} from "../../../lib/megastructures/megastructureMoves";
import { megastructurePageNeeds, originOf } from "../../../lib/megastructures/placedRows";
import {
  megastructureLook,
  megastructureYaw,
  modelKey,
} from "../../../lib/megastructures/structures";
import type { SceneBody } from "../bodies";
import type { SystemContext } from "../context";
import {
  captureReach,
  change,
  degrees,
  grabOf,
  heldAbout,
  holdFrom,
  holdHint,
  nearestWithin,
  NO_MARKS,
  ORIGIN,
  type Drag,
  type DragMarks,
  type DragPointer,
  type DragStep,
  type Hold,
  type Polar,
} from "../drag";
import { FreeDrag } from "../freeDrag";
import type { SystemSources } from "../sources";
import {
  artOf,
  AT_ITS_POINT,
  drifted,
  NOTHING,
  opensPage,
  placedTip,
  placeStructure,
  PLAIN_ICON,
  plateOf,
  structureChance,
  structureIn,
  type SceneStructure,
  type StructureKindRow,
  type StructureScene,
} from "./structure";

/** Each type's production rows as last worked out, so a structure redrawn keeps its rows. */
const keptProduced = new WeakMap<
  MegastructureView,
  { icons: SystemSources["resourceIcons"]; rows: readonly ResourceRow[] }
>();

function producedOf(
  type: MegastructureView,
  icons: SystemSources["resourceIcons"],
): readonly ResourceRow[] {
  if (type.produces.length === 0) return NOTHING;
  const kept = keptProduced.get(type);
  if (kept?.icons === icons) return kept.rows;
  const rows = producedRows(type.produces, icons);
  keptProduced.set(type, { icons, rows });
  return rows;
}

/** Within this many save units of its body's point, a floating row stands at its standard spot. */
const ON_BODY = 1e-3;

/**
 * Where `row` stands in `roll`: a scenario row at a body stands where the roll lands the body;
 * any other row where its source puts it.
 */
function rolledAt(
  roll: SystemRoll | null,
  row: MegastructureSummary,
): readonly [number, number] | null {
  return roll?.structures?.find((s) => s.id === row.id)?.at ?? row.at;
}

/** What `row` is drawn as, held where `moved` puts it; null for a type that draws nothing. */
function oneOf(
  { src, bodyById, base, editing }: StructureScene,
  row: MegastructureSummary,
  moved: MegastructurePlace | undefined,
): SceneStructure | null {
  const type = src.megastructureTypes.get(row.kind);
  const look = megastructureLook(type);
  if (look.kind === "none") return null;
  const homeBody = row.planet === null ? undefined : bodyById.get(row.planet);
  const home = { star: homeBody?.placement.star === true };
  const floats = row.planet !== null && floatsFree(type, home.star);
  const offset = type?.entity_offset ?? [0, 0];
  const centred = offset[0] === 0 && offset[1] === 0;
  const sourceAt = rolledAt(src.roll, row);
  let body: SceneBody | undefined;
  let at: readonly [number, number] | null;
  let on: number | null;
  if (moved !== undefined && moved.place !== "body") {
    [body, at, on] = [undefined, [moved.x, moved.y], null];
  } else if (moved !== undefined) {
    body = bodyById.get(moved.body);
    [at, on] = [null, centred ? (body?.placement.id ?? null) : null];
  } else if (floats && homeBody) {
    const was = base.bodies.find((b) => b.id === homeBody.placement.id);
    const point = floatPoint(sourceAt, was);
    at = drifted(point, homeBody.placement, was);
    body = undefined;
    const standard = point !== null && was !== undefined && atBody(point, was);
    on = centred && standard ? homeBody.placement.id : null;
  } else {
    [body, at] = [homeBody, sourceAt];
    on = centred ? (body?.placement.id ?? null) : null;
  }
  // Held off its body, it keeps its home planet's size.
  const sizeBody = type?.scales_with_planet === true ? (body ?? homeBody) : undefined;
  const placed = placeStructure(look, { body, at, offset, sizeBody }, src.scales.body_scale);
  if (placed === null) return null;
  // Held, it keeps the facing it had and turns once when dropped: a new facing is a new model to bake.
  const held =
    floats && homeBody
      ? floatPoint(
          sourceAt,
          base.bodies.find((b) => b.id === homeBody.placement.id),
        )
      : sourceAt;
  const yaw = megastructureYaw(type, moved === undefined ? at : held);
  const chance = structureChance(row.spawn);
  const name = megastructureName(row.kind, src.names);
  const art = artOf(row, {
    modelKey: look.kind === "model" ? modelKey(row.culture, look.entity, yaw) : null,
    iconKeys: [MEGASTRUCTURE_ICON_KEY],
    ...PLAIN_ICON,
    chance,
  });
  const plate = plateOf(row, {
    name: chance.random ? randomlyPlacedLabel(name) : name,
    named: true,
    // One drawn off its body, as a Strategic Coordination Center beside its star, has its own plate.
    // A held one keeps its own plate, so the labels lay out once at pickup, not at each body it crosses.
    on: moved === undefined ? on : null,
    resources: type ? producedOf(type, src.resourceIcons) : NOTHING,
  });
  return {
    kind: "megastructure",
    id: row.id,
    ...placed,
    ...art,
    ...plate,
    art,
    plate,
    level: null,
    move: editing.megastructures ? megastructureMove(row, type, home) : null,
    minPx: 0,
    ...AT_ITS_POINT,
  };
}

/** Whether `point` is `body`'s own point. */
function atBody(point: readonly [number, number], body: BodyPlacement): boolean {
  return Math.abs(point[0] - body.x) < ON_BODY && Math.abs(point[1] - body.y) < ON_BODY;
}

/** Where a floating row stands before any drift: its own point, else its home body's. */
function floatPoint(
  sourceAt: readonly [number, number] | null,
  was: { readonly x: number; readonly y: number } | undefined,
): readonly [number, number] | null {
  return sourceAt ?? (was ? ([was.x, was.y] as const) : null);
}

/** What a megastructure's drag reads of the scene as it starts. */
type MegastructureFrame = Pick<SystemContext, "id" | "details" | "structures" | "bodies">;

/** Megastructure `id` of `system` put `at`. */
function placed(system: number, megastructure: number, at: MegastructurePlace) {
  return { kind: "moveMegastructure", system, megastructure, at } as const satisfies GeometryIntent;
}

type Tied = Extract<MegastructureMove, { place: "body" }>;

/**
 * A megastructure tied to a body dragged onto another body of the system, the bodies its type may
 * stand on ringed while it is held. It follows the pointer and settles on a body that takes it;
 * released anywhere else, one the game draws at its own point stays there, still tied to its body,
 * as a moon does, and one the game draws on its body goes back to it.
 */
class TiedDrag implements Drag {
  constructor(
    private readonly system: number,
    private readonly id: number,
    private readonly name: string,
    private readonly how: Tied,
    /** Where the save puts it. */
    private readonly at: Pt,
    /** From the pointer to its point, as it was grabbed. */
    private readonly grab: Pt,
    private readonly bodies: readonly SceneBody[],
  ) {
    for (const body of bodies) {
      const { id: bodyId, star } = body.placement;
      if (bodyId === how.on) continue;
      const why = targetRefusal(how, name, { id: bodyId, star, name: body.name });
      if (why === null) this.targets.push(bodyId);
      else this.refusals.set(bodyId, why);
    }
  }

  /** Why each body that will not take it refuses, by id. */
  private readonly refusals = new Map<number, string>();
  /** The bodies that will take it. */
  private readonly targets: number[] = [];
  /** Ctrl's hold on a floating structure, while Ctrl is down. */
  private hold: Hold | null = null;
  /** Where the last move put a floating structure about its body. */
  private last: Polar | null = null;

  private intent(at: MegastructurePlace) {
    return placed(this.system, this.id, at);
  }

  move(pointer: DragPointer): DragStep {
    const { on, floats } = this.how;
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

/**
 * The drag of megastructure `id`, pressed at `from`, or null when it may not move: a free drag for
 * one at a point of its own, else onto a body.
 */
function megastructureDrag(frame: MegastructureFrame, id: number, from: Pt): Drag | null {
  const system = frame.id;
  const shown = structureIn(frame, "megastructure", id);
  const row = frame.details?.megastructures.find((r) => r.id === id);
  const how = shown?.move;
  if (system === null || !shown || !row || !how || how.place === "fixed") return null;
  const at = row.at ? { x: row.at[0], y: row.at[1] } : { x: shown.x, y: shown.y };
  const grab = grabOf(at, from);
  if (how.place === "body") {
    return new TiedDrag(system, id, shown.name, how, at, grab, frame.bodies);
  }
  return new FreeDrag({
    at,
    grab,
    marks: { ...NO_MARKS, megastructure: id },
    hint: DRAG_HINTS.megastructure,
    intent: ({ point }) => placed(system, id, { place: "free", x: point.x, y: point.y }),
  });
}

export const MEGASTRUCTURE: StructureKindRow = {
  build: (scene) =>
    (scene.src.details?.megastructures ?? []).flatMap(
      (row) => oneOf(scene, row, scene.moved?.get(row.id)) ?? [],
    ),
  tip: placedTip,
  open: opensPage((_system, id, label) => ({ ref: { kind: "megastructure", id }, label })),
  pageNeeds: (ctx, id) => {
    const row = ctx.details?.megastructures.find((m) => m.id === id);
    return megastructurePageNeeds(row === undefined ? undefined : originOf(row));
  },
  menu: (system, id) => ({ kind: "megastructure", system, id }),
  drag: megastructureDrag,
  plateTips: true,
};

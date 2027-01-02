/**
 * Moving a system's bodies, belts, inner radius and wormholes, whatever the document is: what the
 * drag, the fields and the nudge ask for, what an adapter answers, and the words for both.
 *
 * The drag, the fields and the nudge say where a thing should end up as an absolute intent. A
 * source's adapter (`saveGeometry.ts`) says what may be edited, what the scene draws while an
 * intent is shown, and the op that makes it so.
 */
import type { Bounds } from "../../generated/Bounds";
import type { MegastructurePlace } from "../../generated/MegastructurePlace";
import type { MegastructureSummary } from "../../generated/MegastructureSummary";
import type { MegastructureView } from "../../generated/MegastructureView";
import type { Op } from "../../generated/Op";
import type { PlanetClassView } from "../../generated/PlanetClassView";
import type { SystemDetails } from "../../generated/SystemDetails";
import type { SystemRadii } from "../../generated/SystemRadii";
import type { WormholeSummary } from "../../generated/WormholeSummary";
import type { EntityRef } from "../../store/inspectorStore";
import { t, type MessageKey } from "../i18n";
import {
  polar,
  polarAbout,
  rounded,
  wrapDegrees,
  type BodyOrbit,
  type LayoutOverride,
  type SystemLayout,
} from "./orbits";

export type { BodyOrbit, LayoutOverride } from "./orbits";

/** A radius or an angle as typed: one value, or a range for a source that leaves it to a draw. */
export type Span = number | Bounds;

/**
 * Where a body, a belt, the inner radius or a wormhole should end up. Radius and angle are about
 * the new parent's point, in `polar`'s degrees; `parent: null` is the system's centre, which a
 * wormhole is always placed about.
 */
export type GeometryIntent =
  | { kind: "move"; system: number; body: number; radius: Span; angle: Span }
  | {
      kind: "reparent";
      system: number;
      body: number;
      parent: number | null;
      radius: Span;
      angle: Span;
    }
  | { kind: "addBelt"; system: number; beltKind: string; radius: number }
  | { kind: "setBeltRadius"; system: number; index: number; radius: number }
  | { kind: "setBeltKind"; system: number; index: number; beltKind: string }
  | { kind: "removeBelt"; system: number; index: number }
  | { kind: "innerRadius"; system: number; radius: number }
  | { kind: "moveWormhole"; system: number; wormhole: number; radius: number; angle: number }
  | {
      kind: "moveMegastructure";
      system: number;
      megastructure: number;
      at: MegastructurePlace;
      /** Where the scene draws it while a drag holds it away from where it lands; the op ignores it. */
      shown?: { x: number; y: number };
    }
  /** An ambient object to `x`, `y` about the system's centre, as the scene draws it. */
  | { kind: "moveAmbientObject"; system: number; ambientObject: number; x: number; y: number }
  /** A fleet to `x`, `y` about the system's centre, in orbit of `body` where it is given. */
  | {
      kind: "moveFleet";
      system: number;
      fleet: number;
      x: number;
      y: number;
      body?: number;
      /** The fleets moved with it, and where each goes. */
      along?: readonly { fleet: number; x: number; y: number }[];
    };

/** Why a body may not move, host or be given another parent; `GEOMETRY_REASONS` has the words. */
export type BodyRefusal =
  | "star"
  | "orbitsCentre"
  | "starMoon"
  | "hasMoons"
  | "moonHost"
  | "asteroidHost"
  | "aboutPlanet"
  | "ringworld"
  | "noOrbit";

/** What may be done to one body. */
export interface BodyEditing {
  /** It can be dragged, nudged or typed along and across its orbit. */
  move: boolean;
  /** Another body may be made its moon, or for a star off the centre, its planet. */
  host: boolean;
  /** It may be given another parent: a star at least. */
  reparent: boolean;
  /** It may become a moon of a planet: it has no moons of its own. */
  asMoon: boolean;
  /**
   * For a moon, or a planet of a star off the centre, the parent it gets when dragged away from
   * what it orbits: null for the centre.
   */
  detachTo?: number | null;
  /**
   * It has no orbit to move along, as a moon whose planet is missing: a drag or its Orbits field
   * makes it a planet of the star where it ends up.
   */
  detachOnly?: boolean;
  /** For a body that may host, the orbit a new moon of it takes, or a new planet of a star. */
  moonRing?: number;
  /** Why it may not move, host or be given another parent, where one of those is false. */
  refusal?: BodyRefusal;
  /** Why no body may be dropped on it to orbit it, where `host` is false. */
  hostRefusal?: BodyRefusal;
  /** What the drag's readout adds about the body, as its source sees it. */
  note?: string;
}

/** What may be edited in a system. A body the map leaves out is fixed. */
export interface SceneEditing {
  bodies: ReadonlyMap<number, BodyEditing>;
  belts: boolean;
  innerRadius: boolean;
  /** The least the inner radius may be set to. */
  innerFloor: number;
  /** The wormholes that may be dragged, by id. */
  wormholes: ReadonlySet<number>;
  /** Megastructures may be dragged, each as its type and row allow. */
  megastructures: boolean;
  /** The ambient objects that may be dragged, by id. */
  ambientObjects: ReadonlySet<number>;
  /** Fleets may be dragged, all but stations. */
  fleets: boolean;
}

/** What an adapter reads of a system. */
export interface GeometryFrame {
  layout: SystemLayout;
  details: SystemDetails | null;
  planetClasses: ReadonlyMap<string, PlanetClassView>;
  /** How the install sizes a system; `VANILLA_SYSTEM_RADII` before game data gives them. */
  radii: SystemRadii;
  /** What the install says of each megastructure type, by key; empty before game data. */
  megastructureTypes: ReadonlyMap<string, MegastructureView>;
  /** What an edit's description calls the system, as `systemLabel` says; set when the edit is sent. */
  systemLabel?: string;
}

/** The op an intent makes, or why it is refused; null when it changes nothing. */
export type GeometryOp = { op: Op } | { refused: string } | null;

/** How one source's geometry is edited. */
export interface GeometryAdapter {
  /** Whether a typed radius or angle may be a range. */
  ranges: boolean;
  editing(frame: GeometryFrame): SceneEditing;
  /** What the scene draws while `intent` is shown. */
  preview(intent: GeometryIntent, frame: GeometryFrame): LayoutOverride;
  op(intent: GeometryIntent, frame: GeometryFrame): GeometryOp;
}

/** Why a body may not do what is asked of it, as the status bar and the pages say it. */
export const GEOMETRY_REASONS = {
  star: "details.geometry_reason.star",
  orbitsCentre: "details.geometry_reason.orbits_centre",
  starMoon: "details.geometry_reason.star_moon",
  hasMoons: "details.geometry_reason.has_moons",
  moonHost: "details.geometry_reason.moon_host",
  asteroidHost: "details.geometry_reason.asteroid_host",
  aboutPlanet: "details.geometry_reason.about_planet",
  ringworld: "details.geometry_reason.ringworld",
  noOrbit: "details.geometry_reason.no_orbit",
  itself: "details.geometry_reason.itself",
  elsewhere: "details.geometry_reason.elsewhere",
  notANumber: "details.geometry_reason.not_a_number",
  range: "details.geometry_reason.range",
  asteroidPast: "details.geometry_reason.asteroid_past",
  lockedWormhole: "details.geometry_reason.locked_wormhole",
  wormholeElsewhere: "details.geometry_reason.wormhole_elsewhere",
  wormholeAtCentre: "details.geometry_reason.wormhole_at_centre",
  megastructureElsewhere: "details.geometry_reason.megastructure_elsewhere",
  ambientObjectElsewhere: "details.geometry_reason.ambient_object_elsewhere",
  fleetElsewhere: "details.geometry_reason.fleet_elsewhere",
} as const satisfies Record<string, MessageKey>;

/** The inner radius may not go below `least`. */
export function innerTooSmall(least: number): string {
  return t("details.geometry_reason.inner_too_small", { least: String(rounded(least)) });
}

/** What the status bar says while something is dragged. */
export const DRAG_HINTS = {
  free: "details.drag_hint.free",
  along: "details.drag_hint.along",
  across: "details.drag_hint.across",
  toPlanet: "details.drag_hint.to_planet",
  belt: "details.drag_hint.belt",
  innerRadius: "details.drag_hint.inner_radius",
  wormhole: "details.drag_hint.wormhole",
  /** Added to the readout of a body that can move. */
  movable: "details.drag_hint.movable",
  /** Under the name of a wormhole that can move. */
  movableWormhole: "details.drag_hint.movable_wormhole",
  /** A megastructure standing at a point of its own. */
  megastructure: "details.drag_hint.megastructure",
  /** A megastructure tied to a body, before it is over one that takes it. */
  toBody: "details.drag_hint.to_body",
  /** A megastructure tied to a body that stands at a point of its own. */
  floating: "details.drag_hint.floating",
  /** An ambient object, which stands at a point of its own. */
  ambientObject: "details.drag_hint.ambient_object",
  /** A fleet, which is placed as a wormhole is. */
  fleet: "details.drag_hint.wormhole",
  /** Under the name of a megastructure at a point of its own. */
  movableMegastructure: "details.drag_hint.movable_megastructure",
  /** Under the name of a megastructure tied to a body. */
  movableToBody: "details.drag_hint.movable_to_body",
  /** Under the name of a megastructure tied to a body that stands at a point of its own. */
  movableFloating: "details.drag_hint.movable_floating",
} as const satisfies Record<string, MessageKey>;

/** Whether a `natural_wormholes` entry is a natural wormhole, the only kind that may be moved. */
export function isNaturalWormhole(wormhole: WormholeSummary): boolean {
  return wormhole.kind === "wormhole";
}

/** Where `wormhole` stands about the star, as its page's Distance and Angle fields show it. */
export function wormholePlace(wormhole: WormholeSummary): { radius: number; angle: number } {
  return polarAbout(wormhole, { x: 0, y: 0 });
}

/** A field of a Position block: the distance from its centre, or the angle about it. */
export type PositionField = "radius" | "angle";

/**
 * Where a thing at `at` stands about `centre` once `typed` goes into its Distance or Angle
 * field, the other kept exact.
 */
export function typedPlace(
  centre: { x: number; y: number },
  at: { x: number; y: number },
  field: PositionField,
  typed: number,
): { radius: number; angle: number } {
  const place = polarAbout(at, centre);
  return field === "angle" ? { ...place, angle: wrapDegrees(typed) } : { ...place, radius: typed };
}

/** The move typing `typed` into a wormhole's Distance or Angle field asks for. */
export function wormholeFieldIntent(
  system: number,
  wormhole: WormholeSummary,
  field: PositionField,
  typed: number,
): GeometryIntent {
  const to = typedPlace({ x: 0, y: 0 }, wormhole, field, typed);
  return { kind: "moveWormhole", system, wormhole: wormhole.id, ...to };
}

/**
 * The move typing `typed` into the Distance or Angle field of `row`, a megastructure at a point
 * of its own about the system's centre, asks for; null for a row with no point.
 */
export function megastructureFieldIntent(
  system: number,
  row: MegastructureSummary,
  field: PositionField,
  typed: number,
): GeometryIntent | null {
  if (row.at === null) return null;
  const [x, y] = row.at;
  const { radius, angle } = typedPlace({ x: 0, y: 0 }, { x, y }, field, typed);
  const to = polar(0, 0, radius, angle);
  return { kind: "moveMegastructure", system, megastructure: row.id, at: { place: "free", ...to } };
}

/**
 * The move typing `typed` into the Distance or Angle field of ambient object `ambientObject`,
 * standing at `at` about the system's centre and measured from its main star at `star`, asks for.
 */
export function ambientObjectFieldIntent(
  system: number,
  ambientObject: number,
  at: { x: number; y: number },
  star: { x: number; y: number },
  field: PositionField,
  typed: number,
): GeometryIntent {
  const { radius, angle } = typedPlace(star, at, field, typed);
  return {
    kind: "moveAmbientObject",
    system,
    ambientObject,
    ...polar(star.x, star.y, radius, angle),
  };
}

/**
 * The move typing `typed` into the Distance or Angle field of fleet `fleet`, standing at `at` about
 * the system's centre, asks for: it stands there on its own, in orbit of nothing.
 */
export function fleetFieldIntent(
  system: number,
  fleet: number,
  at: { x: number; y: number },
  field: PositionField,
  typed: number,
): GeometryIntent {
  const { radius, angle } = typedPlace({ x: 0, y: 0 }, at, field, typed);
  return { kind: "moveFleet", system, fleet, ...polar(0, 0, radius, angle) };
}

/** What the status bar says while a megastructure is held over `body`, which takes it. */
export function toStructureHint(body: string): string {
  return t("details.drag_hint.to_structure", { body });
}

/** What the status bar says while a body is held over `host`, which it would orbit. */
export function toMoonHint(host: string): string {
  return t("details.drag_hint.to_moon", { host });
}

/** What the status bar says while a body is held over `star`, which it would orbit as a planet. */
export function toStarHint(star: string): string {
  return t("details.drag_hint.to_star", { star });
}

/** The name of what a lock keeps a body on; null where that is the star, or a body with no name. */
export function lockedToName(
  parent: number | null,
  nameOf: (id: number) => string | undefined,
): string | null {
  return (parent === null ? undefined : nameOf(parent)) || null;
}

/** What the status bar says of a body locked to `parent`, as `lockedToName` names it. */
export function lockedHint(parent: string | null): string {
  return parent === null
    ? t("details.drag_hint.locked_to_star")
    : t("details.drag_hint.locked_to", { parent });
}

/** The belt kind a new belt gets: the system's first belt's, else rocky. */
export function defaultBeltKind(details: SystemDetails | null): string {
  return details?.belts[0]?.kind ?? "rocky_asteroid_belt";
}

/** Where body `id` stands about what it orbits; null for one with no orbit to move along. */
export function bodyOrbit(layout: SystemLayout, id: number): BodyOrbit | null {
  const body = layout.bodies.find((b) => b.id === id);
  if (!body?.ring) return null;
  return { parent: body.parent, radius: body.ring.radius, angle: body.angle };
}

/**
 * The body of `system` that `ref` opens, or null: a body of this system the layout lists. The scene
 * rings it, and the nudge moves it.
 */
export function inspectedBody(
  layout: SystemLayout,
  system: number | null,
  ref: EntityRef | null,
): number | null {
  if (ref?.kind !== "body" || ref.system !== system) return null;
  return layout.bodies.some((b) => b.id === ref.id) ? ref.id : null;
}

/**
 * How near a whole number a value must be to stand on it for a step. A save keeps a place to five
 * decimals, so an angle read back from one is off by up to a thousandth of a degree near the centre.
 */
const ON_WHOLE = 1e-3;

/** `value` moved `by` whole steps, landing on a whole number: 45.3 up one is 46, down one 45. */
function stepWhole(value: number, by: number): number {
  if (by === 0) return value;
  const near = Math.round(value);
  const start = Math.abs(value - near) < ON_WHOLE ? near : value;
  return by > 0 ? Math.floor(start) + by : Math.ceil(start) + by;
}

/**
 * `orbit` turned `turn` degrees and stepped `out` units, each landing on a whole number; the
 * radius stops at 1 and a value not asked to change stays exact.
 */
export function nudged(orbit: BodyOrbit, { turn, out }: { turn: number; out: number }): BodyOrbit {
  return {
    parent: orbit.parent,
    radius: out === 0 ? orbit.radius : Math.max(1, stepWhole(orbit.radius, out)),
    angle: turn === 0 ? orbit.angle : wrapDegrees(stepWhole(orbit.angle, turn)),
  };
}

/**
 * `orbit` with the value typed into one of its fields, the other kept exact; null for a radius
 * not above 0 or a number that is not one.
 */
export function fieldIntent(
  orbit: BodyOrbit,
  field: "radius" | "angle",
  typed: number,
): BodyOrbit | null {
  if (!Number.isFinite(typed)) return null;
  if (field === "angle") return { ...orbit, angle: wrapDegrees(typed) };
  return typed > 0 ? { ...orbit, radius: typed } : null;
}

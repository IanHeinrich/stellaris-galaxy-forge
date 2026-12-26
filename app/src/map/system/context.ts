import type { BeltKindView } from "../../generated/BeltKindView";
import type { BeltLook } from "../../generated/BeltLook";
import { WORMHOLE_RADIUS } from "../../lib/details/discs";
import { geometryOf } from "../../lib/details/geometry";
import {
  inspectedBody,
  type LayoutOverride,
  type SceneEditing,
} from "../../lib/details/orbitIntent";
import {
  exitBearing,
  FIT_MARGIN,
  placeholderPlanets,
  systemLayout,
  type BeltBand,
  type RolledPlanet,
  type SystemLayout,
} from "../../lib/details/orbits";
import { shownLocale } from "../../lib/i18n";
import { lastOf } from "../../lib/memo";
import type { EntityRef } from "../../store/inspectorStore";
import { BODY_KEYS, sceneBodies, type SceneBody } from "./bodies";
import type { DragMarks } from "./drag";
import { sceneHandles, type SceneHandle } from "./handles";
import { NO_SOURCES, type SystemSources } from "./sources";
import { sceneStructures } from "./structures/kinds";
import { STRUCTURE_KEYS, type SceneStructure } from "./structures/structure";
import { sceneWormholes, WORMHOLE_KEYS, type SceneWormhole } from "./wormholes";

/**
 * An asteroid belt as the scene draws it: its band widened by its kind's width, and how its
 * pieces look.
 */
export interface SceneBelt extends BeltBand {
  readonly look: BeltLook;
  /** Its pieces glow. */
  readonly emissive: boolean;
  /** How many pieces it has against a plain belt of the same radius, its wider band included. */
  readonly density: number;
}

/** The widest a kind's band is drawn, against a plain belt's, so a wide kind leaves its planets clear. */
const MAX_BELT_WIDTH = 3;

/** How a belt of a kind the game data has not given looks. */
const PLAIN_BELT: Pick<BeltKindView, "look" | "emissive" | "width" | "density"> = Object.freeze({
  look: "rocky",
  emissive: false,
  width: 1,
  density: 1,
});

function sceneBelt(belt: BeltBand, kinds: SystemSources["beltKinds"]): SceneBelt {
  const { look, emissive, width, density } = kinds.get(belt.kind) ?? PLAIN_BELT;
  const widening = Math.min(Math.max(width, 0), MAX_BELT_WIDTH);
  const half = ((belt.outer - belt.inner) / 2) * widening;
  return {
    ...belt,
    inner: belt.radius - half,
    outer: belt.radius + half,
    look,
    emissive,
    density: Math.max(density, 0) * widening,
  };
}

/** A hyperlane leaving the system, drawn as an arrow on the inner radius towards the neighbour. */
export interface Exit {
  readonly neighbour: number;
  readonly name: string;
  readonly length: number;
  /** Unit direction to the neighbour in the galaxy's (and the scene's) frame. */
  readonly dx: number;
  readonly dy: number;
  /** The same direction in screen radians. */
  readonly rotation: number;
  /** The inner radius the arrow stands on. */
  readonly radius: number;
}

/** What the scene draws in place of the source while a drag or an edit it sent is shown. */
export interface ScenePreview {
  readonly override: LayoutOverride;
  readonly marks: DragMarks | null;
}

/**
 * A frozen snapshot of the system the scene shows, with where everything in it is drawn. Each of
 * `layout`, `bodies`, `belts`, `exits` and `rolled` is the same object as the last snapshot's while
 * nothing it is drawn from changed.
 */
export interface SystemContext extends SystemSources {
  readonly layout: SystemLayout;
  readonly bodies: readonly SceneBody[];
  /** Each body by its placement's id. */
  readonly bodyById: ReadonlyMap<number, SceneBody>;
  readonly belts: readonly SceneBelt[];
  readonly exits: readonly Exit[];
  /** The system lies in a nebula. */
  readonly inNebula: boolean;
  /** The planets drawn to show that the game rolls this system's; none where the source has any. */
  readonly rolled: readonly RolledPlanet[];
  /** What of the system's geometry may be edited, as its source's adapter says. */
  readonly editing: SceneEditing;
  /** The handles on its belts and inner radius, where they may be edited. */
  readonly handles: readonly SceneHandle[];
  /** Its wormholes and shroud tunnels, while the Bypasses switch is on. */
  readonly wormholes: readonly SceneWormhole[];
  /** Its megastructures and starbases, while their switch is on. */
  readonly structures: readonly SceneStructure[];
  /**
   * The radius the camera fits on entering the system: the layout's, out to the wormholes drawn,
   * which often stand near the outer radius. Only the layout's changing refits a view in place.
   */
  readonly viewRadius: number;
  /** What a drag marks; null while nothing is dragged. */
  readonly drag: DragMarks | null;
}

const NOTHING: never[] = [];

const EXIT_KEYS = ["node", "neighbours", "nodeName"] as const;

function sceneExits(src: Pick<SystemSources, (typeof EXIT_KEYS)[number]>, radius: number): Exit[] {
  const { node } = src;
  if (!node) return NOTHING;
  return src.neighbours.map(({ node: other, length }) => {
    const { dx, dy, rotation } = exitBearing(node, other);
    return {
      neighbour: other.id,
      name: src.nodeName(other.name),
      length,
      dx,
      dy,
      rotation,
      radius,
    };
  });
}

/**
 * `compute`, giving its last answer again while the fields `keys` names, every other argument and
 * the language shown are the ones it was computed from. It is handed those fields alone, so it reads none unseen.
 */
function memoOn<K extends keyof SystemSources, A extends readonly unknown[], R>(
  keys: readonly K[],
  compute: (src: Pick<SystemSources, NoInfer<K>>, ...args: A) => R,
): (src: SystemSources, ...args: A) => R {
  const last = lastOf<R>();
  return (src, ...args) =>
    last([shownLocale(), ...keys.map((key) => src[key]), ...args], () => compute(src, ...args));
}

const lastBodies = memoOn(BODY_KEYS, sceneBodies);
const lastById = lastOf<ReadonlyMap<number, SceneBody>>();
const lastBelts = memoOn(["beltKinds"], (src, belts: readonly BeltBand[]) =>
  belts.map((belt) => sceneBelt(belt, src.beltKinds)),
);
const lastExits = memoOn(EXIT_KEYS, sceneExits);
const lastRolled = memoOn(["roll", "planetClasses", "scales"], (src) =>
  src.roll?.rolls_planets ? placeholderPlanets(src.roll, src.planetClasses, src.scales) : NOTHING,
);
const lastHandles = lastOf<readonly SceneHandle[]>();
const lastStructures = memoOn(
  STRUCTURE_KEYS,
  (
    src,
    shown: boolean,
    bodyById: ReadonlyMap<number, SceneBody>,
    base: SystemLayout,
    editing: SceneEditing,
    moved: LayoutOverride["megastructures"],
    movedObjects: LayoutOverride["ambientObjects"],
    movedFleets: LayoutOverride["fleets"],
  ): readonly SceneStructure[] =>
    shown
      ? sceneStructures({ src, bodyById, base, editing, moved, movedObjects, movedFleets })
      : NOTHING,
);

const lastWormholes = memoOn(WORMHOLE_KEYS, sceneWormholes);

/**
 * Where everything of the system `src` names is drawn, with `preview`'s override and marks in
 * place of the source's own where one is shown. What may be edited is read from the source alone.
 */
export function systemContext(
  src: SystemSources,
  preview: ScenePreview | null = null,
): SystemContext {
  const { layout: base, editing } = geometryOf({ ...src, adapter: src.geometry });
  const layout = preview
    ? systemLayout(src.details, src.roll, src.planetClasses, src.scales, preview.override)
    : base;
  const shown = src.sceneLayers;
  const bodies = lastBodies(src, layout, shown.megastructures);
  const bodyById = lastById([bodies], () => new Map(bodies.map((b) => [b.placement.id, b])));
  const wormholes = lastWormholes(src, shown.bypasses, editing, preview?.override.wormholes);
  return Object.freeze({
    ...src,
    layout,
    bodies,
    bodyById,
    belts: lastBelts(src, layout.belts),
    exits: lastExits(src, layout.innerRadius),
    inNebula: src.node?.nebula != null,
    rolled: lastRolled(src),
    editing,
    handles: lastHandles([layout.belts, layout.innerRadius, editing], () =>
      sceneHandles(layout, editing),
    ),
    wormholes,
    structures: lastStructures(
      src,
      shown.megastructures,
      bodyById,
      base,
      editing,
      preview?.override.megastructures,
      preview?.override.ambientObjects,
      preview?.override.fleets,
    ),
    viewRadius: Math.max(
      layout.fitRadius,
      ...wormholes.map((w) => Math.hypot(w.x, w.y) + WORMHOLE_RADIUS + FIT_MARGIN),
    ),
    drag: preview?.marks ?? null,
  });
}

export const EMPTY_SYSTEM_CONTEXT: SystemContext = systemContext(NO_SOURCES);

/** The wormhole of `ctx` that `ref` opens, or null. */
export function selectedWormhole(ctx: SystemContext, ref: EntityRef | null): number | null {
  if (ref?.kind !== "wormhole" || ref.system !== ctx.id) return null;
  return ctx.wormholes.some((w) => w.id === ref.id) ? ref.id : null;
}

/** The body of `ctx` that `ref` opens, or null, as the nudge finds it. */
export function selectedBody(ctx: SystemContext, ref: EntityRef | null): number | null {
  return inspectedBody(ctx.layout, ctx.id, ref);
}

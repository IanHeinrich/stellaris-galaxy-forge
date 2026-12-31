import type { Capabilities } from "../../generated/Capabilities";
import type { SystemNode } from "../../generated/SystemNode";
import type { Symmetry } from "../../lib/geometry/symmetry";
import { reachOf } from "../../lib/guides";
import { onTextChange, t, type MessageKey } from "../../lib/i18n/index";
import { groundFor } from "../../lib/placement/ground";
import { arrangement, seatsToSettle, type ArrangeGround } from "../../lib/shapes/arrange";
import { shapePlacement } from "../../lib/shapes/placement";
import { PLACEMENT_RULES, shapePath, type PlacementPath } from "../../lib/placement/rules";
import { valueOf } from "../../lib/read";
import { starWeights } from "../../lib/shapes/stars";
import type { PendingShape, SettledSeats, ShapeGround, ShapePreview } from "../../lib/shapes/types";
import type { SpatialGrid } from "../../lib/spatialGrid";
import { useFileSessionStore } from "../fileSessionStore";
import { useGalaxyStore } from "../galaxyStore";
import { useGameDataStore } from "../gameDataStore";
import { type GeneratorStarClass } from "../gameData/generatorStore";
import { useMapChromeStore } from "../mapChromeStore";
import { useToolStore } from "../toolStore";

/** Why a shape cannot be rolled into a save without the generator's star classes. */
export const SHAPE_NEEDS_GAME_DATA: MessageKey = "shapes.refusal.needs_game_data";

/** Why a shape cannot be rolled when none of the stars it may take can be rolled. */
export const SHAPE_NO_STARS: MessageKey = "shapes.refusal.no_stars";

/**
 * Why `preview` cannot be placed on `path`, or null when it can: an arrange as it says, and a
 * save's shape needs a star class rolled for every point.
 */
export function shapeRefusal(preview: ShapePreview, path: PlacementPath | null): string | null {
  if (preview.arranged) return preview.arranged.refusal;
  if (path !== "rolled") return null;
  if (preview.classes === null) return t(SHAPE_NEEDS_GAME_DATA);
  return preview.classes.length < preview.points.length ? t(SHAPE_NO_STARS) : null;
}

/** Whether `preview` waits for the star classes game data gives before it can be placed on `path`. */
export function needsStarClasses(preview: ShapePreview, path: PlacementPath | null): boolean {
  return !preview.arranged && path === "rolled" && preview.classes === null;
}

/** Everything a shape's preview reads, each compared by identity. */
interface Inputs {
  pending: PendingShape | null;
  systems: ReadonlyMap<number, SystemNode>;
  grid: SpatialGrid | null;
  radius: number;
  symmetry: Symmetry;
  laneDensity: number;
  capabilities: Capabilities | null;
  /** The generator's star classes, which a save's shape rolls its stars among; null until read. */
  starClasses: readonly GeneratorStarClass[] | null;
  /** Where the arranged systems last settled. */
  settled: SettledSeats | null;
}

function inputsNow(): Inputs {
  const galaxy = useGalaxyStore.getState();
  const tools = useToolStore.getState();
  const session = useFileSessionStore.getState();
  return {
    pending: tools.pendingShape,
    systems: galaxy.systems,
    grid: galaxy.grid,
    radius: galaxy.galaxy?.galaxy_radius ?? 0,
    symmetry: tools.symmetry,
    laneDensity: useMapChromeStore.getState().laneDensity,
    capabilities: session.capabilities,
    starClasses: valueOf(useGameDataStore.getState().rolledStarClasses),
    settled: tools.settledSeats,
  };
}

function groundOf(inputs: Inputs, pending: PendingShape): ShapeGround | null {
  const { grid, radius, starClasses } = inputs;
  const path = shapePath(inputs.capabilities);
  if (grid === null || path === null) return null;
  const rules = PLACEMENT_RULES[path];
  const extent = reachOf(rules.edge, radius);
  if (extent === null) return null;
  return {
    placement: groundFor(inputs.systems, grid, inputs.symmetry),
    extent,
    laneDensity: inputs.laneDensity,
    rules,
    starWeights:
      path === "rolled" && starClasses !== null ? starWeights(pending.stars, starClasses) : null,
  };
}

/** The galaxy `pending` is placed into as it stands now; null when the open document takes no shapes. */
export function shapeGround(pending: PendingShape): ShapeGround | null {
  return groundOf(inputsNow(), pending);
}

/**
 * What placing `pending` would do to the galaxy as it stands now, worked out afresh; null when the
 * document takes no shapes. Linked systems take the places `shown` gave them while the shape
 * still has those, and near them where an edit since has changed its points.
 */
export function placementNow(pending: PendingShape, shown?: Moves): ShapePreview | null {
  return placementOf(inputsNow(), pending, shown);
}

type Moves = SettledSeats["moves"];

/** Where the last preview put the systems it kept together, which the next one of the same Arrange holds to. */
let stood: SettledSeats | null = null;
/** The settled seats `stood` last took up. */
let taken: SettledSeats | null = null;

/** Where the systems of `pending`'s Arrange stood last, each Arrange having an `ids` of its own. */
function stoodFor(pending: PendingShape): Moves | undefined {
  const { purpose } = pending;
  return purpose.kind === "arrange" && stood?.ids === purpose.ids ? stood.moves : undefined;
}

let cached: { inputs: Inputs; preview: ShapePreview | null } | null = null;
// A refusal in the preview is worded when it is made.
onTextChange(() => {
  cached = null;
});

function sameInputs(a: Inputs, b: Inputs): boolean {
  return (Object.keys(a) as Array<keyof Inputs>).every((key) => a[key] === b[key]);
}

function arrangeGround(inputs: Inputs, ground: ShapeGround): ArrangeGround {
  return {
    systems: inputs.systems,
    extent: ground.extent,
    rules: ground.rules,
    symmetry: inputs.symmetry,
    laneDensity: inputs.laneDensity,
  };
}

/**
 * What placing `pending` does to the galaxy `inputs` read: the systems it adds or the arrange it
 * makes, holding linked systems to where they `stood`.
 */
function placementOf(inputs: Inputs, pending: PendingShape, stood?: Moves): ShapePreview | null {
  const ground = groundOf(inputs, pending);
  if (ground === null) return null;
  const { purpose } = pending;
  if (purpose.kind === "add") return shapePlacement(pending, ground);
  return arrangement(
    { ...pending, purpose },
    arrangeGround(inputs, ground),
    purpose.together ? { by: "links", stood } : { by: "nearest" },
  );
}

/** What settling the pending Arrange's linked systems takes; null when nothing is to settle. */
export function settlingNow(): (ReturnType<typeof seatsToSettle> & { stood: Moves }) | null {
  const inputs = inputsNow();
  const { pending } = inputs;
  if (pending?.purpose.kind !== "arrange" || !pending.purpose.together) return null;
  const shown = previewOf(inputs)?.arranged;
  const ground = groundOf(inputs, pending);
  if (!shown || shown.refusal !== null || ground === null) return null;
  const { purpose } = pending;
  const settling = seatsToSettle(
    { ...pending, purpose },
    arrangeGround(inputs, ground),
    shown.moves,
  );
  return settling && { ...settling, stood: shown.moves };
}

function previewOf(inputs: Inputs): ShapePreview | null {
  if (cached && sameInputs(cached.inputs, inputs)) return cached.preview;
  const { pending, settled } = inputs;
  if (settled !== taken) stood = taken = settled;
  const preview = pending && placementOf(inputs, pending, stoodFor(pending));
  cached = { inputs, preview };
  // A refused preview seats nobody, so the systems hold to where they were before it.
  if (pending?.purpose.kind === "arrange" && pending.purpose.together) {
    const { ids } = pending.purpose;
    if (preview?.arranged?.refusal === null) stood = { ids, moves: preview.arranged.moves };
  }
  return preview;
}

/**
 * What placing the pending shape would add to the galaxy as it stands; null with no pending
 * shape. Cached on the identity of its inputs, so the map and the panels share one result.
 */
export function shapePreview(): ShapePreview | null {
  return previewOf(inputsNow());
}

/** `shapePreview()`, read by a component that redraws when it changes. */
export function useShapePreview(): ShapePreview | null {
  return previewOf({
    pending: useToolStore((s) => s.pendingShape),
    systems: useGalaxyStore((s) => s.systems),
    grid: useGalaxyStore((s) => s.grid),
    radius: useGalaxyStore((s) => s.galaxy?.galaxy_radius ?? 0),
    symmetry: useToolStore((s) => s.symmetry),
    laneDensity: useMapChromeStore((s) => s.laneDensity),
    capabilities: useFileSessionStore((s) => s.capabilities),
    starClasses: useGameDataStore((s) => valueOf(s.rolledStarClasses)),
    settled: useToolStore((s) => s.settledSeats),
  });
}

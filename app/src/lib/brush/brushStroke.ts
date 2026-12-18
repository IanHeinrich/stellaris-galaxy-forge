import { msg, t } from "../i18n";
import { BRUSH_TOOLS, type BrushTool, type EraseTarget, type StrokeKind } from "./brushTools";
import { flagChanges, type FlagBrush } from "./flagBrush";
import { HeightSculpt, type HeightBrush, type HeightsOver } from "./heightBrush";
import { SpreadSculpt, type MovesOver, type SpreadBrush } from "./spread";
import { LANE_REACH, laneIndex, meshWithin, placedLanes, type LaneMode } from "../placement/lanes";
import { PlacementGround } from "../placement/ground";
import type { Placement } from "../placement/placement";
import { symmetricCopies } from "../placement/symmetricCopies";
import { SAMPLE_CAP } from "../placement/limits";
import { StrokeSampler } from "./sample";
import { sweptLanes, sweptSystems } from "./sweep";
import { copies, imagesOfStamps, type Symmetry } from "../geometry/symmetry";
import { delaunayPairs, type MeshPoint } from "../geometry/mesh";
import { PairSet, type Pair } from "../geometry/pairs";
import type { Pt } from "../geometry/pt";
import type { SegmentIndex, Segment } from "../geometry/segments";
import { seeded } from "../random";
import type { SpatialGrid } from "../spatialGrid";
import type { HeightPreview } from "../height";
import type { SystemMove } from "../../generated/SystemMove";
import type { SystemNode } from "../../generated/SystemNode";

export interface BrushSettings {
  tool: BrushTool;
  /** Brush diameter, in world units. */
  size: number;
  spacing: number;
  laneMode: LaneMode;
  eraseTarget: EraseTarget;
  eraseSpecials: boolean;
  symmetry: Symmetry;
  /** The Lane density of the lanes a paint or connect stroke adds. */
  laneDensity: number;
  /** Whether a paint or connect stroke groups its lanes into islands as the game does. */
  laneIslands: boolean;
  /** What a height stroke does. */
  height: HeightBrush;
  /** What a spread stroke does. */
  spread: SpreadBrush;
  /** What a flag stroke does. */
  flag: FlagBrush;
}

/**
 * What a stroke does so far. A paint stroke's new points carry provisional ids -1..-n in
 * `points` order, and its lanes may join them to existing systems by their real ids. A
 * connect stroke's pairs join systems it swept; `sparse` is true when the lane density is the
 * only reason it added none. A height stroke's heights are the shown heights it would give the
 * galaxy it began on, and `over` works them out again from the heights an edit finds. A spread
 * stroke's moves place every system it has moved on the galaxy it began on, symmetric images
 * included, and `over` lays its passes again over the galaxy an edit finds. A flag stroke's
 * systems are those of `swept` it would change on the galaxy it began on; the edit picks them
 * from `swept` again over the galaxy it finds, so two strokes sent before the first lands add up.
 */
export type StrokeResult =
  | ({ kind: "paint" } & Placement)
  | { kind: "erase"; doomed: number[]; kept: number[] }
  | { kind: "cut"; lanes: Pair[] }
  | { kind: "connect"; swept: number[]; pairs: Pair[]; sparse: boolean }
  | { kind: "height"; heights: HeightPreview; over: HeightsOver }
  | { kind: "move"; moves: SystemMove[]; over: MovesOver; gather: boolean }
  | { kind: "flag"; brush: FlagBrush; swept: number[]; systems: number[] };

/**
 * Where the map draws each system and a grid over those points: where an erase, connect or cut
 * stroke finds the systems and lanes it sweeps. New lanes are still laid between the systems'
 * own positions.
 */
export interface SweptGround {
  readonly systems: ReadonlyMap<number, SystemNode>;
  readonly grid: SpatialGrid;
}

function sorted(ids: Set<number>): number[] {
  return [...ids].sort((a, b) => a - b);
}

/** The middle of the distances from each point to its nearest neighbour among `points`. */
function medianNearest(points: readonly MeshPoint[]): number {
  const nearest = new Map<number, number>();
  const at = new Map(points.map((p) => [p.id, p]));
  for (const [a, b] of delaunayPairs(points)) {
    const p = at.get(a)!;
    const q = at.get(b)!;
    const d = Math.hypot(p.x - q.x, p.y - q.y);
    nearest.set(a, Math.min(nearest.get(a) ?? Infinity, d));
    nearest.set(b, Math.min(nearest.get(b) ?? Infinity, d));
  }
  const lengths = [...nearest.values()].sort((x, y) => x - y);
  return lengths.length === 0 ? 0 : lengths[Math.floor(lengths.length / 2)];
}

/** The galaxy a stroke is laid over, fixed at its start, and what each kind of stroke asks of it. */
class StrokeGround {
  readonly r: number;
  readonly placement: PlacementGround;
  private sweptLaneIndex: SegmentIndex<MeshPoint> | null = null;

  constructor(
    readonly settings: BrushSettings,
    readonly systems: ReadonlyMap<number, SystemNode>,
    readonly grid: SpatialGrid,
    readonly swept: SweptGround,
  ) {
    this.r = settings.size / 2;
    this.placement = new PlacementGround(systems, grid, settings.symmetry);
  }

  /** The stamps and every image of them. */
  images(stamps: readonly Pt[]): Pt[] {
    return imagesOfStamps(stamps, this.settings.symmetry).flat();
  }

  /**
   * Adds to `into` every system within reach of the stamps or their images, special ones too,
   * for a stroke that moves and removes no system.
   */
  sweepInto(into: Set<number>, stamps: readonly Pt[]): void {
    const reached = sweptSystems(this.images(stamps), this.r, this.swept.grid, {
      includeSpecials: true,
    });
    for (const id of reached.doomed) into.add(id);
  }

  /** As `PlacementGround.lanesNear`, between where the map draws the lanes' ends. */
  sweptLanesNear(points: readonly Pt[], d: number): Array<Segment<MeshPoint>> {
    this.sweptLaneIndex ??= laneIndex(this.swept.systems);
    return this.sweptLaneIndex.near(points, d);
  }
}

/**
 * One kind of stroke: what its stamps take in, and what it would do so far. `amount` is how many
 * frames the stamps stand for together, which only a stroke that keeps working while held reads.
 */
interface Strategy {
  add(stamps: readonly Pt[], amount: number): void;
  result(): StrokeResult;
}

class PaintStroke implements Strategy {
  private readonly sampler: StrokeSampler;
  private painted: { base: number; result: StrokeResult } | null = null;

  constructor(
    private readonly ground: StrokeGround,
    private readonly seed: number,
  ) {
    const { r, settings, grid } = ground;
    this.sampler = new StrokeSampler({
      r,
      spacing: settings.spacing,
      blockers: grid,
      rand: seeded(seed),
      cap: Math.floor(SAMPLE_CAP / copies(settings.symmetry)),
      symmetry: settings.symmetry,
    });
  }

  add(stamps: readonly Pt[]): void {
    this.sampler.add(stamps);
  }

  /** Re-meshed only when the stroke has placed new points. */
  result(): StrokeResult {
    const base = this.sampler.points;
    if (this.painted?.base === base.length) return this.painted.result;
    const { laneMode: mode, laneDensity: density, spacing, symmetry } = this.ground.settings;
    const islandSeed = this.ground.settings.laneIslands ? this.seed : null;
    // The sampler keeps every image `spacing` from the rest, so none merges.
    const { points, imageOfNew } = symmetricCopies(base, symmetry);
    const pairs = placedLanes({
      points,
      base: base.length,
      mode,
      density,
      spacing,
      ground: this.ground.placement,
      imageOfNew,
      islandSeed,
    });
    const result: StrokeResult = { kind: "paint", points, pairs };
    this.painted = { base: base.length, result };
    return result;
  }
}

class EraseStroke implements Strategy {
  private readonly doomed = new Set<number>();
  private readonly kept = new Set<number>();

  constructor(private readonly ground: StrokeGround) {}

  add(stamps: readonly Pt[]): void {
    const { r, swept: ground, settings } = this.ground;
    const swept = sweptSystems(this.ground.images(stamps), r, ground.grid, {
      includeSpecials: settings.eraseSpecials,
    });
    for (const id of swept.doomed) this.doomed.add(id);
    for (const id of swept.kept) this.kept.add(id);
  }

  result(): StrokeResult {
    return { kind: "erase", doomed: sorted(this.doomed), kept: sorted(this.kept) };
  }
}

class ConnectStroke implements Strategy {
  private readonly swept = new Set<number>();
  private connected: { swept: number; result: StrokeResult } | null = null;

  constructor(
    private readonly ground: StrokeGround,
    private readonly seed: number,
  ) {}

  add(stamps: readonly Pt[]): void {
    this.ground.sweepInto(this.swept, stamps);
  }

  /** The mesh over the swept systems, less pairs already linked or kept apart; redone only when the sweep grows. */
  result(): StrokeResult {
    if (this.connected?.swept === this.swept.size) return this.connected.result;
    const ground = this.ground;
    const { systems, placement } = ground;
    const swept = sorted(this.swept);
    const points = swept.flatMap((id): MeshPoint[] => {
      const s = systems.get(id);
      return s ? [{ id, x: s.x, y: s.y }] : [];
    });
    // As a paint stroke caps lanes at three spacings, with the swept systems' own spacing.
    const maxLength = LANE_REACH * medianNearest(points);
    const prevented = (a: number, b: number) => !!systems.get(a)?.prevented.includes(b);
    const apart = (a: number, b: number) =>
      prevented(a, b) || !!systems.get(a)?.lanes.some((l) => l.to === b);
    const existing = placement.lanesNear(points, maxLength);
    const keep = (a: number, b: number) => !apart(a, b) && !apart(b, a);
    const { laneDensity: density, laneIslands } = ground.settings;
    // Islands grow over the lanes already there too, so a stroke over linked systems adds few.
    const meshed = laneIslands
      ? meshWithin(points, {
          density,
          maxLength,
          existing,
          keep: (a, b) => !prevented(a, b) && !prevented(b, a),
          islandSeed: this.seed,
        }).filter(([a, b]) => keep(a, b))
      : meshWithin(points, { density, maxLength, existing, keep });
    const pairs = placement.symmetric
      ? placement.symmetricLanes(
          meshed,
          () => null,
          (id) => systems.get(id)!,
          existing,
          keep,
        )
      : meshed;
    // Nothing to add at the chosen density: true only when the densest mesh would add one, so an
    // already-linked or crossing pair still reads as a plain zero.
    const sparse =
      meshed.length === 0 &&
      points.length >= 2 &&
      meshWithin(points, { density: 1, maxLength, existing, keep }).length > 0;
    const result: StrokeResult = { kind: "connect", swept, pairs, sparse };
    this.connected = { swept: this.swept.size, result };
    return result;
  }
}

class CutStroke implements Strategy {
  private readonly cut = new PairSet();

  constructor(private readonly ground: StrokeGround) {}

  add(stamps: readonly Pt[]): void {
    const all = this.ground.images(stamps);
    const r = this.ground.r;
    for (const [a, b] of sweptLanes(all, r, this.ground.sweptLanesNear(all, r))) {
      this.cut.add(a, b);
    }
  }

  result(): StrokeResult {
    return { kind: "cut", lanes: this.cut.sorted() };
  }
}

class HeightStroke implements Strategy {
  private readonly sculpt: HeightSculpt;

  constructor(private readonly ground: StrokeGround) {
    const { settings, r, systems, grid } = ground;
    this.sculpt = new HeightSculpt(settings.height, r, systems, grid);
  }

  add(stamps: readonly Pt[]): void {
    this.sculpt.add(this.ground.images(stamps));
  }

  result(): StrokeResult {
    const sculpt = this.sculpt;
    return {
      kind: "height",
      heights: sculpt.heights(),
      over: (systems) => sculpt.heights(systems),
    };
  }
}

class SpreadStroke implements Strategy {
  private readonly sculpt: SpreadSculpt;

  constructor(private readonly ground: StrokeGround) {
    const { settings, r, systems, grid } = ground;
    this.sculpt = new SpreadSculpt(settings.spread, r, systems, grid, settings.symmetry);
  }

  /** One pass per stamp, over the stamp and its images, sharing `amount` between them. */
  add(stamps: readonly Pt[], amount: number): void {
    for (const stamp of stamps) {
      this.sculpt.add(this.ground.images([stamp]), amount / stamps.length);
    }
  }

  result(): StrokeResult {
    const { gather } = this.ground.settings.spread;
    return { kind: "move", moves: this.sculpt.moves(), over: this.sculpt.over, gather };
  }
}

class FlagStroke implements Strategy {
  private readonly swept = new Set<number>();

  constructor(private readonly ground: StrokeGround) {}

  add(stamps: readonly Pt[]): void {
    this.ground.sweepInto(this.swept, stamps);
  }

  result(): StrokeResult {
    const brush = this.ground.settings.flag;
    const swept = sorted(this.swept);
    const systems =
      brush.name === null ? [] : flagChanges(swept, this.ground.systems, brush.name, brush.remove);
    return { kind: "flag", brush, swept, systems };
  }
}

const STRATEGIES: Record<StrokeKind, (ground: StrokeGround, seed: number) => Strategy> = {
  paint: (ground, seed) => new PaintStroke(ground, seed),
  erase: (ground) => new EraseStroke(ground),
  connect: (ground, seed) => new ConnectStroke(ground, seed),
  cut: (ground) => new CutStroke(ground),
  height: (ground) => new HeightStroke(ground),
  spread: (ground) => new SpreadStroke(ground),
  flag: (ground) => new FlagStroke(ground),
};

/**
 * One stroke of a brush over a galaxy fixed at its start. Stamps arrive as the pointer moves;
 * what they do depends only on the settings, the seed and the stamp sequence, so the preview
 * drawn from `result` is exactly what the release commits.
 */
export class BrushStroke {
  readonly r: number;
  private readonly strategy: Strategy;

  constructor(
    settings: BrushSettings,
    systems: ReadonlyMap<number, SystemNode>,
    grid: SpatialGrid,
    seed: number,
    swept: SweptGround,
  ) {
    const ground = new StrokeGround(settings, systems, grid, swept);
    this.r = ground.r;
    const kind = BRUSH_TOOLS[settings.tool].stroke(settings.eraseTarget);
    this.strategy = STRATEGIES[kind](ground, seed);
  }

  /** `amount`: how many frames the stamps stand for together, for a stroke that works while held. */
  add(stamps: readonly Pt[], amount = 1): void {
    this.strategy.add(stamps, amount);
  }

  /** What the stroke does so far. */
  result(): StrokeResult {
    return this.strategy.result();
  }
}

/** The count the cursor carries while a stroke is held. */
export function strokeLabel(result: StrokeResult): string {
  switch (result.kind) {
    case "paint":
      return t("tools.stroke.paint", {
        systems: msg("counts.system", { n: result.points.length }),
        lanes: msg("counts.lane", { n: result.pairs.length }),
      });
    case "erase": {
      const systems = msg("counts.system", { n: result.doomed.length });
      return result.kept.length === 0
        ? t("tools.stroke.erase", { systems })
        : t("tools.stroke.erase_kept", { systems, kept: result.kept.length });
    }
    case "cut":
      return t("tools.stroke.cut", { lanes: msg("counts.lane", { n: result.lanes.length }) });
    case "connect":
      return result.sparse
        ? t("tools.stroke.connect_sparse")
        : t("tools.stroke.connect", { lanes: msg("counts.lane", { n: result.pairs.length }) });
    case "height":
      return t("tools.stroke.height", {
        systems: msg("counts.system", { n: result.heights.size }),
      });
    case "move":
      return t(result.gather ? "tools.stroke.gather" : "tools.stroke.spread", {
        systems: msg("counts.system", { n: result.moves.length }),
      });
    case "flag":
      return t(result.brush.remove ? "tools.stroke.flag_remove" : "tools.stroke.flag_add", {
        systems: msg("counts.system", { n: result.systems.length }),
      });
  }
}

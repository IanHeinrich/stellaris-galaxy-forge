/**
 * The graphs of how the empires stand with each other: one in the middle with the others round it,
 * the better the relations the closer, or all of them in a circle.
 */
import type { PairView } from "../../generated/PairView";
import type { RelationsBand } from "../../generated/RelationsBand";
import type { Standings } from "../../generated/Standings";
import {
  BANDS,
  gridGroups,
  pairBetween,
  tiesOf,
  type GridGroup,
  type GridTie,
  type Pairs,
} from "./standings";

/** What ties two empires, whichever of them it is read from. */
export type TieKind = Exclude<GridTie, "subject">;
export const TIE_KINDS: readonly TieKind[] = ["war", "overlord", "ally", "pact", "truce"];

const kindOf = (tie: GridTie): TieKind => (tie === "subject" ? "overlord" : tie);

/** What the graphs show, by what the player has ticked. */
export interface GraphShown {
  bands: Readonly<Record<RelationsBand, boolean>>;
  ties: Readonly<Record<TieKind, boolean>>;
  fallen: boolean;
}

/** The part of what is between two empires that is shown: a level of relations, a tie, or both. */
export interface Link {
  band: RelationsBand | null;
  tie: GridTie | null;
}

/** What to draw between the two; null for nothing. */
export function linkOf(pair: PairView, { bands, ties }: GraphShown): Link | null {
  const band = pair.relations !== undefined && bands[pair.relations] ? pair.relations : null;
  const tie = tiesOf(pair).find((each) => ties[kindOf(each)]) ?? null;
  return band === null && tie === null ? null : { band, tie };
}

/** The groups of the grid without the empires left out, and without the groups that empties. */
export function graphGroups(standings: Standings, { fallen }: GraphShown): GridGroup[] {
  const kinds = new Map(standings.empires.map((each) => [each.country, each.kind]));
  return gridGroups(standings)
    .map(({ bloc, countries }) => ({
      bloc,
      countries: countries.filter((id) => fallen || kinds.get(id) === "empire"),
    }))
    .filter(({ countries }) => countries.length > 0);
}

export type OrbitBands = Record<RelationsBand, readonly number[]>;

/**
 * The empires something is shown between and `country`, by how good their relations are, those of
 * one bloc together.
 */
export function orbitBands(
  standings: Standings,
  pairs: Pairs,
  country: number,
  shown: GraphShown,
): OrbitBands {
  const held: Record<RelationsBand, number[]> = {
    excellent: [],
    positive: [],
    neutral: [],
    tense: [],
    terrible: [],
  };
  for (const other of graphGroups(standings, shown).flatMap((group) => group.countries)) {
    const pair = pairBetween(pairs, country, other);
    if (pair?.relations === undefined || linkOf(pair, shown) === null) continue;
    held[pair.relations].push(other);
  }
  return held;
}

/** Half the room an empire's symbol and name take, in pixels. */
const HALF_WIDTH = 50;
const HALF_HEIGHT = 31;
/** Half the room the empire in the middle is left, in pixels. */
const MIDDLE = { x: 70, y: 32 };
/** How thick the band of a level nobody has is, against one row of empires. */
const EMPTY = 0.2;
/** How many ways round a row is tried, for the one that keeps its names clear of the others. */
const TURNS = 48;

/** The outline of a level's band: an ellipse round the middle. */
export interface OrbitRing {
  band: RelationsBand;
  rx: number;
  ry: number;
}

export interface OrbitSpot {
  country: number;
  band: RelationsBand;
  /** From the middle, in pixels. */
  x: number;
  y: number;
}

export interface Orbits {
  /** From the best level to the worst, so from the smallest to the largest. */
  rings: readonly OrbitRing[];
  spots: readonly OrbitSpot[];
}

type Point = readonly [x: number, y: number];
const MID: Point = [0, 0];

/** How far apart two empires are; under 1 their symbols or names run into each other. */
const apart = ([ax, ay]: Point, [bx, by]: Point) =>
  Math.max(Math.abs(ax - bx) / (2 * HALF_WIDTH), Math.abs(ay - by) / (2 * HALF_HEIGHT));

/** How much more it counts that names are clear of each other than of the lines. */
const CLEAR = 4;

/** How far an empire has to stay from another's line to the middle, in pixels. */
const LINE_ROOM = 34;

/** How far the nearer of two empires is from the line of the farther, as a part of the room it needs. */
function offLine(a: Point, b: Point): number {
  const [near, far] = Math.hypot(...a) < Math.hypot(...b) ? [a, b] : [b, a];
  if (near[0] * far[0] + near[1] * far[1] <= 0) return 1;
  const across = Math.abs(near[0] * far[1] - near[1] * far[0]) / Math.hypot(...far);
  return Math.min(across / LINE_ROOM, 1);
}

/** The points each of `parts` of the way round an ellipse, by its length and from its top. */
function along(rx: number, ry: number, parts: readonly number[]): Point[] {
  const steps = 180;
  const lengths = [0];
  const at = (step: number): Point => {
    const angle = (step / steps) * 2 * Math.PI - Math.PI / 2;
    return [rx * Math.cos(angle), ry * Math.sin(angle)];
  };
  for (let step = 1; step <= steps; step++) {
    const [ax, ay] = at(step - 1);
    const [bx, by] = at(step);
    lengths.push(lengths[step - 1] + Math.hypot(bx - ax, by - ay));
  }
  return parts.map((part) => {
    const wanted = (((part % 1) + 1) % 1) * lengths[steps];
    const step = Math.max(
      1,
      lengths.findIndex((length) => length >= wanted),
    );
    const over = (wanted - lengths[step - 1]) / (lengths[step] - lengths[step - 1]);
    return at(step - 1 + over);
  });
}

/** How many empires fit in a row of these radii. */
const roomIn = (rx: number, ry: number) =>
  Math.max(1, Math.floor((Math.PI * (rx + ry)) / (2 * HALF_WIDTH + 10)));

/** `countries` over `rooms`, each row taking its share of them by its room, in their order. */
function shared(countries: readonly number[], rooms: readonly number[]): number[][] {
  const total = rooms.reduce((sum, room) => sum + room, 0);
  let before = 0;
  return rooms.map((room) => {
    const from = Math.round((before / total) * countries.length);
    before += room;
    return countries.slice(from, Math.round((before / total) * countries.length));
  });
}

/** The orbits over `width` by `height`. A level of many empires takes more rows, and one of none a sliver. */
export function orbitsOf(bands: OrbitBands, width: number, height: number): Orbits {
  const outX = Math.max(width / 2, 2 * HALF_WIDTH);
  const outY = Math.max(height / 2, 2 * HALF_HEIGHT);
  const rows: Record<RelationsBand, number> = {
    excellent: 1,
    positive: 1,
    neutral: 1,
    tense: 1,
    terrible: 1,
  };
  const weight = (band: RelationsBand) => (bands[band].length === 0 ? EMPTY : rows[band]);
  /** The radii `part` of the way from the empire in the middle to the edge. */
  const at = (part: number) => ({
    rx: MIDDLE.x + part * (outX - MIDDLE.x),
    ry: MIDDLE.y + part * (outY - MIDDLE.y),
  });
  const radii = () => {
    const unit = 1 / BANDS.reduce((sum, band) => sum + weight(band), 0);
    let from = 0;
    return BANDS.map((band) => {
      const inner = from;
      from += weight(band) * unit;
      const middles = Array.from({ length: rows[band] }, (_, row) =>
        at(inner + (row + 0.5) * unit),
      );
      return {
        band,
        outer: at(from),
        middles,
        rooms: middles.map(({ rx, ry }) => roomIn(rx, ry)),
      };
    });
  };
  let laid = radii();
  // Each row added takes room from the others, so this stops well before it would go round.
  for (let more = 0; more < 6; more++) {
    const full = laid.find(
      ({ band, rooms }) => bands[band].length > rooms.reduce((sum, room) => sum + room, 0),
    );
    if (full === undefined) break;
    rows[full.band]++;
    laid = radii();
  }

  const placed: Point[] = [MID];
  const spots: OrbitSpot[] = [];
  for (const { band, middles, rooms } of laid) {
    shared(bands[band], rooms).forEach((countries, row) => {
      if (countries.length === 0) return;
      const { rx, ry } = middles[row];
      let best: Point[] = [];
      let clearest = -1;
      for (let turn = 0; turn < TURNS && clearest < CLEAR + 1; turn++) {
        const points = along(
          rx,
          ry,
          countries.map((_, i) => (i + turn / TURNS) / countries.length),
        );
        const others = points.flatMap((point, i) =>
          [...placed, ...points.slice(0, i)].map((other) => [point, other] as const),
        );
        // Names on top of each other are worse than a line behind one.
        const clear =
          CLEAR * Math.min(1, ...others.map(([a, b]) => apart(a, b))) +
          Math.min(1, ...others.filter(([, b]) => b !== MID).map(([a, b]) => offLine(a, b)));
        if (clear > clearest) [best, clearest] = [points, clear];
      }
      placed.push(...best);
      best.forEach(([x, y], i) => spots.push({ country: countries[i], band, x, y }));
    });
  }
  return {
    rings: laid.map(({ band, outer }) => ({ band, ...outer })),
    spots,
  };
}

/** An empire on the circle, and where its lines start, inside the arcs of the blocs. */
export interface CircleSpot {
  country: number;
  x: number;
  y: number;
  from: Point;
}

/** The stretch of the circle a bloc takes, as points along it. */
export interface CircleArc {
  group: GridGroup;
  points: readonly Point[];
}

export interface Circle {
  spots: readonly CircleSpot[];
  arcs: readonly CircleArc[];
  /** Whether the names have room beside each other. */
  roomy: boolean;
}

/** How far inside the empires the arcs are, and the lines inside those. */
const ARC_IN = { x: 62, y: 46 };
const LINE_IN = 6;
/** How much of an empire's share of the circle is left open after each bloc. */
const GAP = 0.6;
/** How far apart the empires of the circle have to be for their names: most are short of the full width. */
const NAMES_APART = 0.8;

/** Every empire of `groups` round a circle that fills `width` by `height`, those of a bloc together. */
export function circleOf(groups: readonly GridGroup[], width: number, height: number): Circle {
  const rx = Math.max(width / 2 - HALF_WIDTH, 2 * HALF_WIDTH);
  const ry = Math.max(height / 2 - HALF_HEIGHT - 4, 2 * HALF_HEIGHT);
  const arcX = rx - ARC_IN.x;
  const arcY = ry - ARC_IN.y;
  const inward = ([x, y]: Point, by: number): Point => [
    (x / rx) * (arcX - by),
    (y / ry) * (arcY - by),
  ];
  const count = groups.reduce((sum, { countries }) => sum + countries.length, 0);
  const share = 1 / (count + GAP * groups.length);
  const spots: CircleSpot[] = [];
  const arcs: CircleArc[] = [];
  let before = 0;
  for (const group of groups) {
    const { countries } = group;
    const start = before;
    along(
      rx,
      ry,
      countries.map((_, i) => (start + i + 0.5) * share),
    ).forEach((point, i) => {
      const [x, y] = point;
      spots.push({ country: countries[i], x, y, from: inward(point, LINE_IN) });
    });
    const bends = 8 * countries.length;
    const parts = Array.from(
      { length: bends + 1 },
      (_, i) => (start + 0.1 + (i / bends) * (countries.length - 0.2)) * share,
    );
    arcs.push({ group, points: along(rx, ry, parts).map((point) => inward(point, 0)) });
    before += countries.length + GAP;
  }
  const roomy = spots.every(({ x, y }, i) => {
    const { x: nextX, y: nextY } = spots[(i + 1) % spots.length];
    return spots.length === 1 || apart([x, y], [nextX, nextY]) >= NAMES_APART;
  });
  return { spots, arcs, roomy };
}

import type { SystemNode } from "../../generated/SystemNode";
import type { OwnerEntry } from "../../lib/empires/ownership";
import { distance, type OwnerColors } from "../../lib/visual/ownerColors";
import type { Pt } from "../../lib/geometry/pt";
import { SampleGalaxy, type GalaxySample } from "./SampleGalaxy";
import { keptMount } from "./stillRenderer";

/** The empire whose border is shown, as the map's owner table describes it. */
export type SampleEmpire = Pick<OwnerEntry, "label" | "colors" | "country">;

/** The owners of the made-up galaxy, by ids that mean nothing outside it. */
const EMPIRE = 1;
const NEIGHBOUR = 2;
/** An amber and a blue, of which one is far from any border the empire can have. */
const NEIGHBOUR_COLORS: readonly [OwnerColors, OwnerColors] = [
  { outline: 0xd08a2a, fill: 0x7d5a2c },
  { outline: 0x3a6ad0, fill: 0x2f4a86 },
];

/** Each system of the made-up galaxy: where it is and whose. */
const PLACES: readonly (Pt & { owner: number | null })[] = [
  { x: 2, y: 3, owner: EMPIRE },
  { x: 26, y: 12, owner: EMPIRE },
  { x: 18, y: -17, owner: EMPIRE },
  { x: -8, y: -21, owner: EMPIRE },
  { x: -24, y: -4, owner: EMPIRE },
  { x: -15, y: 20, owner: EMPIRE },
  { x: 9, y: 27, owner: EMPIRE },
  { x: -47, y: 8, owner: NEIGHBOUR },
  { x: -52, y: -18, owner: NEIGHBOUR },
  { x: -66, y: 24, owner: NEIGHBOUR },
  { x: 52, y: -12, owner: EMPIRE },
  { x: 47, y: 18, owner: EMPIRE },
  { x: 73, y: -36, owner: null },
  { x: 70, y: 44, owner: null },
];
/** The lanes between them, by their places in `PLACES`. */
const LANES: readonly (readonly [number, number])[] = [
  [0, 1],
  [0, 3],
  [0, 5],
  [1, 2],
  [2, 3],
  [3, 4],
  [4, 5],
  [5, 6],
  [6, 1],
  [4, 7],
  [7, 8],
  [7, 9],
  [2, 10],
  [10, 11],
  [11, 1],
  [10, 12],
  [11, 13],
];

/** Close to where the two empires meet, and far enough out for the whole empire with a long name. */
const VIEWS = {
  near: { centre: { x: -35, y: 2 }, scale: 5 },
  far: { centre: { x: 15, y: 3 }, scale: 1.35, across: 140 },
} as const satisfies Record<string, Pick<GalaxySample, "centre" | "scale" | "across">>;
export type BorderView = keyof typeof VIEWS;

const SYSTEMS = PLACES.map(({ x, y, owner }, id): SystemNode => ({
  id,
  name: { key: "", literal: true, variables: [] },
  x,
  y,
  star_class: "",
  lanes: LANES.flatMap(([a, b]) => (a === id ? [b] : b === id ? [a] : [])).map((to) => ({
    to,
    length: 0,
    bridge: false,
    stale: false,
  })),
  nebula: null,
  bypass_ids: [],
  planet_count: 0,
  initializer: "",
  marauder: null,
  spawn_weight: null,
  spawn_modifiers: [],
  spawn_script: null,
  spawn_design: null,
  fe_zone: null,
  wormhole_pair: null,
  fe_link: { custom: false, id: null, to: [] },
  prevented: [],
  position_range: false,
  flags: [],
  owner,
  added: false,
}));
const OWNERS: ReadonlyMap<number, number> = new Map(
  PLACES.flatMap(({ owner }, id) => (owner === null ? [] : [[id, owner] as const])),
);
/** The neighbour of an empire whose border is `outline`, in the colours that stand out from it. */
function neighbourOf({ outline }: OwnerColors): OwnerEntry {
  const [amber, blue] = NEIGHBOUR_COLORS;
  const colors = distance(blue.outline, outline) > distance(amber.outline, outline) ? blue : amber;
  return { id: NEIGHBOUR, label: "", kind: "country", colors };
}

/** `empire`'s territory beside a neighbour's in a small made-up galaxy, seen from `view`. */
export function borderSample(empire: SampleEmpire, view: BorderView): GalaxySample {
  return {
    systems: SYSTEMS,
    named: new Set(),
    planned: [],
    layers: ["owners", "lanes", "systems"],
    over: {
      owners: OWNERS,
      table: new Map([
        [EMPIRE, { ...empire, id: EMPIRE, kind: "country" }],
        [NEIGHBOUR, neighbourOf(empire.colors)],
      ]),
      starTints: false,
    },
    ...VIEWS[view],
  };
}

const mount = () => keptMount((renderer) => new SampleGalaxy(renderer));
/** What draws each view. Both stay up at once, so each has layers of its own. */
export const BORDER_STILLS = { near: mount(), far: mount() } satisfies Record<BorderView, unknown>;

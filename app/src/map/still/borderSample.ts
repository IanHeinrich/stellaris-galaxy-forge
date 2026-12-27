import type { SystemNode } from "../../generated/SystemNode";
import type { OwnerEntry } from "../../lib/empires/ownership";
import type { OwnerColors } from "../../lib/visual/ownerColors";
import type { Pt } from "../../lib/geometry/pt";
import { SampleGalaxy, type GalaxySample } from "./SampleGalaxy";
import { keptMount } from "./stillRenderer";

/** The empire whose border is shown, as the map's owner table describes it. */
export type SampleEmpire = Pick<OwnerEntry, "label" | "colors" | "country">;

/** The owners of the made-up galaxy, by ids that mean nothing outside it. */
const EMPIRE = 1;
const NEIGHBOUR = 2;
/** A grey that stands beside any colours the empire can have. */
const NEIGHBOUR_COLORS: OwnerColors = { outline: 0x8a8f98, fill: 0x6b7079 };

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
  { x: 58, y: -28, owner: null },
  { x: 50, y: 48, owner: null },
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
  [1, 11],
];

/** Close to where the two empires meet, and far enough out for the whole empire and its name. */
const VIEWS = {
  near: { centre: { x: -35, y: 2 }, scale: 5 },
  far: { centre: { x: -4, y: 3 }, scale: 1.15 },
} as const satisfies Record<string, Pick<GalaxySample, "centre" | "scale">>;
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
const NEIGHBOUR_ENTRY: OwnerEntry = {
  id: NEIGHBOUR,
  label: "",
  kind: "country",
  colors: NEIGHBOUR_COLORS,
};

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
        [NEIGHBOUR, NEIGHBOUR_ENTRY],
      ]),
      starTints: false,
    },
    ...VIEWS[view],
  };
}

const mount = () => keptMount((renderer) => new SampleGalaxy(renderer));
/** What draws each view. Both stay up at once, so each has layers of its own. */
export const BORDER_STILLS = { near: mount(), far: mount() } satisfies Record<BorderView, unknown>;

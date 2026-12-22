import type { Capabilities } from "../../generated/Capabilities";
import type { CapabilityFlag } from "../capabilities";
import type { DocumentKind } from "../../generated/DocumentKind";
import type { SpecialKind } from "../../generated/SpecialKind";
import { DOCUMENT_KINDS } from "../documentKinds";
import type { MessageKey } from "../i18n";

export const LAYER_IDS = [
  "nebulae",
  "lanes",
  "owners",
  "bypasses",
  "systems",
  "classes",
  "heights",
  "issues",
  "labels",
  "initializers",
  "spawns",
  "feZones",
  "marauders",
  "mapBorder",
  "lCluster",
  "details",
  "orbitRadii",
  "megastructures",
  "colonies",
  "claims",
  "day_one_bypasses",
  "special",
  "precursors",
  "precursorRings",
  "waylines",
  "watchlist",
  "highlights",
] as const;
export type LayerId = (typeof LAYER_IDS)[number];

/**
 * Every layer the map draws: the switched ones, and those no menu switches. The extra ids must be
 * exactly the registry entries marked `switched: false`.
 */
export type MapLayerId = LayerId | "outcomes" | "territoryMarks";

/**
 * The layers the system scene draws, each switched there apart from the galaxy, with what the
 * scene starts with. `sceneOnly` marks one the galaxy map does not draw, and `needs` the
 * capability without which the scene draws nothing for it.
 */
const SCENE_LAYERS = [
  { id: "labels", on: true },
  { id: "details", on: true },
  { id: "nebulae", on: true },
  { id: "bypasses", on: true, needs: "bypasses" },
  { id: "orbitRadii", on: false, sceneOnly: true },
  { id: "megastructures", on: true, sceneOnly: true, needs: "structures" },
] as const satisfies readonly {
  id: LayerId;
  on: boolean;
  sceneOnly?: true;
  needs?: CapabilityFlag;
}[];

type SceneLayer = (typeof SCENE_LAYERS)[number];
export type SceneLayerId = SceneLayer["id"];
export const SCENE_LAYER_IDS: readonly SceneLayerId[] = SCENE_LAYERS.map((layer) => layer.id);

export function isSceneLayer(id: LayerId): id is SceneLayerId {
  return (SCENE_LAYER_IDS as readonly LayerId[]).includes(id);
}

/** Whether the system scene draws anything for switch `id` in a document with `capabilities`. */
export function sceneDraws(id: SceneLayerId, capabilities: Capabilities): boolean {
  const layer: SceneLayer | undefined = SCENE_LAYERS.find((one) => one.id === id);
  return layer === undefined || !("needs" in layer) || capabilities[layer.needs];
}

/** The layers only the system scene draws; the galaxy's menus list them as switches of their own. */
export const SCENE_ONLY_IDS: readonly LayerId[] = SCENE_LAYERS.filter(
  (layer) => "sceneOnly" in layer,
).map((layer) => layer.id);

/** The layers the galaxy map switches: every layer but the ones only the system scene draws. */
export type GalaxyLayerId = Exclude<LayerId, Extract<SceneLayer, { sceneOnly: true }>["id"]>;
export type GalaxyLayers = Record<GalaxyLayerId, boolean>;

export function isGalaxyLayer(id: LayerId): id is GalaxyLayerId {
  return !SCENE_ONLY_IDS.includes(id);
}

/**
 * What the system scene starts with: names, resources, clouds, wormholes, megastructures and
 * starbases drawn, radii not.
 */
export const DEFAULT_SCENE_LAYERS = Object.fromEntries(
  SCENE_LAYERS.map((layer) => [layer.id, layer.on]),
) as Record<SceneLayerId, boolean>;

export const GALAXY_LAYER_IDS: readonly GalaxyLayerId[] = LAYER_IDS.filter(isGalaxyLayer);

/** The layers with their own icon toggle in the top bar. */
export const PRIMARY_LAYERS: readonly LayerId[] = [
  "lanes",
  "systems",
  "labels",
  "spawns",
  "details",
  "owners",
  "bypasses",
  "nebulae",
  "orbitRadii",
  "megastructures",
];

/** The point-of-interest kinds with their own icon toggle in the top bar. */
export const PRIMARY_KINDS: readonly SpecialKind[] = ["leviathan", "enclave"];

/** What the number keys 1–9 toggle, in order; the spawn points have none left to take. */
export const LAYER_KEYS: readonly GalaxyLayerId[] = [
  "lanes",
  "systems",
  "labels",
  "details",
  "owners",
  "bypasses",
  "special",
  "nebulae",
  "issues",
];

/** The Layers menu, in its groups. */
export const LAYER_GROUPS: ReadonlyArray<{ label: MessageKey; layers: readonly LayerId[] }> = [
  {
    label: "edits.layers.group_map",
    layers: [
      "lanes",
      "systems",
      "classes",
      "labels",
      "details",
      "orbitRadii",
      "megastructures",
      "colonies",
      "heights",
    ],
  },
  {
    label: "edits.layers.group_overlays",
    layers: [
      "owners",
      "claims",
      "day_one_bypasses",
      "bypasses",
      "waylines",
      "special",
      "precursors",
      "watchlist",
      "initializers",
      "spawns",
      "feZones",
      "marauders",
      "nebulae",
      "mapBorder",
      "lCluster",
    ],
  },
  { label: "edits.layers.group_editing", layers: ["issues"] },
];

/** What the layers panel calls each layer, in the game's own words. */
export const LAYER_LABELS: Record<LayerId, MessageKey> = {
  nebulae: "edits.layers.nebulae",
  lanes: "edits.layers.lanes",
  owners: "edits.layers.owners",
  bypasses: "edits.layers.bypasses",
  waylines: "edits.layers.waylines",
  systems: "edits.layers.systems",
  classes: "edits.layers.classes",
  heights: "edits.layers.heights",
  special: "edits.layers.special",
  precursors: "edits.layers.precursors",
  precursorRings: "edits.layers.precursorRings",
  initializers: "edits.layers.initializers",
  spawns: "edits.layers.spawns",
  feZones: "edits.layers.feZones",
  marauders: "edits.layers.marauders",
  mapBorder: "edits.layers.mapBorder",
  lCluster: "edits.layers.lCluster",
  issues: "edits.layers.issues",
  labels: "edits.layers.labels",
  details: "edits.layers.details",
  orbitRadii: "edits.layers.orbitRadii",
  megastructures: "edits.layers.megastructures",
  colonies: "edits.layers.colonies",
  claims: "edits.layers.claims",
  day_one_bypasses: "edits.layers.day_one_bypasses",
  watchlist: "edits.layers.watchlist",
  highlights: "edits.layers.highlights",
};

/**
 * The layers without a number key of their own, each on the key of a layer that is not shown
 * where it is.
 */
export const BORROWED_KEYS: Readonly<Partial<Record<LayerId, LayerId>>> = {
  orbitRadii: "systems",
  megastructures: "special",
};

/** What is on when the app starts: what a scenario opens with. */
export const DEFAULT_LAYERS: GalaxyLayers = DOCUMENT_KINDS.scenario.layers;

/** What a document of `kind` opens with, under whatever the user has since set by hand. */
export function defaultLayers(kind: DocumentKind): GalaxyLayers {
  return { ...DOCUMENT_KINDS[kind].layers };
}

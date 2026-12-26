import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../api/gamedata", () => import("../../test/textures"));

import { Texture, type Container, type Renderer } from "pixi.js";
import { empireFlagKey } from "../../lib/details/fleets";
import { SCENARIO_CAPABILITIES } from "../../lib/capabilities";
import { ready } from "../../lib/read";
import { clearTextures } from "../../lib/visual/textures";
import { useDetailsStore } from "../../store/detailsStore";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useMapChromeStore } from "../../store/mapChromeStore";
import {
  byId,
  countryNode,
  fleetSummary,
  megastructureSummary,
  offCentreMainStar,
  placedNode,
  planetClassView,
  rowOrigin,
  saveBody,
  shipSizeView,
  starbaseSummary,
  systemDetails,
} from "../../test/builders";
import { recordingCanvas, stubWindowKeys } from "../../test/canvas";
import { flush } from "../../test/flush";
import { systemSpawn } from "../../test/spawn";
import { textureFetch } from "../../test/textures";
import { until } from "../../test/wait";
import { DERELICT, PLACEMENT, RELAY, STAR_CLASSES, STARPORT } from "./contextFixture";
import { dead, stubTextMeasurement, textured } from "./drawFixture";
import { EARTH, LUNA, MARS, SUN, SYSTEM, WORMHOLE } from "./fixture";
import { decodeAfresh, hazy, iconed, resetTextures } from "./layers/bodiesFixture";
import { SystemScene } from "./SystemScene";

stubTextMeasurement();

const renderer = {
  generateTexture: () => new Texture({ label: "baked" }),
} as unknown as Renderer;

const EMPIRE = countryNode({
  id: 9,
  colors: ["red", "black"],
  flag_icon: { category: "human", file: "flag_human_9.dds" },
  flag_background: { category: "backgrounds", file: "00_solid.dds" },
});
const HABITAT = planetClassView("pc_habitat", false, null, {
  flat_art: true,
  body_model: "orbital_habitat_01_entity",
});

/** A system with one of each thing the scene draws from the game's own pictures. */
const EVERYTHING = systemDetails({
  id: SYSTEM,
  inner_radius: 400,
  planets: [
    { ...SUN, star_class: "sc_g" },
    { ...EARTH, colonised: true, capital: true, owner: EMPIRE.id, ring: true },
    LUNA,
    { ...MARS, deposits: [{ resource: "energy", amount: 13 }] },
    saveBody(6, HABITAT.key, [-150, 0], 150, 5, SUN),
  ],
  megastructures: [
    megastructureSummary({ id: 50, kind: RELAY.key, at: [200, 0] }),
    megastructureSummary({ id: 51, kind: "of_no_known_type", at: [-200, 0] }),
  ],
  starbase: starbaseSummary({ level: STARPORT.key }),
  fleets_present: [
    fleetSummary({ id: 20, at: [-60, 220], ship_sizes: [{ key: "corvette", count: 3 }] }),
  ],
  wormholes: [WORMHOLE],
});

/** The same for a scenario, whose system places an ambient object of its own. */
const PLACED = {
  ...offCentreMainStar({ id: SYSTEM }),
  with_game_data: true,
  spawn: systemSpawn({
    ambient_objects: [
      { kind: DERELICT.key, place: { place: "point", x: 60, y: 60 }, origin: rowOrigin(70) },
    ],
  }),
};

let scene: SystemScene | null = null;

beforeEach(() => {
  stubWindowKeys();
  resetTextures();
  decodeAfresh();
  textureFetch.mode = "views";
  textureFetch.model = (key) => (/^model:/.test(key) ? PLACEMENT : undefined);
  useGameDataStore.setState({
    status: "ready",
    starClasses: new Map(STAR_CLASSES),
    planetClasses: new Map(
      [
        planetClassView("pc_g_star"),
        { ...hazy("pc_continental"), icon_sprite: "GFX_continental" },
        iconed("pc_barren"),
        iconed("pc_arid"),
        HABITAT,
      ].map((view) => [view.key, view]),
    ),
    megastructureTypes: new Map([[RELAY.key, RELAY]]),
    starbaseLevels: new Map([[STARPORT.key, STARPORT]]),
    shipSizes: new Map([
      ["corvette", shipSizeView("corvette", { icon: "ship_size_military_1", role: "military" })],
    ]),
    ambientObjects: ready(new Map([[DERELICT.key, DERELICT]])),
  });
  const { sceneLayers } = useMapChromeStore.getState();
  useMapChromeStore.setState({
    sceneLayers: { ...sceneLayers, details: true, labels: true, nebulae: true, bypasses: true },
  });
});

afterEach(() => {
  scene?.dispose();
  scene = null;
  resetTextures();
  vi.unstubAllGlobals();
  useDetailsStore.getState().clear();
  useFileSessionStore.setState(useFileSessionStore.getInitialState());
  useGalaxyStore.setState(useGalaxyStore.getInitialState());
  useGameDataStore.setState(useGameDataStore.getInitialState());
  useMapChromeStore.setState(useMapChromeStore.getInitialState());
});

const shownIn = (item: Container): boolean =>
  item.visible && (item.parent === null || shownIn(item.parent));

/** The keys of the game's pictures `shown` has up, in order. */
const pictures = (shown: SystemScene): string[] =>
  textured(shown.root)
    .filter(shownIn)
    .map(({ texture }) => texture.label ?? "")
    .filter((key) => /:|^planet_ring$/.test(key))
    .sort();

/** Shows `SYSTEM` as the stores hold it, and waits for its pictures to stop landing. */
async function entered(): Promise<SystemScene> {
  scene = new SystemScene(renderer, recordingCanvas());
  scene.show(SYSTEM, 1);
  scene.cam.setViewport(800, 600);
  scene.activate();
  await settled(scene);
  return scene;
}

async function settled(shown: SystemScene): Promise<void> {
  let was = -1;
  await until(async () => {
    shown.tick();
    await flush();
    const now = pictures(shown).length;
    const same = now === was;
    was = now;
    expect(same && now > 0).toBe(true);
  });
}

describe("the system view while the game's pictures are dropped and read again", () => {
  it.each([
    [
      "a save's system",
      () => useDetailsStore.setState({ details: new Map([[SYSTEM, EVERYTHING]]) }),
      [
        "model:none:orbital_habitat_01_entity",
        "model:none:hyper_relay_entity",
        "model:none:starbase_starport_section_entity",
        "sprite:GFX_ship_size_military_1",
        "planet_ring",
        empireFlagKey(EMPIRE),
      ],
    ],
    [
      "a scenario's system",
      () => {
        useFileSessionStore.setState({ kind: "scenario", capabilities: SCENARIO_CAPABILITIES });
        useDetailsStore.setState({ details: new Map([[SYSTEM, PLACED]]) });
      },
      [DERELICT.portrait],
    ],
  ])("draws %s from no picture that is gone, and shows each again", async (_, fill, some) => {
    useGalaxyStore.setState({
      systems: byId({ ...placedNode(SYSTEM, 0, 0), star_class: "sc_g" }),
      countries: new Map([[EMPIRE.id, EMPIRE]]),
    });
    fill();
    const shown = await entered();
    const before = pictures(shown);
    expect(before).toEqual(expect.arrayContaining(some));

    clearTextures();
    expect(dead(shown.root)).toEqual([]);
    await flush();
    expect(dead(shown.root)).toEqual([]);
    shown.tick();
    expect(dead(shown.root)).toEqual([]);

    await settled(shown);
    expect(pictures(shown)).toEqual(before);
    expect(dead(shown.root)).toEqual([]);
  });
});

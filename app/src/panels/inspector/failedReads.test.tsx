import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

vi.mock("../useTextureUrl", () => ({
  useTextureUrl: () => undefined,
  useTextureFailed: () => false,
}));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import { bindStores } from "../../store/bindStores";
import { DETAILS_DEBOUNCE_MS } from "../../store/batching";
import { useDetailsStore } from "../../store/detailsStore";
import { runOp } from "../../store/editor/editorEdits";
import {
  editResult,
  entityView,
  fact,
  megastructureSummary,
  planetPage,
} from "../../store/fixture";
import {
  ambientObjectEntry,
  fleetEntry,
  megastructureEntry,
  useInspectorStore,
  wormholeEntry,
  type Entry,
  type InspectorTab,
} from "../../store/inspectorStore";
import { holdPage } from "../../store/pages/pageFixture";
import { usePageStore } from "../../store/pages/pageStore";
import { useSceneStore } from "../../store/sceneStore";
import { drawnBy, drawnButton } from "../../test/drawn";
import { shown } from "../../test/elements";
import { mockedIpc } from "../../test/ipc";
import { systemSpawn } from "../../test/spawn";
import { rowOrigin } from "../../test/builders";
import { PlanetView } from "./entity/bodies/PlanetView";
import { AmbientObjectView } from "./entity/megastructures/AmbientObjectView";
import { FleetView } from "./entity/megastructures/FleetView";
import { MegastructureView } from "./entity/megastructures/MegastructureView";
import { WormholeView } from "./entity/megastructures/WormholeView";
import { details, land, open, overview, planet, resetStores, SYSTEM } from "./inspectorFixture";
import { BodySelectionView } from "./selection/BodySelectionView";

bindStores();

const FLEET = 21;

afterEach(() => {
  vi.useRealTimers();
});

beforeEach(() => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  resetStores();
});

/** Draws `View` on `entry`, on top of its system. */
const draw = (View: (props: { entry: Entry }) => React.ReactNode, entry: Entry) => () => {
  useInspectorStore.setState({
    stack: [{ ref: { kind: "system", id: SYSTEM }, label: "Alpha Centauri" }, entry],
  });
  return renderToStaticMarkup(<View entry={entry} />);
};

/** The core knows the fleet is in `SYSTEM`, whose details would place it. */
function fleetPage(): string {
  const view = entityView("fleet", {
    addr: { kind: "fleet", id: FLEET },
    overview: [
      {
        ...fact("System", "Alpha Centauri"),
        link: { kind: "system", id: SYSTEM },
        path: ["movement_manager", "coordinate", "origin"],
      },
    ],
  });
  holdPage("view", { addr: view.addr, path: view.path }, view);
  return draw(FleetView, fleetEntry(FLEET, "Drake"))();
}

function bodySelection(): string {
  useSceneStore.setState({ bodySelection: { system: SYSTEM, ids: [1, 2] } });
  return draw(BodySelectionView, { ref: { kind: "bodies", system: SYSTEM }, label: "2" })();
}

it.each<[string, "save" | "scenario", InspectorTab, () => string, string]>([
  ["a save system's Overview", "save", "overview", overview, "Hyperlanes · 4"],
  ["a scenario system's Overview", "scenario", "overview", overview, "Hyperlanes · 4"],
  ["a system's Contents tab", "save", "contents", overview, "#1"],
  [
    "a wormhole's page",
    "save",
    "overview",
    draw(WormholeView, wormholeEntry(SYSTEM, 30, "Wormhole")),
    "Wormhole #30",
  ],
  [
    "an ambient object's page",
    "scenario",
    "overview",
    draw(AmbientObjectView, ambientObjectEntry(SYSTEM, 5, "Derelict")),
    "Derelict",
  ],
  ["a fleet's page", "save", "overview", fleetPage, "Drake #21"],
  [
    "a scenario body's page",
    "scenario",
    "overview",
    draw(PlanetView, { ref: { kind: "body", system: SYSTEM, id: 4 }, label: "Kepler" }),
    "Kepler",
  ],
  ["the fields of selected bodies", "save", "overview", bodySelection, "2 planets"],
])(
  "%s says its system's contents couldn't be read, and reads them again",
  async (_, kind, tab, page, stays) => {
    await open(kind);
    mockedIpc.getSystemDetails.mockRejectedValue(new Error("disk full"));
    useDetailsStore.getState().request([SYSTEM]);
    await vi.advanceTimersByTimeAsync(DETAILS_DEBOUNCE_MS);
    useInspectorStore.setState({ tab });

    const text = shown(drawnBy(page));
    expect(text).toMatch(/could not be read: .*disk full Try again/);
    expect(text).toContain(stays);

    drawnButton("Try again").onClick();
    expect(shown(page())).not.toContain("disk full");
    mockedIpc.getSystemDetails.mockResolvedValue([details()]);
    useDetailsStore.getState().request([SYSTEM]);
    await vi.advanceTimersByTimeAsync(DETAILS_DEBOUNCE_MS);
    expect(useDetailsStore.getState().details.has(SYSTEM)).toBe(true);
  },
);

const PLACED = {
  megastructures: [megastructureSummary({ id: 6, kind: "think_tank_3" })],
  spawn: systemSpawn({
    ambient_objects: [
      {
        kind: "derelict_ship_object",
        place: { place: "point", x: 50, y: 0 },
        origin: rowOrigin(5),
      },
    ],
  }),
  planets: [planet(4, "Kepler"), planet(1, "Alpha"), planet(2, "Beta")],
};
const KEPLER: Entry = { ref: { kind: "body", system: SYSTEM, id: 4 }, label: "Kepler" };
const RUIN = megastructureEntry(6, "Science Nexus");

it.each<[string, "save" | "scenario", () => string]>([
  ["a ruin's page", "scenario", draw(MegastructureView, RUIN)],
  ["a save megastructure's page", "save", draw(MegastructureView, RUIN)],
  [
    "an ambient object's page",
    "scenario",
    draw(AmbientObjectView, ambientObjectEntry(SYSTEM, 5, "Derelict")),
  ],
  ["a scenario body's page", "scenario", draw(PlanetView, KEPLER)],
  ["the fields of selected bodies", "save", bodySelection],
  ["a system's Overview", "save", overview],
])("%s says so too when its system couldn't be read again", async (_, kind, page) => {
  await open(kind);
  await land(details(PLACED));
  expect(shown(page())).not.toContain("could not be read");

  mockedIpc.getSystemDetails.mockRejectedValue(new Error("disk full"));
  useDetailsStore.getState().invalidate([SYSTEM]);
  useDetailsStore.getState().request([SYSTEM]);
  await vi.advanceTimersByTimeAsync(DETAILS_DEBOUNCE_MS);
  expect(shown(page())).toMatch(/could not be read: .*disk full Try again/);
});

it("a save body's page says so too when it couldn't be read again", async () => {
  await open("save");
  const page = draw(PlanetView, KEPLER);
  await land(details(PLACED));
  holdPage("planet", 4, planetPage({ id: 4 }));
  expect(shown(page())).not.toContain("could not be read");

  mockedIpc.getPlanetPage.mockRejectedValue(new Error("disk full"));
  mockedIpc.applyOp.mockResolvedValue(
    editResult({ touched_entities: [{ kind: "planet", id: 4 }] }),
  );
  await runOp({ type: "SetBodySize", body: 4, size: 12 });
  usePageStore.getState().request("planet", 4);
  await vi.advanceTimersByTimeAsync(0);
  expect(shown(page())).toMatch(/could not be read: .*disk full Try again/);
});

it("a save body's page says so when neither its system nor the body alone could be read again", async () => {
  await open("save");
  const page = draw(PlanetView, KEPLER);
  await land(details(PLACED));
  holdPage("planet", 4, planetPage({ id: 4 }));
  mockedIpc.getSystemDetails.mockRejectedValue(new Error("disk full"));
  mockedIpc.getUnlistedBody.mockRejectedValue(new Error("disk full"));
  useDetailsStore.getState().invalidate([SYSTEM]);
  useDetailsStore.getState().request([SYSTEM]);
  usePageStore.getState().request("unlisted", { id: 4, system: SYSTEM });
  await vi.advanceTimersByTimeAsync(DETAILS_DEBOUNCE_MS);
  expect(shown(page())).toMatch(/could not be read: .*disk full Try again/);
});

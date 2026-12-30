import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("zustand", () => import("../../test/zustandSnapshot"));
vi.mock("./GameDataPanel", () => ({ GameDataPanel: () => "[game data]" }));

import { bindStores } from "../../store/bindStores";
import { useDetailsStore } from "../../store/detailsStore";
import { OPEN_RESULT, name, planetSummary, systemDetails } from "../../store/fixture";
import { usePlanetMoveStore } from "../../store/bodies/planetMoveStore";
import { useMapPlacementStore } from "../../store/pickers/mapPlacementStore";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useSceneStore } from "../../store/sceneStore";
import { armSession, resetStores } from "../../store/storeFixture";
import { shown } from "../../test/elements";
import { mockedIpc } from "../../test/ipc";
import { openWith } from "../../test/session";
import { CutBar } from "./CutBar";
import { StatusBar } from "./StatusBar";
import { flush } from "../../test/flush";

bindStores();

const [SOL, EARTH, LUNA, VENUS] = [0, 12, 14, 15];
const placement = () => useMapPlacementStore.getState();
const moves = () => usePlanetMoveStore.getState();

beforeEach(async () => {
  resetStores();
  armSession();
  await openWith(OPEN_RESULT);
  const planets = [
    planetSummary({ id: EARTH, name: name("Earth"), name_key: "Earth" }),
    planetSummary({ id: LUNA, name: name("Luna"), name_key: "Luna", moon: true, parent: EARTH }),
    planetSummary({ id: VENUS, name: name("Venus"), name_key: "Venus" }),
  ];
  useDetailsStore.setState({ details: new Map([[SOL, systemDetails({ id: SOL, planets })]]) });
  mockedIpc.planetMoveTargets.mockImplementation(async (planets) => ({
    planets,
    refused: [],
    systems: [{ system: 1, warnings: [] }],
  }));
});

async function cut(...ids: number[]): Promise<void> {
  useSceneStore.getState().selectBody(SOL, ids[0]);
  for (const id of ids.slice(1)) useSceneStore.getState().toggleBody(SOL, id);
  await flush();
  moves().cutSelection();
}

describe("the cut bar", () => {
  it("says what is moving, from where, and how to paste or cancel", async () => {
    expect(renderToStaticMarkup(<CutBar />)).toBe("");
    mockedIpc.planetMoveTargets.mockResolvedValue({ planets: [EARTH], refused: [], systems: [] });
    await cut(EARTH, LUNA);
    expect(shown(renderToStaticMarkup(<CutBar />))).toBe(
      "Moving Earth from Sol · right-click a system to paste · Esc cancels",
    );
  });

  it("says a lone moon arrives as a planet", async () => {
    await cut(LUNA);
    expect(shown(renderToStaticMarkup(<CutBar />))).toContain("Moving Luna from Sol as a planet");
  });

  it("says what is copied and how to paste or clear it, and keeps it after a paste", async () => {
    mockedIpc.copyBodies.mockResolvedValue([{ class: "pc_arid" }, { class: "pc_desert" }] as never);
    useSceneStore.getState().selectBody(SOL, EARTH);
    useSceneStore.getState().toggleBody(SOL, VENUS);
    await moves().copySelection();
    expect(shown(renderToStaticMarkup(<CutBar />))).toBe(
      "2 planets copied · right-click a system to paste · Esc clears",
    );
    expect(renderToStaticMarkup(<StatusBar />)).toContain(
      '<span class="muted">Right-click a system to paste</span><span class="muted">2 planets copied</span>',
    );

    mockedIpc.copyBodies.mockResolvedValue([{ class: "pc_barren" }] as never);
    useSceneStore.getState().selectBody(SOL, LUNA);
    await moves().copySelection();
    expect(shown(renderToStaticMarkup(<CutBar />))).toContain("Luna copied as a planet");
    moves().clearClipboard();
    expect(renderToStaticMarkup(<CutBar />)).toBe("");
  });

  it("says how to place a planet that waits for a click, until the map shows something else", async () => {
    await cut(EARTH);
    useSceneStore.getState().enterSystem(SOL);
    const place = () => Promise.resolve(true);
    placement().wait({ system: SOL, name: () => "Barren", belt: null, place });
    const line = "Barren · click where it goes · Esc cancels";
    expect(shown(renderToStaticMarkup(<CutBar />))).toBe(line);
    expect(renderToStaticMarkup(<StatusBar />)).toContain(`<span class="muted">${line}</span>`);

    await placement().placeAt(0, 0);
    expect(shown(renderToStaticMarkup(<CutBar />))).toBe(
      "Barren · too close to the centre, click further out · Esc cancels",
    );
    expect(useFileSessionStore.getState().error).toBeNull();
    useSceneStore.getState().exitScene();
    expect(placement().waiting).toBeNull();
    expect(shown(renderToStaticMarkup(<CutBar />))).toContain("Moving Earth from Sol");
  });

  it("says a belt waits for a click by name", () => {
    useSceneStore.getState().enterSystem(SOL);
    const place = () => Promise.resolve(true);
    const name = () => "Icy Asteroid Belt";
    placement().wait({ system: SOL, name, belt: "icy_asteroid_belt", place });
    const line = "Icy Asteroid Belt · click where the belt goes · Esc cancels";
    expect(shown(renderToStaticMarkup(<CutBar />))).toBe(line);
    expect(renderToStaticMarkup(<StatusBar />)).toContain(`<span class="muted">${line}</span>`);
  });

  it("puts the paste hint and the count in the status bar in either view", async () => {
    await cut(EARTH);
    const hint = '<span class="muted">Right-click a system to paste</span>';
    const count = '<span class="muted">1 planet cut</span>';
    expect(renderToStaticMarkup(<StatusBar />)).toContain(hint + count);
    useSceneStore.getState().enterSystem(SOL);
    expect(renderToStaticMarkup(<StatusBar />)).toContain(hint + count);
    moves().cancelCut();
    expect(renderToStaticMarkup(<StatusBar />)).not.toContain(hint);
  });

  it("says how many bodies are selected in the system view, and how to add or clear them", async () => {
    useSceneStore.getState().enterSystem(SOL);
    useSceneStore.getState().selectBody(SOL, EARTH);
    expect(renderToStaticMarkup(<StatusBar />)).not.toContain("selected ·");
    useSceneStore.getState().toggleBody(SOL, LUNA);
    expect(renderToStaticMarkup(<StatusBar />)).toContain(
      "2 planets selected · Ctrl or Shift-click to add planets · Esc clears",
    );
  });
});

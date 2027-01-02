import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../api/gamedata", () => import("../../test/textures"));

import { Texture, type Renderer } from "pixi.js";
import { useDetailsStore } from "../../store/detailsStore";
import { SAVE_CAPABILITIES } from "../../generated/constants";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { markedPower } from "../../lib/details/fleets";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useSceneStore } from "../../store/sceneStore";
import { useInspectorStore } from "../../store/inspectorStore";
import { useMapChromeStore } from "../../store/mapChromeStore";
import { byId, fleetSummary, name, placedNode, systemDetails } from "../../test/builders";
import { recordingCanvas, stubWindowKeys } from "../../test/canvas";
import { EARTH, SUN, SYSTEM, stubTextMeasurement } from "./drawFixture";
import { drawnPoint } from "./geometry";
import { SystemScene } from "./SystemScene";

stubTextMeasurement();

const NAMED_EARTH = {
  ...EARTH,
  name: name("NAME_Earth"),
  name_key: "NAME_Earth",
};

beforeEach(() => {
  stubWindowKeys();
});

const renderer = { generateTexture: () => new Texture() } as unknown as Renderer;

let scene: SystemScene | null = null;

/** The scene entered on `SYSTEM`, sized as the host sizes it, after its first frame. */
function entered(canvas = recordingCanvas()): SystemScene {
  useGalaxyStore.setState({ systems: byId(placedNode(SYSTEM, 0, 0)) });
  scene = new SystemScene(renderer, canvas);
  scene.show(SYSTEM, 1);
  scene.cam.setViewport(800, 600);
  scene.activate();
  scene.tick();
  return scene;
}

afterEach(() => {
  scene?.dispose();
  scene = null;
  vi.unstubAllGlobals();
  useDetailsStore.getState().clear();
  useGameDataStore.setState(useGameDataStore.getInitialState());
  useMapChromeStore.setState(useMapChromeStore.getInitialState());
  useInspectorStore.setState(useInspectorStore.getInitialState());
  useSceneStore.getState().spreadOut([]);
  useSceneStore.getState().clearPicked();
  useFileSessionStore.setState(useFileSessionStore.getInitialState());
});

describe("a fleet in the system scene", () => {
  it("names itself, its owner and its power on hover, and opens its page on a click", () => {
    const drake = fleetSummary({
      id: 21,
      name: name("Ether Drake"),
      name_key: "Ether Drake",
      owner: 3,
      boss: true,
      military_power: 8019,
      at: [-90, 0],
    });
    const details = systemDetails({
      id: SYSTEM,
      inner_radius: 400,
      planets: [SUN, NAMED_EARTH],
      fleets_present: [drake],
    });
    useDetailsStore.setState({ details: new Map([[SYSTEM, details]]) });
    const canvas = recordingCanvas();
    const shown = entered(canvas);
    shown.cam.scale = 4;
    shown.cam.x = -90;
    shown.cam.rev++;
    shown.tick();
    const at = shown.cam.worldToScreen(-90, 0);
    canvas.fire("pointermove", at.x, at.y);
    expect(useMapChromeStore.getState().tooltip).toMatchObject({
      title: "Ether Drake",
      lines: ["Guardian", "#3", { label: markedPower("8,019"), value: "" }, "drag to move"],
    });

    canvas.fire("pointerdown", at.x, at.y);
    canvas.fire("pointerup", at.x, at.y);
    const { stack } = useInspectorStore.getState();
    expect(stack[stack.length - 1]).toEqual({
      ref: { kind: "fleet", id: 21 },
      label: "Ether Drake",
    });
    useInspectorStore.setState(useInspectorStore.getInitialState());
  });

  it("lists the fleets of a count on hover, and opens the system's page at them on a click", () => {
    const fleets = Array.from({ length: 11 }, (_, i) =>
      fleetSummary({
        id: 40 + i,
        name: name(`Fleet ${i}`),
        name_key: `Fleet ${i}`,
        owner: 3,
        military: true,
        military_power: 1000 + i,
        at: [-90, i * 1.5],
      }),
    );
    const details = systemDetails({
      id: SYSTEM,
      inner_radius: 400,
      planets: [SUN, NAMED_EARTH],
      fleets_present: fleets,
    });
    useDetailsStore.setState({ details: new Map([[SYSTEM, details]]) });
    const canvas = recordingCanvas();
    const shown = entered(canvas);
    const [count] = shown.context().structures;
    expect(shown.context().structures).toHaveLength(1);
    const { x, y } = drawnPoint(count, shown.cam.scale);
    const at = shown.cam.worldToScreen(x, y);
    canvas.fire("pointermove", at.x, at.y);
    const { tooltip } = useMapChromeStore.getState();
    expect(tooltip?.title).toBe("#3 · 11 fleets");
    expect(tooltip?.lines).toHaveLength(11);
    expect(tooltip?.lines[0]).toEqual({ label: "Total power", value: markedPower("11,055") });
    expect(tooltip?.lines[1]).toEqual({ label: "Fleet 10", value: markedPower("1,010") });
    expect(tooltip?.lines[9]).toBe("and 3 more");
    expect(tooltip?.lines[10]).toBe("Click to spread them out");

    const page = { ref: { kind: "system" as const, id: SYSTEM }, label: "Here" };
    const body = { ref: { kind: "body" as const, system: SYSTEM, id: 2 }, label: "Earth" };
    useInspectorStore.setState({
      stack: [page, body],
      tab: "data",
      sections: { "system.military": true },
    });
    canvas.fire("pointerdown", at.x, at.y);
    canvas.fire("pointerup", at.x, at.y);
    expect(useInspectorStore.getState()).toMatchObject({
      stack: [page],
      tab: "overview",
      sections: { "system.military": false },
      reveal: "system.military",
    });
    expect(useSceneStore.getState().spreadFleets).toEqual(fleets.map(({ id }) => id));
    useInspectorStore.setState(useInspectorStore.getInitialState());
  });

  it("groups the fleets again only when the zoom changes what overlaps", () => {
    const fleets = [0, 1, 2, 3, 4].map((i) => fleetSummary({ id: 40 + i, at: [-90, i * 6] }));
    const details = systemDetails({
      id: SYSTEM,
      inner_radius: 400,
      planets: [SUN],
      fleets_present: fleets,
    });
    useDetailsStore.setState({ details: new Map([[SYSTEM, details]]) });
    const shown = entered();
    const before = shown.context().structures;
    expect(before.map((s) => s.kind)).toEqual(["fleet_group"]);
    const zoomTo = (scale: number) => {
      shown.cam.scale = scale;
      shown.cam.rev++;
      shown.tick();
    };
    zoomTo(shown.cam.scale * 1.001);
    expect(shown.context().structures).toBe(before);
    zoomTo(8);
    expect(shown.context().structures.map((s) => s.kind)).toEqual(fleets.map(() => "fleet"));
  });

  it("names what a zoom's new groups bring under a pointer that stays still", () => {
    const fleets = [0, 1, 2, 3, 4].map((i) =>
      fleetSummary({
        id: 40 + i,
        name: name(`Fleet ${i}`),
        name_key: `Fleet ${i}`,
        owner: 3,
        at: [-90, i * 6],
      }),
    );
    const details = systemDetails({
      id: SYSTEM,
      inner_radius: 400,
      planets: [SUN],
      fleets_present: fleets,
    });
    useDetailsStore.setState({ details: new Map([[SYSTEM, details]]) });
    const canvas = recordingCanvas();
    const shown = entered(canvas);
    const far = shown.cam.scale;
    const pointer = { x: 300, y: 200 };
    /** Zooms to `scale` with the world point (x, y) under the pointer, and draws a frame. */
    const zoomOnto = (scale: number, x: number, y: number) => {
      shown.cam.scale = scale;
      const at = shown.cam.worldToScreen(x, y);
      shown.cam.panBy(pointer.x - at.x, pointer.y - at.y);
      shown.tick();
    };
    const title = () => useMapChromeStore.getState().tooltip?.title;
    const [count] = shown.context().structures;
    const middle = drawnPoint(count, far);

    zoomOnto(far, middle.x, middle.y);
    canvas.fire("pointermove", pointer.x, pointer.y);
    expect(title()).toBe("#3 · 5 fleets");
    zoomOnto(8, -90, 12);
    expect(title()).toBe("Fleet 2");
    zoomOnto(far, middle.x, middle.y);
    expect(title()).toBe("#3 · 5 fleets");

    // A click there reaches what is named.
    zoomOnto(8, -90, 12);
    canvas.fire("pointerdown", pointer.x, pointer.y);
    canvas.fire("pointerup", pointer.x, pointer.y);
    expect(useInspectorStore.getState().stack.at(-1)?.ref).toEqual({ kind: "fleet", id: 42 });

    canvas.fire("pointerleave", pointer.x, pointer.y);
    zoomOnto(far, middle.x, middle.y);
    expect(title()).toBeUndefined();
  });
});

describe("several fleets selected in the system scene", () => {
  const standing = (apart: number) =>
    [0, 1, 2, 3, 4].map((i) => fleetSummary({ id: 40 + i, at: [-90, i * apart] }));
  const ids = standing(0).map(({ id }) => id);

  /** The scene on a save with `fleets`, with what points at one of them and clicks it. */
  function shownWith(fleets = standing(1)) {
    const details = systemDetails({
      id: SYSTEM,
      inner_radius: 400,
      planets: [SUN, NAMED_EARTH],
      fleets_present: fleets,
    });
    useDetailsStore.setState({ details: new Map([[SYSTEM, details]]) });
    useFileSessionStore.setState({
      status: "ready",
      kind: "save",
      capabilities: SAVE_CAPABILITIES,
    });
    const canvas = recordingCanvas();
    const shown = entered(canvas);
    const at = (index: number) => {
      const { x, y } = drawnPoint(shown.context().structures[index], shown.cam.scale);
      return shown.cam.worldToScreen(x, y);
    };
    const shiftClick = (index: number) => {
      const { x, y } = at(index);
      canvas.fire("pointerdown", x, y, { shiftKey: true });
      canvas.fire("pointerup", x, y, { shiftKey: true });
      shown.tick();
    };
    return { canvas, shown, at, shiftClick };
  }
  const selected = () => useSceneStore.getState().fleetSelection?.ids ?? null;

  it("takes all of a count on a shift-click, spreads them, and lets one go on another", () => {
    const { shown, shiftClick } = shownWith();
    expect(shown.context().structures.map((s) => s.kind)).toEqual(["fleet_group"]);
    shiftClick(0);
    expect(selected()).toEqual(ids);
    expect(shown.context().structures.map((s) => s.kind)).toEqual(ids.map(() => "fleet"));
    const [first] = shown.context().structures;
    shiftClick(0);
    expect(selected()).toEqual(ids.filter((id) => id !== first.id));
  });

  it("drags them all with the one held, and keeps them selected", () => {
    const fleets = standing(60);
    const { canvas, shown, at, shiftClick } = shownWith(fleets);
    for (const index of fleets.keys()) shiftClick(index);
    const from = at(0);
    canvas.fire("pointerdown", from.x, from.y);
    canvas.fire("pointermove", from.x + 40, from.y);
    canvas.fire("pointermove", from.x + 80, from.y + 30);
    shown.tick();
    const moved = shown.context().structures.filter((s) => s.kind === "fleet");
    const by = moved.map((s) => {
      const was = fleets.find((f) => f.id === s.id)!.at!;
      return [Math.round(s.x - was[0]), Math.round(s.y - was[1])].join();
    });
    expect(new Set(by).size).toBe(1);
    expect(by[0]).not.toBe("0,0");
    expect(selected()).toEqual(ids);
  });

  it("lets the fleets go once a planet is selected", () => {
    const { shiftClick } = shownWith();
    shiftClick(0);
    useSceneStore.getState().selectBody(SYSTEM, EARTH.id);
    expect(useSceneStore.getState()).toMatchObject({
      fleetSelection: null,
      bodySelection: { system: SYSTEM, ids: [EARTH.id] },
    });
  });
});

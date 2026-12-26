import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../api/gamedata", () => import("../../test/textures"));

import { NO_PRECURSORS } from "../../lib/empires/precursors";
import { useEditorStore } from "../../store/editorStore";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useMapChromeStore } from "../../store/mapChromeStore";
import { useToolStore } from "../../store/toolStore";
import { name, systemNode } from "../../test/builders";
import { stubTextMeasurement } from "../layers/fixture";
import { PRECURSOR_NODES, PRECURSOR_REGIONS, precursorContext } from "../layers/precursorFixture";
import { PrecursorsLayer } from "../layers/PrecursorsLayer";
import { current, installControllerHooks, mapOver } from "./controllerHarness";
import { InteractionController } from "./InteractionController";

installControllerHooks();
stubTextMeasurement();

const ADDED = systemNode({ id: 6, name: name("Dorellion"), added: true });
const HELD = systemNode({ id: 7, x: 100, name: name("Nekkar") });

const tooltip = () => useMapChromeStore.getState().tooltip;

function ticks(n: number): void {
  const map = current();
  if (!(map instanceof InteractionController)) throw new Error("not over the galaxy map");
  for (let i = 0; i < n; i++) map.tick();
}

describe("the tooltip on an added system's star", () => {
  let map: ReturnType<typeof mapOver>;
  const star = (x: number) => map.cam.worldToScreen(x, 0);
  const pointAt = ({ x, y }: { x: number; y: number }) => map.surface.fire("pointermove", x, y);

  beforeEach(() => {
    useToolStore.setState({ tool: "select" });
    map = mapOver([ADDED, HELD]);
    pointAt(star(0));
  });

  it("says the system was added this session, and follows the pointer on its star", () => {
    expect(tooltip()).toEqual({ ...star(0), title: "Dorellion #6", lines: ["Added this session"] });
    pointAt(star(1));
    expect(tooltip()).toMatchObject(star(1));
  });

  it("goes when the pointer moves to a system the file already held, or off the stars", () => {
    pointAt(star(100));
    expect(tooltip()).toBeNull();
    pointAt(star(0));
    pointAt(star(50));
    expect(tooltip()).toBeNull();
  });

  it("goes under a still pointer when an undo takes the system away, and comes back with a redo", () => {
    ticks(3);
    expect(tooltip()).not.toBeNull();
    useGalaxyStore.getState().applyDelta({ systems: [], removed: [6] });
    ticks(1);
    expect(tooltip()).toBeNull();
    useGalaxyStore.getState().applyDelta({ systems: [ADDED] });
    ticks(3);
    expect(tooltip()).toMatchObject({ title: "Dorellion #6" });
  });

  it("is back after a drag that came and went between two frames", () => {
    ticks(3);
    const at = star(0);
    map.surface.fire("pointerdown", at.x, at.y);
    map.surface.fire("pointermove", at.x + 60, at.y);
    expect(tooltip()).toBeNull();
    map.surface.fire("pointermove", at.x, at.y);
    map.surface.fire("pointercancel", at.x, at.y);
    ticks(3);
    expect(tooltip()).toMatchObject({ title: "Dorellion #6" });
  });

  it("waits for a button held since a pan with the keys, and is back once it is let go", () => {
    ticks(3);
    const at = star(0);
    current().panKeys(true);
    ticks(1);
    map.surface.fire("pointerdown", at.x, at.y);
    current().panKeys(false);
    ticks(5);
    expect(tooltip()).toBeNull();
    map.surface.fire("pointerup", at.x, at.y, { buttons: 0 });
    ticks(3);
    expect(tooltip()).toMatchObject({ title: "Dorellion #6" });
    expect(useEditorStore.getState().hover).toBe(6);
  });

  it("leaves another part of the app's tooltip alone", () => {
    const other = { x: 0, y: 0, title: "Warning", lines: [] };
    useMapChromeStore.getState().showTooltip(other);
    pointAt(star(50));
    ticks(3);
    expect(tooltip()).toBe(other);
  });
});

describe("the tooltip of a layer that speaks of systems and of the ground", () => {
  let map: ReturnType<typeof mapOver>;
  let layer: PrecursorsLayer;
  const at = (x: number) => map.cam.worldToScreen(x, 0);
  const pointAt = (x: number) => map.surface.fire("pointermove", at(x).x, at(x).y);

  beforeEach(() => {
    // The layer restrokes over Pixi's own frames, which here never come.
    vi.stubGlobal("requestAnimationFrame", () => 0);
    useToolStore.setState({ tool: "select" });
    layer = new PrecursorsLayer();
    map = mapOver(PRECURSOR_NODES, [layer]);
    map.cam.scale = 8;
    map.cam.rev++;
    layer.rebuild(precursorContext(PRECURSOR_REGIONS));
    layer.onViewport(map.cam);
  });

  it("stands at the hovered star, and goes in the frame the camera takes the star away", () => {
    pointAt(0);
    expect(tooltip()).toEqual({
      ...at(0),
      title: "Vultaum only",
      lines: [{ label: "Precursors", value: "Vultaum" }],
    });
    map.surface.fire("pointermove", at(0).x + 1, at(0).y);
    expect(tooltip()).toMatchObject(at(0));

    for (let i = 0; i < 5; i++) {
      map.cam.panBy(200, 0);
      ticks(1);
      expect(tooltip()?.title).not.toBe("Vultaum only");
    }
  });

  it("names the ground under a still pointer as the camera moves over it", () => {
    pointAt(-5);
    expect(tooltip()).toMatchObject({ title: "Vultaum", lines: [] });
    map.cam.panBy(at(-5).x - at(5).x, 0);
    ticks(1);
    expect(tooltip()).toMatchObject({ title: "Vultaum · Zroni" });
    map.cam.panBy(2000, 0);
    ticks(1);
    expect(tooltip()).toBeNull();
  });

  it("names a region traced under a still pointer, and takes its new name", () => {
    layer.rebuild(precursorContext(NO_PRECURSORS));
    pointAt(-5);
    ticks(3);
    expect(tooltip()).toBeNull();
    layer.rebuild(precursorContext(PRECURSOR_REGIONS));
    ticks(1);
    expect(tooltip()).toMatchObject({ title: "Vultaum" });
    const [vultaum, zroni] = PRECURSOR_REGIONS.legend;
    const legend = [{ ...vultaum, name: "Star Assembly" }, zroni];
    layer.rebuild(precursorContext({ ...PRECURSOR_REGIONS, legend }));
    ticks(1);
    expect(tooltip()).toMatchObject({ title: "Star Assembly" });
  });

  it("gives way on a star to that the system was added", () => {
    useGalaxyStore.getState().applyDelta({ systems: [{ ...PRECURSOR_NODES[0], added: true }] });
    pointAt(0);
    expect(tooltip()).toMatchObject({ lines: ["Added this session"] });
  });

  it("is not there with a brush out", () => {
    useToolStore.setState({ tool: "cut" });
    for (const x of [0, -5]) {
      pointAt(x);
      ticks(3);
      expect(tooltip()).toBeNull();
    }
  });
});

import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../api/gamedata", () => import("../../test/textures"));

import { useGalaxyStore } from "../../store/galaxyStore";
import { useMapChromeStore } from "../../store/mapChromeStore";
import { useToolStore } from "../../store/toolStore";
import { name, systemNode } from "../../test/builders";
import { current, installControllerHooks, mapOver } from "./controllerHarness";
import { InteractionController } from "./InteractionController";

installControllerHooks();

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

  it("leaves another part of the app's tooltip alone", () => {
    const other = { x: 0, y: 0, title: "Warning", lines: [] };
    useMapChromeStore.getState().showTooltip(other);
    pointAt(star(50));
    ticks(3);
    expect(tooltip()).toBe(other);
  });
});

import { beforeEach, expect, it, vi } from "vitest";

import { placedNode } from "../../test/builders";
import { openFixtureSave } from "../editorFixture";
import { useGalaxyStore } from "../galaxyStore";
import { sceneSystem, useSceneStore } from "../sceneStore";
import { useMapPlacementStore } from "./mapPlacementStore";

const SYSTEM = 0;
const OTHER = 1;
const state = () => useMapPlacementStore.getState();
const place = vi.fn<(x: number, y: number) => Promise<boolean>>();
const wait = (system = SYSTEM) =>
  state().wait({ system, name: () => "Gateway", belt: null, place });

beforeEach(async () => {
  await openFixtureSave();
  useGalaxyStore.setState({
    systems: new Map([SYSTEM, OTHER].map((id) => [id, placedNode(id, 0, 0)])),
  });
  place.mockReset().mockResolvedValue(true);
});

it("opens the system's view from the galaxy map, and adds nothing before the click", () => {
  expect(sceneSystem()).toBeNull();
  wait();
  expect(sceneSystem()).toBe(SYSTEM);
  expect(state().waiting?.name()).toBe("Gateway");
  expect(place).not.toHaveBeenCalled();
});

it("adds once where the click is, and then waits for nothing", async () => {
  wait();
  const first = state().placeAt(30, -40);
  expect(await state().placeAt(50, 50)).toBe(false);
  expect(await first).toBe(true);
  expect(place.mock.calls).toEqual([[30, -40]]);
  expect(state().waiting).toBeNull();
});

it("waits on after a refused add, and after a click at the centre, which adds nothing", async () => {
  wait();
  expect(await state().placeAt(0, 0)).toBe(false);
  expect(place).not.toHaveBeenCalled();
  expect(state().centreClicked).toBe(true);
  place.mockResolvedValueOnce(false);
  expect(await state().placeAt(30, 40)).toBe(false);
  expect(state().waiting).not.toBeNull();
  expect(state().centreClicked).toBe(false);
  expect(await state().placeAt(60, 80)).toBe(true);
});

it("drops what waits once the map shows something else", () => {
  wait();
  useSceneStore.getState().enterSystem(OTHER);
  expect(state().waiting).toBeNull();
  wait();
  useSceneStore.getState().exitScene();
  expect(state().waiting).toBeNull();
  expect(place).not.toHaveBeenCalled();
});

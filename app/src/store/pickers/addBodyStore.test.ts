import { afterEach, beforeEach, expect, it, vi } from "vitest";

import type { BodyAsk } from "../../api/bodies";
import type { BodyClassPick } from "../../generated/BodyClassPick";
import type { PlacedBody } from "../../generated/PlacedBody";
import { polar } from "../../lib/details/orbits";
import { ready, WAITING } from "../../lib/read";
import {
  detail,
  orbitClasses,
  orbitSystem,
  placedNode,
  planetSummary,
  systemDetails,
} from "../../test/builders";
import { mockedIpc } from "../../test/ipc";
import { stubPrefs } from "../../test/prefs";
import { later } from "../../test/wait";
import { openFixtureSave, sessionError } from "../editorFixture";
import { useDetailsStore } from "../detailsStore";
import { editResult } from "../fixture";
import { useGalaxyStore } from "../galaxyStore";
import { useGameDataStore } from "../gameDataStore";
import { useSceneStore } from "../sceneStore";
import { shownNow, shownPlanet, useAddBodyStore } from "./addBodyStore";
import { useMapPlacementStore } from "./mapPlacementStore";
import { REST_MS } from "./restedRoll";

vi.mock("zustand", () => import("../../test/zustandSnapshot"));

const stored = new Map<string, string>();
const PLANET = 2;
const DESERT: BodyClassPick = { key: "pc_desert", name: "Desert", min_size: 12, max_size: 25 };
const BARREN: BodyClassPick = { key: "pc_barren", name: "Barren", min_size: 5, max_size: 15 };
const window = () => useAddBodyStore.getState();
const placement = () => useMapPlacementStore.getState();
/** A click in the system's view on the orbit `radius`, at `angle`. */
const clickAt = (radius: number, angle: number) => {
  const { x, y } = polar(0, 0, radius, angle);
  return placement().placeAt(x, y);
};
const rest = () => vi.advanceTimersByTimeAsync(REST_MS);
const settled = () => vi.advanceTimersByTimeAsync(0);
const lastAsk = () => mockedIpc.showNewBody.mock.lastCall?.[0];

/** The system with the body `ask` adds, of the class and size it asks for. */
const placed = (ask: BodyAsk): PlacedBody => ({
  body: 20,
  system: {
    node: placedNode(0, 0, 0),
    details: systemDetails({
      id: 0,
      planets: [
        ...orbitSystem({ id: 0 }).planets,
        planetSummary({ id: 20, class: ask.class ?? "pc_barren", size: ask.size ?? 7 }),
      ],
    }),
    roll: null,
  },
});
const ADDED = { edit: editResult(), planets: [20], megastructures: [], ambient_objects: [] };

beforeEach(async () => {
  stored.clear();
  stubPrefs(stored);
  await openFixtureSave();
  useGameDataStore.setState({
    status: "ready",
    planetClasses: orbitClasses(),
    addedPlanetClasses: ready([DESERT, BARREN]),
    addedMoonClasses: ready([BARREN]),
  });
  useDetailsStore.setState({
    details: new Map([[0, systemDetails({ id: 0, planets: orbitSystem({ id: 0 }).planets })]]),
  });
  mockedIpc.showNewBody.mockReset().mockImplementation((ask) => Promise.resolve(placed(ask)));
  mockedIpc.addBody.mockReset().mockResolvedValue(ADDED);
  vi.useFakeTimers();
});
afterEach(() => vi.useRealTimers());

it("opens on a random planet where it was pressed, and shows one", async () => {
  window().openAt(0, { at: { radius: 150, angle: 307 } });
  await rest();
  expect(lastAsk()).toEqual({
    system: 0,
    parent: null,
    class: null,
    size: null,
    radius: 150,
    angle: 307,
    seed: window().seed,
    look: { model: null, landscape: null, ring: null },
  });
  expect(shownPlanet(shownNow(window())!)?.id).toBe(20);
});

it("places exactly what it shows, closes, and lists the class first in Recent", async () => {
  window().openAt(0, { at: { radius: 150, angle: 307 } });
  window().highlight("pc_desert");
  window().setSize(18);
  window().setRing(true);
  window().openLook();
  window().setDraft({ model: "wreck_entity" });
  window().setDraft({ landscape: "pc_arctic" });
  window().closeLook(true);
  await rest();
  const shown = lastAsk();
  expect(shown).toMatchObject({
    class: "pc_desert",
    size: 18,
    look: { model: "wreck_entity", landscape: "pc_arctic", ring: true },
  });
  expect(await window().place()).toBe(true);
  expect(mockedIpc.addBody.mock.calls).toEqual([[shown]]);
  expect(window().system).toBeNull();
  expect(window().recent).toEqual(["pc_desert"]);
});

it("waits for the body asked for last before it places it, and adds it once", async () => {
  window().openAt(0, { at: { radius: 150, angle: 307 } });
  window().highlight("pc_barren");
  const placing = Promise.all([window().place(), window().place()]);
  await settled();
  expect(await placing).toEqual([false, true]);
  expect(mockedIpc.addBody).toHaveBeenCalledTimes(1);
  expect(mockedIpc.addBody.mock.calls[0][0]).toMatchObject({ class: "pc_barren" });
});

it("rolls a choice only once it has rested, and drops the answer to one before it", async () => {
  window().openAt(0);
  window().highlight("pc_desert");
  window().highlight("pc_barren");
  expect(mockedIpc.showNewBody).not.toHaveBeenCalled();
  await rest();
  expect(mockedIpc.showNewBody).toHaveBeenCalledTimes(1);

  let answer: (body: PlacedBody) => void = () => undefined;
  mockedIpc.showNewBody.mockImplementationOnce(() => new Promise((resolve) => (answer = resolve)));
  window().setSize(9);
  await rest();
  const late = lastAsk()!;
  window().setSize(11);
  await rest();
  answer(placed(late));
  await settled();
  expect(window().shown?.ask.size).toBe(11);
});

it("takes a size asked for in another class to the nearest the game gives this one", async () => {
  window().openAt(0);
  window().highlight("pc_desert");
  window().setSize(25);
  window().highlight("pc_barren");
  await rest();
  expect(lastAsk()?.size).toBe(15);
  window().highlight("pc_desert");
  await rest();
  expect(lastAsk()?.size).toBe(25);
});

it("takes any size from 1 up for the class it is asked for", async () => {
  window().openAt(0);
  window().highlight("pc_desert");
  for (const [asked, size] of [
    [60, 60],
    [3, 3],
    [0, 1],
  ]) {
    window().setSize(asked);
    await rest();
    expect(lastAsk()?.size).toBe(size);
  }
  window().setSize(null);
  await rest();
  expect(lastAsk()?.size).toBeNull();
});

it("drops the look with the class, and what Back leaves", async () => {
  window().openAt(0);
  window().highlight("pc_desert");
  window().openLook();
  window().setDraft({ model: "wreck_entity" });
  await rest();
  expect(lastAsk()?.look?.model).toBe("wreck_entity");
  window().closeLook(false);
  await rest();
  expect(lastAsk()?.look?.model).toBeNull();
  expect(window().draft).toBeNull();

  window().openLook();
  window().setDraft({ model: "wreck_entity" });
  window().closeLook(true);
  window().highlight("pc_barren");
  expect(window().look).toEqual({ model: null, landscape: null });
});

it("goes round a planet on its next free moon orbit, and back to where it was about the star", async () => {
  window().openAt(0, { at: { radius: 150, angle: 307 } });
  window().highlight("pc_desert");
  window().setRing(true);
  window().setAround(PLANET);
  await rest();
  // No moon can be a Desert World, so it is a random one again.
  expect(lastAsk()).toMatchObject({
    parent: PLANET,
    class: null,
    radius: 25,
    angle: 325,
    look: { ring: null },
  });
  window().highlight("pc_barren");
  await rest();
  expect(lastAsk()).toMatchObject({ class: "pc_barren", look: { ring: null } });
  window().setAround(null);
  await rest();
  expect(lastAsk()).toMatchObject({ parent: null, class: "pc_barren", radius: 150, angle: 307 });
});

it("reads both lists as it opens, and shows and places nothing before it has the one it needs", async () => {
  const [planets, moons] = [later<BodyClassPick[]>(), later<BodyClassPick[]>()];
  mockedIpc.getBodyClasses
    .mockReset()
    .mockImplementation((moon) => (moon ? moons.promise : planets.promise));
  useGameDataStore.setState({ addedPlanetClasses: WAITING, addedMoonClasses: WAITING });
  window().openAt(0, { at: { radius: 150, angle: 307 } });
  expect(mockedIpc.getBodyClasses.mock.calls).toEqual([[false], [true]]);
  window().highlight("pc_desert");
  window().setSize(18);
  await rest();
  expect(mockedIpc.showNewBody).not.toHaveBeenCalled();

  planets.land([DESERT, BARREN]);
  await settled();
  expect(lastAsk()).toMatchObject({ class: "pc_desert", size: 18 });
  expect(shownNow(window())).not.toBeNull();

  window().setAround(PLANET);
  await rest();
  expect(mockedIpc.showNewBody).toHaveBeenCalledTimes(1);
  expect(shownNow(window())).toBeNull();
  moons.land([BARREN]);
  await settled();
  // No moon can be a Desert World, so it is a random one.
  expect(window().highlighted).toBe("random");
  expect(lastAsk()).toMatchObject({ parent: PLANET, class: null, size: null });
  expect(await window().place()).toBe(true);
  expect(mockedIpc.addBody.mock.calls).toEqual([[lastAsk()]]);
});

it("reads a list that couldn't be read again on Retry", async () => {
  mockedIpc.getBodyClasses.mockReset().mockRejectedValueOnce(new Error("no list"));
  mockedIpc.getBodyClasses.mockResolvedValue([BARREN]);
  useGameDataStore.setState({ addedPlanetClasses: WAITING });
  window().openAt(0, { at: { radius: 150, angle: 307 } });
  await rest();
  expect(mockedIpc.showNewBody).not.toHaveBeenCalled();
  expect(useGameDataStore.getState().addedPlanetClasses.kind).toBe("failed");
  window().readClasses();
  await rest();
  expect(shownNow(window())).not.toBeNull();
});

it("closes on a planet with no place, and places the one shown on the orbit clicked", async () => {
  window().openAt(0);
  await rest();
  const shown = lastAsk()!;
  const radii = orbitSystem({ id: 0 }).planets.map((p) => p.orbit ?? 0);
  expect(shown.radius).toBeGreaterThan(Math.max(...radii));
  expect(shown.class).toBeNull();
  expect(useSceneStore.getState().scene.kind).toBe("galaxy");
  expect(await window().place()).toBe(true);
  expect(window().system).toBeNull();
  expect(useSceneStore.getState().scene).toEqual({ kind: "system", id: 0 });
  expect(mockedIpc.addBody).not.toHaveBeenCalled();

  const placing = [clickAt(88, 45), clickAt(90, 50)];
  expect(await Promise.all(placing)).toEqual([true, false]);
  // Its class was drawn on another orbit, so the one shown is asked for by name.
  const clicked = { ...shown, class: "pc_barren", size: 7, radius: 88, angle: 45 };
  expect(mockedIpc.addBody.mock.calls).toEqual([[clicked]]);
  expect(placement().waiting).toBeNull();
  expect(window().recent).toEqual([]);
});

it("waits on where the click was refused, and drops the planet on Escape or in another view", async () => {
  const wait = async () => {
    window().openAt(0);
    window().highlight("pc_desert");
    await rest();
    await window().place();
    expect(placement().waiting?.name()).toBe("Desert World");
  };
  await wait();
  expect(await clickAt(0, 0)).toBe(false);
  expect(placement().centreClicked).toBe(true);
  expect(sessionError()).toBeNull();
  expect(mockedIpc.addBody).not.toHaveBeenCalled();
  mockedIpc.addBody.mockRejectedValueOnce({ kind: "op", message: detail("no room") });
  expect(await clickAt(80, 45)).toBe(false);
  expect(placement().centreClicked).toBe(false);
  expect(sessionError()).toBe("no room");
  expect(await clickAt(90, 45)).toBe(true);
  expect(mockedIpc.addBody.mock.lastCall?.[0]).toMatchObject({ class: "pc_desert", size: null });
  expect(window().recent).toEqual(["pc_desert"]);

  await wait();
  await clickAt(0, 0);
  expect(placement().drop()).toBe(true);
  expect(placement().centreClicked).toBe(false);
  expect(placement().drop()).toBe(false);
  expect(await clickAt(88, 45)).toBe(false);

  await wait();
  useSceneStore.getState().exitScene();
  placement().noteScene();
  expect(placement().waiting).toBeNull();
  expect(mockedIpc.addBody).toHaveBeenCalledTimes(2);
});

it("moves a moon's next orbit with its planet's moons, and keeps a place that was pressed", async () => {
  window().openAt(0, { around: PLANET });
  expect(window().at.radius).toBe(25);
  const planets = orbitSystem({ id: 0 }).planets.map((p) =>
    p.parent === PLANET ? { ...p, orbit: 40 } : p,
  );
  const edited = systemDetails({ id: 0, planets });
  useDetailsStore.setState({ details: new Map([[0, edited]]) });
  window().noteSystem();
  expect(window().at.radius).toBe(45);
  window().openAt(0, { at: { radius: 150, angle: 307 } });
  useDetailsStore.setState({ details: new Map([[0, { ...edited }]]) });
  window().noteSystem();
  expect(window().at).toEqual({ radius: 150, angle: 307 });
});

it("shuffles with a new seed, and says why a body can't be shown", async () => {
  window().openAt(0);
  await rest();
  const { seed } = window();
  mockedIpc.showNewBody.mockRejectedValueOnce({ kind: "op", message: detail("no room") });
  window().shuffle();
  await settled();
  expect(window().seed).not.toBe(seed);
  expect(window().failed).toBe("no room");
  expect(await window().place()).toBe(false);
  expect(mockedIpc.addBody).not.toHaveBeenCalled();
});

it("shows it again in an edited system, about the star once its planet is gone", async () => {
  window().openAt(0, { around: PLANET });
  await rest();
  const planets = orbitSystem({ id: 0 }).planets.filter((p) => p.id !== PLANET);
  useDetailsStore.setState({ details: new Map([[0, systemDetails({ id: 0, planets })]]) });
  expect(shownNow(window())).toBeNull();
  window().noteSystem();
  await rest();
  expect(window().around).toBeNull();
  expect(shownNow(window())).not.toBeNull();

  useGalaxyStore.setState({ systems: new Map() });
  window().noteSystem();
  expect(window().system).toBeNull();
});

it("rolls again on a change of game data, and closes where there is none left or the file goes", async () => {
  window().openAt(0);
  await rest();
  useGameDataStore.setState({ status: "ready" });
  window().noteGameData();
  await rest();
  expect(mockedIpc.showNewBody).toHaveBeenCalledTimes(2);
  useGameDataStore.setState({ status: "idle" });
  window().noteGameData();
  expect(window().system).toBeNull();

  useGameDataStore.setState({ status: "ready" });
  window().openAt(0);
  await openFixtureSave();
  expect(window().system).toBeNull();
});

it("adds another body chosen while the one before it is still being added", async () => {
  const first = later<typeof ADDED>();
  mockedIpc.addBody.mockReturnValueOnce(first.promise);
  window().openAt(0, { at: { radius: 150, angle: 307 } });
  window().highlight("pc_desert");
  await rest();
  const one = window().place();
  await settled();
  window().close();
  window().openAt(0, { at: { radius: 90, angle: 20 } });
  window().highlight("pc_barren");
  const roll = later<PlacedBody>();
  mockedIpc.showNewBody.mockReturnValueOnce(roll.promise);
  const two = window().place();
  await settled();
  first.land(ADDED);
  useDetailsStore.setState({
    details: new Map([[0, systemDetails({ id: 0, planets: orbitSystem({ id: 0 }).planets })]]),
  });
  window().noteSystem();
  roll.land(placed(lastAsk()!));
  await rest();
  expect(await one).toBe(true);
  expect(await two).toBe(true);
  expect(mockedIpc.addBody.mock.calls.map(([ask]) => ask.class)).toEqual([
    "pc_desert",
    "pc_barren",
  ]);
  expect(window().system).toBeNull();
});

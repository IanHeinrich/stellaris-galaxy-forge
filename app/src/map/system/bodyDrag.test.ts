import { describe, expect, it } from "vitest";
import { t } from "../../lib/i18n";
import { DRAG_HINTS, GEOMETRY_REASONS, toMoonHint } from "../../lib/details/orbitIntent";
import { polar } from "../../lib/details/orbits";
import { NO_GEOMETRY } from "../../lib/details/geometryAdapters";
import { SAVE_GEOMETRY } from "../../lib/details/saveGeometry";
import { orbitClasses, orbitSystem, saveBody } from "../../test/builders";
import { sceneRecorder as recorder } from "../../test/mapIntent";
import { systemContext } from "./context";
import {
  around,
  ASTEROID,
  BESIDE,
  grab,
  lastStep,
  LONE,
  MOON,
  named,
  on,
  ORBITS,
  orbitFrame,
  outward,
  PLANET,
  pointOf,
  STAR,
  start,
  without,
} from "./dragFixture";
import { over } from "./fixture";
import { DISC_ONLY, drawnDisc } from "./geometry";
import { NO_SOURCES } from "./sources";
import { SystemGestureModel } from "./SystemGestureModel";

describe("a body dragged in the system scene", () => {
  it("does nothing under the threshold", () => {
    const { model, intent } = start();
    const from = pointOf(intent.frame(), LONE);
    model.handle(on("down", from, { target: over("body", LONE), draggable: true }), intent);
    model.handle(on("move", { x: from.x + 2, y: from.y + 1 }), intent);
    expect(intent.calls).toEqual([]);
  });

  it("opens the body's page, then moves it freely in whole units and degrees", () => {
    const { model, intent } = start();
    grab(model, intent, LONE, around(120));
    model.handle(on("move", polar(0, 0, 107.4, 133.4)), intent);
    expect(named(intent.calls, "openBody")).toEqual([["openBody", ORBITS, LONE]]);
    const step = lastStep(intent);
    expect(step?.intent).toEqual({
      kind: "move",
      system: ORBITS,
      body: LONE,
      radius: 107,
      angle: 133,
    });
    expect(step?.readout.text).toBe("orbit 100 → 107 · 133°");
    expect(step?.hint).toBe(t(DRAG_HINTS.free));
  });

  it("with Ctrl, moves it along its orbit at its radius in whole degrees", () => {
    const { model, intent } = start();
    grab(model, intent, LONE, around(120));
    model.handle(on("move", polar(0, 0, 97, 133.4), { ctrl: true }), intent);
    const step = lastStep(intent);
    expect(step?.intent).toEqual({
      kind: "move",
      system: ORBITS,
      body: LONE,
      radius: 100,
      angle: 133,
    });
    expect(step?.readout.text).toBe("orbit 100 · 133°");
    expect(step?.hint).toBe(t(DRAG_HINTS.along));
  });

  it("snaps to 15° with Shift, also when Shift changes with the pointer still", () => {
    const { model, intent } = start();
    grab(model, intent, LONE, around(120));
    const there = polar(0, 0, 100, 128);
    model.handle(on("move", there), intent);
    expect(lastStep(intent)?.intent).toMatchObject({ angle: 128 });
    model.handle(on("move", there, { shift: true }), intent);
    expect(lastStep(intent)?.intent).toMatchObject({ radius: 100, angle: 135 });
    model.handle(on("move", there), intent);
    expect(lastStep(intent)?.intent).toMatchObject({ angle: 128 });
  });

  it("with Ctrl, moves it across orbits in whole units, its angle held", () => {
    const { model, intent } = start();
    grab(model, intent, LONE, outward(120));
    model.handle(on("move", polar(0, 0, 107.4, 121), { ctrl: true }), intent);
    const step = lastStep(intent);
    expect(step?.intent).toMatchObject({ kind: "move", body: LONE, radius: 107 });
    expect(step?.intent.kind === "move" && step.intent.angle).toBeCloseTo(120);
    expect(step?.readout.text).toBe("orbit 100 → 107 · 120°");
    expect(step?.hint).toBe(t(DRAG_HINTS.across));
  });

  it("holds it where it is when Ctrl goes down mid-drag, and frees it when Ctrl is released", () => {
    const { model, intent } = start();
    grab(model, intent, LONE, outward(120));
    model.handle(on("move", polar(0, 0, 107.4, 121)), intent);
    const there = polar(0, 0, 107.4, 131);
    model.handle(on("move", there), intent);
    expect(lastStep(intent)?.intent).toMatchObject({ radius: 107, angle: 131 });
    model.handle(on("move", there, { ctrl: true }), intent);
    const held = lastStep(intent);
    expect(held?.intent).toMatchObject({ radius: 107, angle: 131 });
    expect(held?.hint).toBe(t(DRAG_HINTS.along));
    model.handle(on("move", polar(0, 0, 97, 140), { ctrl: true }), intent);
    expect(lastStep(intent)?.intent).toMatchObject({ radius: 107, angle: 140 });
    model.handle(on("move", polar(0, 0, 97, 140)), intent);
    expect(lastStep(intent)?.intent).toMatchObject({ radius: 97, angle: 140 });
    expect(lastStep(intent)?.hint).toBe(t(DRAG_HINTS.free));
  });

  it("with Ctrl pressed mid-drag, takes the axis from the travel so far and holds the angle it has reached", () => {
    const { model, intent } = start();
    grab(model, intent, LONE, around(120));
    const there = polar(0, 0, 145.4, 123);
    model.handle(on("move", there), intent);
    model.handle(on("move", there, { ctrl: true }), intent);
    const held = lastStep(intent);
    expect(held?.intent).toMatchObject({ radius: 145, angle: 123 });
    expect(held?.hint).toBe(t(DRAG_HINTS.across));
    model.handle(on("move", polar(0, 0, 160.4, 110), { ctrl: true }), intent);
    expect(lastStep(intent)?.intent).toMatchObject({ radius: 160, angle: 123 });
  });

  it("with Ctrl, stays about the star over another planet and over one that refuses it", () => {
    const { model, intent } = start();
    grab(model, intent, LONE, around(120), { ctrl: true });
    const planet = pointOf(intent.frame(), PLANET);
    model.handle(on("move", { x: planet.x + 3, y: planet.y }, { ctrl: true }), intent);
    const over = lastStep(intent);
    expect(over?.intent).toMatchObject({ kind: "move", body: LONE, radius: 100 });
    expect(over?.marks.host).toBeNull();
    expect(over?.hint).toBe(t(DRAG_HINTS.along));
    model.handle(on("move", pointOf(intent.frame(), MOON), { ctrl: true }), intent);
    const refusing = lastStep(intent);
    expect(refusing?.intent).toMatchObject({ kind: "move", body: LONE, radius: 100 });
    expect(refusing?.refused).toBeUndefined();
    expect(refusing?.marks.tone).not.toBe("refused");
  });

  it("takes another ring's radius exactly within a few pixels of it, at the pointer's angle", () => {
    const { model, intent } = start();
    grab(model, intent, LONE, around(120));
    model.handle(on("move", polar(0, 0, 119, 150)), intent);
    const step = lastStep(intent);
    expect(step?.intent).toMatchObject({ radius: 124, angle: 150 });
    expect(step?.marks).toMatchObject({ tone: "shared", other: ASTEROID });
    expect(step?.readout.text).toBe("orbit 124 · shared with P6");
  });

  it("marks a body it would stand on top of, and still commits the move", () => {
    const { model, intent } = start();
    grab(model, intent, PLANET, around(30));
    model.handle(on("move", polar(0, 0, 60, 90.3)), intent);
    const step = lastStep(intent);
    expect(step?.marks).toMatchObject({ tone: "overlap", other: BESIDE });
    expect(step?.readout).toEqual({ text: "overlaps P7", tone: "warn" });
    expect(step?.refused).toBeUndefined();
    model.handle(on("up", polar(0, 0, 60, 90.3)), intent);
    expect(named(intent.calls, "commit")).toHaveLength(1);
  });

  it("makes it a moon of a planet it is held over, and a plain move again once it leaves", () => {
    const { model, intent } = start();
    grab(model, intent, LONE, around(120));
    const planet = pointOf(intent.frame(), PLANET);
    model.handle(on("move", { x: planet.x + 3, y: planet.y }), intent);
    const hosted = lastStep(intent);
    expect(hosted?.intent).toEqual({
      kind: "reparent",
      system: ORBITS,
      body: LONE,
      parent: PLANET,
      radius: 25,
      angle: 0,
    });
    expect(hosted?.marks.host).toBe(PLANET);
    expect(hosted?.readout.text).toBe("moon of P2 · orbit 25 · 0°");
    expect(hosted?.hint).toBe(toMoonHint("P2"));
    model.handle(on("move", polar(0, 0, 100, 150)), intent);
    expect(lastStep(intent)?.intent).toMatchObject({ kind: "move", radius: 100, angle: 150 });
  });

  it("takes it as a moon within the ring it would land on, and holds it until half as far again", () => {
    const { model, intent } = start();
    grab(model, intent, LONE, around(120));
    const planet = intent.frame().layout.bodies.find((b) => b.id === PLANET)!;
    const reach = Math.max(18, drawnDisc(planet.disc, 1, DISC_ONLY) + 10, 25 + 8);
    const away = (px: number) => polar(planet.x, planet.y, px, 300);
    model.handle(on("move", away(reach + 0.5)), intent);
    expect(lastStep(intent)?.marks.host).toBeNull();
    model.handle(on("move", away(reach - 0.5)), intent);
    expect(lastStep(intent)?.marks.host).toBe(PLANET);
    model.handle(on("move", away(reach * 1.4)), intent);
    expect(lastStep(intent)?.marks.host).toBe(PLANET);
    model.handle(on("move", away(reach * 1.6)), intent);
    expect(lastStep(intent)?.marks.host).toBeNull();
    expect(lastStep(intent)?.intent.kind).toBe("move");
  });

  it.each([
    ["a moon", MOON, t(GEOMETRY_REASONS.moonHost), "P3 is a moon"],
    ["an asteroid", ASTEROID, t(GEOMETRY_REASONS.asteroidHost), "P6 is an asteroid"],
    ["the star it orbits", STAR, t(GEOMETRY_REASONS.orbitsCentre), "P1 is the star it orbits"],
  ])(
    "refuses %s as a parent, held on its orbit, and says why on release",
    (_, id, reason, text) => {
      const { model, intent } = start();
      grab(model, intent, LONE, around(120));
      const over = pointOf(intent.frame(), id);
      model.handle(on("move", over), intent);
      const step = lastStep(intent);
      expect(step?.refused).toBe(reason);
      expect(step?.readout).toEqual({ text, tone: "warn" });
      expect(step?.intent).toMatchObject({ kind: "move" });
      const before = intent.calls.length;
      model.handle(on("up", over), intent);
      const after = intent.calls.slice(before);
      expect(after.map(([n]) => n)).toEqual(["preview", "hover", "refuse"]);
      expect(after[0]).toEqual(["preview", null]);
      expect(after[2]).toEqual(["refuse", reason]);
    },
  );

  it("refuses a ring world segment as a parent, saying why", () => {
    const model = new SystemGestureModel();
    const frame = orbitFrame();
    const planets = [
      ...frame.details!.planets,
      saveBody(8, "pc_ringworld_seam", [0, -160], 160, 10),
    ];
    const planetClasses = new Map(orbitClasses());
    const segment = { ...planetClasses.get("pc_arid")!, key: "pc_ringworld_seam", ringworld: true };
    planetClasses.set("pc_ringworld_seam", segment);
    const named8 = planets.map((p) => ({ ...p, name_key: `NAME_P${p.id}` }));
    const intent = recorder(
      systemContext({
        ...NO_SOURCES,
        id: ORBITS,
        details: { ...frame.details!, planets: named8 },
        planetClasses,
        geometry: SAVE_GEOMETRY,
      }),
    );
    grab(model, intent, LONE, around(120));
    model.handle(on("move", [0, -160]), intent);
    const step = lastStep(intent);
    expect(step?.refused).toBe(t(GEOMETRY_REASONS.ringworld));
    expect(step?.readout).toEqual({ text: "P8 is a ring world segment", tone: "warn" });
  });

  it("moves a companion star freely, and says a star can't become a moon over a planet", () => {
    const model = new SystemGestureModel();
    const details = orbitSystem();
    const companion = saveBody(8, "pc_g_star", [-240, 0], 240, 20);
    const planets = [...details.planets, companion].map((p) => ({
      ...p,
      name_key: `NAME_P${p.id}`,
    }));
    const intent = recorder(
      systemContext({
        ...NO_SOURCES,
        id: ORBITS,
        details: { ...details, planets },
        planetClasses: orbitClasses(),
        geometry: SAVE_GEOMETRY,
      }),
    );
    grab(model, intent, 8, around(180));
    model.handle(on("move", polar(0, 0, 250.3, 170.2)), intent);
    expect(lastStep(intent)?.intent).toMatchObject({ kind: "move", radius: 250, angle: 170 });
    model.handle(on("move", pointOf(intent.frame(), LONE)), intent);
    const step = lastStep(intent);
    expect(step?.readout).toEqual({ text: "overlaps P5", tone: "warn" });
    expect(step?.marks.host).toBeNull();
    model.handle(on("move", polar(0, 0, 100, 125)), intent);
    expect(lastStep(intent)?.readout).toEqual({ text: t(GEOMETRY_REASONS.starMoon), tone: "warn" });
  });

  it("makes a moon a planet once it is dragged far from its planet", () => {
    const { model, intent } = start();
    const planet = pointOf(intent.frame(), PLANET);
    grab(model, intent, MOON, outward(90));
    model.handle(on("move", { x: planet.x, y: planet.y + 30 }), intent);
    expect(lastStep(intent)?.intent).toMatchObject({ kind: "move", radius: 30 });
    const away = { x: planet.x, y: planet.y + 75 };
    model.handle(on("move", away), intent);
    const step = lastStep(intent);
    expect(step?.intent).toEqual({
      kind: "reparent",
      system: ORBITS,
      body: MOON,
      parent: null,
      radius: Math.round(Math.hypot(away.x, away.y)),
      angle: Math.round((Math.atan2(away.y, away.x) * 180) / Math.PI),
    });
    expect(step?.hint).toBe(t(DRAG_HINTS.toPlanet));
    expect(step?.readout.text).toMatch(/^planet · orbit \d+ · \d+°$/);
  });

  it("makes a moon whose planet is missing a planet of the star where it is dropped", () => {
    const model = new SystemGestureModel();
    const details = orbitSystem();
    const orphan = saveBody(58, "pc_barren", [100, 20], 10, 6, 57);
    const planets = [...details.planets, orphan].map((p) => ({ ...p, name_key: `NAME_P${p.id}` }));
    const intent = recorder(
      systemContext({
        ...NO_SOURCES,
        id: ORBITS,
        details: { ...details, planets },
        planetClasses: orbitClasses(),
        geometry: SAVE_GEOMETRY,
      }),
    );
    const from = Math.hypot(100, 20);
    grab(model, intent, 58, around((Math.atan2(20, 100) * 180) / Math.PI));
    model.handle(on("move", polar(0, 0, from, 40), { ctrl: true }), intent);
    const step = lastStep(intent);
    expect(step?.intent).toMatchObject({ kind: "reparent", body: 58, parent: null, angle: 40 });
    expect(step?.intent.kind === "reparent" && step.intent.radius).toBeCloseTo(from);
    expect(step?.changed).toBe(true);
    model.handle(on("up", polar(0, 0, from, 40), { ctrl: true }), intent);
    expect(named(intent.calls, "commit")).toHaveLength(1);
  });

  it("ends the drag with no commit when the last button up is not the left", () => {
    const { model, intent } = start();
    grab(model, intent, LONE, around(120));
    model.handle(on("move", polar(0, 0, 100, 140)), intent);
    model.handle(on("up", polar(0, 0, 100, 140), { button: 2 }), intent);
    expect(intent.calls[intent.calls.length - 1]).toEqual(["preview", null]);
    expect(named(intent.calls, "commit")).toEqual([]);
    expect(model.busy()).toBe(false);
  });

  it("keeps a locked planet about the star over another planet, and says what it is locked to", () => {
    const model = new SystemGestureModel();
    const intent = recorder({ ...orbitFrame(), lockedBodies: new Set([LONE]) });
    grab(model, intent, LONE, around(120));
    const planet = pointOf(intent.frame(), PLANET);
    model.handle(on("move", { x: planet.x + 3, y: planet.y }), intent);
    const step = lastStep(intent);
    expect(step?.intent).toMatchObject({ kind: "move", body: LONE });
    expect(step?.marks.host).toBeNull();
    expect(step?.readout.text).toMatch(/^locked to the star · orbit 60 · shared with P\d$/);
  });

  it("says why a planet with moons cannot become a moon when held over a planet, and moves it on release", () => {
    const { model, intent } = start();
    grab(model, intent, PLANET, around(30));
    const over = polar(0, 0, 100, 125);
    model.handle(on("move", over), intent);
    const step = lastStep(intent);
    expect(step?.readout).toEqual({ text: t(GEOMETRY_REASONS.hasMoons), tone: "warn" });
    expect(step?.marks.host).toBeNull();
    expect(step?.refused).toBeUndefined();
    expect(step?.intent).toMatchObject({ kind: "move", body: PLANET, radius: 100, angle: 125 });
    model.handle(on("up", over), intent);
    expect(named(intent.calls, "commit")).toEqual([["commit", step?.intent]]);
    expect(named(intent.calls, "refuse")).toEqual([]);
  });

  it("puts it back with no commit on Esc mid-drag", () => {
    const { model, intent } = start();
    grab(model, intent, LONE, around(120));
    model.handle(on("move", polar(0, 0, 100, 140)), intent);
    model.cancel(intent);
    model.handle(on("up", polar(0, 0, 100, 140)), intent);
    expect(intent.calls[intent.calls.length - 1]).toEqual(["preview", null]);
    expect(named(intent.calls, "commit")).toEqual([]);
    expect(model.busy()).toBe(false);
  });

  it("commits once, on release, what it last showed", () => {
    const { model, intent } = start();
    grab(model, intent, LONE, around(120));
    for (const angle of [125, 130, 140]) model.handle(on("move", polar(0, 0, 100, angle)), intent);
    model.handle(on("up", polar(0, 0, 100, 140)), intent);
    expect(named(intent.calls, "commit")).toEqual([
      ["commit", { kind: "move", system: ORBITS, body: LONE, radius: 100, angle: 140 }],
    ]);
  });

  it("pans when the frame lets nothing move, as a scenario's does", () => {
    const model = new SystemGestureModel();
    const frame = orbitFrame();
    const intent = recorder({ ...frame, editing: NO_GEOMETRY.editing(frame) });
    const from = pointOf(frame, LONE);
    model.handle(on("down", from, { target: over("body", LONE), draggable: true }), intent);
    expect(model.handle(on("move", { x: from.x + 10, y: from.y }), intent)).toBe("pan");
    model.handle(on("up", { x: from.x + 10, y: from.y }), intent);
    expect(without(intent.calls, "hover")).toEqual([]);
  });

  it("pans on a middle drag from a body that can move", () => {
    const { model, intent } = start();
    const from = pointOf(intent.frame(), LONE);
    const press = { target: over("body", LONE), draggable: true, button: 1 };
    model.handle(on("down", from, press), intent);
    expect(model.handle(on("move", { x: from.x + 10, y: from.y }), intent)).toBe("pan");
    model.handle(on("up", { x: from.x + 10, y: from.y }, { button: 1 }), intent);
    expect(without(intent.calls, "hover")).toEqual([]);
  });
});

import { t } from "../i18n";
import { describe, expect, it } from "vitest";
import {
  megastructureSummary,
  megastructureTypeView,
  rowOrigin,
  structureSpawn,
} from "../../test/builders";
import {
  MEGASTRUCTURE_FIXED,
  MEGASTRUCTURE_REFUSALS,
  megastructureMove,
  moveMegastructureOp,
  snapBody,
  targetRefusal,
} from "./megastructureMoves";

const gateway = megastructureTypeView("gateway_final", {
  bypass_type: "gateway",
  placement: { place: "free", outside_gravity_well: true },
});
const seal = megastructureTypeView("shroud_seal", {
  placement: { place: "free", outside_gravity_well: false },
});
const nexus = megastructureTypeView("think_tank_3");
const sphere = megastructureTypeView("dyson_sphere_5", {
  placement: { place: "body", star_only: true },
});

describe("how a megastructure moves", () => {
  it("moves a gateway, an L-Gate or the Shroud Seal to any point", () => {
    const row = megastructureSummary({ kind: "gateway_final", at: [0, 210] });
    expect(megastructureMove(row, gateway)).toEqual({ place: "free" });
    expect(megastructureMove(row, seal)).toEqual({ place: "free" });
    const lgate = megastructureSummary({ kind: "lgate_base", at: [21, 21] });
    const lgateType = megastructureTypeView("lgate_base", {
      bypass_type: "lgate",
      placement: { place: "free", outside_gravity_well: true },
    });
    expect(megastructureMove(lgate, lgateType)).toEqual({ place: "free" });
  });

  it("moves a gateway of a type of its own to any point", () => {
    const row = megastructureSummary({ kind: "other_gateway", at: [0, 210] });
    const type = megastructureTypeView("other_gateway", {
      bypass_type: "other_gateway_bypass",
      placement: { place: "free", outside_gravity_well: true },
    });
    expect(megastructureMove(row, type)).toEqual({ place: "free" });
  });

  it("moves a structure tied to a body onto another body, a star-only type only onto a star", () => {
    const tied = megastructureSummary({ kind: "think_tank_3", planet: 5 });
    expect(megastructureMove(tied, nexus)).toEqual({
      place: "body",
      on: 5,
      starOnly: false,
      planetOnly: false,
      floats: true,
    });
    const onStar = megastructureSummary({ kind: "dyson_sphere_5", planet: 1 });
    expect(megastructureMove(onStar, sphere, { star: true })).toEqual({
      place: "body",
      on: 1,
      starOnly: true,
      planetOnly: false,
      floats: false,
    });
  });

  it("keeps a planet-only type off stars, but not the finished Arc Furnace", () => {
    const tied = megastructureSummary({ kind: "think_tank_3", planet: 5 });
    const planetOnly = megastructureTypeView("think_tank_3", { planet_only: true });
    expect(megastructureMove(tied, planetOnly)).toMatchObject({ planetOnly: true });
    const furnaceRow = { ...tied, kind: "orbital_arc_furnace_4" };
    const furnace = megastructureTypeView("orbital_arc_furnace_4", {
      planet_only: true,
      may_stand_on_star: true,
    });
    expect(megastructureMove(furnaceRow, furnace)).toMatchObject({ planetOnly: false });
    const stage = megastructureTypeView("orbital_arc_furnace_1", { planet_only: true });
    expect(megastructureMove({ ...tied, kind: stage.key }, stage)).toMatchObject({
      planetOnly: true,
    });
    expect(megastructureMove(tied, undefined)).toMatchObject({ planetOnly: false, floats: false });
  });

  it("floats a structure the game draws at its own point, and keeps a wrapping one on its body", () => {
    const tied = megastructureSummary({ kind: "think_tank_3", planet: 5 });
    expect(megastructureMove(tied, nexus)).toMatchObject({ floats: true });
    const ring = megastructureTypeView("orbital_ring_ruined", { scales_with_planet: true });
    expect(megastructureMove({ ...tied, kind: ring.key }, ring)).toMatchObject({ floats: false });
    const onStar = megastructureSummary({ kind: "dyson_sphere_5", planet: 1 });
    expect(megastructureMove(onStar, sphere, { star: true })).toMatchObject({
      floats: false,
    });
    const centre = megastructureTypeView("strategic_coordination_center_ruined", {
      entity_offset: [0, -20],
    });
    const beside = megastructureSummary({ kind: centre.key, planet: 1 });
    expect(megastructureMove(beside, centre, { star: true })).toMatchObject({
      floats: true,
    });
  });

  it("keeps a structure on the planet it made", () => {
    const world = megastructureSummary({
      kind: "cosmogenesis_world_0",
      planet: 5,
      made_body: true,
    });
    expect(megastructureMove(world, nexus)).toEqual({
      place: "fixed",
      why: t(MEGASTRUCTURE_FIXED.made),
    });
    const bodies = [{ id: 5, x: 100, y: 0, star: false }];
    expect(snapBody({ ...world, at: [-40, 30] }, nexus, bodies)).toBeNull();
    expect(snapBody({ ...world, at: [-40, 30], made_body: false }, nexus, bodies)).toBe(5);
  });

  it("offers no snap for a scenario ruin on the star, even standing away from it", () => {
    const floating = megastructureTypeView("dyson_sphere_ruined", {
      floats_free: true,
      floats_free_on_star: true,
    });
    const onStar = megastructureSummary({
      id: 6,
      kind: "dyson_sphere_ruined",
      planet: 1,
      at: [30, 40],
      spawn: structureSpawn(rowOrigin(6)),
    });
    const bodies = [{ id: 1, x: 0, y: 0, star: true }];
    expect(snapBody(onStar, floating, bodies)).toBeNull();
    expect(snapBody({ ...onStar, spawn: undefined }, floating, bodies)).toBe(1);
  });

  it("moves a tied row by its own shape without game data", () => {
    const tied = megastructureSummary({ kind: "think_tank_3", planet: 5 });
    expect(megastructureMove(tied, undefined)).toEqual({
      place: "body",
      on: 5,
      starOnly: false,
      planetOnly: false,
      floats: false,
    });
    const free = megastructureSummary({ kind: "gateway_ruined", at: [10, 0] });
    expect(megastructureMove(free, undefined)).toEqual({ place: "free" });
  });

  it("keeps a bypass not yet tried in game, a ring world section, a starbase's structure, one at the centre and one that comes with a planet", () => {
    const fixed = (why: string) => ({ place: "fixed", why });
    const catapult = megastructureSummary({ kind: "quantum_catapult_3", at: [21, 21] });
    const catapultType = megastructureTypeView("quantum_catapult_3", {
      bypass_type: "quantum_catapult",
      placement: { place: "unsupported", why: { kind: "bypass", bypass: "quantum_catapult" } },
    });
    expect(megastructureMove(catapult, catapultType)).toEqual(fixed(t(MEGASTRUCTURE_FIXED.bypass)));
    const ring = megastructureSummary({ kind: "ring_world_ruined", at: [45, 0] });
    expect(megastructureMove(ring, undefined)).toEqual(fixed(t(MEGASTRUCTURE_FIXED.ringWorld)));
    const giga = megastructureSummary({ kind: "giga_ring_frame", at: [90, 0] });
    const gigaType = megastructureTypeView("giga_ring_frame", { ring_world: true });
    expect(megastructureMove(giga, gigaType)).toEqual(fixed(t(MEGASTRUCTURE_FIXED.ringWorld)));
    const citadel = megastructureTypeView("deep_space_citadel_0", {
      placement: { place: "unsupported", why: { kind: "becomes_starbase" } },
    });
    const station = megastructureSummary({ kind: "deep_space_citadel_0", planet: 4 });
    expect(megastructureMove(station, citadel)).toEqual(fixed(t(MEGASTRUCTURE_FIXED.starbase)));
    const ruin = megastructureSummary({ kind: "dyson_sphere_5", at: [0, 0] });
    expect(megastructureMove(ruin, sphere)).toEqual(fixed(t(MEGASTRUCTURE_FIXED.centre)));
    const shipyardType = megastructureTypeView("giga_equatorial_shipyard_3", { host_planet: true });
    const shipyard = megastructureSummary({ kind: "giga_equatorial_shipyard_3", planet: 6 });
    expect(megastructureMove(shipyard, shipyardType)).toEqual(fixed(t(MEGASTRUCTURE_FIXED.whole)));
  });
});

describe("which bodies take a dragged megastructure", () => {
  const tied = { place: "body", on: 5, starOnly: false, planetOnly: false, floats: true } as const;
  const starOnly = { ...tied, starOnly: true } as const;
  const body = (id: number, star = false) => ({ id, star, name: `P${id}` });

  it("takes a planet or star, free or holding a megastructure", () => {
    expect(targetRefusal(tied, "Science Nexus", body(7))).toBeNull();
    expect(targetRefusal(tied, "Science Nexus", body(1, true))).toBeNull();
    expect(targetRefusal(tied, "Science Nexus", body(2))).toBeNull();
  });

  it("refuses a planet for a type built only around a star", () => {
    expect(targetRefusal(starOnly, "Dyson Sphere", body(7))).toBe(
      t(MEGASTRUCTURE_REFUSALS.starOnly, { name: "Dyson Sphere" }),
    );
    expect(targetRefusal(starOnly, "Dyson Sphere", body(1, true))).toBeNull();
  });

  it("refuses a star for a type the game never builds on one, as an Arc Furnace is", () => {
    const furnace = { ...tied, planetOnly: true } as const;
    expect(targetRefusal(furnace, "Arc Furnace", body(1, true))).toBe(
      t(MEGASTRUCTURE_REFUSALS.planetOnly, { name: "Arc Furnace" }),
    );
    expect(targetRefusal(furnace, "Arc Furnace", body(7))).toBeNull();
  });
});

describe("the op a move makes", () => {
  it("names the place, and makes nothing where the row stands already", () => {
    const free = megastructureSummary({ id: 40, kind: "gateway_final", at: [0, 210] });
    const to = { place: "free", x: 50, y: 60 } as const;
    expect(moveMegastructureOp(free, to)).toEqual({
      type: "MoveMegastructure",
      megastructure: 40,
      at: to,
    });
    expect(moveMegastructureOp(free, { place: "free", x: 0, y: 210.000001 })).toBeNull();
    const tied = megastructureSummary({ id: 41, kind: "think_tank_3", planet: 5 });
    expect(moveMegastructureOp(tied, { place: "body", body: 5 })).toBeNull();
  });
});

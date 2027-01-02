import { describe, expect, it } from "vitest";
import { planetClassView } from "../../../test/builders";
import { modelThumb, planetPictures } from "./look";

describe("a planet's pictures", () => {
  const view = planetClassView("pc_x", false);
  const world = { id: 7, class: "pc_x", entity: 2, culture: "avian_01" };
  const DEFAULT = { model: null, ring: true };
  const WRECK = { model: "wreck_entity", ring: true };

  /** A picture that has room for a ring and shows its own. */
  const dressed = (key: string) => ({ key, framed: true, ring: false });
  /** A picture the planet fills, with a ring drawn round it where `ring`. */
  const bare = (key: string, ring = false) => ({ key, framed: false, ring });

  it("show which of its class's models the planet has, then the class's first", () => {
    const numbered = { ...view, models: 3, icon_sprite: "GFX_x" };
    expect(modelThumb(world, numbered, null)).toEqual([
      "planet_disc:pc_x:model3",
      "planet_disc:pc_x",
      "sprite:GFX_x",
    ]);
    expect(planetPictures(world, numbered, DEFAULT)).toEqual([
      dressed("planet_disc:pc_x:model3:ring:haze:pc_x:px512"),
      dressed("planet_disc:pc_x:ring:haze:pc_x:px512"),
      bare("sprite:GFX_x", true),
    ]);
  });

  it("break a shattered world as its id does, with a ring of their own", () => {
    const shattered = { ...view, shattered: true };
    const shards = "planet_disc_shattered:pc_x:7";
    expect(planetPictures(world, shattered, DEFAULT)).toEqual([bare(shards, true)]);
    expect(planetPictures(world, shattered, { ...DEFAULT, ring: false })).toEqual([bare(shards)]);
    expect(planetPictures(world, shattered, WRECK)).toEqual([
      dressed("planet_model:wreck_entity:ring:haze:pc_x:px512"),
      bare("model:none:wreck_entity:px512", true),
      bare(shards, true),
    ]);
  });

  it("show a habitat in its owner's culture, then its icon, and a ring world segment bare", () => {
    const habitat = {
      ...view,
      flat_art: true,
      icon_sprite: "GFX_habitat",
      body_model: "orbital_habitat_01_entity",
    };
    expect(planetPictures(world, habitat, DEFAULT)).toEqual([
      bare("model:avian_01:orbital_habitat_01_entity:px512"),
      bare("sprite:GFX_habitat", true),
    ]);
    expect(planetPictures(world, { ...habitat, ringworld: true }, DEFAULT)[0]).toEqual(
      bare("model:none:orbital_habitat_01_entity:px512"),
    );
  });

  it("show the model chosen for a habitat in 3D, and a planet's, which has nothing in 3D, as that planet", () => {
    const habitat = { ...view, flat_art: true, body_model: "orbital_habitat_01_entity" };
    expect(modelThumb(world, habitat, "wreck_entity")).toEqual([
      "model:avian_01:wreck_entity:px128",
      "planet_model:wreck_entity",
    ]);
    expect(planetPictures(world, habitat, WRECK)).toEqual([
      bare("model:avian_01:wreck_entity:px512"),
      dressed("planet_model:wreck_entity:ring:haze:pc_x:px512"),
    ]);
  });

  it("show a model with no surface in 3D, with the planet's ring, and one with neither as its class", () => {
    const iconed = { ...view, icon_sprite: "GFX_x" };
    expect(modelThumb(world, iconed, "wreck_entity")).toEqual([
      "planet_model:wreck_entity",
      "model:none:wreck_entity:px128",
      "planet_disc:pc_x",
      "sprite:GFX_x",
    ]);
    expect(planetPictures(world, iconed, WRECK)).toEqual([
      dressed("planet_model:wreck_entity:ring:haze:pc_x:px512"),
      bare("model:none:wreck_entity:px512", true),
      dressed("planet_disc:pc_x:ring:haze:pc_x:px512"),
      bare("sprite:GFX_x", true),
    ]);
  });

  it("show the icon of a class drawn from it", () => {
    const flat = { ...view, flat_art: true, icon_sprite: "GFX_broken" };
    expect(planetPictures(world, flat, DEFAULT)).toEqual([bare("sprite:GFX_broken", true)]);
  });
});

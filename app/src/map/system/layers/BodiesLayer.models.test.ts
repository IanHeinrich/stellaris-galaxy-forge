import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../../api/gamedata", () => import("../../../test/textures"));

import { planetClassView, saveBody } from "../../../test/builders";
import type { PlanetClassView } from "../../../generated/PlanetClassView";
import type { PlanetSummary } from "../../../generated/PlanetSummary";
import { PLANET_SCALED_DISC } from "../../../lib/megastructures/structures";
import { clearTextures, getTexture, requestTextures } from "../../../lib/visual/textures";
import { getTextures, textureFetch } from "../../../test/textures";
import { until } from "../../../test/wait";
import { SUN, blankSceneTextures, viewport } from "../drawFixture";
import { drawnDisc, onBodyModels } from "../geometry";
import { pickBody } from "../picking";
import { systemContext } from "../context";
import { BodiesLayer } from "./BodiesLayer";
import { LocksLayer } from "./LocksLayer";
import {
  answerFetch,
  classedContext,
  decodeByKey,
  hazy,
  holderAt,
  iconed,
  part,
  resetTextures,
  sprite,
} from "./bodiesFixture";

beforeEach(resetTextures);

const HABITAT = planetClassView("pc_habitat", false, null, {
  flat_art: true,
  body_model: "orbital_habitat_01_entity",
});
const SEGMENT = planetClassView("pc_ringworld_tech", false, null, {
  flat_art: true,
  ringworld: true,
  body_model: "ringworld_tech_entity_01_entity",
});
const BROKEN = planetClassView("pc_shattered", false, null, { flat_art: true });
const CLASSES = [HABITAT, SEGMENT, BROKEN];

/** A model 8 units wide and 4 tall whose origin is at its middle. */
const PLACEMENT = { width: 8, height: 4, anchor_x: 0.5, anchor_y: 0.5 };

describe("a habitat or a ring world segment drawn from its model", () => {
  it("takes a habitat's model in its owner's culture, and a segment's bare and turned to the star", () => {
    const owned = { ...saveBody(2, HABITAT.key, [60, 0], 60, 5, SUN), culture: "avian_01" };
    const named = {
      ...saveBody(3, HABITAT.key, [0, 60], 60, 5, SUN),
      entity_name: "reptilian_01_habitat_phase_03_entity",
    };
    const segment = { ...saveBody(4, SEGMENT.key, [0, 45], 45, 10, SUN), culture: "avian_01" };
    const broken = saveBody(5, BROKEN.key, [-60, 0], 60, 10, SUN);
    const ctx = classedContext([owned, named, segment, broken], CLASSES);
    const model = (id: number) => ctx.bodyById.get(id)!.look.model;
    expect(model(owned.id)).toBe("model:avian_01:orbital_habitat_01_entity");
    expect(model(named.id)).toBe("model:none:reptilian_01_habitat_phase_03_entity");
    expect(model(segment.id)).toBe("model:none:ringworld_tech_entity_01_entity:yaw270");
    expect(model(broken.id)).toBeNull();
  });

  it("draws a Gigastructural Engineering segment's model as it draws the base game's", () => {
    const base = {
      ...saveBody(3, SEGMENT.key, [0, 45], 45, 10, SUN),
      entity_name: "avian_01_ringworld_tech_entity_01_entity",
    };
    const giga = {
      ...saveBody(4, SEGMENT.key, [0, 90], 90, 10, SUN),
      entity_name: "avian_01_titanic_tech_sector_entity",
    };
    const ctx = classedContext([base, giga], CLASSES);
    const look = (id: number) => ctx.bodyById.get(id)!.look;
    expect(look(base.id).model).toBe("model:none:avian_01_ringworld_tech_entity_01_entity:yaw270");
    expect(look(giga.id).model).toBe("model:none:avian_01_titanic_tech_sector_entity:yaw270");
    const rest = (id: number) => ({ ...look(id), model: null, named: null });
    expect(rest(giga.id)).toEqual(rest(base.id));
  });

  it("shows its icon until the model lands, then the model at its own size, which picking and its plate follow", async () => {
    const textureFor = decodeByKey();
    textureFetch.model = (key) => (key.startsWith("model:") ? PLACEMENT : undefined);
    const habitat = saveBody(2, HABITAT.key, [60, 0], 60, 5, SUN);
    const ctx = classedContext([habitat], CLASSES);
    const body = ctx.bodyById.get(habitat.id)!;
    const layer = new BodiesLayer(blankSceneTextures());
    layer.rebuild(ctx);
    const cam = viewport(layer, 4);
    const holder = holderAt(layer, 60, 0);
    const model = sprite(holder, "model");
    expect(model.visible).toBe(false);
    expect(sprite(holder, "disc").visible).toBe(true);
    const before = drawnDisc(body.placement.disc, cam.scale, body.look);

    await answerFetch();
    await until(() => expect(model.visible).toBe(true));
    const texture = textureFor("model:none:orbital_habitat_01_entity");
    expect(model.texture).toBe(texture);
    expect(model.scale.x * texture.width).toBeCloseTo(PLACEMENT.width);
    expect(model.scale.y * texture.height).toBeCloseTo(PLACEMENT.height);
    expect(sprite(holder, "disc").visible).toBe(false);

    const after = drawnDisc(body.placement.disc, cam.scale, body.look);
    expect(after).toBeCloseTo(PLACEMENT.width / 2);
    expect(after).not.toBeCloseTo(before);
    expect(pickBody(ctx.bodies, cam, { x: 60 + 0.9 * after, y: 0 })).toBe(habitat.id);
    layer.destroy();
  });

  it("shows nothing of a ring world segment while its turned model bakes, then the model", async () => {
    decodeByKey();
    textureFetch.model = (key) => (key.startsWith("model:") ? PLACEMENT : undefined);
    const segment = saveBody(4, SEGMENT.key, [0, 45], 45, 10, SUN);
    const layer = new BodiesLayer(blankSceneTextures());
    layer.rebuild(classedContext([segment], CLASSES));
    viewport(layer, 4);
    const holder = holderAt(layer, 0, 45);
    const shown = () =>
      ["model", "disc", "art", "lit", "glow"].filter((label) => part(holder, label)?.visible);
    expect(shown()).toEqual([]);

    await answerFetch();
    await until(() => expect(shown()).toEqual(["model"]));
    layer.destroy();
  });

  it("keeps a ring world segment's disc where its model cannot be baked", async () => {
    decodeByKey();
    textureFetch.mode = "views";
    textureFetch.fails = (key) => key.startsWith("model:");
    const segment = saveBody(4, SEGMENT.key, [0, 45], 45, 10, SUN);
    const layer = new BodiesLayer(blankSceneTextures());
    layer.rebuild(classedContext([segment], CLASSES));
    viewport(layer, 4);
    const holder = holderAt(layer, 0, 45);
    await until(() => expect(part(holder, "disc")?.visible).toBe(true));
    expect(part(holder, "model")?.visible).toBe(false);
    layer.destroy();
  });

  it("hides its shading, haze and ring while the model shows", async () => {
    decodeByKey();
    textureFetch.model = (key) => (key.startsWith("model:") ? PLACEMENT : undefined);
    const round = { ...hazy("pc_round_habitat"), body_model: "orbital_habitat_01_entity" };
    const habitat = { ...saveBody(2, round.key, [60, 0], 60, 5, SUN), ring: true };
    const layer = new BodiesLayer(blankSceneTextures());
    layer.rebuild(classedContext([habitat], [round]));
    viewport(layer, 4);
    const holder = holderAt(layer, 60, 0);
    const extras = ["shade", "rim", "ringBack", "ringFront"];
    for (const label of extras) expect(part(holder, label)?.visible, label).toBe(true);

    await answerFetch();
    await until(() => expect(sprite(holder, "model").visible).toBe(true));
    for (const label of [...extras, "ringBackStrip", "ringFrontStrip"]) {
      expect(part(holder, label)?.visible, label).toBe(false);
    }
    layer.destroy();
  });

  it("moves a locked habitat's padlock out to the model's edge once the model lands", async () => {
    decodeByKey();
    textureFetch.model = (key) => (key.startsWith("model:") ? PLACEMENT : undefined);
    const habitat = saveBody(2, HABITAT.key, [60, 0], 60, 5, SUN);
    const base = classedContext([habitat], CLASSES);
    const ctx = systemContext({ ...base, lockedBodies: new Set([habitat.id]) });
    const bodies = new BodiesLayer(blankSceneTextures());
    const locks = new LocksLayer();
    bodies.rebuild(ctx);
    locks.rebuild(ctx);
    viewport(bodies, 4);
    viewport(locks, 4);
    const reach = () => {
      const { minX, maxX } = locks.locks.getLocalBounds();
      return Math.max(Math.abs(minX - 60), Math.abs(maxX - 60));
    };
    const before = reach();

    await answerFetch();
    await until(() => expect(sprite(holderAt(bodies, 60, 0), "model").visible).toBe(true));
    expect(reach()).toBeGreaterThan(before);
    bodies.destroy();
    locks.destroy();
  });
});

describe("a body whose save names a model", () => {
  const NAMED = "planet_model:wreck_entity";
  const PARTS = ["glow", "disc", "model", "lit", "art", "shade", "rim"];

  /** A body of `view`'s class that names the wreck model, drawn 40 pixels to the unit. */
  function drawnNamed(view: PlanetClassView, over: Partial<PlanetSummary> = {}) {
    const body = {
      ...saveBody(2, view.key, [60, 0], 60, 5, SUN),
      entity_name: "wreck_entity",
      ...over,
    };
    const ctx = classedContext([body], [view]);
    const layer = new BodiesLayer(blankSceneTextures());
    layer.rebuild(ctx);
    viewport(layer, 40, { x: 60, y: 0 });
    const holder = holderAt(layer, 60, 0);
    const { look, placement } = ctx.bodyById.get(body.id)!;
    return {
      ctx,
      layer,
      holder,
      shown: () => PARTS.filter((label) => part(holder, label)?.visible),
      texture: (label: string) => sprite(holder, label).texture,
      disc: placement.disc,
      reach: () => drawnDisc(placement.disc, 40, look),
    };
  }

  const ROCK = { ...iconed("pc_rock"), asteroid: true };
  const FLAT = { ...hazy("pc_flat"), icon_sprite: "GFX_pc_flat", flat_art: true };
  const SHARDS = { ...hazy("pc_shards"), shattered: true };
  const WORLD = hazy("pc_world");
  const ROUND = ["lit", "shade"];

  it.each([
    { name: "an asteroid", view: ROCK, own: ["art"], key: "sprite:GFX_pc_rock", now: ROUND },
    {
      name: "a class drawn from its icon",
      view: FLAT,
      own: ["glow", "art"],
      key: "sprite:GFX_pc_flat",
      now: [...ROUND, "rim"],
    },
    {
      name: "a shattered world",
      view: SHARDS,
      own: ["lit"],
      key: "planet_disc_shattered:pc_shards:2",
      now: [...ROUND, "rim"],
    },
    {
      name: "a planet",
      view: WORLD,
      own: [...ROUND, "rim"],
      key: "planet_disc:pc_world",
      now: [...ROUND, "rim"],
    },
  ])(
    "draws $name as its class is while the model bakes and where it has no surface, and then as the model",
    async ({ view, own, key, now }) => {
      const textureFor = decodeByKey();
      textureFetch.mode = "views";
      requestTextures([key]);
      await until(() => expect(getTexture(key)).toBe(textureFor(key)));
      textureFetch.mode = "never";
      const baking = drawnNamed(view);
      expect(baking.shown()).toEqual(own);
      baking.layer.destroy();

      clearTextures();
      textureFetch.mode = "views";
      textureFetch.fails = (each) => each === NAMED || each.startsWith("model:");
      const { ctx, layer, shown, texture, reach } = drawnNamed(view);
      const capped = reach();
      await until(() => expect(shown()).toEqual(own));
      expect(texture(own.includes("art") ? "art" : "lit")).toBe(textureFor(key));

      textureFetch.fails = () => false;
      let settled = 0;
      const unsubscribe = onBodyModels(
        () => ctx.bodies,
        () => settled++,
      );
      clearTextures();
      await until(() => expect(texture("lit")).toBe(textureFor(NAMED)));
      expect(settled).toBeGreaterThan(0);
      unsubscribe();
      expect(shown()).toEqual(now);
      if (view.flat_art) expect(reach()).toBeGreaterThan(capped);
      else expect(reach()).toBe(capped);
      layer.destroy();
    },
  );

  const HOME = { ...HABITAT, icon_sprite: "GFX_home" };
  it.each([
    { name: "a habitat", view: HOME },
    { name: "a ring world segment", view: SEGMENT },
  ])(
    "draws a planet's model on $name as that planet once its 3D bake has failed",
    async ({ view }) => {
      const textureFor = decodeByKey();
      textureFetch.mode = "views";
      textureFetch.fails = (key) => key.startsWith("model:");
      const { layer, shown, texture, disc, reach } = drawnNamed(view);
      await until(() => expect(shown()).toEqual(ROUND));
      expect(texture("lit")).toBe(textureFor(NAMED));
      expect(reach()).toBe(disc);
      layer.destroy();
    },
  );

  it.each([
    { name: "a habitat", view: HOME, key: "model:none:wreck_entity" },
    { name: "a ring world segment", view: SEGMENT, key: "model:none:wreck_entity" },
  ])(
    "draws the 3D model $name names at once where it has landed, and asks for no surface",
    async ({ view, key }) => {
      const textureFor = decodeByKey();
      textureFetch.mode = "views";
      textureFetch.model = (each) => (each.startsWith("model:") ? PLACEMENT : undefined);
      requestTextures([key]);
      await until(() => expect(getTexture(key)).toBe(textureFor(key)));
      getTextures.mockClear();
      const { layer, shown, texture, reach } = drawnNamed(view);
      expect(shown()).toEqual(["model"]);
      expect(texture("model")).toBe(textureFor(key));
      expect(reach()).toBe(PLACEMENT.width / 2);

      requestTextures(["flag:last"]);
      await until(() => expect(getTexture("flag:last")).toBeTruthy());
      expect(getTextures.mock.calls.flat(2)).not.toContain(NAMED);
      layer.destroy();
    },
  );

  it.each([
    { name: "a planet", view: WORLD, own: "planet_disc:pc_world" },
    { name: "a class drawn from its icon", view: FLAT, own: "sprite:GFX_pc_flat" },
  ])(
    "draws the 3D model $name names in place of its disc where the model has no surface, with its ring",
    async ({ view, own }) => {
      const textureFor = decodeByKey();
      const WRECK = "model:none:wreck_entity";
      const ringed = ["ringBack", "ringFront", "ringBackStrip", "ringFrontStrip"];
      textureFetch.mode = "views";
      textureFetch.model = (key) => (key.startsWith("model:") ? PLACEMENT : undefined);
      textureFetch.fails = (key) => key === NAMED;
      const { layer, shown, texture, disc, reach, holder } = drawnNamed(view, { ring: true });
      await until(() => expect(shown()).toEqual(["model"]));
      expect(texture("model")).toBe(textureFor(WRECK));
      expect(ringed.filter((label) => part(holder, label)?.visible)).toHaveLength(2);

      // Grown with the planet, as the game draws it, and its ring round the planet itself.
      const grown = disc / PLANET_SCALED_DISC;
      const model = sprite(holder, "model");
      expect(model.scale.x * model.texture.width).toBeCloseTo(PLACEMENT.width * grown);
      expect(model.scale.y * model.texture.height).toBeCloseTo(PLACEMENT.height * grown);
      expect(reach()).toBeCloseTo((PLACEMENT.width / 2) * grown);
      viewport(layer, 0.01);
      expect(model.scale.x * model.texture.width).toBeGreaterThan(PLACEMENT.width * grown);
      layer.destroy();

      textureFetch.fails = (key) => key === NAMED || key === WRECK;
      clearTextures();
      const failed = drawnNamed(view);
      const label = own.startsWith("sprite:") ? "art" : "lit";
      await until(() => expect(failed.texture(label)).toBe(textureFor(own)));
      expect(failed.shown()).not.toContain("model");
      failed.layer.destroy();
    },
  );

  it("ends a ring world segment's wait where neither its model nor the surface it names can be made", async () => {
    decodeByKey();
    textureFetch.mode = "views";
    textureFetch.fails = () => true;
    const { layer, shown } = drawnNamed(SEGMENT);
    expect(shown()).toEqual([]);
    await until(() => expect(shown()).toEqual(["glow", "disc"]));
    layer.destroy();
  });
});

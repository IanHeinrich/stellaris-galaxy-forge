import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../../api/gamedata", () => import("../../../test/textures"));

import { BitmapText, Container, Sprite } from "pixi.js";
import { starGlyph } from "../../../lib/visual/starGlyphs";
import { clearTextures } from "../../../lib/visual/textures";
import {
  byId,
  placedNode,
  planetClassView,
  saveBody,
  starClassView,
  systemDetails,
} from "../../../test/builders";
import { textureFetch } from "../../../test/textures";
import { until } from "../../../test/wait";
import { STAR_ART_BLEND } from "../../layers/StarClusters";
import { systemContext } from "../context";
import { scenario, scenarioNode } from "../contextFixture";
import { SYSTEM, blankSceneTextures, viewport } from "../drawFixture";
import { NO_SOURCES } from "../sources";
import { BodiesLayer } from "./BodiesLayer";
import { answerFetch, decodeByKey, resetTextures, starContext } from "./bodiesFixture";

/** A glow in the colour the star's class has on the map. */
const OWN = null;

beforeEach(resetTextures);

describe("the stars of the system scene's bodies layer", () => {
  it("draws a scenario system still loading as its initializer's star, beams and no question mark", () => {
    const layer = new BodiesLayer(blankSceneTextures());
    layer.rebuild(scenario(null, null, scenarioNode("sc_pulsar")));
    viewport(layer, 2);
    const holder = layer.container.children[0] as Container;
    expect(holder.children.some((c) => c instanceof BitmapText)).toBe(false);
    expect(holder.children.map((c) => c.label)).toContain("beams");
    layer.destroy();
  });

  it("draws a star as its tinted disc in a soft added glow, then its surface in place of the disc once it lands, its art behind and a bloom on its limb", async () => {
    const textureFor = decodeByKey();
    const textures = blankSceneTextures();
    const layer = new BodiesLayer(textures);
    layer.rebuild(starContext("pc_g_star", "sc_g"));
    viewport(layer, 2);
    const star = layer.container.children[0] as Container;
    const shown = () => star.children.filter((c): c is Sprite => c instanceof Sprite && c.visible);
    const labelled = (label: string) => star.children.find((c) => c.label === label) as Sprite;

    const placeholder = [textures.corona, textures.disc, textures.halo];
    expect(shown().map((s) => s.texture)).toEqual(placeholder);
    expect(labelled("glow").blendMode).toBe("add");
    const halo = labelled("halo");
    expect(halo.blendMode).toBe("add");
    expect(halo.tint).toBe(starGlyph("sc_g", new Map()).tint);
    expect(labelled("disc").tint).toBe(starGlyph("sc_g", new Map()).tint);

    await answerFetch();
    await until(() => expect(labelled("lit").visible).toBe(true));
    const lit = labelled("lit");
    const art = labelled("art");
    expect(lit.texture).toBe(textureFor("star_disc:pc_g_star"));
    expect(shown().map((s) => s.label)).toEqual(["glow", "art", "lit", "halo"]);
    expect(art.texture).toBe(textureFor("star_class:sc_g"));
    expect(art.blendMode).toBe(STAR_ART_BLEND);
    expect(lit.scale.x).toBeGreaterThan(0);
    expect(lit.width).toBeCloseTo(labelled("disc").width);
    for (const flare of ["beams", "jets", "wisps", "wash", "haze", "aura", "bloom"]) {
      expect(labelled(flare)).toBeUndefined();
    }

    clearTextures();
    expect(shown().map((s) => s.texture)).toEqual(placeholder);
    layer.destroy();
  });

  it("keeps a star's tinted disc when the install bakes no surface for it", async () => {
    textureFetch.fails = (key) => key.startsWith("star_disc:");
    const textureFor = decodeByKey();
    const layer = new BodiesLayer(blankSceneTextures());
    layer.rebuild(starContext("pc_modded_star", "sc_modded"));
    viewport(layer, 2);
    const star = layer.container.children[0] as Container;
    const labelled = (label: string) => star.children.find((c) => c.label === label) as Sprite;

    await answerFetch();
    await until(() => expect(labelled("art").visible).toBe(true));
    expect(labelled("art").texture).toBe(textureFor("star_class:sc_modded"));
    expect(labelled("disc").visible).toBe(true);
    expect(labelled("lit").visible).toBe(false);
    layer.destroy();
  });

  /** The one star `planetClass` of `starClass`, drawn: its parts by label, and the disc's width. */
  const drawnStar = (planetClass: string, starClass: string) => {
    const layer = new BodiesLayer(blankSceneTextures());
    layer.rebuild(starContext(planetClass, starClass));
    viewport(layer, 2);
    const star = layer.container.children[0] as Container;
    const labels = star.children.map((c) => c.label);
    const labelled = (label: string) => star.children.find((c) => c.label === label) as Sprite;
    const all = (label: string) =>
      star.children.filter((c): c is Sprite => c instanceof Sprite && c.label === label);
    return { layer, labels, labelled, all, disc: labelled("disc").width };
  };

  /**
   * A pale wash and a strong near-white bloom round the limb over the surface, and a bloom on each
   * end of the star's lights, over the limb and above them all.
   */
  const expectBloomsOnTheLimb = (star: ReturnType<typeof drawnStar>, rotation: number) => {
    const lit = star.labels.indexOf("lit");
    expect(star.labels.indexOf("wash")).toBeGreaterThan(lit);
    expect(star.labels.indexOf("halo")).toBeGreaterThan(star.labels.indexOf("wash"));
    expect(star.labelled("wash").blendMode).toBe("add");
    const lettered = drawnStar("pc_g_star", "sc_g");
    expect(star.labelled("halo").alpha).toBeGreaterThan(lettered.labelled("halo").alpha);
    lettered.layer.destroy();
    const blooms = star.all("bloom");
    expect(blooms).toHaveLength(2);
    for (const bloom of blooms) {
      expect(star.labels.indexOf("bloom")).toBeGreaterThan(star.labels.indexOf("halo"));
      expect(bloom.blendMode).toBe("add");
      expect(Math.hypot(bloom.x, bloom.y)).toBeCloseTo(star.disc / 2);
      const along = Math.atan2(bloom.y, bloom.x);
      expect(Math.abs(Math.sin(along - rotation))).toBeCloseTo(0);
    }
  };

  it("passes a pulsar's two thin beams behind it on a slant, blooming where they leave the limb, in a large swirl of haze", () => {
    const star = drawnStar("pc_pulsar", "sc_pulsar");
    const beams = star.labelled("beams");
    expect(star.labels.indexOf("beams")).toBeLessThan(star.labels.indexOf("disc"));
    expect(beams.blendMode).toBe("add");
    expect(beams.rotation % (Math.PI / 2)).not.toBeCloseTo(0);
    expectBloomsOnTheLimb(star, beams.rotation);
    const haze = star.labelled("haze");
    expect(star.labels.indexOf("haze")).toBeLessThan(star.labels.indexOf("disc"));
    expect(haze.blendMode).toBe("add");
    expect(star.labelled("jets")).toBeUndefined();
    star.layer.destroy();
  });

  it("sends a neutron star's broad jets up and down behind it, blazing over both poles, in a wide blue glow with faint wisps flung far out", () => {
    const star = drawnStar("pc_neutron_star", "sc_neutron_star");
    const jets = star.labelled("jets");
    expect(star.labels.indexOf("jets")).toBeLessThan(star.labels.indexOf("disc"));
    expect(jets.rotation).toBeCloseTo(Math.PI / 2);
    expect(jets.width).toBeGreaterThan(2 * star.disc);
    expect(jets.height).toBeGreaterThan(star.disc);
    expectBloomsOnTheLimb(star, jets.rotation);
    const wisps = star.labelled("wisps");
    expect(star.labels.indexOf("wisps")).toBeLessThan(star.labels.indexOf("disc"));
    expect(wisps.blendMode).toBe("add");
    expect(star.labelled("aura").blendMode).toBe("add");
    expect(star.labels.indexOf("aura")).toBeLessThan(star.labels.indexOf("disc"));
    expect(star.labelled("beams")).toBeUndefined();
    star.layer.destroy();
  });

  it("draws a black hole black, its swirl behind the disc and no ring or glow round it", () => {
    const ctx = systemContext({
      ...NO_SOURCES,
      id: SYSTEM,
      systems: byId(placedNode(SYSTEM, 0, 0)),
      details: systemDetails({
        id: SYSTEM,
        planets: [{ ...saveBody(1, "pc_black_hole", [0, 0], 0, 16), star_class: "sc_black_hole" }],
      }),
      starClasses: new Map([["sc_black_hole", starClassView("sc_black_hole", "pc_black_hole")]]),
    });
    const layer = new BodiesLayer(blankSceneTextures());
    layer.rebuild(ctx);
    viewport(layer, 2);
    const hole = layer.container.children[0] as Container;
    const labels = hole.children.map((c) => c.label);
    expect(labels).not.toContain("glow");
    expect(labels.indexOf("art")).toBeLessThan(labels.indexOf("disc"));
    const disc = hole.children.find((c) => c.label === "disc") as Sprite;
    expect(disc.tint).toBe(0x000000);
    expect(labels).not.toContain("halo");
    layer.destroy();
  });

  /** The star `planetClass` of `starClass` whose save names `model`, drawn once its art lands. */
  const modelledStar = async (planetClass: string, starClass: string, model: string | null) => {
    const textureFor = decodeByKey();
    const star = (key: string) => planetClassView(key);
    const layer = new BodiesLayer(blankSceneTextures());
    layer.rebuild(
      systemContext({
        ...NO_SOURCES,
        id: SYSTEM,
        systems: byId(placedNode(SYSTEM, 0, 0)),
        details: systemDetails({
          id: SYSTEM,
          planets: [
            {
              ...saveBody(1, planetClass, [0, 0], 0, 16),
              star_class: starClass,
              entity_name: model ?? undefined,
            },
          ],
        }),
        planetClasses: new Map([
          ["pc_g_star", { ...star("pc_g_star"), atmosphere_color: "#b27936" }],
          ["pc_t_star", { ...star("pc_t_star"), draws_as_planet: true }],
          ["pc_rift_star", { ...star("pc_rift_star"), astral_rift: true }],
          [
            "pc_black_hole",
            { ...star("pc_black_hole"), star_model: "hole_entity", atmosphere_color: "#ffedde" },
          ],
          ["pc_pulsar", { ...star("pc_pulsar"), star_model: "pulsar_entity" }],
        ]),
        starClasses: new Map(
          [
            ["sc_g", "pc_g_star"],
            ["sc_t", "pc_t_star"],
            ["sc_rift", "pc_rift_star"],
            ["sc_black_hole", "pc_black_hole"],
            ["sc_pulsar", "pc_pulsar"],
          ].map(([key, body]) => [key, starClassView(key, body)]),
        ),
      }),
    );
    viewport(layer, 2);
    await answerFetch();
    const holder = layer.container.children[0] as Container;
    const labelled = (label: string) => holder.children.find((c) => c.label === label) as Sprite;
    await until(() => expect(labelled("art").visible).toBe(true));
    return { layer, labelled, labels: holder.children.map((c) => c.label), textureFor };
  };

  it("gives a star with a pulsar's model the beams about its own surface, with no wash over it", async () => {
    const { layer, labelled, labels, textureFor } = await modelledStar(
      "pc_g_star",
      "sc_g",
      "pulsar_entity",
    );
    expect(labels).toContain("beams");
    expect(labels).not.toContain("wash");
    expect(labelled("glow").tint).toBe(starGlyph("sc_g", new Map()).tint);
    await until(() => expect(labelled("lit").texture).toBe(textureFor("star_disc:pc_g_star")));
    expect(labelled("art").texture).toBe(textureFor("star_class:sc_pulsar"));
    layer.destroy();
  });

  it("draws a star with a black hole's model as the hole, its swirl in a light shade of the star's colour", async () => {
    const { layer, labelled, labels, textureFor } = await modelledStar(
      "pc_g_star",
      "sc_g",
      "hole_entity",
    );
    expect(labels).not.toContain("glow");
    expect(labelled("disc").tint).toBe(0x000000);
    expect(labelled("art").texture).toBe(textureFor("star_class:sc_black_hole"));
    expect(labelled("art").tint).toBe(0xffd6a6);
    layer.destroy();
  });

  it.each([
    ["a G star's beams halfway to its own light", "pc_g_star", "sc_g", "pulsar_entity", 0xe7c9a6],
    ["a pulsar's own beams as they are", "pc_pulsar", "sc_pulsar", "pulsar_entity", 0xcfe4ff],
    [
      "the beams on a star with no light of its own as they are",
      "pc_rift_star",
      "sc_rift",
      "pulsar_entity",
      0xcfe4ff,
    ],
  ])("tints %s", async (_, planetClass, starClass, model, tint) => {
    const { layer, labelled } = await modelledStar(planetClass, starClass, model);
    expect(labelled("beams").tint).toBe(tint);
    layer.destroy();
  });

  it.each([
    ["a black hole", "pc_black_hole", "sc_black_hole", "pulsar_entity", 0xffedde],
    ["an astral rift", "pc_rift_star", "sc_rift", "pulsar_entity", OWN],
    ["a black hole", "pc_black_hole", "sc_black_hole", "crisis_star_entity", 0xffedde],
    ["an astral rift", "pc_rift_star", "sc_rift", "crisis_star_entity", OWN],
  ])(
    "leaves the middle of %s (%s, %s) dark with the model %s, in its own glow",
    async (_, planetClass, starClass, model, light) => {
      const { layer, labelled, labels } = await modelledStar(planetClass, starClass, model);
      expect(labels).not.toContain("lit");
      expect([labelled("disc").visible, labelled("disc").tint]).toEqual([true, 0x000000]);
      const glow = light === OWN ? starGlyph(starClass, new Map()).tint : light;
      expect(labelled("glow").tint).toBe(glow);
      layer.destroy();
    },
  );

  it("draws an astral rift with its own model as a star", async () => {
    const { layer, labelled, textureFor } = await modelledStar("pc_rift_star", "sc_rift", null);
    await until(() => expect(labelled("lit").texture).toBe(textureFor("star_disc:pc_rift_star")));
    layer.destroy();
  });

  it.each([
    ["takes a pulsar's beams off with a model that throws none", "crisis_star_entity", []],
    ["keeps them with its own class's model", "pulsar_entity", ["beams", "wash"]],
  ])("%s", async (_, model, lights) => {
    const { layer, labels } = await modelledStar("pc_pulsar", "sc_pulsar", model);
    expect(labels.filter((label) => ["beams", "wash"].includes(label))).toEqual(lights);
    layer.destroy();
  });

  it.each([
    ["shows a pulsar's model on a star whose class the install lacks", "pulsar_entity", ["beams"]],
    ["leaves such a star as it is with a model it lacks too", "from_a_mod", []],
  ])("%s", async (_, model, lights) => {
    const { layer, labels } = await modelledStar("pc_of_a_mod_off", "sc_g", model);
    expect(labels.filter((label) => label === "beams")).toEqual(lights);
    layer.destroy();
  });

  it("draws a brown dwarf with a planet's model as that planet", async () => {
    const { layer, labelled, textureFor } = await modelledStar("pc_t_star", "sc_t", "ocean_entity");
    await until(() =>
      expect(labelled("lit").texture).toBe(textureFor("planet_model:ocean_entity")),
    );
    layer.destroy();
  });
});

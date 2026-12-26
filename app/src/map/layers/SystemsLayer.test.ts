import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { until } from "../../test/wait";

vi.mock("../../api/gamedata", () => import("../../test/textures"));

import { Texture, type Renderer } from "pixi.js";
import {
  clearTextures,
  getTexture,
  requestTextures,
  setTextureDecoder,
} from "../../lib/visual/textures";
import { starClassView } from "../../test/builders";
import { flush } from "../../test/flush";
import { resetTextureFetch, textureFetch } from "../../test/textures";
import { DrawnPositions } from "../drawnPositions";
import { dead, dragOf, mapContext, mapNode, textured } from "./fixture";
import { SystemsLayer } from "./SystemsLayer";

const renderer = { generateTexture: () => Texture.EMPTY } as unknown as Renderer;
const STAR = "star_class:sc_g";

beforeEach(() => {
  textureFetch.mode = "views";
  setTextureDecoder(() => Promise.resolve(Texture.EMPTY));
});

afterEach(() => {
  setTextureDecoder(null);
  resetTextureFetch();
  clearTextures();
  vi.restoreAllMocks();
});

describe("the galaxy map's systems layer as textures land", () => {
  it("places its systems again for a star texture and for no other", async () => {
    const drawn = new DrawnPositions();
    const placed = vi.spyOn(drawn, "y");
    const layer = new SystemsLayer(renderer, drawn);
    const nodes = Array.from({ length: 5 }, (_, i) => mapNode(i, i * 10, `S${i}`));
    layer.rebuild(mapContext(nodes, { starClasses: new Map([["sc_g", starClassView("sc_g")]]) }));
    await until(() => expect(getTexture(STAR)).toBeDefined());

    placed.mockClear();
    requestTextures(["model:gateway:yaw90", "icon:megastructure"]);
    await until(() => expect(getTexture("icon:megastructure")).toBeDefined());
    expect(placed).not.toHaveBeenCalled();

    clearTextures();
    expect(placed).toHaveBeenCalled();
  });

  it("shows a star's art that was on its way when the textures were dropped, as a load of game data drops them", async () => {
    setTextureDecoder((view) => Promise.resolve(new Texture({ label: view.key })));
    const layer = new SystemsLayer(renderer, new DrawnPositions());
    layer.rebuild(
      mapContext([mapNode(1, 0, "S1")], {
        starClasses: new Map([["sc_g", starClassView("sc_g")]]),
      }),
    );
    clearTextures();
    await until(() =>
      expect(textured(layer.container).map(({ texture }) => texture.label)).toEqual([STAR]),
    );
    layer.destroy();
  });

  it("keeps a dragged star's ghost fit to be drawn when the textures are dropped", async () => {
    setTextureDecoder((view) => Promise.resolve(new Texture({ label: view.key })));
    const positions = new DrawnPositions();
    const layer = new SystemsLayer(renderer, positions);
    positions.onDrag((change) => layer.onDrawn(change));
    layer.rebuild(
      mapContext([mapNode(1, 0, "S1")], {
        starClasses: new Map([["sc_g", starClassView("sc_g")]]),
      }),
    );
    const drawnFrom = () =>
      textured(layer.container).filter(({ texture }) => texture.label === STAR).length;
    await until(() => expect(drawnFrom()).toBe(1));
    positions.setDrag(dragOf({ id: 1, x: 20, y: 0 }));
    expect(drawnFrom()).toBe(2);

    clearTextures();
    await flush();
    expect(dead(layer.container)).toEqual([]);
    layer.destroy();
  });
});

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { Texture } from "pixi.js";
import type { TextureView } from "../../generated/TextureView";

vi.mock("../../api/gamedata", () => import("../../test/textures"));

import * as api from "../../api/gamedata";
import { resetTextureFetch, textureFetch, textureView } from "../../test/textures";
import {
  clearTextures,
  firstTextureUrl,
  getTexture,
  onTextures,
  requestTextures,
  setTextureDecoder,
} from "./textures";
import { detail } from "../../test/builders";

const getTextures = vi.mocked(api.getTextures);

/** Stands in for a decoded picture, which no test has a browser to decode. */
function fakeTexture(key: string): Texture {
  return new Texture({ label: key });
}

beforeEach(() => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  clearTextures();
  setTextureDecoder(async (view) => fakeTexture(view.key));
  resetTextureFetch();
  textureFetch.mode = "views";
  textureFetch.fails = (key) => key.startsWith("bad:");
});

afterEach(() => {
  setTextureDecoder(null);
  vi.useRealTimers();
});

describe("requestTextures", () => {
  it("sends every request made in the same tick as one call and caches what lands", async () => {
    const landed = vi.fn<(keys: string[]) => void>();
    const off = onTextures(landed);
    requestTextures(["star_class:g", "star_class:k"]);
    requestTextures(["star_class:k", "flag:1"]);
    expect(getTextures).not.toHaveBeenCalled();
    expect(getTexture("star_class:g")).toBeUndefined();

    await vi.advanceTimersByTimeAsync(0);
    expect(getTextures).toHaveBeenCalledTimes(1);
    expect(getTextures).toHaveBeenCalledWith(["star_class:g", "star_class:k", "flag:1"]);
    expect(landed).toHaveBeenCalledTimes(1);
    expect(landed).toHaveBeenCalledWith(["star_class:g", "star_class:k", "flag:1"]);
    expect(getTexture("star_class:g")?.label).toBe("star_class:g");

    off();
    requestTextures(["star_class:g", "flag:2"]);
    await vi.advanceTimersByTimeAsync(0);
    expect(getTextures).toHaveBeenLastCalledWith(["flag:2"]);
    expect(landed).toHaveBeenCalledTimes(1);
  });

  it("chunks a large request into calls of at most 100 keys", async () => {
    requestTextures(Array.from({ length: 250 }, (_, i) => `flag:${i}`));
    await vi.advanceTimersByTimeAsync(0);
    expect(getTextures).toHaveBeenCalledTimes(3);
    expect(getTextures.mock.calls.map(([keys]) => keys.length)).toEqual([100, 100, 50]);
  });

  it("fetches a portrait on its own, so nothing asked for with it waits for the bake", async () => {
    requestTextures(["star_class:g", "portrait:human:tex2", "flag:1"]);
    await vi.advanceTimersByTimeAsync(0);
    const calls = getTextures.mock.calls.map(([keys]) => keys);
    expect(calls).toHaveLength(2);
    expect(calls).toContainEqual(["portrait:human:tex2"]);
    expect(calls).toContainEqual(["star_class:g", "flag:1"]);
  });

  it("caches a key that failed as null and never asks for it again", async () => {
    const landed = vi.fn<(keys: string[]) => void>();
    onTextures(landed);
    requestTextures(["bad:one", "star_class:g"]);
    await vi.advanceTimersByTimeAsync(0);
    expect(getTexture("bad:one")).toBeNull();
    expect(landed).toHaveBeenCalledWith(["bad:one", "star_class:g"]);

    requestTextures(["bad:one"]);
    await vi.advanceTimersByTimeAsync(0);
    expect(getTextures).toHaveBeenCalledTimes(1);
  });

  it("asks again key by key when a call of several fails as a whole", async () => {
    getTextures.mockRejectedValueOnce({ kind: "io", message: detail("the call failed") });
    requestTextures(["model:none:a_entity", "model:none:b_entity"]);
    await vi.advanceTimersByTimeAsync(0);
    expect(getTextures.mock.calls.map(([keys]) => keys)).toEqual([
      ["model:none:a_entity", "model:none:b_entity"],
      ["model:none:a_entity"],
      ["model:none:b_entity"],
    ]);
    expect(getTexture("model:none:a_entity")).not.toBeNull();
    expect(getTexture("model:none:b_entity")).not.toBeNull();
  });

  it("a rejected call settles its keys as null", async () => {
    getTextures.mockRejectedValueOnce({ kind: "no_session", message: detail("no game data") });
    requestTextures(["star_class:g", "star_class:k"]);
    await vi.advanceTimersByTimeAsync(0);
    expect(getTextures).toHaveBeenCalledTimes(1);
    expect(getTexture("star_class:g")).toBeNull();
    expect(getTexture("star_class:k")).toBeNull();
  });
});

describe("firstTextureUrl", () => {
  const png = (key: string): TextureView => ({
    ...textureView(key),
    png_base64: "AAAA",
  });

  it("waits on a key still loading instead of showing a later one, and passes over one that failed", async () => {
    const keys = ["bad:disc", "sprite:icon", "sprite:generic"];
    getTextures.mockResolvedValueOnce([png("sprite:icon")]);
    requestTextures(["sprite:icon"]);
    await vi.advanceTimersByTimeAsync(0);
    expect(firstTextureUrl(["planet_disc:x", "sprite:icon"])).toBeUndefined();

    requestTextures(["bad:disc"]);
    await vi.advanceTimersByTimeAsync(0);
    expect(firstTextureUrl(keys)).toBe("data:image/png;base64,AAAA");
    expect(firstTextureUrl(["bad:disc", "sprite:generic"])).toBeUndefined();
    expect(firstTextureUrl(["", "sprite:icon"])).toBe("data:image/png;base64,AAAA");
  });
});

describe("clearTextures", () => {
  it("forgets every key, tells listeners before freeing the textures, and drops answers still in flight", async () => {
    requestTextures(["star_class:g"]);
    await vi.advanceTimersByTimeAsync(0);
    const texture = getTexture("star_class:g")!;
    const freed = vi.fn();
    texture.source.on("unload", freed);

    let finish!: (views: TextureView[]) => void;
    getTextures.mockReturnValueOnce(new Promise((r) => (finish = r)));
    requestTextures(["flag:1"]);
    await vi.advanceTimersByTimeAsync(0);

    const heard: Array<{ keys: string[]; freed: number }> = [];
    const off = onTextures((keys) => heard.push({ keys, freed: freed.mock.calls.length }));
    clearTextures();
    off();
    expect(getTexture("star_class:g")).toBeUndefined();
    expect(heard).toEqual([{ keys: ["star_class:g", "flag:1"], freed: 0 }]);
    await vi.advanceTimersByTimeAsync(0);
    expect(freed).toHaveBeenCalledTimes(1);

    finish([textureView("flag:1")]);
    await vi.advanceTimersByTimeAsync(0);
    expect(getTexture("flag:1")).toBeUndefined();

    requestTextures(["star_class:g"]);
    await vi.advanceTimersByTimeAsync(0);
    expect(getTextures).toHaveBeenCalledTimes(3);
  });

  it("leaves a texture that something still shows fit to be drawn", async () => {
    requestTextures(["star_class:g"]);
    await vi.advanceTimersByTimeAsync(0);
    const held = getTexture("star_class:g")!;
    const { source } = held;
    clearTextures();
    await vi.advanceTimersByTimeAsync(0);
    expect(held.destroyed).toBe(false);
    expect(held.source).toBe(source);
    expect(source.destroyed).toBe(false);
  });
});

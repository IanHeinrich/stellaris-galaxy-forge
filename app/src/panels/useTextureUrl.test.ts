import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { Texture } from "pixi.js";

vi.mock("react", async () => ({
  ...(await (await import("../test/hookHost")).hostedReact()),
  useSyncExternalStore: (_subscribe: unknown, snapshot: () => unknown) => snapshot(),
}));
vi.mock("../api/gamedata", () => import("../test/textures"));

import { hookHost } from "../test/hookHost";
import { getTextures, resetTextureFetch, textureFetch } from "../test/textures";
import { clearTextures, getTexture, setTextureDecoder } from "../lib/visual/textures";
import { useTextureUrl } from "./useTextureUrl";

/** How often `key` was asked for. */
const asked = (key: string) => getTextures.mock.calls.flat(2).filter((k) => k === key).length;
const settle = () => vi.advanceTimersByTimeAsync(0);

beforeEach(() => {
  vi.useFakeTimers();
  clearTextures();
  getTextures.mockClear();
  resetTextureFetch();
  setTextureDecoder(async (view) => new Texture({ label: view.key }));
});

afterEach(() => {
  setTextureDecoder(null);
  vi.useRealTimers();
});

// The answer is undefined before and after the clear, so React has no reason to render again.
describe("a picture with no answer when the textures are cleared", () => {
  it("is asked for again when it had failed", async () => {
    textureFetch.mode = "views";
    textureFetch.fails = () => true;
    const { render } = hookHost(() => useTextureUrl(["flag:failed"]));
    expect(render()).toBeUndefined();
    await settle();
    expect(asked("flag:failed")).toBe(1);
    expect(getTexture("flag:failed")).toBeNull();

    textureFetch.fails = () => false;
    clearTextures();
    await settle();
    expect(asked("flag:failed")).toBe(2);
    expect(getTexture("flag:failed")?.label).toBe("flag:failed");
  });

  it("is asked for again when it was on its way", async () => {
    textureFetch.mode = "never";
    const { render } = hookHost(() => useTextureUrl(["flag:loading"]));
    render();
    await settle();
    expect(asked("flag:loading")).toBe(1);

    textureFetch.mode = "views";
    clearTextures();
    await settle();
    expect(asked("flag:loading")).toBe(2);
    expect(getTexture("flag:loading")?.label).toBe("flag:loading");
  });
});

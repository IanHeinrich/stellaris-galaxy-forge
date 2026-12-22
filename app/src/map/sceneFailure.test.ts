import type { Renderer } from "pixi.js";
import { Texture } from "pixi.js";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const held = vi.hoisted(() => {
  const listeners = new Set<object>();
  return {
    listeners,
    /** How many more listeners are taken before one is refused. */
    left: Infinity,
    listen(): () => void {
      if (held.left-- <= 0) throw new Error("no room");
      const listener = {};
      listeners.add(listener);
      return () => void listeners.delete(listener);
    },
  };
});

vi.mock("../api/ipc");
vi.mock("../api/invoke");
vi.mock("../api/gamedata", () => import("../test/textures"));
vi.mock("../lib/visual/textures", async (original) => ({
  ...(await original<typeof import("../lib/visual/textures")>()),
  onTextures: held.listen,
}));
vi.mock("../lib/i18n", async (original) => ({
  ...(await original<typeof import("../lib/i18n")>()),
  onTextChange: held.listen,
}));

import { logAppError } from "../api/invoke";
import { stubWindowKeys } from "../test/canvas";
import { GalaxyScene } from "./GalaxyScene";
import { SystemsLayer } from "./layers/SystemsLayer";
import { PickIndex } from "./picking/pickIndex";
import { stubTextMeasurement } from "./system/drawFixture";
import { SystemScene } from "./system/SystemScene";

stubTextMeasurement();

const ERROR = new Error("no such star");
const throws = () => {
  throw ERROR;
};

const generateTexture = vi.fn(() => new Texture());
const renderer = { width: 800, height: 600, generateTexture } as unknown as Renderer;

const onCanvas = new Set<string>();
const canvas = {
  style: {},
  addEventListener: (type: string) => void onCanvas.add(type),
  removeEventListener: (type: string) => void onCanvas.delete(type),
} as unknown as HTMLCanvasElement;

beforeEach(() => {
  stubWindowKeys();
  vi.stubGlobal(
    "Worker",
    class {
      postMessage(): void {}
      terminate(): void {}
    },
  );
  held.left = Infinity;
  held.listeners.clear();
  onCanvas.clear();
  vi.mocked(logAppError).mockClear();
});

afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
  expect([...onCanvas]).toEqual([]);
  expect(held.listeners.size).toBe(0);
  expect(logAppError).not.toHaveBeenCalled();
});

describe("a galaxy scene that can't be made leaves no listener behind", () => {
  it("when a layer can't be drawn", () => {
    vi.spyOn(SystemsLayer.prototype, "rebuild").mockImplementation(throws);
    expect(() => new GalaxyScene(renderer, canvas)).toThrow(ERROR);
  });

  it("when the pointer can't follow the galaxy", () => {
    vi.spyOn(PickIndex.prototype, "build").mockImplementation(throws);
    expect(() => new GalaxyScene(renderer, canvas)).toThrow(ERROR);
  });

  it("nor does one that was made and taken down", () => {
    const scene = new GalaxyScene(renderer, canvas);
    expect(held.listeners.size).toBeGreaterThan(0);
    scene.dispose();
  });
});

describe("a system scene that can't be made leaves no listener behind", () => {
  it("when its textures can't be baked", () => {
    generateTexture.mockImplementationOnce(throws);
    expect(() => new SystemScene(renderer, canvas)).toThrow(ERROR);
  });

  it.each([2, 3, 4, 5, 6, 7, 8])("when it fails with %i held", (count) => {
    held.left = count;
    expect(() => new SystemScene(renderer, canvas)).toThrow("no room");
  });

  it("nor does one that was made and taken down", () => {
    const scene = new SystemScene(renderer, canvas);
    expect(held.listeners.size).toBe(9);
    scene.dispose();
  });
});

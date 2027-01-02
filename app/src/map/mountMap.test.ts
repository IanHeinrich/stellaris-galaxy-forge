import type { ApplicationOptions } from "pixi.js";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const made = vi.hoisted(() => ({
  init: vi.fn<(options: Partial<ApplicationOptions>) => Promise<void>>(),
  destroy: vi.fn<() => void>(),
  dispose: vi.fn<() => void>(),
  build: vi.fn<() => void>(),
  update: vi.fn<(time: number) => void>(),
  setCursor: vi.fn<(mode: string) => void>(),
  apps: [] as {
    ticker: { update(time: number): void };
    renderer: { events: { setCursor(mode: string): void } };
  }[],
}));

vi.mock("../api/invoke");
vi.mock("pixi.js/unsafe-eval", () => ({}));
vi.mock("pixi.js", () => ({
  Application: class {
    canvas = "canvas";
    ticker = { update: made.update };
    renderer = { events: { setCursor: made.setCursor } };
    init = made.init;
    destroy = made.destroy;
    constructor() {
      made.apps.push(this);
    }
  },
}));
vi.mock("./displayScale", () => ({ drawnScale: () => 1, followDisplayScale: () => () => {} }));
vi.mock("./MapController", () => ({
  MapController: class {
    dispose = made.dispose;
    constructor() {
      made.build();
    }
  },
}));

import { logAppError } from "../api/invoke";
import { flush } from "../test/flush";
import { guarded } from "./mapFailure";
import { mountMap } from "./mountMap";

const ERROR = new Error("lost context");
const throws = () => {
  throw ERROR;
};

const onFail = vi.fn<(error: unknown) => void>();
const appendChild = vi.fn();
let stop: () => void;

async function mounted(): Promise<void> {
  stop = mountMap({ appendChild } as unknown as HTMLElement, onFail);
  await flush();
}

beforeEach(() => {
  vi.resetAllMocks();
  made.apps.length = 0;
  made.init.mockResolvedValue();
});

afterEach(() => stop());

describe("the map's start and end", () => {
  it("takes down the controller before the canvas, once", async () => {
    await mounted();
    expect(appendChild).toHaveBeenCalledWith("canvas");
    stop();
    stop();
    expect(made.dispose).toHaveBeenCalledTimes(1);
    expect(made.destroy).toHaveBeenCalledTimes(1);
    expect(made.dispose.mock.invocationCallOrder[0]).toBeLessThan(
      made.destroy.mock.invocationCallOrder[0],
    );
    expect(onFail).not.toHaveBeenCalled();
  });

  it("destroys a canvas that is ready only after the map was taken down", async () => {
    stop = mountMap({ appendChild } as unknown as HTMLElement, onFail);
    stop();
    await flush();
    expect(made.destroy).toHaveBeenCalledTimes(1);
    expect(appendChild).not.toHaveBeenCalled();
  });
});

it("leaves the pointer on the map, and its cursor, to the scene shown", async () => {
  await mounted();
  expect(made.init.mock.lastCall?.[0].eventFeatures).toMatchObject({
    move: false,
    globalMove: false,
    click: false,
  });
  made.apps[0].renderer.events.setCursor("help");
  expect(made.setCursor).not.toHaveBeenCalled();
});

describe("a map that fails", () => {
  it("tells when Pixi can't start", async () => {
    made.init.mockRejectedValue(ERROR);
    await mounted();
    expect(onFail.mock.calls).toEqual([[ERROR]]);
  });

  it("leaves no canvas when the scenes can't be made", async () => {
    made.build.mockImplementation(throws);
    await mounted();
    expect(onFail.mock.calls).toEqual([[ERROR]]);
    expect(made.destroy).toHaveBeenCalledTimes(1);
  });

  it("takes itself down when a frame can't be drawn, and tells once", async () => {
    await mounted();
    made.update.mockImplementation(throws);
    made.apps[0].ticker.update(16);
    made.apps[0].ticker.update(32);
    expect(onFail.mock.calls).toEqual([[ERROR]]);
    expect(made.dispose).toHaveBeenCalledTimes(1);
    expect(made.destroy).toHaveBeenCalledTimes(1);
  });

  it("does the same when a store's change can't be drawn, without failing the change", async () => {
    await mounted();
    guarded(throws);
    expect(made.destroy).not.toHaveBeenCalled();
    await flush();
    expect(onFail.mock.calls).toEqual([[ERROR]]);
    expect(made.destroy).toHaveBeenCalledTimes(1);
    expect(() => guarded(throws)).toThrow(ERROR);
  });

  it("destroys the canvas even when the controller can't let go", async () => {
    made.dispose.mockImplementation(throws);
    await mounted();
    stop();
    expect(made.destroy).toHaveBeenCalledTimes(1);
    expect(logAppError).toHaveBeenCalledTimes(1);
  });
});

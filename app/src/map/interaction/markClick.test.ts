import { type BitmapText, Container, Matrix } from "pixi.js";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../api/gamedata", () => import("../../test/textures"));

import type { Pt } from "../../lib/geometry/pt";
import { useLGateStore } from "../../store/galaxy/lgateStore";
import { useMapChromeStore } from "../../store/mapChromeStore";
import { useToolStore } from "../../store/toolStore";
import { systemNode } from "../../test/builders";
import { childByLabel, mapContext, mapNode, stubTextMeasurement } from "../layers/fixture";
import { LClusterLayer } from "../layers/GuideLayers";
import { installControllerHooks, key, mapOver } from "./controllerHarness";

installControllerHooks();
stubTextMeasurement();

describe("a click on the L-Cluster's link", () => {
  let map: ReturnType<typeof mapOver>;
  let link: Pt;
  const away = (at: Pt) => ({ x: at.x, y: at.y + 200 });
  const fire = (type: string, at: Pt, extra: Partial<PointerEvent> = {}) =>
    map.surface.fire(type, at.x, at.y, extra);
  const revealed = () => useLGateStore.getState().revealed;

  beforeEach(() => {
    // Nothing renders here, so a mark's place is worked out when it is asked for.
    vi.spyOn(Container.prototype, "worldTransform", "get").mockImplementation(function (
      this: Container,
    ) {
      return this.getGlobalTransform(new Matrix(), false);
    });
    useLGateStore.setState({ revealed: false });
    useToolStore.setState({ tool: "select" });
    const layer = new LClusterLayer();
    map = mapOver([systemNode({ id: 1 })], [layer]);
    const lgate = { outcome: "l_drakes", opened: false } as const;
    layer.rebuild(mapContext([mapNode(0, 0, "S0")], { lgate }));
    const { x, y } = layer.circle!;
    map.cam.panBy(-x * map.cam.scale, -y * map.cam.scale);
    layer.onViewport(map.cam);
    const at = map.cam.worldTransform({ x: 0, y: 0, scaleX: 1, scaleY: 1 });
    map.root.position.set(at.x, at.y);
    map.root.scale.set(at.scaleX, at.scaleY);
    const text = childByLabel(layer.container, "lgateLink") as BitmapText;
    const { minX, minY, maxX, maxY } = text.getLocalBounds();
    const middle = text.toGlobal({ x: (minX + maxX) / 2, y: (minY + maxY) / 2 });
    link = { x: middle.x, y: middle.y };
    fire("pointermove", link);
  });

  afterEach(() => vi.restoreAllMocks());

  it("shows the outcome once the left button is let go on it", () => {
    expect(map.surface.style.cursor).toBe("pointer");
    fire("pointerdown", link);
    expect(revealed()).toBe(false);
    fire("pointerup", link);
    expect(revealed()).toBe(true);
  });

  it("does nothing unless it was both pressed and let go on the link", () => {
    fire("pointerdown", link);
    fire("pointermove", away(link));
    fire("pointerup", away(link));
    fire("pointerdown", away(link));
    fire("pointermove", link);
    fire("pointerup", link);
    fire("pointerdown", link);
    fire("pointercancel", link);
    fire("pointerup", link);
    expect(revealed()).toBe(false);
  });

  it("is dropped by Escape and by a change of tool", () => {
    fire("pointerdown", link);
    expect(key("keydown", "Escape")()).toBe(true);
    fire("pointerup", link);
    fire("pointerdown", link);
    useToolStore.setState({ tool: "paint" });
    useToolStore.setState({ tool: "select" });
    fire("pointerup", link);
    expect(revealed()).toBe(false);
  });

  it("opens the map's menu with the right button", () => {
    fire("pointerdown", link, { button: 2 });
    fire("pointerup", link, { button: 2 });
    expect(useMapChromeStore.getState().contextMenu?.target).toMatchObject({ kind: "space" });
    expect(revealed()).toBe(false);
  });

  it("pans the map with the middle button", () => {
    const { x } = map.cam;
    fire("pointerdown", link, { button: 1, buttons: 4 });
    fire("pointermove", { x: link.x + 50, y: link.y }, { buttons: 4 });
    expect(map.cam.x).not.toBe(x);
    fire("pointerup", link, { button: 1, buttons: 0 });
    expect(revealed()).toBe(false);
  });

  it("goes to the tool in hand, which hides that the link answers", () => {
    useToolStore.setState({ tool: "connect" });
    fire("pointermove", link);
    expect(useMapChromeStore.getState().tooltip).toBeNull();
    fire("pointerdown", link);
    expect(key("keydown", "Escape")()).toBe(true);
    fire("pointerdown", link);
    fire("pointerup", link);
    expect(revealed()).toBe(false);
  });
});

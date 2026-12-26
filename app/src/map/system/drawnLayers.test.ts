import { expect, it, vi } from "vitest";

vi.mock("../../api/gamedata", () => import("../../test/textures"));

import { Camera } from "../Camera";
import { systemContext } from "./context";
import { blankSceneTextures, stubTextMeasurement } from "./drawFixture";
import { orbitFrame } from "./dragFixture";
import { addDrawnLayers } from "./drawnLayers";
import type { BodiesLayer } from "./layers/BodiesLayer";
import type { SystemLayer } from "./layers/SystemLayer";

stubTextMeasurement();

it("draws a system's bodies with no pointer, name plates, handles or highlights", () => {
  const ctx = systemContext(orbitFrame());
  const layers: SystemLayer[] = [];
  addDrawnLayers(blankSceneTextures(), (layer) => layers.push(layer));
  const cam = new Camera();
  cam.setViewport(320, 200);
  cam.fit(ctx.viewRadius);
  for (const layer of layers) {
    layer.rebuild(ctx);
    layer.onViewport?.(cam);
  }
  const names = layers.map((layer) => layer.constructor.name);
  expect(names).toEqual([
    "NebulaLayer",
    "OrbitsLayer",
    "RolledLayer",
    "BeltsLayer",
    "ExitsLayer",
    "RadiiLayer",
    "BodiesLayer",
    "StructuresLayer",
    "WormholesLayer",
    "LocksLayer",
  ]);
  const bodies = layers[names.indexOf("BodiesLayer")] as BodiesLayer;
  expect(bodies.container.children.length).toBeGreaterThan(0);
  for (const layer of layers) layer.destroy();
});

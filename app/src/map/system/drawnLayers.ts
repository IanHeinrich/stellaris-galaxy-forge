import { BeltsLayer } from "./layers/BeltsLayer";
import { BodiesLayer } from "./layers/BodiesLayer";
import { ExitsLayer } from "./layers/ExitsLayer";
import { LocksLayer } from "./layers/LocksLayer";
import { NebulaLayer } from "./layers/NebulaLayer";
import { OrbitsLayer } from "./layers/OrbitsLayer";
import { RadiiLayer } from "./layers/RadiiLayer";
import { RolledLayer } from "./layers/RolledLayer";
import { StructuresLayer } from "./layers/StructuresLayer";
import type { SystemLayer } from "./layers/SystemLayer";
import type { SceneTextures } from "./layers/textures";
import { WormholesLayer } from "./layers/WormholesLayer";

/**
 * Makes the layers that draw a system, without its name plates, handles or highlights, from the
 * bottom up. Each goes to `add` as it is made, so one that fails leaves the ones before it held.
 * They draw what the context they are rebuilt with holds and need no pointer.
 * Exits still show while the context has `neighbours`, and radius tags while `orbitRadii` is on.
 */
export function addDrawnLayers(textures: SceneTextures, add: (layer: SystemLayer) => void): void {
  add(new NebulaLayer(textures.nebula));
  add(new OrbitsLayer());
  add(new RolledLayer());
  add(new BeltsLayer(textures.belt));
  add(new ExitsLayer());
  add(new RadiiLayer());
  add(new BodiesLayer(textures));
  add(new StructuresLayer());
  add(new WormholesLayer(textures));
  add(new LocksLayer());
}

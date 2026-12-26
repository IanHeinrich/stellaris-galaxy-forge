import { Container, Sprite } from "pixi.js";
import type { Textures } from "../../layers/details/cell";
import type { SceneWormhole } from "../wormholes";
import type { SceneLabel } from "./labelSlots";
import { nameplate, PLANET_STYLE, type Plate } from "./plate";

/** How far a wormhole's glyph stands past its plate, and how far it reaches above and below it. */
const WORMHOLE_GLYPH_GAP_PX = 2;
const WORMHOLE_GLYPH_OVERHANG_PX = 2;

/**
 * A wormhole's name on a plate, with its kind's glyph at the plate's right end, in unscaled
 * pixels from the box's top-left.
 */
export interface WormholeLabel extends SceneLabel {
  hole: SceneWormhole;
  plate: Plate;
  /** The glyph, shown once its texture lands; null for a kind with none. */
  glyph: Sprite | null;
  glyphPx: number;
}

/** A wormhole's name on a planet's snug plate, room for its glyph at the right end. */
export function makeWormholeLabel(hole: SceneWormhole): WormholeLabel {
  const holder = new Container();
  const { plate, name, nameY } = nameplate(hole.plateName, PLANET_STYLE, false, null);
  holder.addChild(plate.g, name);
  const glyphPx = plate.h + 2 * WORMHOLE_GLYPH_OVERHANG_PX;
  const top = hole.iconKey === null ? 0 : WORMHOLE_GLYPH_OVERHANG_PX;
  plate.g.position.set(0, top);
  name.position.set(plate.w / 2, top + nameY);
  let glyph: Sprite | null = null;
  let w = plate.w;
  if (hole.iconKey !== null) {
    glyph = new Sprite();
    glyph.label = "glyph";
    glyph.anchor.set(0, 0.5);
    glyph.visible = false;
    glyph.position.set(plate.w + WORMHOLE_GLYPH_GAP_PX, top + plate.h / 2);
    holder.addChild(glyph);
    w += WORMHOLE_GLYPH_GAP_PX + glyphPx;
  }
  return { hole, holder, plate, glyph, glyphPx, scale: 1, w, h: plate.h + 2 * top };
}

/** Whether `labels` name `holes` as they stand, wherever each is. */
export function labelsName(
  labels: readonly WormholeLabel[],
  holes: readonly SceneWormhole[],
): boolean {
  return (
    holes.length === labels.length &&
    labels.every(({ hole }, i) => hole.id === holes[i].id && hole.plateName === holes[i].plateName)
  );
}

/** Shows the glyph of `label` with the art in `tex`, once it is in. */
export function dressWormholeLabel(label: WormholeLabel, tex: Textures): void {
  const { hole, glyph, glyphPx } = label;
  if (!glyph || hole.iconKey === null) return;
  const texture = tex.texture(hole.iconKey);
  glyph.visible = Boolean(texture);
  if (!texture) return;
  glyph.texture = texture;
  glyph.scale.set(glyphPx / Math.max(texture.width, texture.height, 1));
}

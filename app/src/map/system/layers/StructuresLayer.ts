import { BitmapText, Container, Graphics, Sprite, TextStyle, Texture } from "pixi.js";
import { POWER_ICON } from "../../../lib/details/fleets";
import { SAVE_X_SIGN, SAVE_Y_SIGN } from "../../../lib/geometry/geometry";
import { MAP_FONT } from "../../../lib/visual/style";
import { getTexture, onTextures, requestTextures } from "../../../lib/visual/textures";
import type { Pt } from "../../../lib/geometry/pt";
import type { Camera } from "../../Camera";
import { EMPTY_SYSTEM_CONTEXT, type SystemContext } from "../context";
import { dressModelSprite, drawnPoint, landedModel, SAVE_AXES, shownModel } from "../geometry";
import {
  COUNT_FONT_PX,
  COUNT_GAP_PX,
  COUNT_RISE_PX,
  POWER_DROP_PX,
  POWER_FONT_PX,
  POWER_ICON_PX,
} from "../fleetGroups";
import type { SceneStructure } from "../structures/structure";
import { drawHalo } from "./halo";
import type { SystemLayer } from "./SystemLayer";

/** A stand-in for a structure the game places at random shows faint, as placeholder planets do. */
const STAND_IN_ALPHA = 0.35;

/** The plain mark of a structure with no model and no icon, such as a cloud: a ring and a dot. */
const MARK_COLOUR = 0xc7cfdc;
const MARK_WIDTH_PX = 1.5;
const MARK_DOT_PX = 2;

/** An owner's mark at a lower corner of an icon: a dot of its colour, ringed to stand out. */
const SWATCH_PX = 4;
const SWATCH_RING = 0x0b0f16;
const SWATCH_RING_PX = 1;

/** The number beside the icon of several fleets. */
const COUNT_STYLE = new TextStyle({
  fontFamily: MAP_FONT,
  fontSize: COUNT_FONT_PX,
  fontWeight: "600",
  fill: 0xf2f5f9,
  stroke: { color: 0x000000, width: 2 },
});

/** Their power together, under the number. */
const POWER_STYLE = new TextStyle({
  fontFamily: MAP_FONT,
  fontSize: POWER_FONT_PX,
  fontWeight: "600",
  fill: 0xc7cfdc,
  stroke: { color: 0x000000, width: 2 },
});

/**
 * A moving fleet's line starts at the edge of its icon, whose art stops short of its frame by a
 * tenth of its width, and runs towards its heading, at most so far.
 */
const ICON_EDGE = 0.4;
const HEADING_PX = 44;
const HEADING_WIDTH_PX = 1.5;
const HEADING_COLOUR = 0xffffff;
const HEADING_ALPHA = 0.55;

interface Drawn {
  structure: SceneStructure;
  readonly holder: Container;
  readonly model: Sprite;
  readonly icon: Sprite;
  /** The dashed halo round a structure the game may not place; null for any other. */
  readonly halo: Graphics | null;
  /** The plain mark of a structure with no icon, shown where its model doesn't; null for any other. */
  readonly mark: Graphics | null;
  /** The owner's colour at its icon's corner; null for a structure that shows none. */
  readonly swatch: Graphics | null;
  /** A fleet's line towards its heading, empty while it stands still; null for any other. */
  readonly heading: Graphics | null;
  /** How many fleets its icon stands for; null for an icon that stands for one thing. */
  readonly count: BitmapText | null;
  /** The power of several fleets together; null for a structure that stands for itself. */
  readonly power: BitmapText | null;
  /** The game's mark before that power. */
  readonly powerIcon: Sprite | null;
}

/** The first of `keys` that landed, or null while one before it is still loading or none did. */
function firstLanded(keys: readonly string[]): Texture | null {
  for (const key of keys) {
    const texture = getTexture(key);
    if (texture) return texture;
    if (texture === undefined) return null;
  }
  return null;
}

/** Whether `a` and `b` draw the same models and icons for the same structures, in order. */
function sameLooks(a: readonly SceneStructure[], b: readonly SceneStructure[]): boolean {
  return (
    a.length === b.length &&
    a.every(
      (s, i) =>
        s.kind === b[i].kind &&
        s.id === b[i].id &&
        s.art === b[i].art &&
        s.members?.length === b[i].members?.length &&
        s.power === b[i].power,
    )
  );
}

/**
 * Whether `structure` shows its map icon: it has no model, or its model could not be baked. A
 * model still baking shows nothing.
 */
export function showsIcon(structure: SceneStructure): boolean {
  return structure.modelKey === null || getTexture(structure.modelKey) === null;
}

/**
 * Each megastructure and starbase as the sprite baked from its game model, at the size the game
 * draws it, or its map icon where the model is unknown or cannot be baked. Drawn over the bodies,
 * so a Dyson Sphere covers its star and an Arc Furnace its planet. One the game may not place
 * has a dashed halo, and a stand-in for one it places at random is faint. Each fleet is its map
 * icon with its owner's colour, and a line towards its heading while it moves, and a group of one
 * owner's fleets is one icon with their number.
 */
export class StructuresLayer implements SystemLayer {
  readonly container = new Container();
  private structures: readonly SceneStructure[] = EMPTY_SYSTEM_CONTEXT.structures;
  private drawn: Drawn[] = [];
  private scale = -1;
  private readonly unsubTextures: () => void;

  constructor() {
    this.container.label = "structures";
    this.unsubTextures = onTextures(() => {
      this.ask();
      this.dress();
    });
  }

  rebuild(ctx: SystemContext): void {
    if (ctx.structures === this.structures) return;
    const before = this.structures;
    this.structures = ctx.structures;
    if (sameLooks(before, ctx.structures)) {
      this.move();
      return;
    }
    const previous = this.container.removeChildren();
    const shown = new Map<string, Sprite>(
      this.drawn.flatMap((d) =>
        d.model.visible ? [[`${d.structure.kind}:${d.structure.id}`, d.model] as const] : [],
      ),
    );
    this.drawn = ctx.structures.map((structure) => {
      const holder = new Container();
      holder.label = `${structure.kind}:${structure.id}`;
      holder.position.set(structure.x, structure.y);
      const model = new Sprite(Texture.EMPTY);
      model.label = "model";
      const last = shown.get(holder.label);
      if (last) {
        model.texture = last.texture;
        model.anchor.copyFrom(last.anchor);
        model.scale.copyFrom(last.scale);
      }
      model.visible = last !== undefined;
      const icon = new Sprite(Texture.EMPTY);
      icon.label = "icon";
      icon.anchor.set(0.5);
      holder.addChild(model, icon);
      if (structure.chance.random) holder.alpha = STAND_IN_ALPHA;
      const halo = structure.chance.mayNotSpawn ? new Graphics() : null;
      if (halo) {
        halo.label = "halo";
        holder.addChild(halo);
      }
      const fleet = structure.kind === "fleet";
      const mark =
        fleet || structure.members !== null || structure.iconKeys.length === 0
          ? new Graphics()
          : null;
      if (mark) {
        mark.label = "mark";
        holder.addChild(mark);
      }
      const swatch = structure.swatch === null ? null : new Graphics();
      if (swatch) {
        swatch.label = "swatch";
        holder.addChild(swatch);
      }
      const heading = fleet ? new Graphics() : null;
      if (heading) {
        heading.label = "heading";
        holder.addChildAt(heading, 0);
      }
      const count =
        structure.members === null
          ? null
          : new BitmapText({ text: String(structure.members.length), style: COUNT_STYLE });
      if (count) {
        count.label = "count";
        count.anchor.set(0, 0.5);
        holder.addChild(count);
      }
      const power =
        structure.power === null
          ? null
          : new BitmapText({ text: structure.power, style: POWER_STYLE });
      if (power) {
        power.label = "power";
        power.anchor.set(0, 0.5);
        holder.addChild(power);
      }
      const powerIcon = power && new Sprite();
      if (powerIcon) {
        powerIcon.label = "power icon";
        powerIcon.anchor.set(0, 0.5);
        holder.addChild(powerIcon);
      }
      this.container.addChild(holder);
      return {
        structure,
        holder,
        model,
        icon,
        halo,
        mark,
        swatch,
        heading,
        count,
        power,
        powerIcon,
      };
    });
    for (const child of previous) child.destroy({ children: true });
    this.ask();
    this.dress();
  }

  /** Asks for every model and icon not in the cache: all of them once it was cleared. */
  private ask(): void {
    const fights = this.structures.some((s) => s.kind === "fleet" || s.kind === "fleet_group");
    requestTextures([
      ...this.structures.flatMap((s) =>
        s.modelKey === null ? s.iconKeys : [s.modelKey, ...s.iconKeys],
      ),
      // A fleet's tooltip shows it too.
      ...(fights ? [POWER_ICON] : []),
    ]);
  }

  /** Stands each holder at its structure's new point, and resizes the models when a size changed. */
  private move(): void {
    let resized = false;
    this.drawn.forEach((drawn, i) => {
      const structure = this.structures[i];
      resized ||= structure.scale !== drawn.structure.scale;
      drawn.structure = structure;
      this.stand(drawn);
    });
    if (resized) this.dress();
  }

  /** Stands a holder where its structure is drawn at this zoom, its owner's mark and line about it. */
  private stand({ structure, holder, swatch, heading }: Drawn): void {
    const { x, y } = drawnPoint(structure, this.scale);
    holder.position.set(x, y);
    if (this.scale <= 0) return;
    const to = structure.heading && { x: structure.heading.x - x, y: structure.heading.y - y };
    if (heading) drawHeading(heading, structure.iconPx, to, this.scale);
    if (swatch && structure.swatch !== null) {
      drawSwatch(swatch, structure.swatch, structure.iconPx, to, this.scale);
    }
  }

  onViewport(cam: Camera): void {
    if (cam.scale === this.scale) return;
    this.scale = cam.scale;
    // A model with a least size on screen grows or shrinks back as the camera zooms.
    if (this.drawn.some((d) => d.structure.minPx > 0)) this.dress();
    else this.sizeIcons();
  }

  private dress(): void {
    for (const { structure, model, icon, mark } of this.drawn) {
      const key = structure.modelKey;
      const landed = shownModel(structure, this.scale);
      // The last bake stays up while a new one for a turned or changed model is made.
      const baking = key !== null && getTexture(key) === undefined && model.visible;
      if (!baking) model.visible = landed !== null;
      if (landed) dressModelSprite(model, landed, SAVE_AXES);
      const glyph = showsIcon(structure) ? firstLanded(structure.iconKeys) : null;
      icon.visible = glyph !== null;
      if (glyph) icon.texture = glyph;
      const none = structure.iconKeys.every((key) => getTexture(key) === null);
      if (mark) mark.visible = none && !model.visible && showsIcon(structure);
    }
    this.sizeIcons();
  }

  /**
   * Each icon `iconPx` wide on screen, mirrored against the root's axis flip, with each halo round
   * its model or icon, and each owner's mark, heading line and number about it.
   */
  private sizeIcons(): void {
    if (this.scale <= 0) return;
    for (const drawn of this.drawn) {
      const { structure, model, icon, halo, mark, count, power, powerIcon } = drawn;
      this.stand(drawn);
      const side = structure.iconPx / this.scale;
      const k = side / Math.max(icon.texture.width, icon.texture.height, 1);
      icon.scale.set(SAVE_X_SIGN * k, SAVE_Y_SIGN * k);
      if (mark) drawMark(mark, side / 2, this.scale);
      const art = powerIcon && getTexture(POWER_ICON);
      if (powerIcon && art) {
        powerIcon.texture = art;
        const one = POWER_ICON_PX / Math.max(art.width, art.height) / this.scale;
        powerIcon.scale.set(SAVE_X_SIGN * one, SAVE_Y_SIGN * one);
        const right = side / 2 + COUNT_GAP_PX / this.scale;
        const down = POWER_DROP_PX / this.scale;
        powerIcon.position.set(SAVE_X_SIGN * right, SAVE_Y_SIGN * down);
      }
      for (const [text, down, along] of [
        [count, -COUNT_RISE_PX, 0],
        [power, POWER_DROP_PX, art ? POWER_ICON_PX : 0],
      ] as const) {
        if (text === null) continue;
        text.scale.set(SAVE_X_SIGN / this.scale, SAVE_Y_SIGN / this.scale);
        const right = side / 2 + (COUNT_GAP_PX + along) / this.scale;
        text.position.set(SAVE_X_SIGN * right, (SAVE_Y_SIGN * down) / this.scale);
      }
      if (halo) {
        const { x, y, radius } = haloCircle(structure, model.visible, side);
        drawHalo(halo, radius, this.scale, x, y);
      }
    }
  }

  destroy(): void {
    this.unsubTextures();
    this.container.destroy({ children: true });
  }
}

/** Draws a plain mark `radius` world units across its ring, at camera scale `scale`. */
function drawMark(mark: Graphics, radius: number, scale: number): void {
  mark.clear();
  mark.circle(0, 0, radius * 0.6).stroke({ color: MARK_COLOUR, width: MARK_WIDTH_PX / scale });
  mark.circle(0, 0, MARK_DOT_PX / scale).fill({ color: MARK_COLOUR });
}

/**
 * Draws an owner's mark of `color` at the lower right of an icon `iconPx` wide, or at its lower
 * left where the line `to` its heading leaves by the lower right.
 */
function drawSwatch(
  swatch: Graphics,
  color: number,
  iconPx: number,
  to: Pt | null,
  scale: number,
): void {
  const crossed = to !== null && to.x * SAVE_X_SIGN > 0 && to.y * SAVE_Y_SIGN > 0;
  const at = (iconPx / 2 / scale) * 0.75;
  swatch.clear();
  swatch
    .circle((crossed ? -1 : 1) * SAVE_X_SIGN * at, SAVE_Y_SIGN * at, SWATCH_PX / scale)
    .fill({ color })
    .stroke({ color: SWATCH_RING, width: SWATCH_RING_PX / scale });
}

/**
 * Draws the line from the edge of an icon `iconPx` wide towards a heading `to` from its middle: at
 * most `HEADING_PX` long, and no further than the heading. None for a fleet that stands still.
 */
function drawHeading(line: Graphics, iconPx: number, to: Pt | null, scale: number): void {
  line.clear();
  if (to === null) return;
  const far = Math.hypot(to.x, to.y);
  const start = (iconPx * ICON_EDGE) / scale;
  const end = Math.min(start + HEADING_PX / scale, far);
  if (end <= start) return;
  const [ux, uy] = [to.x / far, to.y / far];
  line
    .moveTo(ux * start, uy * start)
    .lineTo(ux * end, uy * end)
    .stroke({ color: HEADING_COLOUR, alpha: HEADING_ALPHA, width: HEADING_WIDTH_PX / scale });
}

/**
 * The circle a structure's halo stands just outside, about its holder: its model sprite's middle
 * and larger half, else its icon's half about its point.
 */
function haloCircle(
  structure: SceneStructure,
  modelShown: boolean,
  iconSide: number,
): { x: number; y: number; radius: number } {
  const landed = modelShown ? landedModel(structure.modelKey, structure.scale) : null;
  if (landed === null) return { x: 0, y: 0, radius: iconSide / 2 };
  const { centre, radius } = landed;
  return { x: SAVE_X_SIGN * centre.x, y: SAVE_Y_SIGN * centre.y, radius };
}

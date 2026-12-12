import { BitmapText, type Container, Sprite, TextStyle } from "pixi.js";
import { SAVE_X_SIGN, SAVE_Y_SIGN } from "../../lib/geometry/geometry";
import type { PieceScan } from "../../lib/geometry/labelFit";
import { MAP_FONT } from "../../lib/visual/style";
import { symbolKey } from "../../lib/visual/specialStyle";
import { getTexture, onTextures, requestTextures } from "../../lib/visual/textures";
import { EMPTY_CONTEXT, type RenderContext } from "../RenderContext";
import { LabelBoard, PieceLabels, type BadgeArt } from "./PieceLabels";

/** The glyph that stands where a marauder clan's flag would: the game's clans fly none. */
export const CLAN_GLYPH = "☠";
const GLYPH_FONT_PX = 32;
const GLYPH_STYLE = new TextStyle({
  fontFamily: MAP_FONT,
  fontSize: GLYPH_FONT_PX,
  fill: 0xffffff,
});
/** The emblem is a square this many font sizes tall, sitting on the name's cap height. */
const EMBLEM_SIZE = 3.2;
/**
 * How far, in font sizes, the emblem's square reaches down into the name's line, whose top
 * stands clear of the letters: in the game the emblem nearly touches the top of the name.
 */
const EMBLEM_DROP = 0.3;
/** Where empire names place among a board's labellers: first. */
const EMPIRE_LABEL_RANK = 0;
/** Flat white and see-through, as the game shows a territory's flag symbol. */
const EMBLEM_ALPHA = 0.7;

/** One territory piece's emblem, and a clan's glyph in its place; each hidden until it applies. */
interface EmblemArt {
  emblem: Sprite;
  /** A clan's emblem, in the outline colour like its name; hidden for a country. */
  glyph: BitmapText;
}

const EMBLEM_ART: BadgeArt<EmblemArt> = {
  size: EMBLEM_SIZE,
  drop: EMBLEM_DROP,
  create(badge: Container): EmblemArt {
    const emblem = new Sprite();
    emblem.anchor.set(0.5, 0.5);
    emblem.alpha = EMBLEM_ALPHA;
    emblem.visible = false;
    const glyph = new BitmapText({ text: CLAN_GLYPH, style: GLYPH_STYLE });
    glyph.anchor.set(0.5, 0.5);
    glyph.alpha = EMBLEM_ALPHA;
    glyph.visible = false;
    badge.addChild(emblem, glyph);
    return { emblem, glyph };
  },
  place({ emblem, glyph }: EmblemArt, centre: number, diameter: number): void {
    glyph.position.set(0, centre);
    emblem.position.set(0, centre);
    const k = diameter / GLYPH_FONT_PX;
    glyph.scale.set(SAVE_X_SIGN * k, SAVE_Y_SIGN * k);
    emblem.scale.set(
      (SAVE_X_SIGN * diameter) / (emblem.texture.width || 1),
      (SAVE_Y_SIGN * diameter) / (emblem.texture.height || 1),
    );
  },
};

/**
 * The empire names and emblems over the territories, above the lanes and stars as in the game:
 * a badge on each piece of an owner's region, fitted to the room the piece has, in the face the
 * map names use. They fade out a moment after system names appear.
 */
export class EmpireLabels {
  private ctx: RenderContext = EMPTY_CONTEXT;
  private readonly labels: PieceLabels<number, EmblemArt>;
  readonly container: Container;
  private readonly emblemKeys = new Map<number, string>();
  private readonly unsubscribeTextures: () => void;

  /** On `board`, the empires' names place first, so no other region's name moves them. */
  constructor(board?: LabelBoard) {
    this.labels = new PieceLabels<number, EmblemArt>(
      {
        text: (id) => this.ctx.table.get(id)?.label ?? "",
        shown: (id) => this.badgesShown(id),
        minWidth: () => this.ctx.border.name_min_width,
        art: EMBLEM_ART,
        restyled: (id) => this.placeEmblem(id),
      },
      board,
      EMPIRE_LABEL_RANK,
    );
    this.container = this.labels.container;
    this.unsubscribeTextures = onTextures((keys) => this.onTexturesLanded(keys));
  }

  /** Draws the names and emblems at `dim` of their strength. */
  setDim(dim: number): void {
    this.labels.setDim(dim);
  }

  setContext(ctx: RenderContext): void {
    this.ctx = ctx;
  }

  setShown(v: boolean): void {
    this.labels.setShown(v);
  }

  onViewport(scale: number): void {
    this.labels.onViewport(scale);
  }

  /** Gives owner `id` a badge on each of `scans`, in its name and emblem. */
  set(id: number, scans: PieceScan[]): void {
    this.labels.set(id, scans);
    this.placeEmblem(id);
  }

  remove(id: number): void {
    this.labels.remove(id);
    this.emblemKeys.delete(id);
  }

  retextAll(): void {
    this.labels.retextAll();
  }

  placeAll(): void {
    for (const id of this.labels.keys()) this.placeEmblem(id);
  }

  refreshVisibility(): void {
    this.labels.refreshVisibility();
  }

  /** Lays every shown piece's label out; see `PieceLabels.layout`. */
  layout(): void {
    this.labels.layout();
  }

  destroy(): void {
    this.unsubscribeTextures();
    this.labels.destroy();
  }

  /** Every owner in the table shows its emblem and name on each piece, unless its eye is off. */
  private badgesShown(id: number): boolean {
    return this.ctx.table.has(id) && !this.ctx.hiddenCountries.has(id);
  }

  private placeEmblem(id: number): void {
    const owner = this.labels.badgesOf(id);
    if (!owner || !this.labels.applyBadgeVisibility(id)) return;
    const entry = this.ctx.table.get(id);
    const clan = entry?.kind === "marauder_clan";
    const key = clan ? null : symbolKey(entry?.country?.flag_icon);
    if (key === null) this.emblemKeys.delete(id);
    else this.emblemKeys.set(id, key);
    const texture = key === null ? null : getTexture(key);
    if (key !== null && texture === undefined) requestTextures([key]);
    owner.art = clan || Boolean(texture);
    for (const { label, art } of owner.pieces) {
      label.tint = clan ? entry.colors.outline : 0xffffff;
      art.emblem.visible = !clan && Boolean(texture);
      art.glyph.visible = clan;
      if (clan) art.glyph.tint = entry.colors.outline;
      if (texture) art.emblem.texture = texture;
    }
  }

  private onTexturesLanded(keys: string[]): void {
    const settled = new Set(keys);
    let landed = false;
    for (const [id, key] of this.emblemKeys) {
      if (!settled.has(key)) continue;
      const shown = this.labels.badgesOf(id) !== undefined;
      if (shown) this.placeEmblem(id);
      landed ||= shown;
    }
    if (landed) this.layout();
  }
}

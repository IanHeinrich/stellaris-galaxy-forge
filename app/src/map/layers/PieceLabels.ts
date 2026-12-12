import { BitmapText, Container, TextStyle, Ticker } from "pixi.js";
import { SAVE_X_SIGN, SAVE_Y_SIGN, clamp } from "../../lib/geometry/geometry";
import {
  labelRects,
  placeLabels,
  type LabelFit,
  type LabelRequest,
  type LabelShape,
  type PieceScan,
} from "../../lib/geometry/labelFit";
import type { Rect } from "../../lib/geometry/polygon";
import { EMPIRE_LABEL_MAX_SCALE } from "../../lib/visual/labels";
import { hasGameMapFont, mapNameFamily, onMapNameFont } from "../../lib/visual/mapFont";

const LABEL_FONT_PX = 32;
/** The game draws names pale and a little see-through, with a soft dark glow and no shadow. */
const NAME_COLOR = 0xeef1f6;
const NAME_ALPHA = 0.85;
const NAME_GLOW = {
  color: 0x000000,
  alpha: 0.45,
  blur: 6,
  distance: 0,
  angle: 0,
};
/** A dark line round each letter, for names drawn over coloured lines of their own. */
const NAME_OUTLINE = { color: 0x000000, width: 4, join: "round" } as const;
/** A name's tracking in the fallback face, which is narrower than the game's. */
const FALLBACK_SPACING = 3;
const GAME_SPACING = 1;
/**
 * Name sizes are font sizes in world units, so names zoom with the map. A name never grows past
 * the cap however large its piece is.
 */
const LABEL_MAX_SIZE = 44;
/**
 * The narrowest a name is written is this share of `MAPNAME_BORDER_MIN_SIZE`, overflowing a
 * piece too small for it: in game screenshots the names on one-system pockets are half as wide
 * as that define read in world units.
 */
const NAME_MIN_WIDTH_SHARE = 0.5;
/** For a short name the floor stops at this font size. */
const LABEL_FLOOR_MAX_SIZE = 6;
/**
 * As in the game, region names wait a moment once the camera closes past the threshold, then fade
 * out slowly. Zooming back out before then cancels the fade; after it they fade back in quickly.
 */
const FADE_OUT_DELAY_MS = 1200;
const FADE_OUT_MS = 800;
const FADE_IN_MS = 450;

/** A new style for every face change: PixiJS keys a dynamic bitmap font by the style object. */
function nameStyle(outlined: boolean): TextStyle {
  const game = hasGameMapFont();
  return new TextStyle({
    fontFamily: mapNameFamily(),
    fontSize: LABEL_FONT_PX,
    fontWeight: game ? "normal" : "300",
    letterSpacing: game ? GAME_SPACING : FALLBACK_SPACING,
    fill: NAME_COLOR,
    dropShadow: NAME_GLOW,
    ...(outlined ? { stroke: NAME_OUTLINE } : {}),
  });
}

function smoothstep(t: number): number {
  return t * t * (3 - 2 * t);
}

/** One region piece's badge: its name, and whatever art stands over it. */
export interface PieceBadge<A> {
  badge: Container;
  label: BitmapText;
  art: A;
}

/** One region's badges: every separate piece of it is labelled. */
export interface RegionBadges<A> {
  badges: Container;
  /** Each piece of the region, scanned for room for its label. */
  scans: PieceScan[];
  pieces: PieceBadge<A>[];
  /** Whether the badges show their art above the name. */
  art: boolean;
}

/** Art over a region's name, such as an empire's emblem, and how it is made and placed. */
export interface BadgeArt<A> {
  /** The art's square, in font sizes. */
  size: number;
  /** How far, in font sizes, the art's square reaches down into the name's line. */
  drop: number;
  /** Makes one piece's art, adding it to the badge, where the name goes over it. */
  create(badge: Container): A;
  /** Puts the art `diameter` wide at `centre` along the badge's y. */
  place(art: A, centre: number, diameter: number): void;
}

/** What a labeller asks of the layer it labels for. */
export interface PieceLabelSource<K, A> {
  /** The name each piece of region `key` shows. */
  text(key: K): string;
  /** Whether region `key`'s badges show at all. */
  shown(key: K): boolean;
  /** `MAPNAME_BORDER_MIN_SIZE`, the game's narrowest region name, in world units. */
  minWidth(): number;
  art?: BadgeArt<A>;
  /** Whether the letters have a dark outline, which a tint leaves dark. */
  outlined?: boolean;
  /** Called for each region once its names change face, before they are laid out again. */
  restyled?(key: K): void;
}

/** A labeller on a `LabelBoard`: it places its labels clear of `avoid`, and says where they went. */
interface BoardMember {
  place(avoid: readonly Rect[]): void;
  boxes(): readonly Rect[];
}

/**
 * The region labellers of one map, in the order they place. Each lays its labels out clear of
 * those placed before it, so a later labeller's names never move an earlier one's.
 */
export class LabelBoard {
  private readonly members: { rank: number; member: BoardMember }[] = [];

  /** Adds `member`, placing after every member of a lower rank. */
  join(member: BoardMember, rank: number): void {
    this.members.push({ rank, member });
    this.members.sort((a, b) => a.rank - b.rank);
  }

  leave(member: BoardMember): void {
    const at = this.members.findIndex((entry) => entry.member === member);
    if (at >= 0) this.members.splice(at, 1);
  }

  /** Lays out `from` and every member after it. */
  layoutFrom(from: BoardMember): void {
    this.layoutPast(from, true);
  }

  /** Lays out every member after `from`, whose labels changed without moving. */
  layoutAfter(from: BoardMember): void {
    this.layoutPast(from, false);
  }

  private layoutPast(from: BoardMember, including: boolean): void {
    const avoid: Rect[] = [];
    let reached = false;
    for (const { member } of this.members) {
      const isFrom = member === from;
      reached ||= isFrom;
      if (reached && (including || !isFrom)) member.place(avoid);
      avoid.push(...member.boxes());
    }
  }
}

/**
 * Region names over the map, above the lanes and stars as in the game: a badge on each piece of a
 * region, fitted to the room the piece has, in the face the map names use. They fade out a moment
 * after system names appear. On a shared `LabelBoard` they keep clear of the names of the
 * labellers ranked before them.
 */
export class PieceLabels<K, A = null> implements BoardMember {
  readonly container = new Container({ label: "badges" });
  private readonly regions = new Map<K, RegionBadges<A>>();
  private labelStyle: TextStyle;
  private shown = true;
  private fade = 1;
  /** A share the names are drawn at whatever the fade, while another layer asks them to step back. */
  private dim = 1;
  private fadeTarget = 1;
  /** How long the names have waited to fade out since the camera passed the threshold. */
  private fadeWaited = 0;
  private fading = false;
  private placed: Rect[] = [];
  private readonly unsubscribeFont: () => void;

  constructor(
    private readonly source: PieceLabelSource<K, A>,
    private readonly board: LabelBoard = new LabelBoard(),
    rank = 0,
  ) {
    this.labelStyle = nameStyle(source.outlined === true);
    board.join(this, rank);
    this.unsubscribeFont = onMapNameFont(() => this.onFontChanged());
  }

  setShown(v: boolean): void {
    if (v === this.shown) return;
    this.shown = v;
    this.applyVisibility();
    this.board.layoutAfter(this);
  }

  onViewport(scale: number): void {
    if (this.shown) this.fadeTowards(scale < EMPIRE_LABEL_MAX_SCALE ? 1 : 0);
  }

  /** Gives region `key` a badge on each of `scans`, in its name. */
  set(key: K, scans: PieceScan[]): void {
    let region = this.regions.get(key);
    if (!region) {
      const badges = new Container();
      badges.visible = false;
      region = { badges, scans, pieces: [], art: false };
      this.container.addChild(badges);
      this.regions.set(key, region);
    }
    region.scans = scans;
    this.matchPieces(region);
    this.retext(key, region);
  }

  /** Region `key`'s badges, for the art and tint a layer gives them. */
  badgesOf(key: K): RegionBadges<A> | undefined {
    return this.regions.get(key);
  }

  remove(key: K): void {
    const region = this.regions.get(key);
    if (!region) return;
    region.badges.destroy({ children: true });
    this.regions.delete(key);
  }

  keys(): IterableIterator<K> {
    return this.regions.keys();
  }

  retextAll(): void {
    for (const [key, region] of this.regions) this.retext(key, region);
  }

  refreshVisibility(): void {
    for (const key of this.regions.keys()) this.applyBadgeVisibility(key);
  }

  /** Shows or hides region `key`'s badges as its source says; whether they show. */
  applyBadgeVisibility(key: K): boolean {
    const region = this.regions.get(key);
    if (!region) return false;
    region.badges.visible = this.source.shown(key);
    return region.badges.visible;
  }

  /**
   * Every shown piece's art over its name, as large as fits inside the piece up to the cap, with
   * no two regions' labels overlapping. A piece too small for the game's narrowest name gets that
   * size and overflows; a label crowded out even at half that size is left out. The labellers
   * after this one on its board are laid out again round where these went.
   */
  layout(): void {
    this.board.layoutFrom(this);
  }

  /** Lays the labels out clear of `avoid`; see `layout`. */
  place(avoid: readonly Rect[]): void {
    const requests: LabelRequest[] = [];
    const pieces: PieceBadge<A>[] = [];
    for (const region of this.regions.values()) {
      region.scans.forEach((scan, i) => {
        const piece = region.pieces[i];
        const request = region.badges.visible ? this.requestOf(piece, scan, region.art) : null;
        if (request === null) {
          piece.badge.visible = false;
          return;
        }
        requests.push(request);
        pieces.push(piece);
      });
    }
    this.placed = [];
    placeLabels(requests, avoid).forEach((fit, k) => {
      this.placePiece(pieces[k], requests[k].shape, fit);
      if (fit) this.placed.push(...labelRects(requests[k].shape, fit));
    });
  }

  /** Where the labels went, while they show. */
  boxes(): readonly Rect[] {
    return this.shown ? this.placed : [];
  }

  destroy(): void {
    this.board.leave(this);
    this.unsubscribeFont();
    Ticker.shared.remove(this.fadeTick, this);
    this.container.destroy({ children: true });
  }

  /** Draws the names at `dim` of their faded strength. */
  setDim(dim: number): void {
    if (dim === this.dim) return;
    this.dim = dim;
    this.applyAlpha();
  }

  private applyAlpha(): void {
    this.container.alpha = smoothstep(this.fade) * this.dim;
  }

  private applyVisibility(): void {
    this.container.visible = this.shown && this.fade > 0;
  }

  /** As many piece badges as the region has pieces. */
  private matchPieces(region: RegionBadges<A>): void {
    while (region.pieces.length > region.scans.length) {
      region.pieces.pop()?.badge.destroy({ children: true });
    }
    while (region.pieces.length < region.scans.length) {
      const text = region.pieces[0]?.label.text ?? "";
      const label = new BitmapText({ text, style: this.labelStyle });
      label.anchor.set(0.5, 0);
      label.alpha = NAME_ALPHA;
      const badge = new Container();
      const art = this.source.art ? this.source.art.create(badge) : (null as A);
      badge.addChild(label);
      region.badges.addChild(badge);
      region.pieces.push({ badge, label, art });
    }
  }

  private retext(key: K, region: RegionBadges<A>): void {
    const text = this.source.text(key);
    for (const piece of region.pieces) if (piece.label.text !== text) piece.label.text = text;
  }

  /**
   * The piece's label per unit of font size, from the cap down to the smallest font size the
   * name takes.
   */
  private requestOf({ label }: PieceBadge<A>, scan: PieceScan, art: boolean): LabelRequest | null {
    label.scale.set(1, 1);
    const drawn = art ? this.source.art : undefined;
    const shape = {
      nameWidth: label.width / LABEL_FONT_PX,
      nameHeight: label.height / LABEL_FONT_PX,
      emblem: drawn?.size ?? 0,
      drop: drawn?.drop ?? 0,
    };
    if (!(shape.nameWidth > 0 && shape.nameHeight > 0)) return null;
    const narrowest = this.source.minWidth() * NAME_MIN_WIDTH_SHARE;
    const floor = Math.min(LABEL_FLOOR_MAX_SIZE, narrowest / shape.nameWidth);
    return { scan, shape, maxScale: LABEL_MAX_SIZE, minScale: floor };
  }

  private placePiece(piece: PieceBadge<A>, shape: LabelShape, fit: LabelFit | null): void {
    const { badge, label, art } = piece;
    badge.visible = fit !== null;
    if (fit === null) return;
    badge.position.set(fit.x, fit.y);
    const ratio = fit.scale / LABEL_FONT_PX;
    label.scale.set(SAVE_X_SIGN * ratio, SAVE_Y_SIGN * ratio);
    label.position.set(0, 0);
    const diameter = shape.emblem * fit.scale;
    if (diameter === 0 || !this.source.art) return;
    const centre = SAVE_Y_SIGN * (shape.drop * fit.scale - diameter / 2);
    this.source.art.place(art, centre, diameter);
  }

  /** Every name redrawn in the face that just loaded or dropped, and refitted to its piece. */
  private onFontChanged(): void {
    this.labelStyle = nameStyle(this.source.outlined === true);
    for (const [key, region] of this.regions) {
      for (const piece of region.pieces) piece.label.style = this.labelStyle;
      this.source.restyled?.(key);
    }
    this.layout();
  }

  private fadeTowards(target: number): void {
    if (target === this.fadeTarget) return;
    this.fadeTarget = target;
    this.fadeWaited = 0;
    if (!this.fading) {
      this.fading = true;
      Ticker.shared.add(this.fadeTick, this);
    }
  }

  private fadeTick(ticker: Ticker): void {
    const out = this.fadeTarget < this.fade;
    if (out && this.fadeWaited < FADE_OUT_DELAY_MS) {
      this.fadeWaited += ticker.deltaMS;
      return;
    }
    const step = ticker.deltaMS / (out ? FADE_OUT_MS : FADE_IN_MS);
    this.fade = clamp(this.fade + (out ? -step : step), 0, 1);
    this.applyAlpha();
    this.applyVisibility();
    if (this.fade === this.fadeTarget) {
      this.fading = false;
      Ticker.shared.remove(this.fadeTick, this);
    }
  }
}

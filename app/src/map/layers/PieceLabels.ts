import { BitmapText, Container, TextStyle, Ticker } from "pixi.js";
import { SAVE_X_SIGN, SAVE_Y_SIGN, clamp } from "../../lib/geometry/geometry";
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

/** A piece's name per unit of font size; null for one with nothing to draw. */
function nameOf<A, P>({ label }: PieceBadge<A>, room: P): PieceName<P> | null {
  label.scale.set(1, 1);
  const width = label.width / LABEL_FONT_PX;
  const height = label.height / LABEL_FONT_PX;
  return width > 0 && height > 0 ? { room, text: label.text, width, height } : null;
}

/** One region piece's badge: its name, and whatever art stands over it. */
export interface PieceBadge<A> {
  badge: Container;
  label: BitmapText;
  art: A;
}

/** One region's badges: every separate piece of it is labelled. */
export interface RegionBadges<A, P> {
  badges: Container;
  /** The room each piece of the region has for its label. */
  rooms: P[];
  pieces: PieceBadge<A>[];
}

/** A name to fit to its piece's room, its size given per unit of font size. */
export interface PieceName<P> {
  room: P;
  text: string;
  width: number;
  height: number;
}

/**
 * Where a piece's label goes: the top middle of its name, and the font size in world units, so
 * names zoom with the map. `art` is the middle and the side of the square its art fills.
 */
export interface PieceFit {
  x: number;
  y: number;
  scale: number;
  art?: { y: number; size: number };
}

/** Art on a region's label, such as an empire's emblem, and how it is made and placed. */
export interface BadgeArt<A> {
  /** Makes one piece's art, adding it to the badge, where the name goes over it. */
  create(badge: Container): A;
  /** Puts the art `diameter` wide at `centre` along the badge's y. */
  place(art: A, centre: number, diameter: number): void;
}

/** What a labeller asks of the layer it labels for. */
export interface PieceLabelSource<K, A, P> {
  /** The name each piece of region `key` shows. */
  text(key: K): string;
  /** Whether region `key`'s badges show at all. */
  shown(key: K): boolean;
  /** Fits every shown name to its room; null for one that is left out. */
  fit(names: PieceName<P>[]): (PieceFit | null)[];
  art?: BadgeArt<A>;
  /** Whether the letters have a dark outline, which a tint leaves dark. */
  outlined?: boolean;
  /** Called for each region once its names change face, before they are laid out again. */
  restyled?(key: K): void;
}

/**
 * Region names over the map, above the lanes and stars as in the game: a badge on each piece of a
 * region, fitted to the room the piece has, in the face the map names use. They fade out a moment
 * after system names appear.
 */
export class PieceLabels<K, P, A = null> {
  readonly container = new Container({ label: "badges" });
  private readonly regions = new Map<K, RegionBadges<A, P>>();
  private labelStyle: TextStyle;
  private shown = true;
  private fade = 1;
  /** A share the names are drawn at whatever the fade, while another layer asks them to step back. */
  private dim = 1;
  private fadeTarget = 1;
  /** How long the names have waited to fade out since the camera passed the threshold. */
  private fadeWaited = 0;
  private fading = false;
  private readonly unsubscribeFont: () => void;

  constructor(private readonly source: PieceLabelSource<K, A, P>) {
    this.labelStyle = nameStyle(source.outlined === true);
    this.unsubscribeFont = onMapNameFont(() => this.onFontChanged());
  }

  setShown(v: boolean): void {
    if (v === this.shown) return;
    this.shown = v;
    this.applyVisibility();
  }

  onViewport(scale: number): void {
    if (this.shown) this.fadeTowards(scale < EMPIRE_LABEL_MAX_SCALE ? 1 : 0);
  }

  /** Gives region `key` a badge in each of `rooms`, in its name. */
  set(key: K, rooms: P[]): void {
    let region = this.regions.get(key);
    if (!region) {
      const badges = new Container();
      badges.visible = false;
      region = { badges, rooms, pieces: [] };
      this.container.addChild(badges);
      this.regions.set(key, region);
    }
    region.rooms = rooms;
    this.matchPieces(region);
    this.retext(key, region);
  }

  /** Region `key`'s badges, for the art and tint a layer gives them. */
  badgesOf(key: K): RegionBadges<A, P> | undefined {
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

  /** Fits every shown piece's label to its room, as the source fits them. */
  layout(): void {
    const names: PieceName<P>[] = [];
    const pieces: PieceBadge<A>[] = [];
    for (const region of this.regions.values()) {
      region.rooms.forEach((room, i) => {
        const piece = region.pieces[i];
        const name = region.badges.visible ? nameOf(piece, room) : null;
        if (name === null) {
          piece.badge.visible = false;
          return;
        }
        names.push(name);
        pieces.push(piece);
      });
    }
    this.source.fit(names).forEach((fit, k) => this.placePiece(pieces[k], fit));
  }

  destroy(): void {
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
  private matchPieces(region: RegionBadges<A, P>): void {
    while (region.pieces.length > region.rooms.length) {
      region.pieces.pop()?.badge.destroy({ children: true });
    }
    while (region.pieces.length < region.rooms.length) {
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

  private retext(key: K, region: RegionBadges<A, P>): void {
    const text = this.source.text(key);
    for (const piece of region.pieces) if (piece.label.text !== text) piece.label.text = text;
  }

  private placePiece({ badge, label, art }: PieceBadge<A>, fit: PieceFit | null): void {
    badge.visible = fit !== null;
    if (fit === null) return;
    badge.position.set(fit.x, fit.y);
    const ratio = fit.scale / LABEL_FONT_PX;
    label.scale.set(SAVE_X_SIGN * ratio, SAVE_Y_SIGN * ratio);
    label.position.set(0, 0);
    if (fit.art) this.source.art?.place(art, fit.art.y - fit.y, fit.art.size);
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

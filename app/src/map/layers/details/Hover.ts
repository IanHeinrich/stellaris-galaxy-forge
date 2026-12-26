import type { BitmapText, Graphics, Sprite } from "pixi.js";
import { HoverTips, type Tip } from "../HoverTips";

export type { Tip };

export type Item = Sprite | BitmapText | Graphics;

/** Where a row's items record the tooltip each shows. */
export interface TipSink {
  bind(item: Item): void;
  set(item: Item, tip: Tip | null): void;
}

/** Routes hover on the items carrying a tooltip to the editor's `MapTooltip`. */
export class Hover implements TipSink {
  private readonly tips = new Map<Item, Tip>();
  private readonly hover = new HoverTips();

  bind(item: Item): void {
    this.hover.watch(item, () => this.tips.get(item) ?? null);
  }

  set(item: Item, tip: Tip | null): void {
    if (tip) {
      this.tips.set(item, tip);
      item.eventMode = "static";
      item.cursor = "help";
    } else {
      this.tips.delete(item);
      item.eventMode = "none";
      this.hover.leave(item);
    }
  }
}

/**
 * Keeps each item's tooltip for its owner to look up by point, for a row drawn where the
 * pointer is picked by hand rather than by PixiJS's events.
 */
export class PickedTips implements TipSink {
  private readonly tips = new Map<Item, Tip>();

  bind(): void {}

  set(item: Item, tip: Tip | null): void {
    item.eventMode = "none";
    if (tip) this.tips.set(item, tip);
    else this.tips.delete(item);
  }

  /** The tooltip of the last item set that covers (x, y), in the pixels its parent is laid out in. */
  at(x: number, y: number): Tip | null {
    let found: Tip | null = null;
    for (const [item, tip] of this.tips) {
      if (!item.visible) continue;
      const b = item.getLocalBounds();
      const lx = (x - item.x) / item.scale.x;
      const ly = (y - item.y) / item.scale.y;
      if (lx >= b.minX && lx <= b.maxX && ly >= b.minY && ly <= b.maxY) found = tip;
    }
    return found;
  }
}

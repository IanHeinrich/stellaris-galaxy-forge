import { type Container, EventBoundary } from "pixi.js";
import type { Pt } from "../../lib/geometry/pt";
import { type Hovered, hoverAnswer, type Tip } from "../layers/hoverMarks";
import { OwnedTooltip } from "../ownedTooltip";
import { addedTip } from "./addedTip";

/** Whether `mark` is drawn under `root` with `at` on it, wherever the last frame left it. */
function isUnder(mark: Container, root: Container, at: Pt): boolean {
  if (mark.destroyed) return false;
  for (let c: Container | null = mark; c !== root; c = c.parent) {
    if (!c || !c.visible || !c.renderable || c.eventMode === "none") return false;
  }
  const local = mark.toLocal(at);
  if (mark.hitArea) return mark.hitArea.contains(local.x, local.y);
  return "containsPoint" in mark && (mark.containsPoint as (p: Pt) => boolean)(local);
}

function sameTip(a: Tip, b: Tip | null): boolean {
  return a.title === b?.title && JSON.stringify(a.lines) === JSON.stringify(b.lines);
}

/**
 * The tooltip of what the pointer is on: a mark of any layer, or a star that has something to
 * say, which wins. The controller asks while nothing else is going on, and clears it otherwise.
 */
export class PointerTips {
  private readonly tip = new OwnedTooltip();
  private readonly boundary: EventBoundary;
  private mark: { readonly item: Container; readonly answer: Hovered; readonly said: Tip } | null =
    null;
  private star: number | null = null;
  private readonly at: Pt = { x: 0, y: 0 };

  constructor(private readonly root: Container) {
    this.boundary = new EventBoundary(root);
  }

  /** The pointer is at (x, y) on the screen, over the star of `system`, if any. */
  look(x: number, y: number, system: number | null): void {
    this.at.x = x;
    this.at.y = y;
    const added = addedTip(system);
    if (added) {
      this.leave();
      this.star = system;
      this.tip.show({ x, y, ...added });
      return;
    }
    const item = this.boundary.hitTest(x, y) as Container | undefined;
    if (item && item === this.mark?.item) return;
    const answer = item && hoverAnswer(item);
    const said = answer?.tip() ?? null;
    this.clear();
    if (!item || !answer || !said) return;
    this.mark = { item, answer, said };
    answer.lit?.(true);
    this.tip.show({ x, y, ...said });
  }

  /**
   * Takes the tooltip down once what it is about has gone, moved out from under the pointer or
   * says something else. The pointer is over the star `starUnder` says. Returns whether it did.
   */
  dropGone(starUnder: () => number | null): boolean {
    const { mark, star } = this;
    if (!mark && star === null) return false;
    const stands = mark
      ? isUnder(mark.item, this.root, this.at) && sameTip(mark.said, mark.answer.tip())
      : starUnder() === star && addedTip(star) !== null;
    if (!stands) this.clear();
    return !stands;
  }

  clear(): void {
    this.leave();
    this.star = null;
    this.tip.hide();
  }

  /** The cursor the mark under the pointer asks for; "" for none. */
  cursor(): string {
    return this.mark ? (this.mark.answer.cursor ?? "help") : "";
  }

  private leave(): void {
    if (this.mark && !this.mark.item.destroyed) this.mark.answer.lit?.(false);
    this.mark = null;
  }
}

import { type Container, EventBoundary } from "pixi.js";
import type { Pt } from "../../lib/geometry/pt";
import { useGalaxyStore } from "../../store/galaxyStore";
import type { Camera } from "../Camera";
import type { DrawnPositions } from "../drawnPositions";
import { type Hovered, hoverAnswer, type Tip } from "../layers/hoverMarks";
import type { MapLayer } from "../layers/MapLayer";
import { OwnedTooltip } from "../ownedTooltip";
import { addedTip } from "./addedTip";

/** What the tooltip up is about, and what it says. */
type Subject =
  | {
      readonly kind: "mark";
      readonly said: Tip;
      readonly item: Container;
      readonly answer: Hovered;
    }
  | { readonly kind: "star"; readonly said: Tip; readonly system: number }
  | { readonly kind: "ground"; readonly said: Tip; readonly x: number; readonly y: number };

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
 * The tooltip of what the pointer is on: a star that has something to say, or else a mark of any
 * layer, or else the ground. The controller asks while nothing else is going on, and clears it
 * otherwise.
 */
export class PointerTips {
  private readonly tip = new OwnedTooltip();
  private readonly boundary: EventBoundary;
  private subject: Subject | null = null;
  private readonly at: Pt = { x: 0, y: 0 };

  constructor(
    private readonly root: Container,
    private readonly layers: readonly MapLayer[],
    private readonly cam: Camera,
    private readonly drawn: DrawnPositions,
  ) {
    this.boundary = new EventBoundary(root);
  }

  /** The mark at (x, y) on the screen, where the star of `system` there says nothing over it. */
  markAt(x: number, y: number, system: number | null): Container | null {
    if (system !== null && this.starTip(system)) return null;
    return (this.boundary.hitTest(x, y) as Container | undefined) ?? null;
  }

  /**
   * The pointer is at (x, y) on the screen, over the star of `system`, if any. A mark made to be
   * clicked says nothing unless `clicks` reach it.
   */
  look(x: number, y: number, system: number | null, clicks: boolean): void {
    this.at.x = x;
    this.at.y = y;
    const { subject } = this;
    if (system !== null && this.lookAtStar(system)) return;
    const item = this.boundary.hitTest(x, y) as Container | undefined;
    if (item && subject?.kind === "mark" && item === subject.item) return;
    const answer = item && hoverAnswer(item);
    const said = answer && (clicks || !answer.click) ? answer.tip() : null;
    if (item && answer && said) {
      this.turnTo({ kind: "mark", said, item, answer });
      this.tip.show({ x, y, ...said });
    } else if (subject?.kind !== "ground") {
      this.clear();
    }
  }

  /**
   * Shows what the layers say of the ground under the pointer, where no star, no mark and no other
   * part of the app has a tooltip up.
   */
  lookAtGround(): void {
    const { subject } = this;
    if (subject !== null && subject.kind !== "ground") return;
    const said = this.said((layer) => layer.groundTip?.());
    if (!said) {
      if (subject) this.clear();
      return;
    }
    const { x, y } = this.at;
    if (subject?.x === x && subject.y === y && sameTip(subject.said, said)) return;
    if (this.tip.showUnlessTaken({ x, y, ...said })) {
      this.subject = { kind: "ground", said, x, y };
    }
  }

  /**
   * Takes the tooltip down once the star or mark it is about has gone, moved out from under the
   * pointer or says something else. The pointer is over the star `starUnder` says. Returns whether
   * it did.
   */
  dropGone(starUnder: () => number | null): boolean {
    const { subject } = this;
    if (subject === null || subject.kind === "ground") return false;
    const stands =
      subject.kind === "mark"
        ? isUnder(subject.item, this.root, this.at) && sameTip(subject.said, subject.answer.tip())
        : starUnder() === subject.system && sameTip(subject.said, this.starTip(subject.system));
    if (!stands) this.clear();
    return !stands;
  }

  clear(): void {
    this.turnTo(null);
    this.tip.hide();
  }

  /** The cursor the mark under the pointer asks for; "" for none. */
  cursor(): string {
    return this.subject?.kind === "mark" ? (this.subject.answer.cursor ?? "help") : "";
  }

  /** Shows what there is to say of `system`; whether there is anything. */
  private lookAtStar(system: number): boolean {
    const added = addedTip(system);
    if (added) {
      this.turnTo({ kind: "star", said: added, system });
      this.tip.show({ ...this.at, ...added });
      return true;
    }
    if (this.subject?.kind === "star" && this.subject.system === system) return true;
    const node = useGalaxyStore.getState().systems.get(system);
    const said = this.starTip(system);
    if (!node || !said) return false;
    this.turnTo({ kind: "star", said, system });
    const { x, y } = this.drawn.at(node);
    this.tip.show({ ...this.cam.worldToScreen(x, y), ...said });
    return true;
  }

  private starTip(system: number): Tip | null {
    return addedTip(system) ?? this.said((layer) => layer.systemTip?.(system));
  }

  /** What the first layer with something to say says. */
  private said(ask: (layer: MapLayer) => Tip | null | undefined): Tip | null {
    for (const layer of this.layers) {
      const said = ask(layer);
      if (said) return said;
    }
    return null;
  }

  private turnTo(next: Subject | null): void {
    const last = this.subject;
    if (last?.kind === "mark" && !last.item.destroyed) last.answer.lit?.(false);
    this.subject = next;
    if (next?.kind === "mark") next.answer.lit?.(true);
  }
}

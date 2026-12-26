import type { Container } from "pixi.js";
import type { MapTooltipLine } from "../../store/mapChromeStore";

export interface Tip {
  title: string;
  lines: MapTooltipLine[];
}

/** What a mark does under a resting pointer. */
export interface Hovered {
  /** What its tooltip says; null while it has nothing to say, which leaves the pointer be. */
  tip(): Tip | null;
  /** The cursor over it, where the tool out has none of its own. */
  readonly cursor?: string;
  /** Lights the mark up, or puts it back. */
  lit?(on: boolean): void;
  /** What a left click on it does while the Select tool is out; other tools find no mark there. */
  click?(): void;
}

const hovered = new WeakMap<Container, Hovered>();

/**
 * Has `mark` answer the pointer with `answer`. When it does is for `PointerTips` alone, so a
 * layer never listens for the pointer or sets a cursor itself.
 */
export function answerHover(mark: Container, answer: Hovered): void {
  mark.eventMode = "static";
  hovered.set(mark, answer);
}

/** What `mark` answers the pointer with, if it does. */
export function hoverAnswer(mark: Container): Hovered | undefined {
  return hovered.get(mark);
}

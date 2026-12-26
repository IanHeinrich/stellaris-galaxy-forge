import type { Container } from "pixi.js";
import { hoverAnswer } from "../layers/hoverMarks";
import type { MapInput } from "./MapIntent";
import type { PointerTips } from "./PointerTips";

/**
 * A left click on a mark that does something of its own, as a menu row does it: pressed and let
 * go on the mark. Only that press is kept from the tool.
 */
export class MarkClick {
  private pressed: Container | null = null;

  constructor(private readonly tips: PointerTips) {}

  /** Whether a press on a mark waits for its release. */
  get held(): boolean {
    return this.pressed !== null;
  }

  /** Whether `input` is the mark's and not the tool's. A press counts only while marks are `free`. */
  takes(input: MapInput, free: boolean): boolean {
    if (input.kind === "move") return false;
    if (input.kind === "down") {
      this.pressed = free && input.button === 0 ? this.under(input) : null;
      return this.held;
    }
    const { pressed } = this;
    if (!pressed) return false;
    this.pressed = null;
    if (input.kind === "up" && this.under(input) === pressed) hoverAnswer(pressed)?.click?.();
    return true;
  }

  drop(): void {
    this.pressed = null;
  }

  private under({ sx, sy, system }: MapInput): Container | null {
    const mark = this.tips.markAt(sx, sy, system);
    return mark && hoverAnswer(mark)?.click ? mark : null;
  }
}

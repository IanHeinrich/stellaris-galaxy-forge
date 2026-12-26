import { BRUSH_TOOLS, type BrushTool, type EraseTarget } from "../../lib/brush/brushTools";
import type { BrushIntent, MapInput, MapModel } from "./MapIntent";

/**
 * A brush (ADR 0005): the left button lays one stroke from press to release, and a bare pointer
 * carries the brush circle. `Alt` held at the press inverts the stroke: it picks the inverse
 * brush, or flips a brush that has none.
 */
export class BrushModel implements MapModel {
  private stroke: BrushTool | null = null;

  /** `eraseTarget` is read at each input, since what Alt inverts Erase into follows it. */
  constructor(
    private readonly tool: BrushTool,
    private readonly intent: BrushIntent,
    private readonly eraseTarget: () => EraseTarget = () => "systems",
  ) {}

  handle(input: MapInput): void {
    switch (input.kind) {
      case "down":
        if (input.button !== 0 || this.stroke) return;
        this.stroke = this.toolAt(input);
        this.intent.beginStroke(this.stroke, input.wx, input.wy, this.flippedAt(input));
        return;
      case "move":
        if (this.stroke) this.intent.extendStroke(input.wx, input.wy);
        else this.hover(input);
        return;
      case "up":
        if (input.button !== 0 || !this.stroke) return;
        this.stroke = null;
        this.intent.commitStroke();
        this.hover(input);
        return;
      case "cancel":
        this.reset();
        return;
    }
  }

  cursor(): string {
    return "crosshair";
  }

  busy(): boolean {
    return this.stroke !== null;
  }

  dragging(): boolean {
    return this.stroke !== null;
  }

  reset(): void {
    if (this.stroke) this.intent.cancelStroke();
    this.stroke = null;
    this.intent.endBrush();
  }

  leave(): void {
    this.intent.endBrush();
  }

  private hover(input: MapInput): void {
    this.intent.hoverBrush(this.toolAt(input), input.wx, input.wy, this.flippedAt(input));
  }

  private toolAt(input: MapInput): BrushTool {
    return (input.alt && BRUSH_TOOLS[this.tool].inverse(this.eraseTarget())) || this.tool;
  }

  /** Whether Alt flips the brush itself, which has no inverse brush to turn into. */
  private flippedAt(input: MapInput): boolean {
    return input.alt && BRUSH_TOOLS[this.tool].inverse(this.eraseTarget()) === null;
  }
}

import type { MapInput, MapModel, TerritoryIntent } from "./MapIntent";
import { pastThreshold } from "./press";

/** A left-button press: where it went down, on which system, and whether it has become a stroke. */
interface Held {
  press: MapInput;
  started: boolean;
}

/**
 * The Territory tool: a click marks the system under it or takes its mark off, and a drag does the
 * same to every system it crosses, from the press on. At rest it says what the system under the
 * pointer has marked.
 */
export class TerritoryModel implements MapModel {
  private held: Held | null = null;
  private idle = "crosshair";

  constructor(private readonly intent: TerritoryIntent) {}

  handle(input: MapInput): void {
    if (!this.held) this.idle = idleCursor(input);
    switch (input.kind) {
      case "down":
        if (input.button !== 0 || this.held) return;
        this.held = { press: input, started: false };
        this.leave();
        return;
      case "move":
        if (this.held) this.drag(this.held, input);
        else this.hover(input);
        return;
      case "up":
        this.up(input);
        return;
      case "cancel":
        this.reset();
        return;
    }
  }

  cursor(): string {
    return this.held?.started ? "crosshair" : this.idle;
  }

  busy(): boolean {
    return this.held !== null;
  }

  dragging(): boolean {
    return this.held?.started ?? false;
  }

  reset(): void {
    if (this.held?.started) this.intent.endMarks(true);
    this.held = null;
    this.leave();
  }

  leave(): void {
    this.intent.hoverMark(null, 0, 0);
  }

  private hover(input: MapInput): void {
    this.intent.hoverMark(input.system, input.sx, input.sy);
  }

  private drag(held: Held, input: MapInput): void {
    if (!held.started) {
      if (!pastThreshold(held.press, input)) return;
      held.started = true;
      this.intent.sweepMarks(held.press.wx, held.press.wy);
    }
    this.intent.sweepMarks(input.wx, input.wy);
  }

  private up(input: MapInput): void {
    if (input.button !== 0 || !this.held) return;
    const { press, started } = this.held;
    this.held = null;
    if (started) this.intent.endMarks(false);
    else if (press.system !== null) this.intent.markSystem(press.system);
    this.idle = idleCursor(input);
    this.hover(input);
  }
}

function idleCursor(input: MapInput): string {
  return input.system === null ? "crosshair" : "pointer";
}

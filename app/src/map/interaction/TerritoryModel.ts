import type { MapInput, MapIntent, MapModel } from "./MapIntent";
import { pastThreshold } from "./press";

/** A left-button press: where it went down, on which system, and whether it has become a stroke. */
interface Held {
  press: MapInput;
  started: boolean;
}

/**
 * The Territory tool: a click marks the system under it or takes its mark off, and a drag does the
 * same to every system it crosses, from the press on. The middle button pans. At rest it says what
 * the system under the pointer has marked.
 */
export class TerritoryModel implements MapModel {
  private held: Held | null = null;
  private panning = false;
  private idle = "crosshair";

  handle(input: MapInput, intent: MapIntent): "consumed" | "pan" {
    if (!this.held) this.idle = input.system === null ? "crosshair" : "pointer";
    switch (input.kind) {
      case "down":
        this.down(input, intent);
        return "consumed";
      case "move":
        if (this.panning) return "pan";
        if (this.held) this.drag(this.held, input, intent);
        else intent.hoverMark(input.system, input.sx, input.sy);
        return "consumed";
      case "up":
        this.up(input, intent);
        return "consumed";
      case "cancel":
        this.reset(intent);
        return "consumed";
    }
  }

  cursor(): string {
    if (this.panning) return "grabbing";
    return this.held?.started ? "crosshair" : this.idle;
  }

  busy(): boolean {
    return this.held !== null || this.panning;
  }

  reset(intent: MapIntent): void {
    if (this.held?.started) intent.endMarks(true);
    intent.hoverMark(null, 0, 0);
    this.held = null;
    this.panning = false;
  }

  private down(input: MapInput, intent: MapIntent): void {
    if (this.busy()) return;
    if (input.button === 0) this.held = { press: input, started: false };
    else if (input.button === 1) this.panning = true;
    else return;
    intent.hoverMark(null, 0, 0);
  }

  private drag(held: Held, input: MapInput, intent: MapIntent): void {
    if (!held.started) {
      if (!pastThreshold(held.press, input)) return;
      held.started = true;
      intent.sweepMarks(held.press.wx, held.press.wy);
    }
    intent.sweepMarks(input.wx, input.wy);
  }

  private up(input: MapInput, intent: MapIntent): void {
    if (input.button === 1 && this.panning) {
      this.panning = false;
    } else if (input.button === 0 && this.held) {
      const { press, started } = this.held;
      this.held = null;
      if (started) intent.endMarks(false);
      else if (press.system !== null) intent.markSystem(press.system);
    } else {
      return;
    }
    this.idle = input.system === null ? "crosshair" : "pointer";
    intent.hoverMark(input.system, input.sx, input.sy);
  }
}

import { useMapChromeStore } from "../../store/mapChromeStore";
import type { Camera } from "../Camera";
import type { InputKind } from "./MapIntent";

/** `PointerEvent.button` values. */
const LEFT = 0;
const MIDDLE = 1;
const RIGHT = 2;
/** The `PointerEvent.buttons` bit of each button, by its `button` value. */
const HELD_BIT = [1, 4, 2];

/** Whether `button` is among those `e` says are down. */
function holds(e: PointerEvent, button: number): boolean {
  return (e.buttons & HELD_BIT[button]) !== 0;
}

/** What the bridge reads of an input: the pointer on the screen. */
interface ScreenInput {
  kind: InputKind;
  sx: number;
  sy: number;
}

/** The scene's gesture model, bound to the scene's intents. */
export interface BridgedModel<I> {
  /** "pan" from a move asks the bridge to pan the camera by the pointer's travel. */
  handle(input: I): "consumed" | "pan";
  cursor(): string;
}

/** What a scene's controller does around the bridge's own handling of each event. */
export interface PointerHooks<I> {
  /** Before the press reaches the model. */
  pressed?(input: I): void;
  /** After the move has reached the model, and the camera followed it when `panned`. */
  moved?(input: I, panned: boolean): void;
  /** After a release or a cancel has reached the model. */
  released?(): void;
  left(): void;
  /**
   * The map starts to pan with no press in progress: takes down what follows the pointer. A scene
   * that has this never sees a middle press, and one without it pans from its model.
   */
  rest?(): void;
  /** `input` measured again under the camera as it stands now, at the same screen point. */
  remeasure?(input: I): I;
}

/**
 * Turns the canvas's pointer events into a scene's inputs, through its picker, and feeds them to
 * its model: it captures the pointer, closes the context menu on a press and shows the model's
 * cursor. The middle button and the pan keys pan the map while they are held, whatever the model
 * is doing: the cursor says so, a gesture in progress waits and goes on after, and with none the
 * model sees no pointer until the pan ends. A gesture ends where its own button is let go, and is
 * cancelled when the pointer or that release is lost.
 */
export class PointerBridge<I extends ScreenInput> {
  private panFrom: { sx: number; sy: number } | null = null;
  /** The button whose press the model holds, until it hears the release. */
  private pressed: number | null = null;
  /** Whether the held middle button pans the map. */
  private middlePan = false;
  /** Whether the pan keys are held. */
  private keyPan = false;
  /** The last move the model saw during a press, which a camera move replays. */
  private lastMove: I | null = null;
  /** The camera's revision when the model last saw the pointer. */
  private rev = -1;
  private readonly listeners: Array<() => void> = [];

  constructor(
    private readonly canvas: HTMLCanvasElement,
    private readonly cam: Camera,
    private readonly pick: (kind: InputKind, e: PointerEvent) => I,
    private readonly model: BridgedModel<I>,
    private readonly hooks: PointerHooks<I>,
  ) {}

  get bound(): boolean {
    return this.listeners.length > 0;
  }

  /** Whether the middle button is panning the map. */
  get panning(): boolean {
    return this.middlePan;
  }

  bind(): void {
    if (this.bound) return;
    const canvas = this.canvas;
    const on = <K extends keyof HTMLElementEventMap>(
      type: K,
      handler: (e: HTMLElementEventMap[K]) => void,
    ) => {
      canvas.addEventListener(type, handler);
      this.listeners.push(() => canvas.removeEventListener(type, handler));
    };

    on("pointerdown", (e) => {
      useMapChromeStore.getState().closeContextMenu();
      if (e.button === MIDDLE && this.hooks.rest) {
        canvas.setPointerCapture(e.pointerId);
        this.startPan(e);
        return;
      }
      const input = this.pick("down", e);
      this.hooks.pressed?.(input);
      this.panFrom = { sx: input.sx, sy: input.sy };
      this.pressed = e.button;
      this.lastMove = null;
      canvas.setPointerCapture(e.pointerId);
      this.handle(input);
    });
    on("pointermove", (e) => {
      if (e.buttons === 0) this.lose(e);
      if (this.chorded(e)) return;
      this.move(this.pick("move", e));
    });
    on("pointerup", (e) => {
      this.endPan();
      if (canvas.hasPointerCapture(e.pointerId)) canvas.releasePointerCapture(e.pointerId);
      if (this.pressed === null) this.move(this.pick("move", e));
      else this.release(this.pick(e.button === this.pressed ? "up" : "cancel", e));
    });
    on("pointercancel", (e) => {
      this.endPan();
      this.release(this.pick("cancel", e));
    });
    on("lostpointercapture", (e) => this.lose(e));
    on("pointerleave", () => this.hooks.left());
    // Windows starts autoscroll, and Linux pastes, on a middle press the page lets through. A
    // right press opens the context menu on pointerdown, and its mousedown would then move focus
    // from the menu to the page.
    on("mousedown", (e) => {
      if (e.button === MIDDLE || e.button === RIGHT) e.preventDefault();
    });
  }

  unbind(): void {
    for (const off of this.listeners.splice(0)) off();
    this.pressed = null;
    this.keyPan = false;
    this.drop();
  }

  /** Ends a pan the pointer makes, and forgets the last move. */
  drop(): void {
    this.endPan();
    this.lastMove = null;
  }

  /** Takes whether the pan keys are held, and answers whether that changed. */
  holdKeys(held: boolean): boolean {
    if (held === this.keyPan) return false;
    this.keyPan = held;
    if (held) this.rest();
    this.showCursor();
    return true;
  }

  /** The cursor of a pan, or else the one the model asks for. */
  showCursor(): void {
    this.canvas.style.cursor = this.middlePan || this.keyPan ? "grabbing" : this.model.cursor();
  }

  /** Hands `input` to the model and shows the cursor it asks for. */
  handle(input: I): "consumed" | "pan" {
    const result = this.model.handle(input);
    if (input.kind === "move" && this.pressed !== null) this.lastMove = input;
    this.rev = this.cam.rev;
    this.showCursor();
    return result;
  }

  /**
   * The camera moved under a held press without the pointer moving, as the pan keys move it: the
   * model sees the last move again, so what it drags stays under the pointer.
   */
  follow(): void {
    if (this.rev === this.cam.rev) return;
    this.rev = this.cam.rev;
    const last = this.lastMove;
    if (this.pressed === null || this.middlePan || !last || !this.hooks.remeasure) return;
    this.move(this.hooks.remeasure(last));
  }

  /** The pointer is at `input`: a held gesture follows it, and with none the model sees it at rest. */
  move(input: I): void {
    if (this.pressed === null && (this.middlePan || this.keyPan)) {
      this.hooks.moved?.(input, true);
      return;
    }
    const panned = this.handle(input) === "pan";
    if (panned) this.panTo(input);
    this.hooks.moved?.(input, panned);
  }

  private release(input: I): void {
    this.pressed = null;
    this.lastMove = null;
    this.handle(input);
    this.hooks.released?.();
    if (this.middlePan || this.keyPan) this.rest();
  }

  /** Cancels what a button holds, whose release went somewhere else. */
  private lose(e: PointerEvent): void {
    if (this.pressed === null && !this.middlePan) return;
    this.endPan();
    this.release(this.pick("cancel", e));
  }

  private rest(): void {
    if (this.pressed === null) this.hooks.rest?.();
  }

  /** Pans the camera by the pointer's travel since the last pan, or starts a pan from here. */
  private panTo(input: I): void {
    const from = this.panFrom;
    if (from) this.cam.panBy(input.sx - from.sx, input.sy - from.sy);
    this.panFrom = { sx: input.sx, sy: input.sy };
    this.rev = this.cam.rev;
  }

  /**
   * While one button is held, the browser sends another's press or release as a move with
   * `button` set to it. The model's own button let go ends the gesture there, whichever others
   * are still down. The middle one pans the map, and the moves while it is held pan it rather
   * than reach the model. Returns whether the bridge dealt with the event itself.
   */
  private chorded(e: PointerEvent): boolean {
    if (this.pressed !== null && e.button === this.pressed && !holds(e, this.pressed)) {
      this.release(this.pick("up", e));
      return true;
    }
    if (!this.middlePan) {
      if (e.button !== MIDDLE || !holds(e, MIDDLE)) return false;
      if (this.pressed !== LEFT && !this.hooks.rest) return false;
      this.startPan(e);
      return true;
    }
    if (e.button === MIDDLE && !holds(e, MIDDLE)) {
      this.endPan();
      return false;
    }
    const input = this.pick("move", e);
    this.panTo(input);
    this.hooks.moved?.(input, true);
    return true;
  }

  private startPan(e: PointerEvent): void {
    useMapChromeStore.getState().closeContextMenu();
    this.middlePan = true;
    const input = this.pick("move", e);
    this.panFrom = { sx: input.sx, sy: input.sy };
    this.rest();
    this.showCursor();
    this.hooks.moved?.(input, true);
  }

  private endPan(): void {
    this.middlePan = false;
    this.panFrom = null;
  }
}

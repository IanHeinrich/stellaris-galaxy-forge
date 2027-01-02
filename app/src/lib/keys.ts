import { SAVE_X_SIGN, SAVE_Y_SIGN } from "./geometry/geometry";
import { TOOLS, type Tool } from "./tools";

/** The key that picks a tool. */
export type ToolAction = `${Tool}Tool`;

/** Global keyboard bindings. Pan keys (WASD/arrows) are held keys and live in the map. */
export type KeyAction =
  | "fit"
  | "fitSelection"
  | "clearSelection"
  | "selectAll"
  | "deleteSelection"
  | "open"
  | "browse"
  | "focusSearch"
  | "undo"
  | "redo"
  | "cutPlanets"
  | "copyPlanets"
  | "pastePlanets"
  | "save"
  | "saveAs"
  | "close"
  | "toggleDock"
  | "issuesTab"
  | "inspectorBack"
  | "browseInitializers"
  | "toggleScriptLayers"
  | "toggleInitializerLayers"
  | "toggleSymmetry"
  | "enterSystem"
  | "toggleSystemView"
  | ToolAction;

/** A world offset that moves the selection one step across the screen. */
export interface Nudge {
  dx: number;
  dy: number;
}

/** One unit of screen travel per arrow, in world coordinates. */
const ARROW_UNIT: Record<string, Nudge> = {
  ArrowUp: { dx: 0, dy: -SAVE_Y_SIGN },
  ArrowDown: { dx: 0, dy: SAVE_Y_SIGN },
  ArrowLeft: { dx: -SAVE_X_SIGN, dy: 0 },
  ArrowRight: { dx: SAVE_X_SIGN, dy: 0 },
};

export interface KeyLike {
  key: string;
  ctrlKey: boolean;
  metaKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
}

interface Binding {
  /** `KeyboardEvent.key`, lower case for a letter. */
  key: string;
  action: KeyAction;
  /** Ctrl, or Cmd on a Mac. */
  mod?: boolean;
  /** Whether Alt must be held; Alt is otherwise the brushes' own modifier. */
  alt?: boolean;
  /** Whether Shift must be held, or must not be; either when absent. */
  shift?: boolean;
  /** Fires while a field has the caret. */
  inInput?: boolean;
  /** Fires whatever modifiers are held. */
  anyModifiers?: boolean;
  /** Fires only while there is somewhere to go back to: a crumb, or out of a system. */
  whileBack?: boolean;
}

/** Every binding, first match wins; an action's first binding is the one its label spells. */
const BINDINGS: readonly Binding[] = [
  { key: "Escape", action: "clearSelection", inInput: true, anyModifiers: true },
  { key: "o", mod: true, shift: false, action: "open", inInput: true },
  { key: "o", mod: true, shift: true, action: "browse", inInput: true },
  { key: "s", mod: true, shift: false, action: "save", inInput: true },
  { key: "s", mod: true, shift: true, action: "saveAs", inInput: true },
  { key: "w", mod: true, action: "close", inInput: true },
  { key: "f", shift: false, action: "focusSearch" },
  { key: "k", mod: true, action: "focusSearch", inInput: true },
  { key: "z", mod: true, shift: false, action: "undo" },
  { key: "y", mod: true, action: "redo" },
  { key: "z", mod: true, shift: true, action: "redo" },
  { key: "x", mod: true, shift: false, action: "cutPlanets" },
  { key: "c", mod: true, shift: false, action: "copyPlanets" },
  { key: "v", mod: true, shift: false, action: "pastePlanets" },
  { key: "a", mod: true, action: "selectAll" },
  { key: "`", action: "toggleScriptLayers" },
  { key: "~", action: "toggleScriptLayers" },
  { key: "0", action: "toggleInitializerLayers" },
  { key: "Home", action: "fit" },
  { key: "f", shift: true, action: "fitSelection" },
  { key: "/", action: "focusSearch" },
  { key: "ArrowLeft", alt: true, action: "inspectorBack", whileBack: true },
  { key: "Backspace", action: "inspectorBack", whileBack: true },
  { key: "Enter", action: "enterSystem" },
  { key: "Delete", action: "deleteSelection" },
  { key: "Backspace", action: "deleteSelection" },
  { key: "b", mod: true, shift: false, action: "toggleDock" },
  { key: "i", shift: false, action: "issuesTab" },
  { key: "i", shift: true, action: "browseInitializers" },
  ...TOOLS.map((t): Binding => ({ key: t.key, shift: false, action: toolAction(t.id) })),
  { key: "m", shift: false, action: "toggleSystemView" },
  { key: "m", shift: true, action: "toggleSymmetry" },
];

/** The action that picks `tool`. */
export function toolAction(tool: Tool): ToolAction {
  return `${tool}Tool`;
}

export function isToolAction(action: KeyAction): action is ToolAction {
  return TOOLS.some((t) => toolAction(t.id) === action);
}

/** The tool `action` picks. */
export function toolOfAction(action: ToolAction): Tool {
  return TOOLS.find((t) => toolAction(t.id) === action)!.id;
}

const KEY_NAMES: Record<string, string> = { Escape: "Esc", Delete: "Del", ArrowLeft: "←" };

function labelOf(b: Binding): string {
  const key = KEY_NAMES[b.key] ?? (b.key.length === 1 ? b.key.toUpperCase() : b.key);
  return [b.mod && "Ctrl", b.alt && "Alt", b.shift && "Shift", key].filter(Boolean).join("+");
}

/** Every bound action with each of its keys, spelled as `shortcutLabel` spells the first. */
export function shortcutLabelsByAction(): Map<KeyAction, string[]> {
  const labels = new Map<KeyAction, string[]>();
  for (const b of BINDINGS) labels.set(b.action, [...(labels.get(b.action) ?? []), labelOf(b)]);
  return labels;
}

/** How menus and tooltips spell the key for `action`, such as "Ctrl+Z" or "V". */
export function shortcutLabel(action: KeyAction): string {
  const binding = BINDINGS.find((b) => b.action === action);
  return binding ? labelOf(binding) : "";
}

function matches(b: Binding, e: KeyLike, key: string, inInput: boolean, canGoBack: boolean) {
  if (b.key !== key || (inInput && !b.inInput) || (b.whileBack && !canGoBack)) return false;
  if (b.anyModifiers) return true;
  const mod = e.ctrlKey || e.metaKey;
  return (
    mod === !!b.mod && e.altKey === !!b.alt && (b.shift === undefined || b.shift === e.shiftKey)
  );
}

/**
 * The action bound to a key press, or null. `inInput` suppresses bare keys while typing, and
 * `canGoBack` gives Backspace and Alt+← to going back while the inspector has a crumb to pop or
 * a system is shown.
 */
export function keyAction(e: KeyLike, inInput: boolean, canGoBack = false): KeyAction | null {
  const key = e.key.length === 1 ? e.key.toLowerCase() : e.key;
  return BINDINGS.find((b) => matches(b, e, key, inInput, canGoBack))?.action ?? null;
}

/** The layer a number key toggles, as an index into the store's number-key table, or null. */
export function layerKeyOf(e: KeyLike, inInput: boolean): number | null {
  if (inInput || e.ctrlKey || e.metaKey || e.altKey || e.shiftKey) return null;
  const digit = Number(e.key);
  return Number.isInteger(digit) && digit >= 1 && digit <= 9 ? digit - 1 : null;
}

/** Shift+Arrow nudges by one unit and Ctrl+Shift+Arrow by ten, in screen directions. */
export function nudgeOf(e: KeyLike, inInput: boolean): Nudge | null {
  const unit = ARROW_UNIT[e.key];
  if (!unit || inInput || !e.shiftKey || e.altKey) return null;
  const step = e.ctrlKey || e.metaKey ? 10 : 1;
  return { dx: unit.dx * step, dy: unit.dy * step };
}

/**
 * A nudge as a system view body takes it, in degrees and units: screen right turns it clockwise
 * as drawn and screen up steps it out.
 */
export function orbitNudge({ dx, dy }: Nudge): { turn: number; out: number } {
  const right = dx * SAVE_X_SIGN;
  const up = -dy * SAVE_Y_SIGN;
  return { turn: right * SAVE_X_SIGN * SAVE_Y_SIGN + 0, out: up + 0 };
}

/**
 * Which way `[` and `]` step, and how far a nebula's radius moves: one, or five with Shift.
 * A brush takes only the sign.
 */
export function radiusStepOf(e: KeyLike, inInput: boolean): number | null {
  if (inInput || e.ctrlKey || e.metaKey || e.altKey) return null;
  const step = e.shiftKey ? 5 : 1;
  if (e.key === "[" || e.key === "{") return -step;
  if (e.key === "]" || e.key === "}") return step;
  return null;
}

/** The types of input that hold no text. */
const UNTYPED = new Set(["checkbox", "radio", "range", "color", "button", "file"]);

/** Whether `target` holds text being typed, which every key but a shortcut's own goes to. */
export function isEditableTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  if (target.tagName === "INPUT") return !UNTYPED.has((target as HTMLInputElement).type);
  return target.tagName === "TEXTAREA" || target.isContentEditable;
}

/** The keys that move a slider, or go from one radio button to the next. */
const STEP_KEYS: Readonly<Record<string, readonly string[]>> = {
  radio: Object.keys(ARROW_UNIT),
  range: [...Object.keys(ARROW_UNIT), "Home", "End", "PageUp", "PageDown"],
};

/**
 * Whether the control `target` answers `e` itself: a text field any key, a list of choices the ones
 * that open it or find a choice in it, and a slider or a radio button the ones that move it.
 */
export function takesKey(target: EventTarget | null, e: KeyLike): boolean {
  if (isEditableTarget(target)) return true;
  if (!(target instanceof HTMLElement)) return false;
  if (target.tagName === "SELECT") return !e.ctrlKey && !e.metaKey && e.key !== "Escape";
  if (target.tagName !== "INPUT") return false;
  return STEP_KEYS[(target as HTMLInputElement).type]?.includes(e.key) === true;
}

/**
 * Whether a modal dialog is open. It holds every key, wherever focus is, so no app or map
 * shortcut answers one; the dialog's own controls handle what reaches them.
 */
export function modalDialogOpen(): boolean {
  return document.querySelector('[aria-modal="true"]') !== null;
}

/** Whether `target` is inside a menu, whose items take the arrow keys. */
export function isMenuTarget(target: EventTarget | null): boolean {
  return target instanceof HTMLElement && target.closest('[role="menu"]') !== null;
}

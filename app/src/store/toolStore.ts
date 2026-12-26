import { create } from "zustand";
import type { EraseTarget } from "../lib/brush/brushTools";
import { chosenFlag, type FlagBrush } from "../lib/brush/flagBrush";
import {
  presetShape,
  type HeightBrush,
  type HeightMode,
  type RipplePreset,
  type RippleShape,
} from "../lib/brush/heightBrush";
import { homeSystems } from "../lib/brush/special";
import type { SpreadBrush } from "../lib/brush/spread";
import { LANE_MODES, type LaneMode } from "../lib/placement/lanes";
import { LEAST_SPACING, MOST_SPACING } from "../lib/placement/limits";
import { clampTo } from "../lib/geometry/geometry";
import { isSymmetry, type ActiveSymmetry, type Symmetry } from "../lib/geometry/symmetry";
import { roundHeight } from "../lib/height";
import { regionIndex } from "../lib/empires/precursors";
import { TOOL_ENTRY, toolTakes, type Tool } from "../lib/tools";
import { barShows, type BarMode } from "../lib/visual/barMode";
import { clampTilt } from "../lib/visual/tilt";
import { documentCapabilities } from "../lib/capabilities";
import { canEdit, useFileSessionStore } from "./fileSessionStore";
import { useGalaxyStore } from "./galaxyStore";
import { useGameDataStore } from "./gameDataStore";
import { openedPrecursors } from "./precursors";
import { PREF_KEYS } from "./app/prefKeys";
import { isBoolean, isFiniteNumber, isOneOf, prefField, type PrefField } from "./app/prefs";
import { placementBoundsNow, shapeSlice, type ShapeState } from "./editor/toolStore.shape";
import { territorySlice, type TerritoryState } from "./editor/toolStore.territory";

/** What Shift+M turns on before any symmetry has been picked. */
export const DEFAULT_SYMMETRY: ActiveSymmetry = { kind: "rotate", n: 4 };

/** Brush diameter, in world units. */
export const SIZE_RANGE = { min: 5, max: 400, fallback: 40 } as const;
/** Distance between the systems a paint stroke lays down, in world units. */
export const SPACING_RANGE = { min: LEAST_SPACING, max: MOST_SPACING, fallback: 25 } as const;
/** What one `[` or `]` multiplies or divides the brush size by. */
const SIZE_STEP = 1.2;

/** The Density slider's integer steps, mapped log-in-spacing so the dense end keeps fine control. */
export const SPACING_SLIDER_MAX = 1000;
const SPACING_LOG_MIN = Math.log(SPACING_RANGE.min);
const SPACING_LOG_MAX = Math.log(SPACING_RANGE.max);
const SPACING_LOG_SPAN = SPACING_LOG_MAX - SPACING_LOG_MIN;

/** Spacing rounded to one decimal place. */
function roundSpacing(value: number): number {
  return Math.round(value * 10) / 10;
}

/** The height brush's controls: Set's height, Raise's and Smooth's strength, and a ripple's shape. */
export const HEIGHT_SET_RANGE = { min: -200, max: 200, step: 0.1 } as const;
export const RAISE_RANGE = { min: 1, max: 50 } as const;
export const SMOOTH_RANGE = { min: 1, max: 100 } as const;
/** The spread brush's Strength, in percent. */
export const SPREAD_RANGE = { min: 1, max: 100 } as const;
/** The ripple's sliders, wide enough for a Dome or Crater at the largest brush. */
export const RIPPLE_RANGES: Record<keyof RippleShape, { min: number; max: number }> = {
  height: { min: -100, max: 100 },
  spacing: { min: 5, max: presetShape("dome", SIZE_RANGE.max).spacing },
  fade: { min: 10, max: presetShape("dome", SIZE_RANGE.max).fade },
};

/** Whether a preset's shape follows the brush size, so a resize keeps it one hump or bowl. */
function followsSize(preset: RipplePreset | null): boolean {
  return preset === "dome" || preset === "crater";
}

/** The most systems one paint brush circle may hold, so a large brush cannot flood the map. */
export const MAX_SYSTEMS_PER_BRUSH = 60;

/** The share of an area a Poisson-disc sample at spacing `d` fills, as systems per d². */
const PACKING = 0.7;

/** The least spacing a brush of `size` may paint at, so its circle holds at most `MAX_SYSTEMS_PER_BRUSH`. */
export function minSpacingFor(size: number): number {
  const r = size / 2;
  const least = Math.sqrt((PACKING * Math.PI * r * r) / MAX_SYSTEMS_PER_BRUSH);
  return clampTo(Math.ceil(least * 10) / 10, SPACING_RANGE);
}

/** The spacing a stroke paints at: the chosen one, widened when the brush is too large for it. */
export function effectiveSpacing(size: number, spacing: number): number {
  return Math.max(spacing, minSpacingFor(size));
}

/** Density slider position (0 sparse .. `SPACING_SLIDER_MAX` dense) for `spacing`, log-in-spacing. */
export function sliderOfSpacing(spacing: number): number {
  const clamped = clampTo(spacing, SPACING_RANGE);
  const t = (SPACING_LOG_MAX - Math.log(clamped)) / SPACING_LOG_SPAN;
  return Math.round(clampTo(t, { min: 0, max: 1 }) * SPACING_SLIDER_MAX);
}

/** The spacing, in world units, for a Density slider position in `[0, SPACING_SLIDER_MAX]`. */
export function spacingOfSlider(v: number): number {
  const t = clampTo(v, { min: 0, max: SPACING_SLIDER_MAX }) / SPACING_SLIDER_MAX;
  const spacing = Math.exp(SPACING_LOG_MAX - t * SPACING_LOG_SPAN);
  return clampTo(roundSpacing(spacing), SPACING_RANGE);
}

const ERASE_TARGETS: readonly EraseTarget[] = ["systems", "lanes"];
export const SYMMETRY_OFF: Symmetry = { kind: "off" };

export interface ToolState extends ShapeState, TerritoryState {
  tool: Tool;
  size: number;
  spacing: number;
  laneMode: LaneMode;
  eraseTarget: EraseTarget;
  /** Whether the erase brush takes systems that carry an initializer, a spawn or a special. */
  eraseSpecials: boolean;
  /** The global symmetry: each edit and brush stroke repeated about the galaxy's centre. */
  symmetry: Symmetry;
  /** The symmetry Shift+M turns back on: the last one picked. */
  lastSymmetry: ActiveSymmetry;
  /** The tilt view's angle in degrees, 0 for the flat map; a view setting, never saved. */
  tilt: number;
  /** Whether the rail's symmetry flyout is open. */
  symmetryMenu: boolean;
  heightMode: HeightMode;
  /** Set's height, as the editor shows it. */
  heightValue: number;
  raiseStrength: number;
  /** Smooth's strength, in percent. */
  smoothStrength: number;
  ripple: RippleShape;
  /** The preset the ripple is, or null once a slider has moved it off one. */
  ripplePreset: RipplePreset | null;
  /** The spread brush's Strength, in percent. */
  spreadStrength: number;
  /** Whether the spread brush moves special and home systems too. */
  spreadSpecials: boolean;
  /** The flag the Flag brush paints, as chosen; null for the first precursor region of the opened save. */
  flagName: string | null;
  /**
   * Switches tool, refusing one the open document cannot take; true when `tool` is now current.
   * Callers check `toolAllowed` first: this does not know which bar is shown.
   */
  setTool(tool: Tool): boolean;
  setSize(size: number): void;
  /** `[` shrinks the brush and `]` grows it, or the pending shape in the Shape tool, by a constant ratio. */
  stepSize(dir: -1 | 1): void;
  setSpacing(spacing: number): void;
  setLaneMode(mode: LaneMode): void;
  setEraseTarget(target: EraseTarget): void;
  setEraseSpecials(on: boolean): void;
  setSymmetry(symmetry: Symmetry): void;
  /** Shift+M: turns symmetry off, or back on as it last was. */
  toggleSymmetry(): void;
  setSymmetryMenu(open: boolean): void;
  setTilt(degrees: number): void;
  setHeightMode(mode: HeightMode): void;
  setHeightValue(value: number): void;
  setRaiseStrength(strength: number): void;
  setSmoothStrength(strength: number): void;
  /** Moves one or more of the ripple's sliders, which leaves any preset. */
  setRipple(change: Partial<RippleShape>): void;
  pickRipplePreset(preset: RipplePreset): void;
  setSpreadStrength(strength: number): void;
  setSpreadSpecials(on: boolean): void;
  setFlagName(name: string): void;
}

function isActiveSymmetry(value: unknown): value is ActiveSymmetry {
  return isSymmetry(value) && value.kind !== "off";
}

const SIZE = prefField(PREF_KEYS.brushSize, SIZE_RANGE.fallback, isFiniteNumber);
const SPACING = prefField(PREF_KEYS.brushSpacing, SPACING_RANGE.fallback, isFiniteNumber);
const LANE_MODE = prefField(PREF_KEYS.brushLaneMode, "nearby", isOneOf(LANE_MODES));
const ERASE_TARGET = prefField(PREF_KEYS.eraseTarget, "systems", isOneOf(ERASE_TARGETS));
const ERASE_SPECIALS = prefField(PREF_KEYS.eraseSpecials, false, isBoolean);
const SPREAD_SPECIALS = prefField(PREF_KEYS.spreadSpecials, false, isBoolean);
const SYMMETRY = prefField(PREF_KEYS.symmetry, SYMMETRY_OFF, isSymmetry);
const LAST_SYMMETRY = prefField(PREF_KEYS.symmetryLast, DEFAULT_SYMMETRY, isActiveSymmetry);

function storedLastSymmetry(): ActiveSymmetry {
  const current = SYMMETRY.read();
  return LAST_SYMMETRY.read(current.kind === "off" ? DEFAULT_SYMMETRY : current);
}

function storedNumber(
  field: PrefField<number>,
  range: { min: number; max: number; fallback: number },
): number {
  return clampTo(field.read(), range);
}

/** The height brush as the options stand, `flipped` while Alt is held. */
export function heightBrush(flipped: boolean): HeightBrush {
  const t = useToolStore.getState();
  return {
    mode: t.heightMode,
    value: t.heightValue,
    raise: t.raiseStrength,
    smooth: t.smoothStrength / 100,
    ripple: t.ripple,
    flipped,
  };
}

/** The spread brush as the options and the open document stand, Gather while Alt is held. */
export function spreadBrush(flipped: boolean): SpreadBrush {
  const t = useToolStore.getState();
  const { systems, countries } = useGalaxyStore.getState();
  return {
    strength: t.spreadStrength / 100,
    specials: t.spreadSpecials,
    gather: flipped,
    ...placementBoundsNow(),
    kept: new Set([
      ...homeSystems(systems.values(), countries.values()),
      ...useGameDataStore.getState().special.keys(),
    ]),
  };
}

/** The Flag brush as the options stand, removing while Alt is held. */
export function flagBrush(flipped: boolean): FlagBrush {
  return {
    name: chosenFlag(useToolStore.getState().flagName, openedPrecursors()),
    remove: flipped,
  };
}

/** Whether the Flag brush is the tool and paints a precursor's region, which shows that layer (D6). */
export function flagBrushPaintsRegion(): boolean {
  if (useToolStore.getState().tool !== "flag") return false;
  const name = flagBrush(false).name;
  return name !== null && regionIndex(useGameDataStore.getState().precursors).has(name);
}

/** Whether `tool` can be picked on the bar `mode`; where the bar hides the tools only Select works. */
export function toolAllowed(tool: Tool, mode: BarMode): boolean {
  if (tool !== "select" && !barShows(mode, "tools")) return false;
  return documentTakes(tool);
}

/** Whether the open document can take `tool`. */
function documentTakes(tool: Tool): boolean {
  if (TOOL_ENTRY[tool].requires === null) return true;
  const session = useFileSessionStore.getState();
  return session.status === "ready" && toolTakes(documentCapabilities(session), tool);
}

/** Whether the open document can take symmetry. */
export function symmetryAllowed(): boolean {
  return canEdit("symmetry");
}

export const useToolStore = create<ToolState>((set, get) => ({
  tool: "select",
  size: storedNumber(SIZE, SIZE_RANGE),
  spacing: storedNumber(SPACING, SPACING_RANGE),
  laneMode: LANE_MODE.read(),
  eraseTarget: ERASE_TARGET.read(),
  eraseSpecials: ERASE_SPECIALS.read(),
  symmetry: SYMMETRY.read(),
  lastSymmetry: storedLastSymmetry(),
  symmetryMenu: false,
  tilt: 0,
  heightMode: "raise",
  heightValue: 20,
  raiseStrength: 10,
  smoothStrength: 50,
  ripple: presetShape("ripples", SIZE_RANGE.fallback),
  ripplePreset: "ripples",
  spreadStrength: 50,
  spreadSpecials: SPREAD_SPECIALS.read(),
  flagName: null,
  ...shapeSlice(set, get),
  ...territorySlice(set, get),

  setTool(tool) {
    if (!documentTakes(tool)) return false;
    const was = get().tool;
    if (was === tool) return true;
    // The tool goes first: a drag the swap cancels puts its shape back only in the Shape tool.
    set({ tool });
    if (was === "shape") get().dropShape();
    if (tool === "shape") get().startShape();
    if (was === "territory") get().clearMarks();
    if (tool === "territory") get().startTerritory();
    return true;
  },

  setSize(size) {
    const clamped = clampTo(Math.round(size), SIZE_RANGE);
    set({ size: clamped });
    SIZE.save(clamped);
    const { ripplePreset } = get();
    if (ripplePreset !== null && followsSize(ripplePreset)) {
      set({ ripple: presetShape(ripplePreset, clamped) });
    }
  },

  stepSize(dir) {
    if (get().tool === "territory") return;
    if (get().tool === "shape") {
      get().scaleShape(dir > 0 ? SIZE_STEP : 1 / SIZE_STEP);
      return;
    }
    const size = get().size;
    get().setSize(dir > 0 ? size * SIZE_STEP : size / SIZE_STEP);
  },

  setSpacing(spacing) {
    const clamped = clampTo(roundSpacing(spacing), SPACING_RANGE);
    set({ spacing: clamped });
    SPACING.save(clamped);
  },

  setLaneMode(laneMode) {
    set({ laneMode });
    LANE_MODE.save(laneMode);
  },

  setEraseTarget(eraseTarget) {
    set({ eraseTarget });
    ERASE_TARGET.save(eraseTarget);
  },

  setEraseSpecials(eraseSpecials) {
    set({ eraseSpecials });
    ERASE_SPECIALS.save(eraseSpecials);
  },

  setSymmetry(symmetry) {
    if (symmetry.kind !== "off" && !symmetryAllowed()) return;
    set({ symmetry });
    SYMMETRY.save(symmetry);
    if (symmetry.kind === "off") return;
    set({ lastSymmetry: symmetry });
    LAST_SYMMETRY.save(symmetry);
  },

  setSymmetryMenu(symmetryMenu) {
    if (get().symmetryMenu !== symmetryMenu) set({ symmetryMenu });
  },

  setTilt(degrees) {
    const tilt = clampTilt(degrees);
    if (get().tilt !== tilt) set({ tilt });
  },

  setHeightMode(heightMode) {
    set({ heightMode });
  },

  setHeightValue(value) {
    set({ heightValue: clampTo(roundHeight(value), HEIGHT_SET_RANGE) });
  },

  setRaiseStrength(strength) {
    set({ raiseStrength: clampTo(Math.round(strength), RAISE_RANGE) });
  },

  setSmoothStrength(strength) {
    set({ smoothStrength: clampTo(Math.round(strength), SMOOTH_RANGE) });
  },

  setRipple(change) {
    const ripple = { ...get().ripple };
    for (const key of Object.keys(change) as Array<keyof RippleShape>) {
      const value = change[key];
      if (value !== undefined) ripple[key] = clampTo(Math.round(value), RIPPLE_RANGES[key]);
    }
    set({ ripple, ripplePreset: null });
  },

  pickRipplePreset(preset) {
    set({ ripple: presetShape(preset, get().size), ripplePreset: preset });
  },

  setSpreadStrength(strength) {
    set({ spreadStrength: clampTo(Math.round(strength), SPREAD_RANGE) });
  },

  setSpreadSpecials(spreadSpecials) {
    set({ spreadSpecials });
    SPREAD_SPECIALS.save(spreadSpecials);
  },

  setFlagName(flagName) {
    set({ flagName });
  },

  toggleSymmetry() {
    const { symmetry, lastSymmetry } = get();
    get().setSymmetry(symmetry.kind === "off" ? lastSymmetry : SYMMETRY_OFF);
  },
}));

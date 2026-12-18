import type { EraseTarget } from "./brush/brushTools";
import type { HeightMode, RipplePreset } from "./brush/heightBrush";
import { t, type MessageKey } from "./i18n";
import type { LaneMode } from "./placement/lanes";

/** One entry of a drop-down the tool options offer, and the words it reads as. */
export interface Choice<T extends string> {
  value: T;
  label: MessageKey;
}

export const LANE_MODE_CHOICES: readonly Choice<LaneMode>[] = [
  { value: "off", label: "tools.lane_mode.off" },
  { value: "new", label: "tools.lane_mode.new" },
  { value: "nearby", label: "tools.lane_mode.nearby" },
];

export const ERASE_TARGET_CHOICES: readonly Choice<EraseTarget>[] = [
  { value: "systems", label: "tools.erase_target.systems" },
  { value: "lanes", label: "tools.erase_target.lanes" },
];

/** The choice whose value is `text`, which a drop-down reports as a string; null when none is. */
export function choiceOf<T extends string>(choices: readonly Choice<T>[], text: string): T | null {
  return choices.find((choice) => choice.value === text)?.value ?? null;
}

/** A mode or preset's button: its name and, for its tooltip, what it does. */
interface ButtonCopy {
  label: MessageKey;
  title: MessageKey;
}

/** Each Height brush mode: its button, and the hint under the options while it is chosen. */
export const HEIGHT_MODE_ROWS: Record<HeightMode, ButtonCopy & { hint: MessageKey }> = {
  set: {
    label: "tools.height_mode.set.label",
    title: "tools.height_mode.set.title",
    hint: "tools.height_mode.set.hint",
  },
  raise: {
    label: "tools.height_mode.raise.label",
    title: "tools.height_mode.raise.title",
    hint: "tools.height_mode.raise.hint",
  },
  ripple: {
    label: "tools.height_mode.ripple.label",
    title: "tools.height_mode.ripple.title",
    hint: "tools.height_mode.ripple.hint",
  },
  smooth: {
    label: "tools.height_mode.smooth.label",
    title: "tools.height_mode.smooth.title",
    hint: "tools.height_mode.smooth.hint",
  },
};

export const SPREAD_HINT: MessageKey = "tools.spread.hint";

export const FLAG_HINT: MessageKey = "tools.flag_brush.hint";

/** Each ripple preset's button. */
export const RIPPLE_PRESET_ROWS: Record<RipplePreset, ButtonCopy> = {
  ripples: {
    label: "tools.ripple_preset.ripples.label",
    title: "tools.ripple_preset.ripples.title",
  },
  waves: { label: "tools.ripple_preset.waves.label", title: "tools.ripple_preset.waves.title" },
  dome: { label: "tools.ripple_preset.dome.label", title: "tools.ripple_preset.dome.title" },
  crater: { label: "tools.ripple_preset.crater.label", title: "tools.ripple_preset.crater.title" },
};

/** The tooltip of a control drawn as an icon alone: its name, as a label would show it, then what it does. */
export function iconTitle(name: MessageKey, hint: MessageKey): string {
  return `${t(name)}\n${t(hint)}`;
}

/** An option's label, and what it does to the map for its tooltip. */
export interface OptionCopy {
  label: MessageKey;
  hint: MessageKey;
}

/** The brushes' options, and the lane options the Shape tool shares with them. */
export type ToolOption =
  | "size"
  | "density"
  | "lanes"
  | "laneDensity"
  | "laneIslands"
  | "eraseTarget"
  | "eraseSpecials"
  | "height"
  | "raise"
  | "smooth"
  | "rippleHeight"
  | "waveSpacing"
  | "fade"
  | "spread"
  | "spreadSpecials"
  | "flag";

export const TOOL_OPTIONS: Record<ToolOption, OptionCopy> = {
  size: { label: "tools.option.size.label", hint: "tools.option.size.hint" },
  density: { label: "tools.option.density.label", hint: "tools.option.density.hint" },
  lanes: { label: "tools.option.lanes.label", hint: "tools.option.lanes.hint" },
  laneDensity: { label: "tools.option.lane_density.label", hint: "tools.option.lane_density.hint" },
  laneIslands: { label: "tools.option.lane_islands.label", hint: "tools.option.lane_islands.hint" },
  eraseTarget: { label: "tools.option.erase_target.label", hint: "tools.option.erase_target.hint" },
  eraseSpecials: {
    label: "tools.option.erase_specials.label",
    hint: "tools.option.erase_specials.hint",
  },
  height: { label: "tools.option.height.label", hint: "tools.option.height.hint" },
  raise: { label: "tools.option.raise.label", hint: "tools.option.raise.hint" },
  smooth: { label: "tools.option.smooth.label", hint: "tools.option.smooth.hint" },
  rippleHeight: {
    label: "tools.option.ripple_height.label",
    hint: "tools.option.ripple_height.hint",
  },
  waveSpacing: { label: "tools.option.wave_spacing.label", hint: "tools.option.wave_spacing.hint" },
  fade: { label: "tools.option.fade.label", hint: "tools.option.fade.hint" },
  spread: { label: "tools.option.spread.label", hint: "tools.option.spread.hint" },
  spreadSpecials: {
    label: "tools.option.spread_specials.label",
    hint: "tools.option.spread_specials.hint",
  },
  flag: { label: "tools.option.flag.label", hint: "tools.option.flag.hint" },
};

/** Why the paint brush's spacing cannot go below `least` at the current brush size. */
export function densityLimit(maxSystems: number, least: number): string {
  return t("tools.paint.density_limit", { max: String(maxSystems), least: String(least) });
}

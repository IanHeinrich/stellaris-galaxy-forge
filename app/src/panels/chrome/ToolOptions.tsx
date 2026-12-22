import type { ComponentType, CSSProperties } from "react";
import {
  HEIGHT_MODES,
  RIPPLE_PRESETS,
  rippleAt,
  rippleEnvelope,
  type RippleShape,
} from "../../lib/brush/heightBrush";
import { heightTint } from "../../lib/height";
import { TOOL_ENTRY, type Tool } from "../../lib/tools";
import {
  densityLimit,
  ERASE_TARGET_CHOICES,
  FLAG_HINT,
  HEIGHT_MODE_ROWS,
  RIPPLE_PRESET_ROWS,
  SPREAD_HINT,
  TOOL_OPTIONS,
} from "../../lib/toolCopy";
import { toCss } from "../../lib/visual/color";
import {
  effectiveSpacing,
  HEIGHT_SET_RANGE,
  MAX_SYSTEMS_PER_BRUSH,
  minSpacingFor,
  RAISE_RANGE,
  RIPPLE_RANGES,
  SIZE_RANGE,
  SMOOTH_RANGE,
  SPACING_RANGE,
  SPACING_SLIDER_MAX,
  SPREAD_RANGE,
  sliderOfSpacing,
  spacingOfSlider,
  useToolStore,
} from "../../store/toolStore";
import { useT } from "../../store/languageStore";
import { HelpLink } from "../HelpLink";
import { Select } from "../Select";
import { FlagChoice } from "./FlagBrushOptions";
import { useKnownProblem } from "../useKnownProblem";
import { ShapeOptions } from "./ShapeOptions";
import { TerritoryOptions } from "./TerritoryOptions";
import { useToolSends } from "./toolSends";
import {
  CheckOption,
  DraftNumber,
  LaneDensityOption,
  LaneIslandsOption,
  LaneModeOption,
  SliderOption,
} from "./toolFields";
import "./chrome.css";
import "../panels.css";

/** The brush diameter as a slider and a number. */
function SizeOption() {
  const t = useT();
  const size = useToolStore((s) => s.size);
  const setSize = useToolStore((s) => s.setSize);
  const { label, hint } = TOOL_OPTIONS.size;
  return (
    <label className="tool-option" title={t(hint)}>
      {t(label)}
      <input
        type="range"
        min={SIZE_RANGE.min}
        max={SIZE_RANGE.max}
        value={size}
        onChange={(e) => setSize(Number(e.target.value))}
        aria-label={t("chrome.tool_options.brush_size")}
      />
      <DraftNumber
        min={SIZE_RANGE.min}
        max={SIZE_RANGE.max}
        value={size}
        onApply={setSize}
        aria-label={t("chrome.tool_options.brush_size_units")}
      />
    </label>
  );
}

function PaintOptions() {
  const t = useT();
  const size = useToolStore((s) => s.size);
  const chosen = useToolStore((s) => s.spacing);
  const spacing = effectiveSpacing(size, chosen);
  const limited = spacing > chosen;
  const least = minSpacingFor(size);
  const reach = sliderOfSpacing(least) / SPACING_SLIDER_MAX;
  const why = densityLimit(MAX_SYSTEMS_PER_BRUSH, least);
  const setSpacing = useToolStore((s) => s.setSpacing);
  const laneMode = useToolStore((s) => s.laneMode);
  const { label, hint } = TOOL_OPTIONS.density;
  return (
    <>
      <SizeOption />
      <label className="tool-option" title={t(hint)}>
        {t(label)}
        <span className="muted">{t("chrome.tool_options.sparse")}</span>
        <span className="density-track" style={{ "--reach": `${reach * 100}%` } as CSSProperties}>
          <input
            type="range"
            min={0}
            max={SPACING_SLIDER_MAX}
            value={sliderOfSpacing(spacing)}
            onChange={(e) => setSpacing(spacingOfSlider(Number(e.target.value)))}
            aria-label={t("chrome.tool_options.density")}
          />
          {reach < 1 && <span className="density-blocked" title={why} aria-hidden="true" />}
        </span>
        <span className="muted">{t("chrome.tool_options.dense")}</span>
        <DraftNumber
          min={SPACING_RANGE.min}
          max={SPACING_RANGE.max}
          step={0.1}
          value={spacing}
          onApply={setSpacing}
          aria-label={t("chrome.tool_options.spacing_units")}
          title={t("chrome.tool_options.spacing_title")}
        />
        {limited && (
          <span className="density-limit" title={why}>
            {t("chrome.tool_options.limited")}
          </span>
        )}
      </label>
      <LaneModeOption />
      <LaneDensityOption disabled={laneMode === "off"} />
      {laneMode !== "off" && <LaneIslandsOption />}
    </>
  );
}

function EraseOptions() {
  const t = useT();
  const eraseTarget = useToolStore((s) => s.eraseTarget);
  const setEraseTarget = useToolStore((s) => s.setEraseTarget);
  const eraseSpecials = useToolStore((s) => s.eraseSpecials);
  const setEraseSpecials = useToolStore((s) => s.setEraseSpecials);
  const target = TOOL_OPTIONS.eraseTarget;
  return (
    <>
      <SizeOption />
      <label className="tool-option" title={t(target.hint)}>
        {t(target.label)}
        <Select value={eraseTarget} choices={ERASE_TARGET_CHOICES} onChange={setEraseTarget} />
      </label>
      <CheckOption
        copy={TOOL_OPTIONS.eraseSpecials}
        checked={eraseSpecials}
        disabled={eraseTarget === "lanes"}
        onChange={setEraseSpecials}
      />
    </>
  );
}

function ConnectOptions() {
  return (
    <>
      <SizeOption />
      <LaneDensityOption />
      <LaneIslandsOption />
    </>
  );
}

function HeightModeOption() {
  const t = useT();
  const mode = useToolStore((s) => s.heightMode);
  const setMode = useToolStore((s) => s.setHeightMode);
  return (
    <div className="segmented" role="radiogroup" aria-label={t("chrome.tool_options.height_mode")}>
      {HEIGHT_MODES.map((m) => (
        <button
          key={m}
          type="button"
          role="radio"
          aria-checked={mode === m}
          title={t(HEIGHT_MODE_ROWS[m].title)}
          onClick={() => setMode(m)}
        >
          {t(HEIGHT_MODE_ROWS[m].label)}
        </button>
      ))}
    </div>
  );
}

const PROFILE = { width: 160, height: 48, samples: 64, margin: 3 } as const;

/** An SVG path through `ys`, sampled evenly from the centre to the brush edge, `top` at the margin. */
function profilePath(ys: readonly number[], top: number): string {
  const { width, height, samples, margin } = PROFILE;
  const mid = height / 2;
  const scale = (mid - margin) / top;
  return ys
    .map((y, i) => {
      const x = (i / samples) * width;
      return `${i === 0 ? "M" : "L"}${x.toFixed(1)} ${(mid - y * scale).toFixed(1)}`;
    })
    .join("");
}

/** The ripple's height from its centre (left) to the brush edge (right), inside its fade. */
function RippleProfile({ shape, r }: { shape: RippleShape; r: number }) {
  const t = useT();
  const { width, height, samples } = PROFILE;
  const along = Array.from({ length: samples + 1 }, (_, i) => (i / samples) * r);
  const top = Math.max(1, Math.abs(shape.height));
  const fade = along.map((d) => rippleEnvelope(d, r, shape));
  const curve = along.map((d) => rippleAt(d, r, shape));
  return (
    <svg
      className="ripple-profile"
      viewBox={`0 0 ${width} ${height}`}
      width={width}
      height={height}
      role="img"
      aria-label={t("chrome.tool_options.ripple_profile")}
    >
      <path className="ripple-axis" d={`M0 ${height / 2}H${width}`} />
      <path className="ripple-fade" d={profilePath(fade, top)} />
      <path
        className="ripple-fade"
        d={profilePath(
          fade.map((e) => -e),
          top,
        )}
      />
      <path className="ripple-curve" d={profilePath(curve, top)} stroke={toCss(heightTint(-1))} />
    </svg>
  );
}

function RippleOptions() {
  const t = useT();
  const shape = useToolStore((s) => s.ripple);
  const preset = useToolStore((s) => s.ripplePreset);
  const size = useToolStore((s) => s.size);
  const setRipple = useToolStore((s) => s.setRipple);
  const pick = useToolStore((s) => s.pickRipplePreset);
  return (
    <>
      <div className="segmented" role="group" aria-label={t("chrome.tool_options.ripple_presets")}>
        {RIPPLE_PRESETS.map((p) => (
          <button
            key={p}
            type="button"
            aria-pressed={preset === p}
            title={t(RIPPLE_PRESET_ROWS[p].title)}
            onClick={() => pick(p)}
          >
            {t(RIPPLE_PRESET_ROWS[p].label)}
          </button>
        ))}
      </div>
      <RippleProfile shape={shape} r={size / 2} />
      <SliderOption
        {...TOOL_OPTIONS.rippleHeight}
        range={RIPPLE_RANGES.height}
        value={shape.height}
        onChange={(height) => setRipple({ height })}
      />
      <SliderOption
        {...TOOL_OPTIONS.waveSpacing}
        range={RIPPLE_RANGES.spacing}
        value={shape.spacing}
        onChange={(spacing) => setRipple({ spacing })}
      />
      <SliderOption
        {...TOOL_OPTIONS.fade}
        range={RIPPLE_RANGES.fade}
        value={shape.fade}
        onChange={(fade) => setRipple({ fade })}
      />
    </>
  );
}

/** The height brush: its mode, its size, the mode's own controls and a line on how to use it. */
function HeightOptions() {
  const t = useT();
  const mode = useToolStore((s) => s.heightMode);
  const value = useToolStore((s) => s.heightValue);
  const setValue = useToolStore((s) => s.setHeightValue);
  const raise = useToolStore((s) => s.raiseStrength);
  const setRaise = useToolStore((s) => s.setRaiseStrength);
  const smooth = useToolStore((s) => s.smoothStrength);
  const setSmooth = useToolStore((s) => s.setSmoothStrength);
  return (
    <>
      <HeightModeOption />
      <SizeOption />
      {mode === "set" && (
        <SliderOption
          {...TOOL_OPTIONS.height}
          range={HEIGHT_SET_RANGE}
          step={HEIGHT_SET_RANGE.step}
          value={value}
          onChange={setValue}
          field={t("chrome.tool_options.height_field")}
        />
      )}
      {mode === "raise" && (
        <SliderOption
          {...TOOL_OPTIONS.raise}
          range={RAISE_RANGE}
          value={raise}
          onChange={setRaise}
        />
      )}
      {mode === "ripple" && <RippleOptions />}
      {mode === "smooth" && (
        <SliderOption
          {...TOOL_OPTIONS.smooth}
          range={SMOOTH_RANGE}
          value={smooth}
          onChange={setSmooth}
          unit="%"
        />
      )}
      <span className="tool-hint muted">{t(HEIGHT_MODE_ROWS[mode].hint)}</span>
    </>
  );
}

/** The spread brush: its size, how far each pass moves a system, and whether special and home systems move. */
function SpreadOptions() {
  const t = useT();
  const strength = useToolStore((s) => s.spreadStrength);
  const setStrength = useToolStore((s) => s.setSpreadStrength);
  const specials = useToolStore((s) => s.spreadSpecials);
  const setSpecials = useToolStore((s) => s.setSpreadSpecials);
  return (
    <>
      <SizeOption />
      <SliderOption
        {...TOOL_OPTIONS.spread}
        range={SPREAD_RANGE}
        value={strength}
        onChange={setStrength}
        unit="%"
      />
      <CheckOption copy={TOOL_OPTIONS.spreadSpecials} checked={specials} onChange={setSpecials} />
      <span className="tool-hint muted">{t(SPREAD_HINT)}</span>
    </>
  );
}

/** The flag brush: the flag it paints, its size, and a line on how to use it. */
function FlagOptions() {
  const t = useT();
  return (
    <>
      <FlagChoice />
      <SizeOption />
      <span className="tool-hint muted">{t(FLAG_HINT)}</span>
    </>
  );
}

/** The controls a tool shows while active; null for none. */
const OPTIONS: Record<Tool, ComponentType | null> = {
  select: null,
  paint: PaintOptions,
  erase: EraseOptions,
  shape: ShapeOptions,
  connect: ConnectOptions,
  cut: SizeOption,
  height: HeightOptions,
  spread: SpreadOptions,
  flag: FlagOptions,
  territory: TerritoryOptions,
};

/** The active brush's options, floating over the map's top-left corner beside the tool rail. */
export function ToolOptions() {
  const t = useT();
  const tool = useToolStore((s) => s.tool);
  const { off, warning } = useKnownProblem(useToolSends()[tool]);
  const problem = off ?? warning;
  const Options = OPTIONS[tool];
  const { help, label } = TOOL_ENTRY[tool];
  if (Options === null) return null;
  return (
    <div
      className="tool-options pop-surface"
      role="toolbar"
      aria-label={t("chrome.tool_options.label")}
    >
      <Options />
      {problem !== undefined && <span className="tool-hint warn">{problem}</span>}
      {help !== null && !help.onHeading && <HelpLink place={help.place} topic={t(label)} />}
    </div>
  );
}

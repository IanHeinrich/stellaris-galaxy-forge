import { useId, type CSSProperties, type ReactNode } from "react";
import type { MessageKey } from "../../lib/i18n";
import type { LaneMode } from "../../lib/placement/lanes";
import { LANE_MODE_CHOICES, TOOL_OPTIONS, type OptionCopy } from "../../lib/toolCopy";
import { TOOL_ENTRY, type Tool } from "../../lib/tools";
import { useT } from "../../store/app/languageStore";
import { useToolStore } from "../../store/toolStore";
import { HelpLink } from "../HelpLink";
import { LaneDensitySlider, LaneIslandsCheckbox } from "../LaneDensitySlider";
import { NumberField } from "./tools/NumberField";
import { SelectField } from "./tools/SelectField";

/** One section of a tool's panel under its heading, which carries the help link of tool `helpFor`. */
export function OptionsSection({
  heading,
  helpFor,
  children,
}: {
  heading: string;
  helpFor?: Tool;
  children: ReactNode;
}) {
  const t = useT();
  const id = useId();
  const tool = helpFor && TOOL_ENTRY[helpFor];
  return (
    <section className="shape-section" aria-labelledby={id}>
      <h3 id={id} className="shape-heading">
        {heading}
        {tool?.help?.onHeading && <HelpLink place={tool.help.place} topic={t(tool.label)} />}
      </h3>
      {children}
    </section>
  );
}

/** The slider in `children` with a word at each end: sparse on the left, dense on the right. */
export function DensityEnds({ children }: { children: ReactNode }) {
  const t = useT();
  return (
    <span className="density-slider">
      <span className="muted">{t("chrome.tool_options.sparse")}</span>
      {children}
      <span className="muted">{t("chrome.tool_options.dense")}</span>
    </span>
  );
}

interface Ends {
  min: number;
  max: number;
}

/** Where a slider's usual values start and end along its track, for its colours. */
function usualEnds(range: Ends, usual: Ends): CSSProperties {
  const along = (value: number) => (value - range.min) / (range.max - range.min);
  return { "--from": along(usual.min), "--to": along(usual.max) } as CSSProperties;
}

/**
 * A labelled slider over `range` and its value, typed into a field when `field` names one; `hint` is
 * its tooltip. The track is coloured over the `usual` values, and the field takes any in
 * `typed`.
 */
export function SliderOption({
  label,
  hint,
  range,
  value,
  onChange,
  step = 1,
  field,
  unit = "",
  name = label,
  usual,
  typed = range,
}: {
  label: MessageKey;
  hint: MessageKey;
  range: Ends;
  value: number;
  onChange(value: number): void;
  step?: number;
  field?: string;
  unit?: string;
  /** What the slider is called where `label` alone doesn't say. */
  name?: MessageKey;
  usual?: Ends;
  typed?: { min: number; max?: number };
}) {
  const t = useT();
  return (
    <label className="tool-option" title={t(hint)}>
      {t(label)}
      <input
        type="range"
        min={range.min}
        max={range.max}
        step={step}
        value={value}
        onChange={(e) => onChange(Number(e.target.value))}
        aria-label={t(name)}
        className={usual && "usual-slider"}
        style={usual && usualEnds(range, usual)}
      />
      {field === undefined ? (
        <span className="tool-value">{`${value}${unit}`}</span>
      ) : (
        <NumberField label={field} range={typed} step={step} value={value} onApply={onChange} />
      )}
    </label>
  );
}

/** The Lanes drop-down over `value`, for whichever tool's lane setting it edits. */
export function LaneModeSelect({
  value,
  onChange,
}: {
  value: LaneMode;
  onChange(mode: LaneMode): void;
}) {
  const t = useT();
  const { label, hint } = TOOL_OPTIONS.lanes;
  return (
    <label className="tool-option" title={t(hint)}>
      {t(label)}
      <SelectField value={value} choices={LANE_MODE_CHOICES} onChange={onChange} />
    </label>
  );
}

/** Which lanes the paint brush's new systems get: none, among themselves, or also to the systems near them. */
export function LaneModeOption() {
  const laneMode = useToolStore((s) => s.laneMode);
  const setLaneMode = useToolStore((s) => s.setLaneMode);
  return <LaneModeSelect value={laneMode} onChange={setLaneMode} />;
}

/** The Lane density of the lanes a brush adds, shared with the selection's mesh. */
export function LaneDensityOption({ disabled = false }: { disabled?: boolean }) {
  const t = useT();
  const { label, hint } = TOOL_OPTIONS.laneDensity;
  return (
    <label className="tool-option" title={t(hint)}>
      {t(label)}
      <DensityEnds>
        <LaneDensitySlider label={t(label)} disabled={disabled} />
      </DensityEnds>
    </label>
  );
}

/** A checkbox in the style of every field the player can edit. */
const CHECK_FIELD = "tool-option edit-field edit-toggle";

/** Whether the lanes a brush adds are grouped into islands as the game does, shared with the selection's mesh. */
export function LaneIslandsOption() {
  return <LaneIslandsCheckbox className={CHECK_FIELD} />;
}

/** A tool's checkbox with its label and tooltip. */
export type CheckCopy = OptionCopy | { text: string; hint: MessageKey };

/** A tool's checkbox with its label and tooltip. */
export function CheckOption({
  copy,
  checked,
  onChange,
  disabled = false,
}: {
  copy: CheckCopy;
  checked: boolean;
  onChange(on: boolean): void;
  disabled?: boolean;
}) {
  const t = useT();
  return (
    <label className={disabled ? `${CHECK_FIELD} disabled` : CHECK_FIELD} title={t(copy.hint)}>
      <input
        type="checkbox"
        checked={checked}
        disabled={disabled}
        onChange={(e) => onChange(e.target.checked)}
      />
      {"text" in copy ? copy.text : t(copy.label)}
    </label>
  );
}

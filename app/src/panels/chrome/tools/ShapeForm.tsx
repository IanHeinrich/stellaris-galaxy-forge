import { clampTo } from "../../../lib/geometry/geometry";
import { extentOf, reachOf, SCENARIO_HALF_EXTENT, type MapExtent } from "../../../lib/guides";
import type { PlacementRules } from "../../../lib/placement/rules";
import { galaxyFrame } from "../../../lib/shapes/drag";
import { EXTRA_KEYS, EXTRA_ROWS, extraApplies } from "../../../lib/shapes/extras";
import { GALAXY_FORM_DESCRIPTIONS, GALAXY_FORMS } from "../../../lib/shapes/galaxies";
import { SHAPE_OPTIONS } from "../../../lib/shapes/shapeCopy";
import { specOf } from "../../../lib/shapes/specs";
import type {
  ExtraKey,
  GalaxyForm,
  GalaxyFrame,
  GalaxyShape,
  Shape,
  ShapeExtras,
} from "../../../lib/shapes/types";
import { useT } from "../../../store/app/languageStore";
import { SHAPE_SIZE_MIN } from "../../../store/editor/toolStore.shape";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useToolStore } from "../../../store/toolStore";
import { useNamed } from "../../useNamed";
import { SliderOption } from "../toolFields";
import { SelectField } from "./SelectField";
import { FieldRows } from "./ShapeFields";
import { shapeFields } from "./shapeNumbers";
import { Section, type SectionProps, type ShapePanel } from "./shapePanel";

/** What the Small chip sets, as a fraction of the galaxy's radius. */
const SMALL_FRACTION = 0.1;

const NO_EDGE: MapExtent = { shape: "square", half: SCENARIO_HALF_EXTENT };

/**
 * The circle a shape's size is measured against, the rules' edge, and the one it may grow to,
 * how far out its systems may stand; the scenario square when a document gives no edge.
 */
function useGalaxyFrames(rules: PlacementRules): { galaxy: GalaxyFrame; reach: GalaxyFrame } {
  const radius = useGalaxyStore((s) => s.galaxy?.galaxy_radius ?? 0);
  return {
    galaxy: galaxyFrame(extentOf(rules.edge, radius) ?? NO_EDGE),
    reach: galaxyFrame(reachOf(rules.edge, radius) ?? NO_EDGE),
  };
}

const noText = () => "";

/** Which of the game's galaxy shapes a galaxy lays out, named and described as the game data has them. */
function GalaxyFormRow({ shape }: { shape: GalaxyShape }) {
  const t = useT();
  const setGalaxyForm = useToolStore((s) => s.setGalaxyForm);
  const name = useNamed(GALAXY_FORMS);
  const describe = useNamed(Object.values(GALAXY_FORM_DESCRIPTIONS), noText);
  const { label, hint } = SHAPE_OPTIONS.galaxyForm;
  return (
    <label className="tool-option" title={t(hint)}>
      {t(label)}
      <span title={describe(GALAXY_FORM_DESCRIPTIONS[shape.form]) || undefined}>
        <SelectField<GalaxyForm>
          value={shape.form}
          choices={GALAXY_FORMS.map((form) => ({ value: form, text: name(form) }))}
          label={t(label)}
          onChange={setGalaxyForm}
        />
      </span>
    </label>
  );
}

function SizeOptions({ shape, rules }: { shape: Shape; rules: PlacementRules }) {
  const t = useT();
  const { galaxy: frame, reach } = useGalaxyFrames(rules);
  const setShapeSize = useToolStore((s) => s.setShapeSize);
  const size = specOf(shape).size(shape);
  const whole = Math.round(frame.radius);
  const small = Math.max(SHAPE_SIZE_MIN, Math.round(frame.radius * SMALL_FRACTION));
  const percent = Math.round((size / frame.radius) * 100);
  return (
    <>
      <SliderOption
        {...SHAPE_OPTIONS.size}
        range={{ min: SHAPE_SIZE_MIN, max: Math.round(reach.radius) }}
        value={Math.round(size)}
        onChange={setShapeSize}
        field={t("chrome.shape.size_units")}
      />
      <div
        className="segmented shape-chips"
        role="group"
        aria-label={t("chrome.shape.size_presets")}
      >
        <button
          type="button"
          title={t(SHAPE_OPTIONS.small.hint)}
          onClick={() => setShapeSize(small)}
        >
          {t(SHAPE_OPTIONS.small.label)}
        </button>
        <span className="muted">
          {t("chrome.shape.percent_of_galaxy", { percent: String(percent) })}
        </span>
        <button
          type="button"
          title={t(SHAPE_OPTIONS.whole.hint)}
          onClick={() => setShapeSize(whole)}
        >
          {t(SHAPE_OPTIONS.whole.label)}
        </button>
      </div>
    </>
  );
}

/** One of the outline's extras as a slider with a field. */
function ExtraRow({ extra, extras }: { extra: ExtraKey; extras: ShapeExtras }) {
  const t = useT();
  const setShapeExtras = useToolStore((s) => s.setShapeExtras);
  const row = EXTRA_ROWS[extra];
  return (
    <SliderOption
      label={row.label}
      range={row.range}
      step={row.step}
      value={extras[extra]}
      onChange={(v) => setShapeExtras({ [extra]: clampTo(v, row.range) })}
      field={t("chrome.shape.as_number", { label: t(row.label) })}
      hint={row.hint}
      unit={row.unit}
    />
  );
}

/** The extras that apply, Gaps only where follow lanes are laid, which Arrange does under Rebuild alone. */
function formExtras({ settings, arranging }: ShapePanel): ExtraKey[] {
  return EXTRA_KEYS.filter(
    (k) =>
      extraApplies(k, settings, arranging ? "arrange" : "add") &&
      (!EXTRA_ROWS[k].followOnly || arranging === null || arranging.lanes === "rebuild"),
  );
}

/** Size, the kind's own fields and the outline's extras; hidden when none of them shows. */
export function FormSection({ section, panel }: SectionProps) {
  const { settings, pending, rules } = panel;
  const { shape, fill } = settings;
  const fields = shapeFields(shape.kind, fill, false).length > 0;
  const extras = formExtras(panel);
  const galaxy = shape.kind === "galaxy" ? shape : null;
  if (pending === null && !galaxy && !fields && extras.length === 0) return null;
  return (
    <Section section={section}>
      {galaxy && <GalaxyFormRow shape={galaxy} />}
      {pending && <SizeOptions shape={shape} rules={rules} />}
      <FieldRows kind={shape.kind} shape={shape} fill={fill} exact={false} />
      {extras.map((k) => (
        <ExtraRow key={k} extra={k} extras={settings.extras} />
      ))}
    </Section>
  );
}

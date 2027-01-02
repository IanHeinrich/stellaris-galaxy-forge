import type { Symmetry } from "../../../lib/geometry/symmetry";
import type { PlacementRules } from "../../../lib/placement/rules";
import { takesCentre } from "../../../lib/shapes/extras";
import { fillSpacing, leastSpacing } from "../../../lib/shapes/placement";
import { SHAPE_OPTIONS } from "../../../lib/shapes/shapeCopy";
import type { Shape, ShapeSettings, SpacedFill } from "../../../lib/shapes/types";
import { useT } from "../../../store/app/languageStore";
import { COUNT_RANGE } from "../../../store/editor/toolStore.shape";
import {
  SPACING_RANGE,
  sliderOfSpacing,
  spacingOfSlider,
  useToolStore,
} from "../../../store/toolStore";
import { StarsRow } from "../ShapeStars";
import { CheckOption, DensityEnds } from "../toolFields";
import { NumberField } from "./NumberField";
import { Section, type SectionProps } from "./shapePanel";

/** The least spacing `fill` can lay `shape` at, and the spacing it is laid at, each to a tenth. */
function spacingOf(
  shape: Shape,
  fill: SpacedFill,
  symmetry: Symmetry,
  rules: PlacementRules,
): { least: number; used: number } {
  // Rounded up, so neither shows a spacing closer than the fill is laid at.
  const tenth = (v: number) => Math.ceil(v * 10) / 10;
  return {
    least: tenth(leastSpacing(shape, fill, symmetry, rules)),
    used: tenth(fillSpacing(shape, fill, symmetry, rules)),
  };
}

function CountOrDensity({ settings, rules }: { settings: ShapeSettings; rules: PlacementRules }) {
  const t = useT();
  const setFill = useToolStore((s) => s.setFill);
  const symmetry = useToolStore((s) => s.symmetry);
  const { shape, fill } = settings;
  if (fill.kind === "outline") {
    const range = { min: COUNT_RANGE.min, max: rules.cap };
    const { label, hint } = SHAPE_OPTIONS.systems;
    return (
      <label className="tool-option" title={t(hint)}>
        {t(label)}
        <NumberField
          label={t("chrome.shape.outline_count")}
          range={range}
          value={fill.count}
          onApply={(n) => setFill({ ...fill, count: Math.round(n) })}
        />
      </label>
    );
  }
  const { least, used } = spacingOf(shape, fill, symmetry, rules);
  const { label, hint } = SHAPE_OPTIONS.density;
  // Sparse (left) to dense (right), as the brushes' Density and Lane density run.
  return (
    <label className="tool-option" title={t(hint)}>
      {t(label)}
      <DensityEnds>
        <input
          type="range"
          min={0}
          max={sliderOfSpacing(least)}
          value={sliderOfSpacing(used)}
          onChange={(e) => setFill({ ...fill, spacing: spacingOfSlider(Number(e.target.value)) })}
          aria-label={t(label)}
        />
      </DensityEnds>
    </label>
  );
}

/** The spacing a scattered or grid fill is laid at, typed in game units. */
export function SpacingField({
  settings,
  rules,
}: {
  settings: ShapeSettings;
  rules: PlacementRules;
}) {
  const t = useT();
  const setFill = useToolStore((s) => s.setFill);
  const symmetry = useToolStore((s) => s.symmetry);
  const { shape, fill } = settings;
  if (fill.kind === "outline") return null;
  const { least, used } = spacingOf(shape, fill, symmetry, rules);
  const { label, hint } = SHAPE_OPTIONS.spacing;
  return (
    <label className="tool-option" title={t(hint)}>
      {t(label)}
      <NumberField
        label={t("chrome.shape.spacing_units")}
        range={{ min: least, max: SPACING_RANGE.max }}
        step={0.1}
        value={used}
        onApply={(spacing) => setFill({ ...fill, spacing })}
      />
    </label>
  );
}

/**
 * How many systems and which stars, whether they keep clear of existing ones, and a centre system.
 * Arranging, the count is on the button, and which system goes where is the choice.
 */
export function SystemsSection({ section, panel }: SectionProps) {
  const setArrangeTogether = useToolStore((s) => s.setArrangeTogether);
  const setSkipNear = useToolStore((s) => s.setSkipNear);
  const setShapeExtras = useToolStore((s) => s.setShapeExtras);
  const { settings, path, rules, arranging, stars, skipNear } = panel;
  return (
    <Section section={section}>
      {arranging ? (
        <CheckOption
          copy={SHAPE_OPTIONS.together}
          checked={arranging.together}
          onChange={setArrangeTogether}
        />
      ) : (
        <CountOrDensity settings={settings} rules={rules} />
      )}
      {path === "rolled" && !arranging && <StarsRow stars={stars} />}
      {!arranging && (
        <CheckOption copy={SHAPE_OPTIONS.skipNear} checked={skipNear} onChange={setSkipNear} />
      )}
      {takesCentre(settings, arranging ? "arrange" : "add") && (
        <CheckOption
          copy={SHAPE_OPTIONS.centre}
          checked={settings.extras.centre !== "none"}
          onChange={(on) => setShapeExtras({ centre: on ? "system" : "none" })}
        />
      )}
    </Section>
  );
}

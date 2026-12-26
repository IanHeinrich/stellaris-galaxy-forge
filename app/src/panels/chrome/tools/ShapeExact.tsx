import { rangeInside, reachOf } from "../../../lib/guides";
import type { PlacementRules } from "../../../lib/placement/rules";
import { SHAPE_OPTIONS } from "../../../lib/shapes/shapeCopy";
import { centreOf } from "../../../lib/shapes/specs";
import type { ShapeSettings } from "../../../lib/shapes/types";
import { useT } from "../../../store/app/languageStore";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useToolStore } from "../../../store/toolStore";
import { NumberField } from "./NumberField";
import { FieldRows } from "./ShapeFields";
import { SpacingField } from "./ShapeSystems";

/** The centre, the kind's exact fields and a fill's spacing, folded away until the player wants to type them. */
export function ExactValues({
  settings,
  rules,
  arranging,
}: {
  settings: ShapeSettings;
  rules: PlacementRules;
  arranging: boolean;
}) {
  const t = useT();
  const moveShape = useToolStore((s) => s.moveShape);
  const settleShape = useToolStore((s) => s.settleShape);
  const radius = useGalaxyStore((s) => s.galaxy?.galaxy_radius ?? 0);
  const { shape, fill } = settings;
  const centre = centreOf(shape);
  const reach = reachOf(rules.edge, radius);
  const held = (other: number) => (reach === null ? undefined : rangeInside(reach, other));
  const centreAt = (axis: "x" | "y") => (v: number) => {
    moveShape(shape, { x: axis === "x" ? v - centre.x : 0, y: axis === "y" ? v - centre.y : 0 });
    settleShape();
  };
  return (
    <details className="shape-exact">
      <summary title={t(SHAPE_OPTIONS.exact.hint)}>{t(SHAPE_OPTIONS.exact.label)}</summary>
      <label className="tool-option" title={t(SHAPE_OPTIONS.centreAt.hint)}>
        {t(SHAPE_OPTIONS.centreAt.label)}
        <NumberField
          label={t("chrome.shape.centre_x")}
          range={held(centre.y)}
          value={centre.x}
          onApply={centreAt("x")}
        />
        <NumberField
          label={t("chrome.shape.centre_y")}
          range={held(centre.x)}
          value={centre.y}
          onApply={centreAt("y")}
        />
      </label>
      <FieldRows kind={shape.kind} shape={shape} fill={fill} exact />
      {!arranging && <SpacingField settings={settings} rules={rules} />}
    </details>
  );
}

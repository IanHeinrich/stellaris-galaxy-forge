import type { MessageKey } from "../../../lib/i18n";
import type { Fill, ShapeField, ShapeKind, ShapeOf } from "../../../lib/shapes/types";
import { useT } from "../../../store/app/languageStore";
import { useToolStore } from "../../../store/toolStore";
import { SliderOption } from "../toolFields";
import { NumberField } from "./NumberField";
import { numberIn, shapeFields } from "./shapeNumbers";

/** What an exact field is called by the unit it is typed in. */
function exactName(unit: string): MessageKey {
  if (unit === "") return "chrome.shape.field_units";
  return unit === "°" ? "chrome.shape.field_degrees" : "chrome.shape.field_percent";
}

/** One of the kind's number fields, as a slider with a field, or a field alone when folded under Exact values. */
function FieldRow<K extends ShapeKind>({
  kind,
  shape,
  field,
}: {
  kind: K;
  shape: ShapeOf<K>;
  field: ShapeField<ShapeOf<K>>;
}) {
  const t = useT();
  const setShapeField = useToolStore((s) => s.setShapeField);
  const value = numberIn<K>(shape, field.key);
  const apply = (v: number) => setShapeField(kind, field.key, v);
  if (field.exact) {
    return (
      <label className="tool-option" title={t(field.hint)}>
        {t(field.label)}
        <NumberField
          label={t(exactName(field.unit), { label: t(field.label) })}
          range={field.range}
          step={field.step}
          value={value}
          onApply={apply}
        />
        {field.unit !== "" && <span className="muted">{field.unit}</span>}
      </label>
    );
  }
  return (
    <SliderOption
      label={field.label}
      hint={field.hint}
      range={field.range}
      step={field.step}
      value={value}
      onChange={apply}
      field={t("chrome.shape.as_number", { label: t(field.label) })}
      unit={field.unit}
    />
  );
}

/** A row for each of `shapeFields`. */
export function FieldRows<K extends ShapeKind>({
  kind,
  shape,
  fill,
  exact,
}: {
  kind: K;
  shape: ShapeOf<K>;
  fill: Fill;
  exact: boolean;
}) {
  return shapeFields(kind, fill, exact).map((f) => (
    <FieldRow key={String(f.key)} kind={kind} shape={shape} field={f} />
  ));
}

import { changeMegastructureType, type TypeField } from "../../../store/megastructureType";
import { useT } from "../../../store/languageStore";
import { EditBlock, EditRow, PickerField } from "../../EditField";

/** Megastructure `id`'s Type field, offering what `field` holds. */
export function MegastructureTypeField({ id, field }: { id: number; field: TypeField }) {
  const t = useT();
  const current = field.choices.find((choice) => choice.key === field.kind) ?? {
    key: field.kind,
    label: field.kind,
  };
  return (
    <EditBlock title={t("entity.megastructure.title")}>
      <EditRow label={t("core.field.type")}>
        <PickerField
          label={t("core.field.type")}
          sends="SetMegastructureType"
          title={t("entity.megastructure.type_hint")}
          current={current}
          items={field.choices}
          onPick={(key) => {
            if (key !== field.kind) void changeMegastructureType(id, key);
          }}
        />
      </EditRow>
    </EditBlock>
  );
}

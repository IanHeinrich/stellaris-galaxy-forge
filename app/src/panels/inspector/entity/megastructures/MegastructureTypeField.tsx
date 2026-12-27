import {
  changeMegastructureType,
  type TypeField,
} from "../../../../store/megastructures/megastructureType";
import { useT } from "../../../../store/app/languageStore";
import { EditBlock, EditRow, PickerField } from "../../../EditField";

/** Megastructure `id`'s Type field, offering what `field` holds. */
export function MegastructureTypeField({ id, field }: { id: number; field: TypeField }) {
  const t = useT();
  const items = field.choices.map(({ key, label, line, group }) => ({
    key,
    label: line,
    fullLabel: label,
    group,
  }));
  const current = items.find((item) => item.key === field.kind) ?? {
    key: field.kind,
    label: field.kind,
  };
  return (
    <EditBlock title={t("entity.megastructure.title")}>
      <EditRow label={t("core.field.type")}>
        <span className="ins-mega-type">
          <PickerField
            label={t("core.field.type")}
            title={t("entity.megastructure.type_hint")}
            current={current}
            items={items}
            onPick={(key) => {
              if (key !== field.kind) void changeMegastructureType(id, key);
            }}
          />
        </span>
      </EditRow>
    </EditBlock>
  );
}

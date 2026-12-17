import { changeMegastructureType, type TypeField } from "../../../store/megastructureType";
import { EditBlock, EditRow, PickerField } from "../../EditField";

/** Megastructure `id`'s Type field, offering what `field` holds. */
export function MegastructureTypeField({ id, field }: { id: number; field: TypeField }) {
  const current = field.choices.find((choice) => choice.key === field.kind) ?? {
    key: field.kind,
    label: field.kind,
  };
  return (
    <EditBlock title="Megastructure">
      <EditRow label="Type">
        <PickerField
          label="Type"
          title="Change it to another stage of its build chain"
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

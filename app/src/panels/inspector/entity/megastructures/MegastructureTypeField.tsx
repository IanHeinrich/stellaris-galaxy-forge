import { stageLine } from "../../../../lib/megastructures/megastructureCopy";
import { megastructureEntries } from "../../../../lib/megastructures/megastructurePicks";
import { useGameDataStore } from "../../../../store/gameDataStore";
import {
  changeMegastructureType,
  type TypeField,
} from "../../../../store/megastructures/megastructureType";
import { useT } from "../../../../store/app/languageStore";
import type { IconPickerItem } from "../../../IconPicker";
import { EditBlock, EditRow, PickerField } from "../../../EditField";

/**
 * The rows of a Type field that offers `choices`: each stage by its place and its own name, under
 * the megastructure's where they are stages of more than one.
 */
function useTypeRows(choices: TypeField["choices"]): IconPickerItem[] {
  const types = useGameDataStore((s) => s.megastructureTypes);
  const names = useGameDataStore((s) => s.names);
  const fits = new Map(choices.map(({ key }) => [key, { variant: key, refusal: null }]));
  const stages = new Map(
    megastructureEntries(types, names, fits).flatMap((entry) =>
      entry.chains.flatMap((chain) =>
        chain.stages.map((stage) => {
          return [stage.key, { of: entry.label, line: stageLine(stage, chain) }] as const;
        }),
      ),
    ),
  );
  const listed = new Set(choices.map(({ key }) => stages.get(key)?.of));
  return choices.map(({ key, label }) => {
    const stage = stages.get(key);
    return {
      key,
      label: stage?.line ?? label,
      fullLabel: label,
      group: listed.size > 1 ? stage?.of : undefined,
    };
  });
}

/** Megastructure `id`'s Type field, offering what `field` holds. */
export function MegastructureTypeField({ id, field }: { id: number; field: TypeField }) {
  const t = useT();
  const items = useTypeRows(field.choices);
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

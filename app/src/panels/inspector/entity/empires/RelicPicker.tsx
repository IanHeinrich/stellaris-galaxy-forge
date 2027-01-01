import type { RelicView } from "../../../../generated/RelicView";
import {
  relicPickRows,
  relicPickSections,
  type RelicPickRow,
} from "../../../../lib/empires/relics";
import { t } from "../../../../lib/i18n";
import { useT, useTextMemo } from "../../../../store/app/languageStore";
import { useCountryName } from "../../../../store/browserRows";
import { useRelicPickerStore, type RelicTarget } from "../../../../store/empires/relicPickerStore";
import { useEveryEmpire } from "../../useEmpireChoices";
import { Icon } from "../../../parts";
import { addButton } from "../picker/pickerItem";
import type { PickerItem } from "../picker/PickerMenu";
import type { PickerKind } from "../picker/EntityPicker";

/** A relic's row: what having it does, and who has it where it would be moved. */
function relicItem({ def, effects, from, held, label }: RelicPickRow): PickerItem {
  const move = t("entity.relic_picker.move_named", { name: label });
  return {
    key: from === null ? def.key : `${def.key}|${from.country}`,
    label,
    effects,
    unsure: true,
    category: def.source ?? undefined,
    description: def.description,
    note: def.event_bound ? t("entity.relics.event_bound") : undefined,
    tags: from === null ? [] : [t("entity.relic_picker.from", { empire: from.name })],
    art: <Icon keys={def.icon === null ? [] : [def.icon]} lazy />,
    notes: def.event_bound ? [t("entity.relics.event_bound_short")] : undefined,
    buttons: [
      from === null
        ? addButton(label, { held: held ? t("entity.relic_picker.has_it") : null })
        : { text: t("entity.relic_picker.move_here"), label: move, title: move },
    ],
  };
}

/** The Add relic picker: the relics other empires have, then every relic of the game data. */
export const RELIC_PICKER: PickerKind<RelicPickRow, "All", RelicView, RelicTarget> = {
  store: useRelicPickerStore,
  window: "stay",
  useTitle({ country }) {
    const t = useT();
    const empire = useCountryName(country) ?? `#${country}`;
    return t("entity.relic_picker.title", { name: empire });
  },
  words: {
    name: "entity.relic_picker.name",
    searchName: "entity.relic_picker.search_name",
    placeholder: "entity.relic_picker.placeholder",
    chipsName: "entity.relic_picker.name",
    reading: "entity.relic_picker.reading",
    noneMatch: "entity.relic_picker.none_match",
    opener: {
      label: "entity.relic_picker.opener_label",
      title: "entity.relic_picker.opener_title",
      needsGameData: "entity.relic_picker.opener_needs_game_data",
    },
  },
  chips: [],
  idPrefix: (target) => `relic-pick-${target.key}`,
  useRows(choices, target) {
    const empires = useEveryEmpire();
    return useTextMemo(() => {
      if (choices === null) return null;
      const names = new Map(empires.map((empire) => [empire.id, empire.name]));
      const defs = new Map(choices.map((def) => [def.key, def]));
      return relicPickRows(target.view, defs, (country) => names.get(country) ?? `#${country}`);
    }, [choices, target.view, empires]);
  },
  sections: (rows, _chip, query) => relicPickSections(rows, query),
  item: relicItem,
  onAdd: (row) => void useRelicPickerStore.getState().add(row),
};

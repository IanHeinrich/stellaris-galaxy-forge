import type { DepositChoice } from "../../../../../generated/DepositChoice";
import {
  addedName,
  amountText,
  amountTitle,
  depositCategory,
  depositChips,
  depositRows,
  depositSections,
  type DepositChip,
  type DepositRow,
} from "../../../../../lib/details/depositPicker";
import { BLOCKER_ICON } from "../../../../../lib/details/planetPage";
import { t } from "../../../../../lib/i18n";
import { useDepositPickerStore } from "../../../../../store/bodies/depositPickerStore";
import { usePlanetDataStore } from "../../../../../store/bodies/planetDataStore";
import { Icon } from "../../../../parts";
import { ConfirmLine } from "../../ConfirmLine";
import type { PickerItem } from "../../picker/PickerMenu";
import type { PickerKind } from "../../picker/EntityPicker";
import { useBodyTitle } from "../../picker/useBodyTitle";
import { ResourceIcon } from "../../ResourceIcon";
import { useTextMemo } from "../../../../../store/app/languageStore";

/** A deposit family's row: its art, marked where it is a blocker, its resources, and a button per amount. */
function depositItem(row: DepositRow): PickerItem {
  const view = row.view;
  return {
    key: row.family,
    label: row.label,
    effects: row.effects,
    category: depositCategory(row),
    description: row.description,
    art: (
      <>
        {view !== undefined && <Icon className="pl-art" keys={[view.texture_key]} glyph="" />}
        {row.category === "Blockers" && (
          <Icon className="pl-bmark" keys={[BLOCKER_ICON]} glyph="" />
        )}
      </>
    ),
    yields: view?.yields.map((y) => <ResourceIcon key={y.resource} amount={y} />),
    buttons: row.amounts.map((amount) => ({
      text: amountText(amount, row.planets),
      label:
        amount.amount === null
          ? t("entity.picker.add_named", { name: row.label })
          : t("entity.deposit_picker.add_amount", { amount: amountText(amount), name: row.label }),
      title: amountTitle(amount, row.planets),
    })),
  };
}

const useDepositChips = (rows: readonly DepositRow[]) =>
  useTextMemo(() => depositChips(rows), [rows]);

/** The confirm for the add waiting on what the game will take away for it; undefined when none waits. */
function usePendingConfirm() {
  const pending = useDepositPickerStore((s) => s.pending);
  if (pending === null) return undefined;
  const store = useDepositPickerStore.getState();
  return (
    <ConfirmLine
      className="dp-confirm"
      warnings={[
        t("entity.deposit_picker.ask", { name: addedName(pending.row, pending.amount) }),
        ...pending.warnings,
      ]}
      confirmLabel={t("entity.deposit_picker.add_anyway")}
      onConfirm={() => void store.confirm()}
      onCancel={() => store.cancel()}
    />
  );
}

/**
 * The picker of deposits and blockers. One row per deposit family has a button per amount, and Left
 * and Right step between them.
 */
export const DEPOSIT_PICKER: PickerKind<DepositRow, DepositChip, DepositChoice> = {
  store: useDepositPickerStore,
  window: "stay",
  words: {
    name: "entity.deposit_picker.name",
    searchName: "entity.deposit_picker.search_name",
    placeholder: "entity.deposit_picker.placeholder",
    chipsName: "entity.deposit_picker.chips_name",
    reading: "entity.deposit_picker.reading",
    noneMatch: "entity.deposit_picker.none_match",
    opener: {
      label: "entity.deposit_picker.opener_label",
      title: "entity.deposit_picker.opener_title",
      needsGameData: "entity.deposit_picker.opener_needs_game_data",
    },
  },
  useTitle: (target) => useBodyTitle(target, "entity.deposit_picker.title"),
  chips: useDepositChips,
  variants: true,
  idPrefix: (target) => `dp-row-${target.key}`,
  useRows(choices, { planets = null }) {
    const views = usePlanetDataStore((s) => s.depositTypes);
    return useTextMemo(
      () => (choices === null ? null : depositRows(choices, views, planets)),
      [choices, views, planets],
    );
  },
  sections: depositSections,
  item: depositItem,
  onAdd(row, amount) {
    const picked = row.amounts[amount];
    if (picked !== undefined) void useDepositPickerStore.getState().add(row, picked);
  },
  useNotice: usePendingConfirm,
  useTakeBack: () => useDepositPickerStore((s) => (s.pending === null ? undefined : s.cancel)),
};

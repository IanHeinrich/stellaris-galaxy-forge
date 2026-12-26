import type { DepositChoice } from "../../../../../generated/DepositChoice";
import {
  amountText,
  blockerChips,
  DEPOSIT_CHIPS,
  depositRows,
  depositSections,
  type DepositChip,
  type DepositRow,
  type PickerMode,
} from "../../../../../lib/details/depositPicker";
import { chipLabel } from "../../../../../lib/details/picker";
import { t } from "../../../../../lib/i18n";
import { useDepositPickerStore } from "../../../../../store/bodies/depositPickerStore";
import { usePlanetDataStore } from "../../../../../store/bodies/planetDataStore";
import { Icon } from "../../../../parts";
import { ConfirmLine } from "../../ConfirmLine";
import type { PickerItem } from "../../picker/PickerMenu";
import type { PickerKind } from "../../picker/EntityPicker";
import { ResourceIcon } from "../../ResourceIcon";
import { useTextMemo } from "../../../../../store/app/languageStore";

/** What the game will take away for adding the deposit type `key`, for the user to confirm. */
export type DepositWarnings = (key: string) => readonly string[];

/** A deposit family's row: its art, its resources, and a button per amount. */
function depositItem(row: DepositRow): PickerItem {
  const view = row.view;
  return {
    key: row.family,
    label: row.label,
    effects: row.effects,
    category: chipLabel(DEPOSIT_CHIPS, row.category),
    description: row.description,
    art: view !== undefined && <Icon className="pl-art" keys={[view.texture_key]} glyph="" />,
    yields: view?.yields.map((y) => <ResourceIcon key={y.resource} amount={y} />),
    buttons: row.amounts.map((amount) => ({
      text: amountText(amount),
      label:
        amount.amount === null
          ? t("entity.picker.add_named", { name: row.label })
          : t("entity.deposit_picker.add_amount", { amount: amountText(amount), name: row.label }),
      title: amount.title,
    })),
  };
}

const useBlockerChips = (rows: readonly DepositRow[]) =>
  useTextMemo(() => blockerChips(rows), [rows]);

/** The confirm for the add waiting on what the game will take away for it; undefined when none waits. */
function usePendingConfirm() {
  const pending = useDepositPickerStore((s) => s.pending);
  if (pending === null) return undefined;
  const store = useDepositPickerStore.getState();
  return (
    <ConfirmLine
      className="dp-confirm"
      warnings={pending.warnings}
      confirmLabel={t("entity.deposit_picker.add_anyway")}
      onConfirm={() => void store.confirm()}
      onCancel={() => store.cancel()}
    />
  );
}

/**
 * The deposit picker, with the chips: categories for deposits, clearing techs for blockers. One
 * row per deposit family has a button per amount, and Left and Right step between them.
 */
function depositPicker(
  mode: PickerMode,
): PickerKind<DepositRow, DepositChip, DepositChoice, DepositWarnings> {
  const blockers = mode === "blockers";
  return {
    store: useDepositPickerStore,
    words: {
      name: blockers
        ? "entity.deposit_picker.blockers_name"
        : "entity.deposit_picker.deposits_name",
      searchName: blockers
        ? "entity.deposit_picker.blockers_search_name"
        : "entity.deposit_picker.deposits_search_name",
      placeholder: blockers
        ? "entity.deposit_picker.blockers_placeholder"
        : "entity.deposit_picker.deposits_placeholder",
      chipsName: blockers
        ? "entity.deposit_picker.blockers_chips_name"
        : "entity.deposit_picker.deposits_chips_name",
      reading: "entity.deposit_picker.reading",
      noneMatch: "entity.deposit_picker.none_match",
      opener: {
        label: blockers
          ? "entity.deposit_picker.blockers_opener_label"
          : "entity.deposit_picker.deposits_opener_label",
        title: blockers
          ? "entity.deposit_picker.blockers_opener_title"
          : "entity.deposit_picker.deposits_opener_title",
        needsGameData: "entity.deposit_picker.opener_needs_game_data",
      },
    },
    chips: blockers ? useBlockerChips : DEPOSIT_CHIPS,
    variants: true,
    idPrefix: (target) => `dp-row-${target.key}-${mode}`,
    useIsOpen: (target) =>
      useDepositPickerStore((s) => s.target?.key === target.key && s.mode === mode),
    open: (target) => useDepositPickerStore.getState().open(target, mode),
    useRows(choices) {
      const views = usePlanetDataStore((s) => s.depositTypes);
      return useTextMemo(
        () => (choices === null ? null : depositRows(choices, views, mode)),
        [choices, views],
      );
    },
    sections: depositSections,
    item: depositItem,
    onAdd(row, amount, warnings) {
      const picked = row.amounts[amount];
      if (picked !== undefined)
        void useDepositPickerStore.getState().add(row, picked, warnings?.(picked.key));
    },
    useNotice: usePendingConfirm,
  };
}

/** The picker for deposits of any type but a blocker, and the one for blockers. */
export const DEPOSIT_PICKERS: Record<PickerMode, ReturnType<typeof depositPicker>> = {
  deposits: depositPicker("deposits"),
  blockers: depositPicker("blockers"),
};

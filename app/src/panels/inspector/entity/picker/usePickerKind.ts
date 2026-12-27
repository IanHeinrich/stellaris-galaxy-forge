import { useEffect, type ReactNode } from "react";
import { nameFirst, type PickTarget } from "../../../../lib/details/picker";
import { valueOf } from "../../../../lib/read";
import { useTextMemo } from "../../../../store/app/languageStore";
import type { CardItem } from "../../HoverCard";
import type { PickerKind, PickerRead, RowControls } from "./EntityPicker";

const NO_CONTROLS = (): ReactNode => null;
const NO_NOTICE = (): ReactNode => undefined;
const NO_QUESTION = (): (() => void) | undefined => undefined;
const NO_MORE = (): PickerRead[] => [];
const NO_ROW_CONTROLS = (): RowControls => ({});
const NO_ROWS: readonly never[] = [];
const NO_CARD = (): CardItem | undefined => undefined;

/**
 * Opens `kind`'s picker on `target`, and gives what it lists there under its chip and search, its
 * chips, and what it draws beside its list. `rows` and `sections` are null until its choices are read.
 */
export function usePickerKind<R, C extends string, T, G extends PickTarget>(
  kind: PickerKind<R, C, T, G>,
  target: G,
) {
  const query = kind.store((s) => s.query);
  const chip = kind.store((s) => s.chip);
  const choices = kind.store((s) => s.choices);
  const useControls = kind.useControls ?? NO_CONTROLS;
  const useNotice = kind.useNotice ?? NO_NOTICE;
  const controls = useControls(target);
  const notice = useNotice();
  const takeBack = (kind.useTakeBack ?? NO_QUESTION)();
  useEffect(() => {
    void kind.store.getState().open(target);
  }, [kind, target]);
  const rows = kind.useRows(valueOf(choices), target);
  const given = kind.chips;
  const useChips = typeof given === "function" ? given : () => given;
  const chips = useChips(rows ?? NO_ROWS);
  // An arrow key in a window draws it anew, and its rows go by whether these are the same.
  const sections = useTextMemo(() => {
    if (rows === null) return null;
    const names = (row: R) => kind.names?.(row) ?? [kind.item(row).label];
    return nameFirst(kind.sections(rows, chip, query), query, names);
  }, [kind, rows, chip, query]);
  return {
    rows,
    chips,
    sections,
    controls,
    notice,
    takeBack,
  };
}

/** What `kind` reads besides its choices, and the card and the controls of `row`, the one described. */
export function usePickerDetail<R, C extends string, T, G extends PickTarget>(
  kind: PickerKind<R, C, T, G>,
  row: R | undefined,
) {
  const useMore = kind.useMore ?? NO_MORE;
  const useCard = kind.useCard ?? NO_CARD;
  const useRowControls = kind.useRowControls ?? NO_ROW_CONTROLS;
  return { more: useMore(), card: useCard(row), rowControls: useRowControls(row) };
}

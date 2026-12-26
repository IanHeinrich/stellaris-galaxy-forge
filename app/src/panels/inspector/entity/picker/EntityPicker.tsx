import { useEffect, type ReactNode } from "react";
import type {
  ChipItem,
  PickerSection,
  PickerTarget,
  PickTarget,
} from "../../../../lib/details/picker";
import type { MessageKey } from "../../../../lib/i18n";
import { valueOf, type Read } from "../../../../lib/read";
import type { CardItem } from "../../HoverCard";
import {
  PickerMenu,
  PickerOpener,
  type PickerHook,
  type PickerItem,
  type PickerOpenerWords,
} from "./PickerMenu";

/** What a picker says, as message keys: the menu's words, for a screen reader and the screen, and the opener's. */
export interface PickerWords {
  name: MessageKey;
  searchName: MessageKey;
  placeholder: MessageKey;
  chipsName: MessageKey;
  /** Shown while the choices are read. */
  reading: MessageKey;
  noneMatch: MessageKey;
  opener: PickerOpenerWords;
}

/**
 * One kind of picker on a page: its store, its words, and how it lists its choices and adds one.
 * `X` is what the page hands the add, such as the warnings to confirm first, and `G` what it adds
 * to, a planet's body unless the kind says otherwise.
 */
export interface PickerKind<
  R,
  C extends string,
  T,
  X = undefined,
  G extends PickTarget = PickerTarget,
> {
  store: PickerHook<C, T, G>;
  words: PickerWords;
  /** The chips, or a function of the rows where they follow them. */
  chips: readonly ChipItem<C>[] | ((rows: readonly R[]) => readonly ChipItem<C>[]);
  /** Left and Right step between a row's buttons, and typing goes to the search. */
  variants?: boolean;
  /** Starts each row's element id. */
  idPrefix(target: G): string;
  /** Whether the kind's picker is open on `target`. */
  useIsOpen(target: G): boolean;
  open(target: G): void;
  /** The rows for the choices read, `null` until they are and where they couldn't be. */
  useRows(choices: T[] | null, target: G): R[] | null;
  /** What the kind reads besides its choices, each with a line in the list until it is here. */
  useMore?(): PickerRead[];
  /** The rows `chip` and `query` leave, under their headings. */
  sections(rows: readonly R[], chip: C, query: string): PickerSection<R>[];
  item(row: R): PickerItem;
  onAdd(row: R, button: number, extra?: X): void;
  /** Drawn under the chips. */
  useControls?(target: G): ReactNode;
  /** Drawn in place of the line saying what was added. */
  useNotice?(): ReactNode;
  /** The card of the row described, where the kind reads more for it than its row holds. */
  useCard?(row: R | undefined): CardItem | undefined;
}

/** Something a picker's rows need besides its choices. */
export interface PickerRead {
  read: Read<unknown>;
  /** Shown while it is read; `null` where the rows do without it until then. */
  waiting: MessageKey | null;
  retry(): void;
}

const NO_CONTROLS = (): ReactNode => null;
const NO_NOTICE = (): ReactNode => undefined;

function PickerOpen<R, C extends string, T, X, G extends PickTarget>({
  kind,
  target,
  extra,
}: {
  kind: PickerKind<R, C, T, X, G>;
  target: G;
  extra?: X;
}) {
  const query = kind.store((s) => s.query);
  const chip = kind.store((s) => s.chip);
  const choices = kind.store((s) => s.choices);
  const useControls = kind.useControls ?? NO_CONTROLS;
  const useNotice = kind.useNotice ?? NO_NOTICE;
  const controls = useControls(target);
  const notice = useNotice();
  useEffect(() => {
    kind.open(target);
  }, [kind, target]);
  const rows = kind.useRows(valueOf(choices), target);
  return (
    <PickerMenu
      kind={kind}
      extra={extra}
      chips={typeof kind.chips === "function" ? kind.chips(rows ?? []) : kind.chips}
      sections={rows === null ? null : kind.sections(rows, chip, query)}
      idPrefix={kind.idPrefix(target)}
      controls={controls}
      notice={notice}
    />
  );
}

/** A picker's button, and its menu below it while open on `target`. */
export function EntityPicker<
  R,
  C extends string,
  T,
  X = undefined,
  G extends PickTarget = PickerTarget,
>({ kind, target, extra }: { kind: PickerKind<R, C, T, X, G>; target: G; extra?: X }) {
  const open = kind.useIsOpen(target);
  if (open) return <PickerOpen kind={kind} target={target} extra={extra} />;
  return <PickerOpener words={kind.words.opener} onOpen={() => kind.open(target)} />;
}

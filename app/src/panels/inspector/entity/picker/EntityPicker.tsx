import { useEffect, useRef, type ReactNode } from "react";
import type {
  ChipItem,
  PickerSection,
  PickerTarget,
  PickTarget,
} from "../../../../lib/details/picker";
import type { MessageKey } from "../../../../lib/i18n";
import type { Read } from "../../../../lib/read";
import { focusBack } from "../../../dialogs/focusBack";
import type { CardItem } from "../../HoverCard";
import {
  PickerMenu,
  PickerOpener,
  type PickerHook,
  type PickerItem,
  type PickerOpenerWords,
} from "./PickerMenu";
import { usePickerKind } from "./usePickerKind";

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
  /** The chips, or a hook giving them where they follow the rows or a read of the kind's own. */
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
  /** Said of the whole list, under the chips or the search. */
  useControls?(target: G): ReactNode;
  /** The choices to make about the row described: beside it in a browser, under the chips in a menu. */
  useRowControls?(row: R | undefined): RowControls;
  /** Drawn in place of the line saying what was added. */
  useNotice?(): ReactNode;
  /** The card of the row described, where the kind reads more for it than its row holds. */
  useCard?(row: R | undefined): CardItem | undefined;
}

/** Where a browser's details hold a kind's own controls. */
export interface RowControls {
  /** Under the row's name, before what it does, as for the level that changes that. */
  underName?: ReactNode;
  /** After all the card says. */
  underCard?: ReactNode;
}

/** Something a picker's rows need besides its choices. */
export interface PickerRead {
  read: Read<unknown>;
  /** Shown while it is read; `null` where the rows do without it until then. */
  waiting: MessageKey | null;
  retry(): void;
}

function PickerOpen<R, C extends string, T, X, G extends PickTarget>({
  kind,
  target,
  extra,
  onLeave,
}: {
  kind: PickerKind<R, C, T, X, G>;
  target: G;
  extra?: X;
  onLeave: () => void;
}) {
  const { chips, sections, controls, notice } = usePickerKind(kind, target);
  return (
    <PickerMenu
      kind={kind}
      extra={extra}
      chips={chips}
      sections={sections}
      idPrefix={kind.idPrefix(target)}
      controls={controls}
      notice={notice}
      onLeave={onLeave}
    />
  );
}

/**
 * A picker's button, and its menu in its place while open on `target`. The button has the focus
 * again once the menu is left.
 */
export function EntityPicker<
  R,
  C extends string,
  T,
  X = undefined,
  G extends PickTarget = PickerTarget,
>({ kind, target, extra }: { kind: PickerKind<R, C, T, X, G>; target: G; extra?: X }) {
  const open = kind.useIsOpen(target);
  const button = useRef<HTMLButtonElement>(null);
  const left = useRef(false);
  useEffect(() => {
    if (open || !left.current) return;
    left.current = false;
    if (document.activeElement === document.body) focusBack(button.current);
  }, [open]);
  if (open) {
    const onLeave = () => {
      left.current = true;
    };
    return <PickerOpen kind={kind} target={target} extra={extra} onLeave={onLeave} />;
  }
  return (
    <PickerOpener words={kind.words.opener} button={button} onOpen={() => kind.open(target)} />
  );
}

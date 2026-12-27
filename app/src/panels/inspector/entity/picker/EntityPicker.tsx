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
import { useFocusHandedOn } from "../../../useKeptFocus";
import type { CardItem } from "../../HoverCard";
import {
  PickerMenu,
  PickerOpener,
  type PickerHook,
  type PickerItem,
  type PickerOpenerWords,
} from "./PickerMenu";
import { usePickerKind } from "./usePickerKind";

/** What a picker says, as message keys: the list's words, for a screen reader and the screen, and the opener's. */
export interface PickerWords {
  name: MessageKey;
  searchName: MessageKey;
  placeholder: MessageKey;
  chipsName: MessageKey;
  /** Shown while the choices are read. */
  reading: MessageKey;
  noneMatch: MessageKey;
  /** What the button of a window that takes one choice says. */
  act?: MessageKey;
  opener: PickerOpenerWords;
}

/**
 * One kind of picker: its store, its words, and how it lists its choices and adds one. `G` is what it
 * adds to, a planet's body unless the kind says otherwise.
 */
export interface PickerKind<R, C extends string, T, G extends PickTarget = PickerTarget> {
  store: PickerHook<C, T, G>;
  words: PickerWords;
  /**
   * It lists in a large window over the map: one that stays open for more adds, or takes one choice
   * and closes. Without it, it lists in a menu on the page.
   */
  window?: "stay" | "one";
  /** The window's title, naming what it adds to; the kind's name where it is null. */
  useTitle?(target: G): string | null;
  /** The chips, or a hook giving them where they follow the rows or a read of the kind's own. */
  chips: readonly ChipItem<C>[] | ((rows: readonly R[]) => readonly ChipItem<C>[]);
  /** Left and Right step between a row's buttons, and typing goes to the search. */
  variants?: boolean;
  /** Left and Right in a window step between a row's levels, picked beside it. */
  step?(row: R, by: 1 | -1): void;
  /** Starts each row's element id. */
  idPrefix(target: G): string;
  /** The rows for the choices read, `null` until they are and where they couldn't be. */
  useRows(choices: T[] | null, target: G): R[] | null;
  /** What the kind reads besides its choices, each with a line in the list until it is here. */
  useMore?(): PickerRead[];
  /** The rows `chip` and `query` leave, under their headings. */
  sections(rows: readonly R[], chip: C, query: string): PickerSection<R>[];
  item(row: R): PickerItem;
  /**
   * The key of the row's item. A kind of thousands of rows gives it, and `names`, so that a window
   * makes the items of only the rows it draws.
   */
  keyOf?(row: R): string;
  /** The names a search finds a row by, where it has more than its item's label. */
  names?(row: R): readonly string[];
  onAdd(row: R, button: number): void;
  /** Said of the whole list, under the chips or the search. */
  useControls?(target: G): ReactNode;
  /** The choices to make about the row described: beside it in a browser, under the chips in a menu. */
  useRowControls?(row: R | undefined): RowControls;
  /** Drawn in place of the line saying what was added. */
  useNotice?(): ReactNode;
  /** Takes back the question the notice asks, which Escape does before it closes the window. */
  useTakeBack?(): (() => void) | undefined;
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

function PickerOpen<R, C extends string, T, G extends PickTarget>({
  kind,
  target,
  onLeave,
}: {
  kind: PickerKind<R, C, T, G>;
  target: G;
  onLeave: () => void;
}) {
  const { chips, sections, controls, notice } = usePickerKind(kind, target);
  return (
    <PickerMenu
      kind={kind}
      chips={chips}
      sections={sections}
      idPrefix={kind.idPrefix(target)}
      controls={controls}
      notice={notice}
      onLeave={onLeave}
    />
  );
}

/** Keeps the open window on the page's own target, which each edit makes anew. */
function WindowTarget<C extends string, T, G extends PickTarget>({
  store,
  target,
}: {
  store: PickerHook<C, T, G>;
  target: G;
}) {
  useEffect(() => void store.getState().open(target), [store, target]);
  return null;
}

/**
 * A picker's button, which opens the kind's window over the map, or its menu in place of the button.
 * The window is drawn by `pickerWindows.tsx`, and lists for `target` as the page last read it. The
 * button has the focus again once a menu is left.
 */
export function EntityPicker<R, C extends string, T, G extends PickTarget = PickerTarget>({
  kind,
  target,
}: {
  kind: PickerKind<R, C, T, G>;
  target: G;
}) {
  const { store } = kind;
  const open = store((s) => s.target?.key === target.key);
  // An add may take the button's place, as the one anomaly a planet holds does.
  const [button, pressed] = useFocusHandedOn();
  const left = useRef(false);
  useEffect(() => {
    if (open || !left.current) return;
    left.current = false;
    if (document.activeElement === document.body) focusBack(button.current);
  }, [open, button]);
  if (open && kind.window === undefined) {
    const onLeave = () => {
      left.current = true;
    };
    return <PickerOpen kind={kind} target={target} onLeave={onLeave} />;
  }
  return (
    <>
      <PickerOpener
        words={kind.words.opener}
        button={button}
        onOpen={() => {
          if (kind.window !== undefined) pressed();
          void store.getState().open(target);
        }}
      />
      {open && <WindowTarget store={store} target={target} />}
    </>
  );
}

import { useEffect, useMemo, useRef, useState } from "react";
import { chipLine, type CommonChip, type PickTarget } from "../../lib/details/picker";
import { wordingText } from "../../lib/i18n";
import { useT, useTextMemo } from "../../store/app/languageStore";
import { HoverCardBody } from "../inspector/HoverCard";
import type { PickerKind } from "../inspector/entity/picker/EntityPicker";
import { pickerCard } from "../inspector/entity/picker/pickerItem";
import type { PickerItem } from "../inspector/entity/picker/PickerMenu";
import { PickerRowCells } from "../inspector/entity/picker/PickerRow";
import { pickerRowClass } from "../inspector/entity/picker/pickerRowClass";
import { usePickerDetail, usePickerKind } from "../inspector/entity/picker/usePickerKind";
import { ReadLine } from "../ReadLine";
import { BrowseDialog } from "./BrowseDialog";
import { shownHighlight } from "./highlight";
import { WindowFoot } from "./WindowFoot";

/** What a pick in the browser does. */
export type KindMode<R> =
  /** Adds the row, and the browser stays open for more until Done. */
  | { kind: "stay" }
  /** Adds the row and closes once it is there. */
  | { kind: "one" }
  /** Closes and gives the row, with the button pressed, to a caller who asks for its place on the map. */
  | { kind: "place"; onPlace: (row: R, button: number) => void };

/**
 * Where the player stands: a row, by its key and its place in the list, which the row that takes
 * its place inherits where it is gone, and one of its buttons.
 */
interface Cursor {
  key: string | null;
  at: number;
  button: number;
}

const NONE_PICKED: ReadonlySet<string> = new Set();
const NO_TITLE = (): string | null => null;

/** The group of what is usual where the picker adds, left out where nothing is. */
const USUAL: CommonChip = "Usual";

const START: Cursor = { key: null, at: 0, button: 0 };

/** `item` with `text` on each button an add turned off. */
function saidAdded(item: PickerItem, text: string): PickerItem {
  const buttons = item.buttons.map((button) => (button.disabled ? { ...button, text } : button));
  return { ...item, buttons };
}

/**
 * A picker's kind in the browser: its chips as the groups, its rows under their headings, and the
 * card of the one highlighted beside them. `mode` says what a pick does. It has the kind's picker
 * open on `target` while it is up, and calls `onClose` as it closes.
 */
export function KindBrowser<R, C extends string, T, G extends PickTarget>({
  kind,
  target,
  mode,
  onClose,
}: {
  kind: PickerKind<R, C, T, G>;
  target: G;
  mode: KindMode<R>;
  onClose: () => void;
}) {
  const t = useT();
  const { store: usePicker, words } = kind;
  const useTitle = kind.useTitle ?? NO_TITLE;
  const title = useTitle(target) ?? t(words.name);
  const query = usePicker((s) => s.query);
  const chip = usePicker((s) => s.chip);
  const added = usePicker((s) => s.added);
  const choices = usePicker((s) => s.choices);
  const readChoices = usePicker((s) => s.readChoices);
  const setQuery = usePicker((s) => s.setQuery);
  const setChip = usePicker((s) => s.setChip);
  const closePicker = usePicker((s) => s.close);
  const { rows, chips, sections, controls, notice, takeBack } = usePickerKind(kind, target);
  const [cursor, setCursor] = useState<Cursor>(START);
  /** The rows whose button the player pressed, which say Added where that turned it off. */
  const [picked, setPicked] = useState<ReadonlySet<string>>(NONE_PICKED);
  const [part, setPart] = useState<{ row: string; key: string } | null>(null);
  useEffect(() => () => closePicker(), [closePicker]);
  // The picker closes itself where an add leaves nothing more to pick, and with its document.
  const isOpen = usePicker((s) => s.target?.key === target.key);
  const openOn = useRef<string | null>(null);
  const done = mode.kind === "one" && added !== null;
  useEffect(() => {
    if (isOpen && !done) openOn.current = target.key;
    else if (openOn.current === target.key) {
      openOn.current = null;
      onClose();
    }
  }, [isOpen, done, target.key, onClose]);

  const listed = useTextMemo(
    () =>
      new Map(
        (sections ?? []).flatMap(({ title, rows }) =>
          rows.map((row) => {
            let item: PickerItem | undefined;
            const listing = {
              row,
              title,
              get item() {
                return (item ??= kind.item(row));
              },
            };
            return [kind.keyOf?.(row) ?? listing.item.key, listing] as const;
          }),
        ),
      ),
    [kind, sections],
  );
  const keys = useMemo(() => [...listed.keys()], [listed]);
  const lit =
    shownHighlight(keys, cursor.key, false) ?? keys[Math.min(cursor.at, keys.length - 1)] ?? null;
  const shown = lit === null ? undefined : listed.get(lit);
  const button = Math.min(cursor.button, (shown?.item.buttons.length ?? 1) - 1);
  const { more, card, rowControls } = usePickerDetail(kind, shown?.row);
  const pointed =
    part?.row === lit ? shown?.item.parts?.find(({ key }) => key === part?.key) : null;
  const art = pointed ? pointed.art : shown?.item.art;
  const pressed = shown?.item.buttons[button];
  const off = pressed === undefined || pressed.disabled === true;

  const move = (key: string, by = 0) => setCursor({ key, at: keys.indexOf(key), button: by });
  /** Goes to a row or a button as the player does, which leaves a question about another behind. */
  const stand = (key: string, by = 0) => {
    if (key !== lit || by !== button) takeBack?.();
    move(key, by);
  };
  /**
   * Goes to a row the pointer is down on. A question about another stays until it is let go: the
   * list grows as the question leaves, which could take the row from under the pointer.
   */
  const press = (key: string) => {
    if (key !== lit || button !== 0) {
      window.addEventListener("mouseup", () => takeBack?.(), { once: true });
    }
    move(key);
  };
  const restart = () => {
    takeBack?.();
    setCursor(START);
  };
  const act = (key: string, by: number) => {
    const row = listed.get(key);
    const add = row?.item.buttons[by];
    if (row === undefined || add === undefined || add.disabled === true) return;
    if (mode.kind === "place") {
      onClose();
      mode.onPlace(row.row, by);
      return;
    }
    setPicked((before) => new Set(before).add(key));
    kind.onAdd(row.row, by);
    move(key, by);
  };

  const latestAct = useRef(act);
  useEffect(() => {
    latestAct.current = act;
  });
  const several = mode.kind === "stay";
  const renderRow = useTextMemo(
    () => (key: string, active: boolean, at: number) => {
      const { item } = listed.get(key)!;
      return (
        <PickerRowCells
          item={picked.has(key) ? saidAdded(item, t("entity.picker.added")) : item}
          cursor={active ? at : null}
          buttons={several || item.buttons.length > 1 ? "pointer" : "none"}
          onPart={(of) => setPart(of === null ? null : { row: key, key: of })}
          onAdd={(by) => latestAct.current(key, by)}
        />
      );
    },
    [listed, picked, several, t],
  );

  const all = "All" as C;
  const own = chips.some((each) => each.count !== undefined);
  const counts = useMemo(() => {
    const count = (each: C) =>
      kind.sections(rows ?? [], each, "").reduce((sum, s) => sum + s.rows.length, 0);
    return own ? null : new Map([all, ...chips.map((each) => each.chip)].map((c) => [c, count(c)]));
  }, [kind, rows, chips, all, own]);
  const groups = chipLine(chips).flatMap((place) => {
    const [heading, held] =
      "menu" in place ? [t(place.menu.label), place.choices] : [undefined, [place.chip]];
    return held
      .filter((each) => each.chip !== all)
      .map((each) => ({
        id: each.chip,
        label: wordingText(each),
        count: each.count ?? counts?.get(each.chip) ?? null,
        heading,
      }))
      .filter(({ id, count }) => id !== USUAL || count !== 0 || rows === null || chip === id);
  });
  const waits = choices.kind !== "ready" && (
    <ReadLine
      read={choices}
      waiting={t(words.reading)}
      className={keys.length === 0 ? undefined : "browse-empty muted"}
      onRetry={() => void readChoices()}
    />
  );

  return (
    <BrowseDialog
      title={title}
      onClose={onClose}
      onEscape={takeBack}
      searchLabel={t(words.searchName)}
      searchPlaceholder={t(words.placeholder)}
      query={query}
      onQuery={(text) => {
        setQuery(text);
        restart();
      }}
      hint={controls || undefined}
      tree={
        groups.length === 0
          ? undefined
          : {
              label: t(words.chipsName),
              groups,
              total: counts?.get(all) ?? null,
              selected: chip === all ? null : chip,
              onSelect: (id) => {
                setChip((id as C | null) ?? all);
                restart();
              },
            }
      }
      keys={keys}
      rows={{
        label: t(words.name),
        idPrefix: `${kind.idPrefix(target)}-`,
        rowClassName: (key) => pickerRowClass(listed.get(key)!.item),
        heading: (key) => listed.get(key)!.title,
        none: t(words.noneMatch),
        renderRow,
        button,
        after: (
          <>
            {waits}
            {more.map(
              ({ read, waiting, retry }, i) =>
                (waiting !== null || read.kind === "failed") && (
                  <ReadLine
                    key={i}
                    read={read}
                    waiting={waiting === null ? "" : t(waiting)}
                    className="browse-empty muted"
                    onRetry={retry}
                  />
                ),
            )}
          </>
        ),
      }}
      unread={keys.length === 0 && waits}
      highlighted={lit}
      onHighlight={(key, held) => {
        if (key === null) return;
        if (held) press(key);
        else stand(key);
      }}
      onChoose={() => {
        if (lit !== null) act(lit, button);
      }}
      onStep={
        kind.variants
          ? (by) => {
              const last = (shown?.item.buttons.length ?? 1) - 1;
              if (lit !== null) stand(lit, Math.max(0, Math.min(button + by, last)));
            }
          : kind.step && ((by) => shown !== undefined && kind.step?.(shown.row, by))
      }
      detail={
        <div className="browse-detail browse-card">
          {shown !== undefined && (
            <>
              <HoverCardBody
                item={
                  pointed?.card ??
                  pickerCard(card ?? shown.item, pressed, picked.has(shown.item.key))
                }
                lead={
                  <>
                    {!pointed && shown.item.mark}
                    {art !== undefined && <span className="browse-card-art">{art}</span>}
                  </>
                }
              >
                {rowControls.underName}
              </HoverCardBody>
              {rowControls.underCard}
            </>
          )}
        </div>
      }
      foot={
        mode.kind === "stay" ? (
          <>
            <span className="browse-note muted" role="status">
              {notice ??
                (added === null
                  ? t("browser.kind.enter_adds")
                  : t("browser.kind.added", { added }))}
            </span>
            <button type="button" className="primary" onClick={onClose}>
              {t("browser.kind.done")}
            </button>
          </>
        ) : (
          <WindowFoot
            note={notice}
            action={
              mode.kind === "place"
                ? t("browser.kind.place")
                : words.act === undefined
                  ? (pressed?.label ?? t("entity.picker.add"))
                  : t(words.act)
            }
            disabled={off}
            blocked={off ? pressed?.title : null}
            onCancel={onClose}
            onAct={() => {
              if (lit !== null) act(lit, button);
            }}
          />
        )
      }
    />
  );
}

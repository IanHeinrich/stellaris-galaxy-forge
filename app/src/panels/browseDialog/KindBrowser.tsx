import { useEffect, useMemo, useRef, useState } from "react";
import type { PickTarget } from "../../lib/details/picker";
import { wordingText } from "../../lib/i18n";
import { useT } from "../../store/app/languageStore";
import { HoverCardBody } from "../inspector/HoverCard";
import type { PickerKind } from "../inspector/entity/picker/EntityPicker";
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

/** Where the player stands: a row, where it was in the list, and one of its buttons. */
interface Cursor {
  key: string | null;
  at: number;
  button: number;
  /** The row was added, so the one that takes its place in the list is next. */
  added: boolean;
}

const NOWHERE: Cursor = { key: null, at: 0, button: 0, added: false };

/**
 * A picker's kind in the browser: its chips as the groups, its rows under their headings, and the
 * card of the one highlighted beside them. `mode` says what a pick does. It has the kind's picker
 * open on `target` while it is up, and calls `onClose` as it closes.
 */
export function KindBrowser<R, C extends string, T, X, G extends PickTarget>({
  kind,
  target,
  extra,
  mode,
  onClose,
}: {
  kind: PickerKind<R, C, T, X, G>;
  target: G;
  /** What the caller hands the kind's add. */
  extra?: X;
  mode: KindMode<R>;
  onClose: () => void;
}) {
  const t = useT();
  const { store: usePicker, words } = kind;
  const query = usePicker((s) => s.query);
  const chip = usePicker((s) => s.chip);
  const added = usePicker((s) => s.added);
  const choices = usePicker((s) => s.choices);
  const addTakesRow = usePicker((s) => s.addTakesRow);
  const readChoices = usePicker((s) => s.readChoices);
  const setQuery = usePicker((s) => s.setQuery);
  const setChip = usePicker((s) => s.setChip);
  const closePicker = usePicker((s) => s.close);
  const { rows, chips, sections, controls, notice } = usePickerKind(kind, target);
  const [cursor, setCursor] = useState<Cursor>(NOWHERE);
  const [part, setPart] = useState<{ row: string; key: string } | null>(null);
  useEffect(() => () => closePicker(), [closePicker]);
  // The picker closes itself where an add leaves nothing more to pick, and with its document.
  const isOpen = kind.useIsOpen(target);
  const openOn = useRef<string | null>(null);
  const done = mode.kind === "one" && added !== null;
  useEffect(() => {
    if (isOpen && !done) openOn.current = target.key;
    else if (openOn.current === target.key) {
      openOn.current = null;
      onClose();
    }
  }, [isOpen, done, target.key, onClose]);

  const listed = new Map(
    (sections ?? []).flatMap(({ title, rows }) =>
      rows.map((row) => {
        const item = kind.item(row);
        return [item.key, { row, item, title }] as const;
      }),
    ),
  );
  const keys = [...listed.keys()];
  const taken = cursor.added ? (keys[Math.min(cursor.at, keys.length - 1)] ?? null) : null;
  const lit = shownHighlight(keys, cursor.key, false) ?? taken;
  const shown = lit === null ? undefined : listed.get(lit);
  const button = Math.min(cursor.button, (shown?.item.buttons.length ?? 1) - 1);
  const { more, card } = usePickerDetail(kind, shown?.row);
  const pointed =
    part?.row === lit ? shown?.item.parts?.find(({ key }) => key === part?.key) : null;
  const pressed = shown?.item.buttons[button];
  const off = pressed === undefined || pressed.disabled === true;

  const move = (key: string | null, by = 0) =>
    setCursor({ key, at: key === null ? 0 : keys.indexOf(key), button: by, added: false });
  const act = (key: string, by: number) => {
    const picked = listed.get(key);
    if (picked === undefined || picked.item.buttons[by].disabled === true) return;
    if (mode.kind === "place") {
      onClose();
      mode.onPlace(picked.row, by);
      return;
    }
    kind.onAdd(picked.row, by, extra);
    setCursor({ key, at: keys.indexOf(key), button: by, added: true });
  };

  const all = "All" as C;
  const counts = useMemo(() => {
    const count = (each: C) =>
      kind.sections(rows ?? [], each, "").reduce((sum, s) => sum + s.rows.length, 0);
    return new Map([all, ...chips.map((each) => each.chip)].map((each) => [each, count(each)]));
  }, [kind, rows, chips, all]);
  const groups = chips
    .filter((each) => each.chip !== all)
    .map((each) => ({
      id: each.chip,
      label: wordingText(each),
      count: counts.get(each.chip) ?? 0,
    }));

  return (
    <BrowseDialog
      title={t(words.name)}
      onClose={onClose}
      searchLabel={t(words.searchName)}
      query={query}
      onQuery={setQuery}
      hint={controls ?? undefined}
      tree={
        groups.length === 0
          ? undefined
          : {
              label: t(words.chipsName),
              groups,
              total: counts.get(all) ?? 0,
              selected: chip === all ? null : chip,
              onSelect: (id) => setChip((id as C | null) ?? all),
            }
      }
      keys={keys}
      rows={{
        label: t(words.name),
        idPrefix: `${kind.idPrefix(target)}-`,
        rowClassName: (key) => pickerRowClass(listed.get(key)!.item),
        heading: (key) => listed.get(key)!.title,
        none: t(words.noneMatch),
        renderRow: (key, active) => {
          const { item } = listed.get(key)!;
          const several = mode.kind === "stay" || item.buttons.length > 1;
          return (
            <PickerRowCells
              item={item}
              cursor={active ? button : null}
              buttons={several ? "pointer" : "none"}
              onPart={(at) => setPart(at === null ? null : { row: key, key: at })}
              onAdd={(by) => act(key, by)}
            />
          );
        },
        after: more.map(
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
        ),
      }}
      unread={
        choices.kind !== "ready" && (
          <ReadLine read={choices} waiting={t(words.reading)} onRetry={() => void readChoices()} />
        )
      }
      highlighted={lit}
      onHighlight={(key) => move(key)}
      onChoose={(_keepOpen, repeat) => {
        if (lit !== null && !(repeat && (addTakesRow || mode.kind !== "stay"))) act(lit, button);
      }}
      onStep={
        kind.variants
          ? (by) => {
              const last = (shown?.item.buttons.length ?? 1) - 1;
              if (lit !== null) move(lit, Math.max(0, Math.min(button + by, last)));
            }
          : undefined
      }
      detail={
        <div className="browse-detail browse-card">
          {shown !== undefined && (
            <HoverCardBody
              item={pointed?.card ?? card ?? shown.item}
              lead={pointed ? pointed.art : <span className="dp-art">{shown.item.art}</span>}
            />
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
                : (pressed?.label ?? t("entity.picker.add"))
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

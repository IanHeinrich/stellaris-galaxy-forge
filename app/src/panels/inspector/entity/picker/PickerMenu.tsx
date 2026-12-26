import {
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  type KeyboardEvent,
  type ReactNode,
  type RefObject,
} from "react";
import {
  chipLine,
  type ChipItem,
  type ChipMenu,
  type PickerSection,
  type PickerTarget,
  type PickTarget,
} from "../../../../lib/details/picker";
import { wordingText, type MessageKey } from "../../../../lib/i18n";
import { hasGameData, useGameDataStore } from "../../../../store/gameDataStore";
import { useT } from "../../../../store/app/languageStore";
import type { PickerState } from "../../../../store/pickers/pickerSlice";
import { listStep } from "../../../gridKeys";
import { ENTER, ESCAPE } from "../../../keys";
import { scrollParents } from "../../../scrollParents";
import { IconPicker } from "../../../IconPicker";
import { useOutsidePress } from "../../../useOutsidePress";
import { EffectSummary, HoverCard, type CardItem } from "../../HoverCard";
import { ReadLine } from "../../../ReadLine";
import type { PickerKind, PickerRead } from "./EntityPicker";

/** The open picker's height where the page has room for it. */
export const PICKER_HEIGHT = 520;
/**
 * The least it shrinks to, which still leaves a few rows in the list, and the card under them
 * where the window has no room for it beside the dock.
 */
export const PICKER_MIN_HEIGHT = 320;
/** The page's padding and the picker's margins, which the picker leaves out of the room it takes. */
const PAGE_ROOM_MARGIN = 24;

/** A picker's store, as the menu reads it. */
export type PickerHook<C extends string, T = unknown, G extends PickTarget = PickerTarget> = <U>(
  selector: (state: PickerState<C, T, G>) => U,
) => U;

/** One of a row's add buttons. */
export interface PickerButton {
  text: string;
  label: string;
  title: string;
  disabled?: boolean;
}

/** What a row shows. */
export interface PickerItem extends CardItem {
  key: string;
  description?: string | null;
  art: ReactNode;
  /** Added to the art's class. */
  artClass?: string;
  /** Drawn before what it gives. */
  yields?: ReactNode;
  /** Drawn under the name in place of the first effects, for a row that gives none. */
  line?: ReactNode;
  /** Things it has, an icon each under its lines, whose own card shows while one is pointed at. */
  parts?: readonly PickerPart[];
  /** The name is a key, set in the code font. */
  mono?: boolean;
  /** More than one makes the row a family, its buttons on a line of their own. */
  buttons: readonly PickerButton[];
  /** It can't be added at all, so it is greyed. */
  off?: boolean;
}

/** One of the things a row's choice has, such as a leader's trait. */
export interface PickerPart {
  key: string;
  art: ReactNode;
  card: CardItem;
}

const NO_MORE = (): PickerRead[] => [];
const NO_CARD = (): CardItem | undefined => undefined;

/** Where the keyboard stands in the list: a row, and one of its buttons. */
interface Cursor {
  row: number;
  button: number;
}

function PickerRow({
  item,
  id,
  lit,
  keyed,
  cursor,
  describedBy,
  onHover,
  onPart,
  onAdd,
}: {
  item: PickerItem;
  id: string;
  /** The card describes this row. */
  lit: boolean;
  /** The keyboard stands on this row, which scrolls into view before the card measures it. */
  keyed: boolean;
  /** The button the keyboard stands on, when it stands on this row and nothing else is lit. */
  cursor: number | null;
  /** The card's id, when it describes the row the keyboard stands on. */
  describedBy: string | undefined;
  onHover: () => void;
  /** Points at the part `key` names, or at none. */
  onPart: (key: string | null) => void;
  /** Adds by `button`, pressed in the row drawn as `el`. */
  onAdd: (button: number, el: HTMLElement | null) => void;
}) {
  const ref = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    if (keyed) ref.current?.scrollIntoView?.({ block: "nearest" });
  }, [keyed]);
  return (
    <div
      ref={ref}
      id={id}
      className={`dp-row${item.buttons.length > 1 ? " family" : ""}${lit ? " active" : ""}${item.off ? " off" : ""}`}
      aria-describedby={describedBy}
      onMouseEnter={onHover}
    >
      <span className={`dp-art${item.artClass === undefined ? "" : ` ${item.artClass}`}`}>
        {item.art}
      </span>
      <span className="dp-text">
        <span className={item.mono ? "l1 mono" : "l1"}>{item.label}</span>
        <span className="l2">
          {item.yields}
          {item.line ?? <EffectSummary effects={item.effects} />}
        </span>
        {item.parts !== undefined && item.parts.length > 0 && (
          <span className="dp-parts" onMouseLeave={() => onPart(null)}>
            {item.parts.map(({ key, art, card }) => (
              <span key={key} role="img" aria-label={card.label} onMouseEnter={() => onPart(key)}>
                {art}
              </span>
            ))}
          </span>
        )}
      </span>
      <span className="dp-amounts">
        {item.buttons.map((button, i) => (
          <button
            key={i}
            type="button"
            className={`dp-amount${cursor === i ? " active" : ""}`}
            aria-label={button.label}
            disabled={button.disabled}
            title={button.title}
            onClick={() => onAdd(i, ref.current)}
          >
            {button.text}
          </button>
        ))}
      </span>
    </div>
  );
}

/** A drop-down on the chip line: `menu`'s label, then the choice picked of `choices`, else its first. */
function ChipDropDown<C extends string>({
  menu,
  choices,
  chip,
  onPick,
}: {
  menu: ChipMenu<C>;
  choices: readonly ChipItem<C>[];
  chip: C;
  onPick: (chip: C) => void;
}) {
  const t = useT();
  const chosen = choices.find((each) => each.chip === chip);
  const choice = (each: ChipItem<C>) => ({ key: each.chip, label: wordingText(each) });
  return (
    <span className={chosen === undefined ? "dp-chip-menu" : "dp-chip-menu on"}>
      {t("inspector.picker.chip_menu", { label: t(menu.label) })}
      <IconPicker
        label={t(menu.label)}
        current={choice(chosen ?? menu.any)}
        items={[menu.any, ...choices].map(choice)}
        triggerClassName="dp-chip"
        onPick={(key) => onPick(key as C)}
      />
    </span>
  );
}

/**
 * The picker's height: its own where the page shows that much, else what the page shows, down to
 * its least. Once on open, the page scrolls the least that brings the whole picker into view, so
 * the end of its list, and the card where it shows under the list, are never below the fold.
 */
function useFittedHeight(root: RefObject<HTMLDivElement | null>): number {
  const [height, setHeight] = useState(PICKER_HEIGHT);
  const [fitted, setFitted] = useState(false);
  useLayoutEffect(() => {
    const el = root.current;
    const page = el === null ? null : (scrollParents(el)[0] ?? null);
    if (page === null) return;
    const fit = () => {
      const room = page.clientHeight - PAGE_ROOM_MARGIN;
      setHeight(Math.max(PICKER_MIN_HEIGHT, Math.min(PICKER_HEIGHT, room)));
      setFitted(true);
    };
    fit();
    const observer = new ResizeObserver(fit);
    observer.observe(page);
    return () => observer.disconnect();
  }, [root]);
  const shown = useRef(false);
  useEffect(() => {
    if (!fitted || shown.current) return;
    shown.current = true;
    root.current?.scrollIntoView?.({ block: "nearest" });
  }, [fitted, root]);
  return height;
}

/**
 * The open picker: a search, the chips, the picker's own `controls`, a line saying what was added,
 * the rows under their headings, and the card of the row under the pointer, else the keyboard.
 * It stays open after an add; Escape, Done or a press outside closes it. The arrows move between
 * rows, and Enter in the search adds the button they stand on.
 */
export function PickerMenu<R, C extends string, T, X, G extends PickTarget>({
  kind,
  extra,
  chips,
  sections,
  idPrefix,
  controls,
  notice,
}: {
  kind: PickerKind<R, C, T, X, G>;
  /** What the page hands the kind's add. */
  extra?: X;
  /** The chips above the rows, resolved from the rows where the kind's follow them. */
  chips: readonly ChipItem<C>[];
  /** The rows the chip and search leave; `null` until the choices are read. */
  sections: readonly PickerSection<R>[] | null;
  /** Starts each row's element id. */
  idPrefix: string;
  /** Drawn under the chips. */
  controls?: ReactNode;
  /** Drawn in place of the line saying what was added. */
  notice?: ReactNode;
}) {
  const { store: usePicker, item, variants = false } = kind;
  const t = useT();
  const { name, searchName, placeholder, chipsName, reading, noneMatch } = kind.words;
  const onAdd = (row: R, button: number) => kind.onAdd(row, button, extra);
  const query = usePicker((s) => s.query);
  const chip = usePicker((s) => s.chip);
  const added = usePicker((s) => s.added);
  const choices = usePicker((s) => s.choices);
  const readChoices = usePicker((s) => s.readChoices);
  const addTakesRow = usePicker((s) => s.addTakesRow);
  const setQuery = usePicker((s) => s.setQuery);
  const setChip = usePicker((s) => s.setChip);
  const close = usePicker((s) => s.close);
  const root = useRef<HTMLDivElement>(null);
  const search = useRef<HTMLInputElement>(null);
  const [cursor, setCursor] = useState<Cursor>({ row: 0, button: 0 });
  const [hovered, setHovered] = useState<number | null>(null);
  /** The part pointed at in the hovered row. */
  const [part, setPart] = useState<string | null>(null);
  const height = useFittedHeight(root);
  useOutsidePress(true, close, root);
  useEffect(() => search.current?.focus(), []);
  /** The row whose button was pressed last. */
  const pressed = useRef<HTMLElement | null>(null);
  // An add can take its row out of the list, and the focus with it, which the picker's keys need.
  useEffect(() => {
    if (sections === null || pressed.current === null || pressed.current.isConnected) return;
    pressed.current = null;
    if (document.activeElement === document.body) search.current?.focus({ preventScroll: true });
  });

  const flat = (sections ?? []).flatMap((s) => s.rows);
  const at = Math.min(cursor.row, flat.length - 1);
  const rowId = (i: number) => `${idPrefix}-${i}`;
  const onKey = (e: KeyboardEvent) => {
    const inMenu = e.target instanceof Element && e.target.closest(".icon-picker") !== null;
    if (inMenu && e.key !== ESCAPE) return;
    const inSearch = e.target === search.current;
    const row = flat[at];
    const stepping = variants && !(inSearch && query !== "");
    const move = (to: number) => {
      setHovered(null);
      setCursor({ row: Math.max(0, Math.min(to, flat.length - 1)), button: 0 });
    };
    const step = (by: number) =>
      row !== undefined &&
      setCursor({
        row: at,
        button: Math.max(0, Math.min(cursor.button + by, item(row).buttons.length - 1)),
      });
    if (e.key === ESCAPE) close();
    else if (e.key === "ArrowDown" || e.key === "ArrowUp")
      move(listStep(e.key, at, flat.length) ?? 0);
    else if (e.key === "ArrowRight" && stepping) step(1);
    else if (e.key === "ArrowLeft" && stepping) step(-1);
    else if (e.key === ENTER && inSearch && row !== undefined) {
      if (!e.repeat || !addTakesRow) onAdd(row, cursor.button);
    } else {
      const typed = e.key.length === 1 && !e.ctrlKey && !e.metaKey;
      const inField = e.target instanceof HTMLInputElement;
      if (variants && !inField && typed) search.current?.focus();
      return;
    }
    e.preventDefault();
    e.stopPropagation();
  };

  const restart = () => {
    setHovered(null);
    setCursor({ row: 0, button: 0 });
  };
  const pickChip = (each: C) => {
    setChip(each);
    restart();
  };
  const lit = hovered ?? at;
  const detailed = flat[lit];
  const useMore = kind.useMore ?? NO_MORE;
  const more = useMore();
  const useCard = kind.useCard ?? NO_CARD;
  const card = useCard(detailed);
  const detail = detailed === undefined ? undefined : item(detailed);
  const pointed = hovered === null ? undefined : detail?.parts?.find(({ key }) => key === part);
  const detailsId = `${idPrefix}-details`;
  let index = 0;
  return (
    <div
      className="dp"
      ref={root}
      style={{ height }}
      role="group"
      aria-label={t(name)}
      onKeyDown={onKey}
      onMouseLeave={() => setHovered(null)}
    >
      <div className="dp-head">
        <input
          ref={search}
          type="search"
          aria-label={t(searchName)}
          placeholder={t(placeholder)}
          value={query}
          onChange={(e) => {
            setQuery(e.target.value);
            restart();
          }}
        />
        <button type="button" className="dp-done" onClick={() => close()}>
          {t("inspector.picker.done")}
        </button>
      </div>
      {chips.length > 0 && (
        <div className="dp-chips" role="group" aria-label={t(chipsName)}>
          {chipLine(chips).map((place) =>
            "menu" in place ? (
              <ChipDropDown
                key={place.menu.label}
                menu={place.menu}
                choices={place.choices}
                chip={chip}
                onPick={pickChip}
              />
            ) : (
              <button
                key={place.chip.chip}
                type="button"
                className="dp-chip"
                aria-pressed={chip === place.chip.chip}
                onClick={() => pickChip(place.chip.chip)}
              >
                {wordingText(place.chip)}
              </button>
            ),
          )}
        </div>
      )}
      {controls}
      {notice ??
        (added !== null && (
          <div className="dp-added" role="status">
            ✓ {added}
          </div>
        ))}
      <div className="dp-list">
        <ReadLine
          read={choices}
          waiting={t(reading)}
          className="dp-empty muted"
          onRetry={() => void readChoices()}
        />
        {choices.kind === "ready" && flat.length === 0 && (
          <div className="dp-empty muted">{t(noneMatch)}</div>
        )}
        {(sections ?? []).map((section) => (
          <div key={section.title}>
            {section.title !== "" && (
              <div className="dp-group">
                {t("inspector.picker.section_heading", {
                  title: section.title,
                  count: String(section.rows.length),
                })}
              </div>
            )}
            {section.rows.map((row) => {
              const i = index++;
              const shown = item(row);
              return (
                <PickerRow
                  key={shown.key}
                  item={shown}
                  id={rowId(i)}
                  lit={i === lit}
                  keyed={i === at}
                  cursor={
                    i === at && lit === at
                      ? Math.min(cursor.button, shown.buttons.length - 1)
                      : null
                  }
                  describedBy={i === at && lit === at ? detailsId : undefined}
                  onHover={() => {
                    setHovered(i);
                    setPart(null);
                  }}
                  onPart={setPart}
                  onAdd={(button, el) => {
                    pressed.current = el;
                    setCursor({ row: i, button });
                    onAdd(row, button);
                  }}
                />
              );
            })}
          </div>
        ))}
        {more.map(
          ({ read, waiting, retry }, i) =>
            (waiting !== null || read.kind === "failed") && (
              <ReadLine
                key={i}
                read={read}
                waiting={waiting === null ? "" : t(waiting)}
                className="dp-empty muted"
                onRetry={retry}
              />
            ),
        )}
      </div>
      {detail !== undefined && (
        <HoverCard id={detailsId} item={pointed?.card ?? card ?? detail} rowId={rowId(lit)} />
      )}
    </div>
  );
}

/** What a closed picker's button says: its label, its tooltip, and why it waits for game data. */
export interface PickerOpenerWords {
  label: MessageKey;
  title: MessageKey;
  needsGameData: MessageKey;
}

/** A closed picker's button, which needs the game data to open. */
export function PickerOpener({ words, onOpen }: { words: PickerOpenerWords; onOpen: () => void }) {
  const t = useT();
  const ready = useGameDataStore(hasGameData);
  return (
    <div className="pl-dep-add">
      <button
        type="button"
        className="edit-field dp-open"
        disabled={!ready}
        title={t(ready ? words.title : words.needsGameData)}
        onClick={onOpen}
      >
        {t(words.label)}
      </button>
    </div>
  );
}

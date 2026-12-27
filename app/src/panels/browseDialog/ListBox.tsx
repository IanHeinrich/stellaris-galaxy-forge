import { Fragment, memo, useEffect, useRef, type ReactNode, type RefObject } from "react";
import { useT } from "../../store/app/languageStore";

export interface ListBoxProps<K extends string> {
  /** What the list is called to a screen reader. */
  label: string;
  /** The rows to draw, in order. */
  keys: readonly K[];
  highlighted: K | null;
  /** Prefixes a row's key to make its element id. */
  idPrefix: string;
  /** A class of the caller's own beside each row's `browse-row`. */
  rowClassName?: string | ((key: K) => string);
  /** The heading a row stands under, drawn above the first of each run; rows have none without it. */
  heading?: (key: K) => string;
  /** What the list says when nothing matches, in place of the usual line. */
  none?: string;
  /** Drawn after the rows. */
  after?: ReactNode;
  /**
   * What a row shows, with the button of it the keys stand on. The same function on every render
   * leaves the rows that haven't changed as they are.
   */
  renderRow: (key: K, active: boolean, button: number) => ReactNode;
  /** The button of the highlighted row the keys stand on; its first without it. */
  button?: number;
  /** The player has scrolled to within a screen of the last row, where there are more to draw. */
  onNearEnd?: () => void;
  /** `held` while the pointer is still down on the row, whose click is yet to come. */
  onHighlight: (key: K, held: boolean) => void;
  /** A double click picks the row. */
  onChoose: () => void;
}

type RowEvents<K extends string> = Pick<ListBoxProps<K>, "onHighlight" | "onChoose">;

/** One row, drawn again only when something of its own has changed. */
const Row = memo(function Row({
  rowKey,
  id,
  className,
  active,
  button,
  events,
  renderRow,
}: {
  rowKey: string;
  id: string;
  className: string;
  active: boolean;
  button: number;
  events: RefObject<RowEvents<string>>;
  renderRow: ListBoxProps<string>["renderRow"];
}) {
  return (
    <div
      id={id}
      role="option"
      aria-selected={active}
      className={active ? `${className} active` : className}
      onMouseDown={(e) => {
        e.preventDefault();
        events.current.onHighlight(rowKey, true);
      }}
      onDoubleClick={() => events.current.onChoose()}
    >
      {renderRow(rowKey, active, button)}
    </div>
  );
});

/** A browser's list of rows, the highlighted one kept in view as the keys move. */
export function ListBox<K extends string>({
  label,
  keys,
  highlighted,
  idPrefix,
  rowClassName,
  heading,
  none,
  after,
  renderRow,
  button = 0,
  onNearEnd,
  onHighlight,
  onChoose,
}: ListBoxProps<K>) {
  const t = useT();
  const ref = useRef<HTMLDivElement>(null);
  const events = useRef<RowEvents<K>>({ onHighlight, onChoose });
  useEffect(() => {
    events.current = { onHighlight, onChoose };
  });
  const rowClass = (key: K) =>
    ["browse-row", typeof rowClassName === "function" ? rowClassName(key) : rowClassName]
      .filter(Boolean)
      .join(" ");

  // By what the rows down to it are: a caller may make a new array of the same ones each time it
  // draws, and more of them at the end leave it where it was.
  const listed = keys.slice(0, highlighted === null ? 0 : keys.indexOf(highlighted) + 1).join("\n");
  useEffect(() => {
    ref.current?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: "nearest" });
  }, [highlighted, listed]);

  return (
    <div
      className="browse-list"
      ref={ref}
      role="listbox"
      aria-label={label}
      aria-activedescendant={highlighted === null ? undefined : idPrefix + highlighted}
      tabIndex={0}
      onScroll={(e) => {
        const { scrollTop, scrollHeight, clientHeight } = e.currentTarget;
        if (scrollHeight - scrollTop - clientHeight < clientHeight) onNearEnd?.();
      }}
    >
      {keys.length === 0 && (
        <div className="muted browse-empty">{none ?? t("browser.dialog.no_matches")}</div>
      )}
      {keys.map((key, i) => {
        const active = key === highlighted;
        const title = heading?.(key) ?? "";
        const row = (
          <Row
            key={key}
            rowKey={key}
            id={idPrefix + key}
            className={rowClass(key)}
            active={active}
            button={active ? button : 0}
            events={events as RefObject<RowEvents<string>>}
            renderRow={renderRow as ListBoxProps<string>["renderRow"]}
          />
        );
        if (title === "" || (i > 0 && heading?.(keys[i - 1]) === title)) return row;
        return (
          <Fragment key={key}>
            <div className="browse-section" role="presentation">
              {title}
            </div>
            {row}
          </Fragment>
        );
      })}
      {after}
    </div>
  );
}

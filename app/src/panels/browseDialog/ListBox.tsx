import { Fragment, useEffect, useRef, type ReactNode } from "react";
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
  /** What a row shows. */
  renderRow: (key: K, active: boolean) => ReactNode;
  /** The player has scrolled to within a screen of the last row, where there are more to draw. */
  onNearEnd?: () => void;
  onHighlight: (key: K) => void;
  /** A double click picks the row. */
  onChoose: () => void;
}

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
  onNearEnd,
  onHighlight,
  onChoose,
}: ListBoxProps<K>) {
  const t = useT();
  const ref = useRef<HTMLDivElement>(null);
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
          <div
            key={key}
            id={idPrefix + key}
            role="option"
            aria-selected={active}
            className={`${rowClass(key)}${active ? " active" : ""}`}
            onMouseDown={(e) => {
              e.preventDefault();
              onHighlight(key);
            }}
            onDoubleClick={onChoose}
          >
            {renderRow(key, active)}
          </div>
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

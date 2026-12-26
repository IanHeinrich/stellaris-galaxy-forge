import { useEffect, useMemo, useRef, type ReactNode } from "react";
import { Dialog } from "../Dialog";
import { GroupTree, type GroupTreeProps } from "./GroupTree";
import { ListBox, type ListBoxProps } from "./ListBox";
import "./browse.css";
import { fallbackHighlight, shownHighlight } from "./highlight";
import type { Rect } from "../../lib/menuAim";
import { useT } from "../../store/languageStore";
import { useBeside } from "./useBeside";
import { useBrowserKeys } from "./useBrowserKeys";

/** How many rows are drawn before the list asks for a narrower search. */
const MAX_ROWS = 300;

export interface BrowseDialogProps<K extends string> {
  /** What the dialog is called to a screen reader. */
  label: string;
  /** A class of the caller's own beside the dialog's. */
  className?: string;
  /**
   * An area of the map, in its pixels, to open beside, with no scrim, so it stays in view;
   * a press or a wheel turn outside the dialog closes it. Without one the dialog sits centred on
   * a scrim.
   */
  beside?: Rect;
  onClose: () => void;
  /** The search field's label and placeholder. */
  searchLabel: string;
  query: string;
  onQuery: (query: string) => void;
  /** The line under the search. */
  hint?: ReactNode;
  tree: GroupTreeProps;
  /** Every row the search and the group leave, in order; the list draws the first few hundred. */
  keys: readonly K[];
  rows: Pick<ListBoxProps<K>, "label" | "idPrefix" | "rowClassName" | "renderRow">;
  /** Shown in place of the list until its rows are here: what is read, or why it couldn't be. */
  unread?: ReactNode;
  /** The row picked last, which stays the caller's while the list is read again without it. */
  highlighted: K | null;
  onHighlight: (key: K) => void;
  /** Picks the highlighted row, keeping the browser open when asked. */
  onChoose: (keepOpen: boolean) => void;
  /** Ctrl+D pins the highlighted row, in a browser that keeps pins. */
  onPin?: (key: K) => void;
  /** The pane right of the list, in a browser that has one. */
  detail?: ReactNode;
  /** The row of actions along the bottom. */
  foot: ReactNode;
}

/**
 * A large browser dialog over the map: a search with its hint across the top, the groups down
 * the left, the list of rows, a detail pane and a foot of actions. Its keys are `useBrowserKeys`.
 */
export function BrowseDialog<K extends string>({
  label,
  className,
  beside,
  onClose,
  searchLabel,
  query,
  onQuery,
  hint,
  tree,
  keys,
  rows,
  unread,
  highlighted,
  onHighlight,
  onChoose,
  onPin,
  detail,
  foot,
}: BrowseDialogProps<K>) {
  const t = useT();
  const inner = useRef<HTMLDivElement>(null);
  const placed = useBeside(beside, inner, onClose);
  const shown = useMemo(() => keys.slice(0, MAX_ROWS), [keys]);
  const more = keys.length - shown.length;
  const waits = Boolean(unread);
  const lit = shownHighlight(keys, highlighted, waits);
  const { search, onKeyDown } = useBrowserKeys({
    keys: shown,
    highlighted: lit,
    onHighlight,
    onChoose: (keepOpen) => {
      if (lit !== null) onChoose(keepOpen);
    },
    onPin,
  });

  // Only the player's own search or group moves the highlight: rows that change under it, as when
  // the game data is read again, would leave a choice highlighted that they never made.
  const asked = JSON.stringify([tree.selected, query]);
  const settled = useRef<string | null>(null);
  useEffect(() => {
    if (waits || keys.length === 0 || settled.current === asked) return;
    settled.current = asked;
    const to = fallbackHighlight(keys, highlighted);
    if (to !== null) onHighlight(to);
  }, [waits, keys, asked, highlighted, onHighlight]);

  return (
    <Dialog
      className={["browse", beside && "browse-beside", className].filter(Boolean).join(" ")}
      style={placed}
      scrim="browse-scrim"
      label={label}
      onClose={onClose}
      onDismiss={beside === undefined ? onClose : undefined}
    >
      <div ref={inner} className="browse-inner" onKeyDown={onKeyDown}>
        <div className="browse-head">
          <button
            type="button"
            className="link browse-close"
            onClick={onClose}
            title={t("browser.dialog.close_titled", { key: "Esc" })}
            aria-label={t("browser.dialog.close")}
          >
            ×
          </button>
          <input
            ref={search}
            type="search"
            className="browse-search"
            aria-label={searchLabel}
            placeholder={searchLabel}
            autoComplete="off"
            autoFocus
            value={query}
            onChange={(e) => onQuery(e.currentTarget.value)}
          />
          {hint !== undefined && <div className="muted browse-hint">{hint}</div>}
        </div>
        <div className="browse-cols">
          <GroupTree {...tree} />
          {unread ? (
            <div className="browse-empty">{unread}</div>
          ) : (
            <ListBox
              {...rows}
              keys={shown}
              highlighted={lit}
              more={more}
              onHighlight={onHighlight}
              onChoose={() => onChoose(false)}
            />
          )}
          {detail}
        </div>
        <div className="browse-foot">{foot}</div>
      </div>
    </Dialog>
  );
}

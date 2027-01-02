import { useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { GroupTree, type GroupTreeProps } from "./GroupTree";
import { ListBox, type ListBoxProps } from "./ListBox";
import { fallbackHighlight } from "./highlight";
import type { BrowserKeys } from "./useBrowserKeys";
import { WindowFrame } from "./WindowFrame";

/** How many rows the list draws as it opens, and how many more as the player nears the last of them. */
const ROWS_AT_ONCE = 300;

export interface BrowseDialogProps<K extends string> {
  /** What the dialog is called, in its head and to a screen reader. */
  title: string;
  /** A class of the caller's own beside the dialog's. */
  className?: string;
  onClose: () => void;
  /** What Escape does in place of `onClose`, as to take back a question the browser asks. */
  onEscape?: () => void;
  /** The search field's label, and its placeholder where `searchPlaceholder` is left out. */
  searchLabel: string;
  searchPlaceholder?: string;
  query: string;
  onQuery: (query: string) => void;
  /** The line under the search. */
  hint?: ReactNode;
  /** The groups down the left; left out where the rows are all of one. */
  tree?: GroupTreeProps;
  /** Every row the search and the group leave, in order; the list draws more of them as it is scrolled. */
  keys: readonly K[];
  /** The rows a search finds, where `keys` lists others beside them: it highlights only these. */
  found?: readonly K[];
  rows: Pick<
    ListBoxProps<K>,
    "label" | "idPrefix" | "rowClassName" | "heading" | "none" | "after" | "renderRow" | "button"
  >;
  /** Drawn in place of the list, which still says what the keys and the search go through. */
  canvas?: ReactNode;
  /** Shown in place of the list until its rows are here: what is read, or why it couldn't be. */
  unread?: ReactNode;
  /**
   * The row of `keys` shown highlighted, which every action is for; null for none, as while the
   * rows are read. The caller keeps the row picked last meanwhile.
   */
  highlighted: K | null;
  /** `held` while the pointer is still down on the row, whose click is yet to come. */
  onHighlight: (key: K | null, held?: boolean) => void;
  /** In place of `onHighlight` for the row a search or a group lights, not the player. */
  onFound?: (key: K | null) => void;
  /** Picks the highlighted row, keeping the browser open when asked. */
  onChoose: BrowserKeys<K>["onChoose"];
  onStep?: BrowserKeys<K>["onStep"];
  /** Ctrl+D pins the highlighted row, in a browser that keeps pins. */
  onPin?: (key: K) => void;
  /** The pane right of the list, in a browser that has one. */
  detail?: ReactNode;
  /** The row of actions along the bottom. */
  foot: ReactNode;
}

/**
 * A large browser dialog over the map: a search with its hint across the top, the groups down
 * the left, the list of rows, a detail pane and a foot of actions. `WindowFrame` places it and
 * gives it its keys.
 */
export function BrowseDialog<K extends string>({
  title,
  className,
  onClose,
  onEscape,
  searchLabel,
  searchPlaceholder,
  query,
  onQuery,
  hint,
  tree,
  keys,
  found = keys,
  rows,
  canvas,
  unread,
  highlighted,
  onHighlight,
  onFound = onHighlight,
  onChoose,
  onStep,
  onPin,
  detail,
  foot,
}: BrowseDialogProps<K>) {
  // What the player asked the list for: a group, a search.
  const asked = JSON.stringify([tree?.selected ?? null, query]);
  const [scrolled, setScrolled] = useState({ asked, rows: ROWS_AT_ONCE });
  // The highlighted row is always drawn, with every row before it. A list that got shorter as the
  // highlight went back up would move the row the player is pressing.
  const lit = highlighted === null ? 0 : keys.indexOf(highlighted) + 1;
  const before = scrolled.asked === asked ? scrolled.rows : ROWS_AT_ONCE;
  const drawn = Math.max(before, Math.ceil(lit / ROWS_AT_ONCE) * ROWS_AT_ONCE);
  if (drawn > before) setScrolled({ asked, rows: drawn });
  const shown = useMemo(() => keys.slice(0, drawn), [keys, drawn]);
  const waits = Boolean(unread);
  const choose = (keepOpen: boolean) => {
    if (highlighted !== null) onChoose(keepOpen);
  };

  // Only the player's own search or group moves the highlight: rows that change under it, as when
  // the game data is read again, would leave a choice highlighted that they never made.
  const settled = useRef<string | null>(null);
  useEffect(() => {
    if (waits || keys.length === 0 || settled.current === asked) return;
    settled.current = asked;
    const to = fallbackHighlight(found, highlighted);
    if (to !== highlighted) onFound(to);
  }, [waits, keys, found, asked, highlighted, onFound]);

  // The pane stays as the row changes, so it would open the next one as far down as the last.
  const cols = useRef<HTMLDivElement>(null);
  const detailed = useRef(highlighted);
  useEffect(() => {
    if (highlighted === null || highlighted === detailed.current) return;
    detailed.current = highlighted;
    const pane = cols.current?.querySelector(".browse-detail");
    if (pane) pane.scrollTop = 0;
  }, [highlighted]);

  const columns = ["browse-cols", tree ? "" : "no-tree", detail === undefined ? "no-detail" : ""];
  return (
    <WindowFrame<K>
      title={title}
      className={className}
      place="centre"
      onClose={onClose}
      onEscape={onEscape}
      search={{ label: searchLabel, placeholder: searchPlaceholder, query, onQuery }}
      hint={hint}
      keyboard={{
        kind: "list",
        list: { keys, highlighted, onHighlight, onChoose: choose, onStep, onPin },
      }}
      foot={foot}
    >
      <div ref={cols} className={columns.filter(Boolean).join(" ")}>
        {tree && <GroupTree {...tree} />}
        {unread ? (
          <div className="browse-empty">{unread}</div>
        ) : canvas ? (
          canvas
        ) : (
          <ListBox
            {...rows}
            keys={shown}
            highlighted={highlighted}
            onNearEnd={
              shown.length < keys.length
                ? () => setScrolled({ asked, rows: drawn + ROWS_AT_ONCE })
                : undefined
            }
            onHighlight={onHighlight}
            onChoose={() => choose(false)}
          />
        )}
        {detail}
      </div>
    </WindowFrame>
  );
}

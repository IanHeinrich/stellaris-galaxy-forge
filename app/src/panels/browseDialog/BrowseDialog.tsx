import { useEffect, useMemo, useRef, type ReactNode } from "react";
import { GroupTree, type GroupTreeProps } from "./GroupTree";
import { ListBox, type ListBoxProps } from "./ListBox";
import { fallbackHighlight } from "./highlight";
import type { Rect } from "../../lib/menuAim";
import type { BrowserKeys } from "./useBrowserKeys";
import { WindowFrame } from "./WindowFrame";

/** How many rows are drawn before the list asks for a narrower search. */
const MAX_ROWS = 300;

export interface BrowseDialogProps<K extends string> {
  /** What the dialog is called, in its head and to a screen reader. */
  title: string;
  /** A class of the caller's own beside the dialog's. */
  className?: string;
  /** An area of the map, in its pixels, to open beside; without one the dialog sits centred. */
  beside?: Rect;
  onClose: () => void;
  /** The search field's label, and its placeholder where `searchPlaceholder` is left out. */
  searchLabel: string;
  searchPlaceholder?: string;
  query: string;
  onQuery: (query: string) => void;
  /** The line under the search. */
  hint?: ReactNode;
  /** The groups down the left; left out where the rows are all of one. */
  tree?: GroupTreeProps;
  /** Every row the search and the group leave, in order; the list draws the first few hundred. */
  keys: readonly K[];
  /** The rows a search finds, where `keys` lists others beside them: it highlights only these. */
  found?: readonly K[];
  rows: Pick<
    ListBoxProps<K>,
    "label" | "idPrefix" | "rowClassName" | "heading" | "none" | "after" | "renderRow"
  >;
  /** Shown in place of the list until its rows are here: what is read, or why it couldn't be. */
  unread?: ReactNode;
  /**
   * The row of `keys` shown highlighted, which every action is for; null for none, as while the
   * rows are read. The caller keeps the row picked last meanwhile.
   */
  highlighted: K | null;
  onHighlight: (key: K | null) => void;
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
  beside,
  onClose,
  searchLabel,
  searchPlaceholder,
  query,
  onQuery,
  hint,
  tree,
  keys,
  found = keys,
  rows,
  unread,
  highlighted,
  onHighlight,
  onChoose,
  onStep,
  onPin,
  detail,
  foot,
}: BrowseDialogProps<K>) {
  // A highlighted row past the first few hundred is drawn after them: a choice is never out of sight.
  const shown = useMemo(() => {
    const first = keys.slice(0, MAX_ROWS);
    return highlighted === null || first.includes(highlighted) ? first : [...first, highlighted];
  }, [keys, highlighted]);
  const more = keys.length - shown.length;
  const waits = Boolean(unread);
  const choose = (keepOpen: boolean, repeat: boolean) => {
    if (highlighted !== null) onChoose(keepOpen, repeat);
  };

  // Only the player's own search or group moves the highlight: rows that change under it, as when
  // the game data is read again, would leave a choice highlighted that they never made.
  const asked = JSON.stringify([tree?.selected ?? null, query]);
  const settled = useRef<string | null>(null);
  useEffect(() => {
    if (waits || keys.length === 0 || settled.current === asked) return;
    settled.current = asked;
    const to = fallbackHighlight(found, highlighted);
    if (to !== highlighted) onHighlight(to);
  }, [waits, keys, found, asked, highlighted, onHighlight]);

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
      place={beside === undefined ? { kind: "centre" } : { kind: "beside", area: beside }}
      onClose={onClose}
      search={{ label: searchLabel, placeholder: searchPlaceholder, query, onQuery }}
      hint={hint}
      keyboard={{
        kind: "list",
        list: { keys: shown, highlighted, onHighlight, onChoose: choose, onStep, onPin },
      }}
      foot={foot}
    >
      <div ref={cols} className={columns.filter(Boolean).join(" ")}>
        {tree && <GroupTree {...tree} />}
        {unread ? (
          <div className="browse-empty">{unread}</div>
        ) : (
          <ListBox
            {...rows}
            keys={shown}
            highlighted={highlighted}
            more={more}
            onHighlight={onHighlight}
            onChoose={() => choose(false, false)}
          />
        )}
        {detail}
      </div>
    </WindowFrame>
  );
}

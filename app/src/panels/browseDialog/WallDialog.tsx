import { useEffect, useRef, type KeyboardEvent, type ReactNode } from "react";
import { columnsOf, groupedGridStep } from "../gridKeys";
import { WindowFrame } from "./WindowFrame";
import "./wall.css";

/** The keys that move over the wall. */
const MOVES: ReadonlySet<string> = new Set([
  "ArrowLeft",
  "ArrowRight",
  "ArrowUp",
  "ArrowDown",
  "Home",
  "End",
]);

const NO_KEYS = {
  kind: "list",
  list: {
    keys: [],
    highlighted: null,
    onHighlight: () => undefined,
    onChoose: () => undefined,
  },
} as const;

export interface WallDialogProps<K extends string> {
  title: string;
  /** A class of the caller's own beside the window's. */
  className?: string;
  onClose: () => void;
  /** What Escape does in place of `onClose`. */
  onEscape?: () => void;
  searchLabel: string;
  query: string;
  onQuery: (query: string) => void;
  /** The line over the wall: what it shows, and what can be done with all of it. */
  heading: ReactNode;
  /** Names the wall to a screen reader. */
  label: string;
  keys: readonly K[];
  /** Parts the wall is split into under a heading each, which hold every one of `keys` in order. */
  sections?: readonly { label: string; keys: readonly K[] }[];
  /** What a tile shows: its picture, then its name and a line or two. */
  tile: (key: K) => ReactNode;
  chosen: K | null;
  onChoose: (key: K) => void;
  /** Said in place of the wall while it has nothing on it. */
  none: ReactNode;
  /** The pane right of the wall, on the chosen one. */
  detail?: ReactNode;
  foot: ReactNode;
}

/**
 * A large window over the map whose things are a wall of pictures: a search across the top, the wall
 * with a line over it, a pane on the chosen one and a foot of actions. The arrows, Home and End move
 * over the wall.
 */
export function WallDialog<K extends string>({
  title,
  className,
  onClose,
  onEscape,
  searchLabel,
  query,
  onQuery,
  heading,
  label,
  keys,
  sections,
  tile,
  chosen,
  onChoose,
  none,
  detail,
  foot,
}: WallDialogProps<K>) {
  const groups = (sections ?? [{ keys }]).map((part) => ({
    items: part.keys.map((key) => ({ key })),
  }));
  const wall = useRef<HTMLDivElement>(null);
  /** The arrows chose a tile, which takes the focus once it is drawn as chosen. */
  const moved = useRef(false);
  useEffect(() => {
    const tile = wall.current?.querySelector<HTMLElement>('[aria-selected="true"]');
    tile?.scrollIntoView({ block: "nearest" });
    if (!moved.current) return;
    moved.current = false;
    tile?.focus();
  }, [chosen]);

  const onKeyDown = (e: KeyboardEvent<HTMLDivElement>) => {
    if (!MOVES.has(e.key)) return;
    e.preventDefault();
    const tiles = e.currentTarget.querySelector<HTMLElement>(".wall-tiles") ?? e.currentTarget;
    const to = groupedGridStep(groups, chosen ?? keys[0], e.key, columnsOf(tiles));
    if (to === null || to === chosen) return;
    moved.current = true;
    onChoose(to as K);
  };

  const tiles = (shown: readonly K[]) =>
    shown.map((key) => (
      <button
        key={key}
        type="button"
        role="option"
        className="wall-tile"
        aria-selected={key === chosen}
        tabIndex={key === (chosen ?? keys[0]) ? 0 : -1}
        onClick={() => onChoose(key)}
      >
        {tile(key)}
      </button>
    ));

  return (
    <WindowFrame
      title={title}
      className={className === undefined ? "wall" : `wall ${className}`}
      place="centre"
      onClose={onClose}
      onEscape={onEscape}
      search={{ label: searchLabel, query, onQuery }}
      keyboard={NO_KEYS}
      foot={foot}
    >
      <div className={detail === undefined ? "wall-cols no-detail" : "wall-cols"}>
        <div className="wall-side">
          <div className="wall-heading">{heading}</div>
          {keys.length === 0 ? (
            <div className="muted">{none}</div>
          ) : (
            <div ref={wall} role="listbox" aria-label={label} onKeyDown={onKeyDown}>
              {sections === undefined ? (
                <div className="wall-tiles">{tiles(keys)}</div>
              ) : (
                sections.map((part) => (
                  <div key={part.label} className="wall-part" role="group" aria-label={part.label}>
                    <h3>{part.label}</h3>
                    <div className="wall-tiles">{tiles(part.keys)}</div>
                  </div>
                ))
              )}
            </div>
          )}
        </div>
        {detail !== undefined && <div className="wall-detail">{detail}</div>}
      </div>
    </WindowFrame>
  );
}

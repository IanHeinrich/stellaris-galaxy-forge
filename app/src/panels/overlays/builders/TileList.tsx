import {
  useEffect,
  useId,
  useRef,
  type KeyboardEvent,
  type ReactNode,
  type RefObject,
} from "react";
import { useT } from "../../../store/app/languageStore";
import { columnsOf, groupedGridStep } from "../../gridKeys";
import { ENTER } from "../../keys";
import "../../panels.css";
import "./builders.css";

/** One choice of a list. */
export interface ListTile {
  key: string;
  label: string;
  /** The heading it is under, the same for every tile of a run. */
  group?: string;
}

interface TileRun<T> {
  group: string | undefined;
  items: T[];
}

/** `tiles` in runs of one heading each. */
function runsOf<T extends ListTile>(tiles: readonly T[]): TileRun<T>[] {
  const runs: TileRun<T>[] = [];
  for (const tile of tiles) {
    const last = runs[runs.length - 1];
    if (last !== undefined && last.group === tile.group) last.items.push(tile);
    else runs.push({ group: tile.group, items: [tile] });
  }
  return runs;
}

/** Scrolls `box` alone, by the least that shows its chosen tile; what it stands in stays put. */
function showChosen(box: HTMLElement): void {
  const tile = box.querySelector('[aria-selected="true"]')?.getBoundingClientRect();
  if (tile === undefined) return;
  const { top, bottom } = box.getBoundingClientRect();
  if (tile.bottom > bottom) box.scrollTop += tile.bottom - bottom;
  if (tile.top < top) box.scrollTop -= top - tile.top;
}

/**
 * Tiles to choose one of by eye, under their headings. A press or an arrow key chooses, and Enter
 * presses the window's button. The chosen one is in view as the list opens, as its size changes and
 * once another is chosen.
 */
export function TileList<T extends ListTile>({
  ref,
  label,
  tiles,
  chosen,
  captions = true,
  picture,
  onChoose,
}: {
  ref?: RefObject<HTMLDivElement | null>;
  label: string;
  tiles: readonly T[];
  chosen: string;
  /** Whether each tile has its name under it, or only as its tooltip. */
  captions?: boolean;
  picture: (tile: T) => ReactNode;
  onChoose: (key: string) => void;
}) {
  const t = useT();
  const id = useId();
  const own = useRef<HTMLDivElement>(null);
  const list = ref ?? own;
  const runs = runsOf(tiles);
  const inView = tiles.some((tile) => tile.key === chosen);
  const tileId = (key: string) => `${id}-tile-${key}`;

  useEffect(() => {
    const box = list.current;
    if (box === null) return undefined;
    // It calls back once as it starts to watch, which is the first time.
    const sized = new ResizeObserver(() => showChosen(box));
    sized.observe(box);
    return () => sized.disconnect();
  }, [list, chosen, tiles.length]);

  const onKeyDown = (e: KeyboardEvent<HTMLElement>) => {
    if (e.key === ENTER) {
      if (!e.repeat) e.currentTarget.closest("form")?.requestSubmit();
    } else {
      const row = list.current?.querySelector<HTMLElement>(".look-tiles");
      const from = inView ? chosen : (tiles[0]?.key ?? "");
      const step = groupedGridStep(runs, from, e.key, row ? columnsOf(row) : 1);
      if (step === null) return;
      const to = inView ? step : from;
      onChoose(to);
      document.getElementById(tileId(to))?.scrollIntoView({ block: "nearest" });
    }
    e.preventDefault();
    e.stopPropagation();
  };

  return (
    <div
      ref={list}
      className="look-list"
      role="listbox"
      aria-label={label}
      aria-activedescendant={inView ? tileId(chosen) : undefined}
      tabIndex={0}
      onKeyDown={onKeyDown}
    >
      {tiles.length === 0 && <div className="muted">{t("browser.dialog.no_matches")}</div>}
      {runs.map(({ group, items }) => (
        <div key={items[0].key} role="group" aria-label={group ?? label}>
          {group !== undefined && <div className="look-group muted">{group}</div>}
          <ul className="look-tiles" role="presentation">
            {items.map((tile) => (
              <li
                key={tile.key}
                id={tileId(tile.key)}
                role="option"
                className="look-tile listbox-option"
                aria-selected={tile.key === chosen}
                aria-label={captions ? undefined : tile.label}
                title={tile.label}
                onClick={() => onChoose(tile.key)}
              >
                {picture(tile)}
                {captions && <span className="look-caption">{tile.label}</span>}
              </li>
            ))}
          </ul>
        </div>
      ))}
    </div>
  );
}

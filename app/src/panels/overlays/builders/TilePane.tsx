import { useEffect, useId, useRef, useState, type KeyboardEvent, type ReactNode } from "react";
import { searchText } from "../../../lib/text";
import { useT } from "../../../store/app/languageStore";
import { BuilderChoice } from "../../browseDialog/BuilderDialog";
import { columnsOf, groupedGridStep } from "../../gridKeys";
import { ENTER } from "../../keys";
import { FilterField, Icon } from "../../parts";
import { useFirstMakeable } from "../../useTextureUrl";
import "../../panels.css";
import "./builders.css";

/** One choice of a pane: its small picture over its name. */
export interface Tile {
  key: string;
  label: string;
  /** The heading it is under, the same for every tile of a run. */
  group?: string;
  /** Its picture's texture keys, the first that renders shown. */
  art: readonly string[];
}

interface TileRun {
  group: string | undefined;
  items: Tile[];
}

/** The small picture of a tile: the first of `keys` that can be made, asked for in turn. */
function Thumb({ keys }: { keys: readonly string[] }) {
  const t = useT();
  const at = useFirstMakeable(keys);
  if (at < 0) return <span className="look-thumb none muted">{t("entity.look.no_picture")}</span>;
  return <Icon className="look-thumb" keys={[keys[at]]} lazy />;
}

/** `tiles` in runs of one heading each. */
function runsOf(tiles: readonly Tile[]): TileRun[] {
  const runs: TileRun[] = [];
  for (const tile of tiles) {
    const last = runs[runs.length - 1];
    if (last !== undefined && last.group === tile.group) last.items.push(tile);
    else runs.push({ group: tile.group, items: [tile] });
  }
  return runs;
}

/**
 * A builder's choice made by eye: every tile whose name matches the search, under its heading. A
 * press or an arrow key chooses, and Enter presses the window's button. `name` is what is chosen.
 */
export function TilePane({
  label,
  search,
  name,
  className,
  tiles,
  chosen,
  note,
  onChoose,
}: {
  label: string;
  /** The search field's words. */
  search: string;
  name: string;
  /** Sets the tiles' width and their pictures' size. */
  className: string;
  tiles: readonly Tile[];
  chosen: string;
  /** What stands over the tiles while there are more to read. */
  note: ReactNode;
  onChoose: (key: string) => void;
}) {
  const t = useT();
  const id = useId();
  const [query, setQuery] = useState("");
  const list = useRef<HTMLDivElement>(null);
  const words = searchText(query.trim());
  const shown = tiles.filter((tile) => searchText(tile.label).includes(words));
  const runs = runsOf(shown);
  const inView = shown.some((tile) => tile.key === chosen);
  const tileId = (key: string) => `${id}-tile-${key}`;

  // Scrolls the pane alone: where the panes scroll as one column, that starts at its top.
  useEffect(() => {
    const box = list.current;
    const tile = box?.querySelector('[aria-selected="true"]');
    if (!box || !tile) return;
    const below = tile.getBoundingClientRect().bottom - box.getBoundingClientRect().bottom;
    if (below > 0) box.scrollTop += below;
  }, [tiles.length]);

  const onSearchKey = (e: KeyboardEvent) => {
    if (e.key !== ENTER && e.key !== "ArrowDown") return;
    // Enter would submit the window's form.
    e.preventDefault();
    if (shown.length > 0) list.current?.focus();
  };
  const onListKey = (e: KeyboardEvent<HTMLElement>) => {
    if (e.key === ENTER) {
      if (!e.repeat) e.currentTarget.closest("form")?.requestSubmit();
    } else {
      const row = list.current?.querySelector<HTMLElement>(".look-tiles");
      const from = inView ? chosen : (shown[0]?.key ?? "");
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
    <div className={`look-pane ${className}`}>
      <BuilderChoice heading={t("entity.look.chosen", { part: label, name })}>
        <FilterField label={search} value={query} onChange={setQuery} onKeyDown={onSearchKey} />
        <div className="look-note">{note}</div>
        <div
          ref={list}
          className="look-list"
          role="listbox"
          aria-label={label}
          aria-activedescendant={inView ? tileId(chosen) : undefined}
          tabIndex={0}
          onKeyDown={onListKey}
        >
          {shown.length === 0 && <div className="muted">{t("browser.dialog.no_matches")}</div>}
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
                    title={tile.label}
                    onClick={() => onChoose(tile.key)}
                  >
                    <Thumb key={tile.art.join(" ")} keys={tile.art} />
                    <span className="look-caption">{tile.label}</span>
                  </li>
                ))}
              </ul>
            </div>
          ))}
        </div>
      </BuilderChoice>
    </div>
  );
}

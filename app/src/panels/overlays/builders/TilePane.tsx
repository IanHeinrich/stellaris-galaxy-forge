import {
  useEffect,
  useRef,
  useState,
  useSyncExternalStore,
  type KeyboardEvent,
  type ReactNode,
} from "react";
import { searchText } from "../../../lib/text";
import { firstTextureUrl, onTextures } from "../../../lib/visual/textures";
import { useT } from "../../../store/app/languageStore";
import { BuilderChoice } from "../../browseDialog/BuilderDialog";
import { ENTER } from "../../keys";
import { FilterField, Icon } from "../../parts";
import { useFirstMakeable } from "../../useTextureUrl";
import { TileList, type ListTile } from "./TileList";
import "../../panels.css";
import "./builders.css";

/** One choice of a pane: its small picture over its name. */
export interface Tile extends ListTile {
  /** Its picture's texture keys, the first that renders shown. */
  art: readonly string[];
}

/**
 * The small picture of a tile: the first of `keys` that can be made, asked for in turn. The one
 * shown before it stays up until it lands.
 */
function Thumb({ keys }: { keys: readonly string[] }) {
  const t = useT();
  const at = useFirstMakeable(keys);
  const key = at < 0 ? null : keys[at];
  const hasLanded = () => key !== null && firstTextureUrl([key]) !== undefined;
  const landed = useSyncExternalStore(onTextures, hasLanded, hasLanded);
  const [last, setLast] = useState(key);
  if ((landed || key === null) && last !== key) setLast(key);
  if (key === null) {
    return <span className="look-thumb none muted">{t("entity.look.no_picture")}</span>;
  }
  const shown = landed || last === null || last === key ? [key] : [last, key];
  return <Icon className="look-thumb" keys={shown} lazy />;
}

/**
 * A builder's choice made by eye: every tile whose name matches the search, under its heading.
 * `name` is what is chosen.
 */
export function TilePane({
  label,
  search,
  beside,
  name,
  className,
  tiles,
  chosen,
  captions,
  note,
  onChoose,
}: {
  label: string;
  /** The search field's words. */
  search: string;
  /** What stands beside the search field, such as another way to narrow the tiles. */
  beside?: ReactNode;
  name: string;
  /** Sets the tiles' width and their pictures' size. */
  className: string;
  tiles: readonly Tile[];
  chosen: string;
  /** Whether each tile has its name under it. */
  captions?: boolean;
  /** What stands over the tiles while there are more to read. */
  note?: ReactNode;
  onChoose: (key: string) => void;
}) {
  const t = useT();
  const [query, setQuery] = useState("");
  const list = useRef<HTMLDivElement>(null);
  const words = searchText(query.trim());
  const shown = tiles.filter((tile) => searchText(tile.label).includes(words));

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

  return (
    <div className={`look-pane ${className}`}>
      <BuilderChoice heading={t("entity.look.chosen", { part: label, name })}>
        <div className="look-find">
          <FilterField label={search} value={query} onChange={setQuery} onKeyDown={onSearchKey} />
          {beside}
        </div>
        <div className="look-note">{note}</div>
        <TileList
          ref={list}
          label={label}
          tiles={shown}
          chosen={chosen}
          captions={captions}
          picture={({ art }) => <Thumb keys={art} />}
          onChoose={onChoose}
        />
      </BuilderChoice>
    </div>
  );
}

import { useEffect, useId, useRef, useState, type KeyboardEvent } from "react";
import type { Sends } from "../lib/knownProblems";
import { useT } from "../store/languageStore";
import { EditRow } from "./EditField";
import { columnsOf, gridPlace, gridStep } from "./gridKeys";
import { groupItems } from "./tileGroups";
import { IconPicker } from "./IconPicker";
import { ENTER, ESCAPE, SPACE } from "./keys";
import { Icon } from "./parts";
import { useSending } from "./useKnownProblem";
import "./panels.css";

export interface TileItem {
  key: string;
  label: string;
  /** The thumbnail: the first of these textures that has landed. */
  textures: readonly string[];
}

/** One entry of the panel's dropdown and the tiles it shows. */
export interface TileGroup {
  key: string;
  label: string;
  /** The dropdown heading the group sits under; groups without one come first. */
  section?: string;
  /** A short muted line beside the label in the dropdown, such as the mod the group comes from. */
  note?: string;
  items: readonly TileItem[];
}

/** Scrolls `grid` alone, not the page around it, so that `tile` shows. */
function reveal(grid: HTMLElement, tile: HTMLElement | null) {
  if (tile === null) return;
  const bottom = tile.offsetTop + tile.offsetHeight;
  if (tile.offsetTop < grid.scrollTop) grid.scrollTop = tile.offsetTop;
  else if (bottom > grid.scrollTop + grid.clientHeight) grid.scrollTop = bottom - grid.clientHeight;
}

/** The open panel: a dropdown of the groups when there is more than one, and the open group's tiles. */
function TilePanel({
  id,
  label,
  current,
  groups,
  onPick,
  onClose,
}: {
  id: string;
  label: string;
  current: TileItem;
  groups: readonly TileGroup[];
  onPick: (key: string) => void;
  onClose: () => void;
}) {
  const t = useT();
  const [start] = useState(() => gridPlace(groups, current.key));
  const [group, setGroup] = useState(start.group);
  const [active, setActive] = useState(start.index);
  const panel = useRef<HTMLDivElement>(null);
  const grid = useRef<HTMLUListElement>(null);
  const dropdown = useRef<HTMLDivElement>(null);
  const tileId = (i: number) => `${id}-tile-${i}`;
  const items = groups[group]?.items ?? [];

  useEffect(() => {
    grid.current?.focus({ preventScroll: true });
    panel.current?.scrollIntoView({ block: "nearest" });
  }, []);
  useEffect(() => {
    if (grid.current) reveal(grid.current, document.getElementById(tileId(active)));
  });

  const showGroup = (key: string) => {
    const at = Math.max(
      0,
      groups.findIndex((g) => g.key === key),
    );
    setGroup(at);
    setActive(
      Math.max(
        0,
        groups[at].items.findIndex((item) => item.key === current.key),
      ),
    );
  };

  // The app's own keys act on the selection, so a key the panel takes goes no further.
  const onPanelKey = (e: KeyboardEvent) => {
    if (e.key !== ESCAPE) return;
    e.preventDefault();
    e.stopPropagation();
    onClose();
  };
  const onGridKey = (e: KeyboardEvent) => {
    if (items.length === 0) return;
    if (e.key === ENTER || e.key === SPACE) onPick(items[active].key);
    else {
      const to = grid.current && gridStep(active, e.key, items.length, columnsOf(grid.current));
      if (to === null) return;
      if (to !== "above") setActive(to);
      else dropdown.current?.querySelector("button")?.focus();
    }
    e.preventDefault();
    e.stopPropagation();
  };

  return (
    <div className="tile-panel" id={id} ref={panel} onKeyDown={onPanelKey}>
      {groups.length > 1 && (
        <div className="tile-panel-dropdown" ref={dropdown}>
          <IconPicker
            label={t("fields.tile_picker.group_label", { label })}
            current={{ key: groups[group]?.key ?? "", label: groups[group]?.label ?? "" }}
            items={groupItems(groups)}
            triggerClassName="edit-field"
            onPick={showGroup}
          />
        </div>
      )}
      <ul
        className="tile-panel-grid"
        role="listbox"
        aria-label={
          groups.length > 1
            ? t("fields.picker.labelled", { label, value: groups[group]?.label ?? "" })
            : label
        }
        aria-activedescendant={items.length > 0 ? tileId(active) : undefined}
        tabIndex={0}
        ref={grid}
        onKeyDown={onGridKey}
      >
        {items.map((item, i) => (
          <li
            key={item.key}
            id={tileId(i)}
            role="option"
            className={
              i === active
                ? "tile-panel-tile listbox-option active"
                : "tile-panel-tile listbox-option"
            }
            aria-selected={item.key === current.key}
            aria-label={item.label}
            title={item.label}
            onMouseMove={i === active ? undefined : () => setActive(i)}
            onClick={() => {
              setActive(i);
              onPick(item.key);
            }}
          >
            <Icon className="tile-panel-thumb" keys={item.textures} />
          </li>
        ))}
      </ul>
    </div>
  );
}

/**
 * An edit row whose field shows `current`'s thumbnail and label and opens a panel of tiles under
 * the row, across the whole block, pushing the rows below down. The caller holds whether it is
 * open, so a page can keep one panel open at a time. A pick applies and closes the panel, as
 * do the field and Esc. Only the open group's tiles are drawn.
 */
export function TilePicker({
  label,
  sends,
  current,
  groups,
  open,
  title,
  disabledReason,
  onOpenChange,
  onPick,
}: {
  label: string;
  /** The op a pick sends; null for a field that edits something of the app's own. */
  sends: Sends | null;
  current: TileItem;
  groups: readonly TileGroup[];
  open: boolean;
  title?: string;
  /** Set when the field cannot take an edit: it shows disabled, and says why on hover. */
  disabledReason?: string;
  onOpenChange: (open: boolean) => void;
  onPick: (key: string) => void;
}) {
  const t = useT();
  const trigger = useRef<HTMLButtonElement>(null);
  const id = useId();
  const shows = useSending({ sends, disabledReason, title });
  const disabled = shows.disabledReason !== undefined;
  const shown = open && !disabled;
  const close = () => {
    onOpenChange(false);
    trigger.current?.focus();
  };
  const onTriggerKey = (e: KeyboardEvent) => {
    if (e.key !== "ArrowDown") return;
    e.preventDefault();
    e.stopPropagation();
    if (shown) document.getElementById(id)?.querySelector<HTMLElement>('[role="listbox"]')?.focus();
    else onOpenChange(true);
  };
  return (
    <>
      <EditRow label={label}>
        <button
          type="button"
          className="icon-picker-trigger edit-field tile-picker-trigger"
          ref={trigger}
          aria-expanded={shown}
          aria-controls={shown ? id : undefined}
          aria-label={t("fields.picker.labelled", { label, value: current.label })}
          title={shows.disabledReason ?? shows.title}
          disabled={disabled}
          onClick={() => onOpenChange(!open)}
          onKeyDown={onTriggerKey}
        >
          <Icon className="tile-picker-thumb" keys={current.textures} />
          <span className="tile-picker-label">{current.label}</span>
          <span className="icon-picker-caret">{shown ? "▴" : "▾"}</span>
        </button>
      </EditRow>
      {shown && (
        <TilePanel
          id={id}
          label={label}
          current={current}
          groups={groups}
          onPick={(key) => {
            onPick(key);
            close();
          }}
          onClose={close}
        />
      )}
    </>
  );
}

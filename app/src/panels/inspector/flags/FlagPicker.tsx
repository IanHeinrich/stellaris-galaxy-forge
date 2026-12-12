import { useEffect, useMemo, useState } from "react";
import type { FlagRow } from "../../../generated/FlagRow";
import {
  addableFlag,
  flagButton,
  flagChips,
  flagPickRows,
  flagSections,
  flagsShownLine,
  type FlagChip,
  type FlagGroupKind,
  type FlagPickRow,
} from "../../../lib/flagPicker";
import { addFlagOp, flagCard, heldByAll } from "../../../lib/gameFlags";
import { regionIndex } from "../../../lib/precursors";
import { toCss } from "../../../lib/visual/color";
import { precursorColor } from "../../../lib/visual/precursorColors";
import { probeHolder, useFlagPickerStore, type FlagTarget } from "../../../store/flagPickerStore";
import { flagKey, useFlagStore } from "../../../store/flagStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useOpCheck } from "../../useOpCheck";
import type { CardItem } from "../HoverCard";
import type { PickerItem } from "../entity/PickerMenu";
import type { PickerKind } from "../entity/PlanetPicker";

/** How long the search rests on a name before the core is asked whether it takes it. */
const CHECK_DELAY_MS = 150;

const NO_GROUPS: ReadonlyMap<string, FlagGroupKind> = new Map();

/** `value`, once it has stayed the same for `ms`. */
function useSettled(value: string, ms: number): string {
  const [settled, setSettled] = useState(value);
  useEffect(() => {
    const timer = setTimeout(() => setSettled(value), ms);
    return () => clearTimeout(timer);
  }, [value, ms]);
  return settled;
}

/** The rows for what the catalogue sent, or the last rows while the next chip or search is read. */
function useFlagRows(
  choices: { list: FlagRow[] } | null,
  target: FlagTarget,
): FlagPickRow[] | null {
  const query = useFlagPickerStore((s) => s.query);
  const chip = useFlagPickerStore((s) => s.chip);
  const shown = useFlagPickerStore((s) => s.shown);
  const grouped = useFlagPickerStore((s) => s.grouped);
  // The chips are drawn from the groups, so the list is drawn again once they land.
  useFlagPickerStore((s) => s.groups);
  const defs = useGameDataStore((s) => s.precursors);
  const name = query.trim();
  const settled = useSettled(name, CHECK_DELAY_MS);
  const probe = settled !== "" && settled === name ? probeHolder(target, name) : null;
  const asked = probe === null ? null : addFlagOp(probe, name);
  const freeRefusal = useOpCheck(asked, target.system);
  const list = choices?.list ?? shown;
  const regions = useMemo(() => regionIndex(defs), [defs]);
  const held = useMemo(() => new Set(heldByAll(target.holders)), [target.holders]);
  const groups = grouped?.level === target.level ? grouped.names : NO_GROUPS;
  return useMemo(
    () =>
      list === null
        ? null
        : flagPickRows(target.level, list, { held, query, chip, regions, groups, freeRefusal }),
    [list, target.level, held, query, chip, regions, groups, freeRefusal],
  );
}

/** The line over a list cut short. */
function useShownLine() {
  const count = useFlagPickerStore(
    (s) => (s.choices?.list ?? s.shown)?.filter(addableFlag).length ?? 0,
  );
  const line = flagsShownLine(count);
  return line === null ? null : <div className="flag-shown-line muted">{line}</div>;
}

/** The card of the row described: what the catalogue read of its flag, once it has. */
function useFlagCard(row: FlagPickRow | undefined): CardItem | undefined {
  const asked = row === undefined || row.free ? null : row;
  const view = useFlagStore((s) =>
    asked === null ? undefined : s.views.get(flagKey(asked.level, asked.name)),
  );
  const requestView = useFlagStore((s) => s.requestView);
  const level = asked?.level;
  const name = asked?.name;
  useEffect(() => {
    if (level !== undefined && name !== undefined) requestView(level, name);
  }, [requestView, level, name]);
  if (row === undefined) return undefined;
  if (asked === null || view === undefined) {
    return { label: row.name, category: row.label ?? undefined, effects: [] };
  }
  return flagCard(row.name, view);
}

function flagItem(row: FlagPickRow): PickerItem {
  const button = flagButton(row);
  return {
    key: row.key,
    label: row.free ? `Add “${row.name}”` : row.name,
    mono: !row.free,
    effects: [],
    description: null,
    line: <span className="muted">{row.line}</span>,
    art:
      row.region === null ? (
        <span className="flag-glyph muted">⚑</span>
      ) : (
        <span className="swatch" style={{ background: toCss(precursorColor(row.region)) }} />
      ),
    buttons: [
      {
        text: button.text,
        label: `Add flag ${row.name}`,
        title: button.title,
        disabled: button.disabled,
      },
    ],
  };
}

/** The Add flag picker: search, the catalogue's groups as chips, and any name typed. */
export const FLAG_PICKER: PickerKind<FlagPickRow, FlagChip, FlagRow, undefined, FlagTarget> = {
  store: useFlagPickerStore,
  words: {
    name: "Add a flag",
    searchName: "Search flags",
    placeholder: "Search, or type a new flag",
    chipsName: "Flag groups",
    reading: "Reading the flags…",
    noneMatch: "No flag matches the search.",
    opener: {
      label: "Add flag…",
      title: "Add a flag",
      needsGameData: "Load the game data to add flags",
    },
  },
  chips: () => flagChips(useFlagPickerStore.getState().groups?.list ?? []),
  idPrefix: (target) => `flag-pick-${target.key}`,
  useIsOpen: (target) => useFlagPickerStore((s) => s.target?.key === target.key),
  open: (target) => useFlagPickerStore.getState().open(target),
  useRows: useFlagRows,
  sections: (rows) => flagSections(rows),
  item: flagItem,
  onAdd: (row) => void useFlagPickerStore.getState().add(row),
  useControls: () => useShownLine(),
  useCard: useFlagCard,
};

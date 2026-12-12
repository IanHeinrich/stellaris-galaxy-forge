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
import { flagCard, heldByAll } from "../../../lib/gameFlags";
import { regionIndex } from "../../../lib/precursors";
import { toCss } from "../../../lib/visual/color";
import { precursorColor } from "../../../lib/visual/precursorColors";
import {
  choosesOnly,
  nameProbes,
  nameRefusal,
  useFlagPickerStore,
  type FlagPickTarget,
} from "../../../store/flagPickerStore";
import { flagKey, useFlagStore } from "../../../store/flagStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useOpCheck } from "../../useOpCheck";
import type { CardItem } from "../HoverCard";
import type { PickerItem } from "../entity/PickerMenu";
import type { PickerKind } from "../entity/PlanetPicker";

/** How long the search rests on a name before the core is asked whether it takes it. */
const CHECK_DELAY_MS = 150;

const NO_GROUPS: ReadonlyMap<string, FlagGroupKind> = new Map();
const NO_PROBES = { add: null, remove: null };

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
  target: FlagPickTarget,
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
  const probes = settled !== "" && settled === name ? nameProbes(target, name) : NO_PROBES;
  const system = choosesOnly(target) ? null : target.system;
  const freeRefusal = nameRefusal(
    target,
    useOpCheck(probes.add, system),
    useOpCheck(probes.remove, system),
  );
  const list = choices?.list ?? shown;
  const regions = useMemo(() => regionIndex(defs), [defs]);
  const holders = choosesOnly(target) ? null : target.holders;
  const held = useMemo(() => new Set(holders === null ? [] : heldByAll(holders)), [holders]);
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

/** A row, its button worded `verb`, as Add or Paint. */
function flagItem(row: FlagPickRow, verb = "Add"): PickerItem {
  const button = flagButton(row, verb);
  return {
    key: row.key,
    label: row.free ? `${verb} “${row.name}”` : row.name,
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
        label: `${verb} flag ${row.name}`,
        title: button.title,
        disabled: button.disabled,
      },
    ],
  };
}

type FlagPickerKind = PickerKind<FlagPickRow, FlagChip, FlagRow, undefined, FlagPickTarget>;

/** The Add flag picker: search, the catalogue's groups as chips, and any name typed. */
export const FLAG_PICKER: FlagPickerKind = {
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

/**
 * The same picker choosing the flag the Flag brush paints: its rows hold nothing, and a pick hands
 * the name to the target and closes.
 */
export const FLAG_CHOICE_PICKER: FlagPickerKind = {
  ...FLAG_PICKER,
  words: {
    ...FLAG_PICKER.words,
    name: "Choose a flag to paint",
    opener: {
      label: "Other flag…",
      title: "Choose any system flag to paint",
      needsGameData: "Load the game data to choose other flags",
    },
  },
  item: (row) => flagItem(row, "Paint"),
};

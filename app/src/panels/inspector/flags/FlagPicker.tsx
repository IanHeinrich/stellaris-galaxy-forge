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
import { flagReadCard, heldByAll, systemsPerFlag } from "../../../lib/gameFlags";
import { msg, t, type MessageKey } from "../../../lib/i18n";
import { valueOf } from "../../../lib/read";
import { regionIndex } from "../../../lib/empires/precursors";
import { toCss } from "../../../lib/visual/color";
import { precursorColor } from "../../../lib/visual/precursorColors";
import {
  choosesOnly,
  nameProbes,
  nameRefusal,
  useFlagPickerStore,
  type FlagPickTarget,
} from "../../../store/pickers/flagPickerStore";
import { flagKey, useFlagStore } from "../../../store/flagStore";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useOpCheck } from "../../useOpCheck";
import type { CardItem } from "../HoverCard";
import type { PickerItem } from "../entity/picker/PickerMenu";
import type { PickerKind, PickerRead } from "../entity/picker/EntityPicker";
import { useTextMemo } from "../../../store/app/languageStore";
import "./flags.css";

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

/** The rows for what the catalogue sent, or the typed name alone until it has. */
function useFlagRows(choices: FlagRow[] | null, target: FlagPickTarget): FlagPickRow[] | null {
  const query = useFlagPickerStore((s) => s.query);
  const chip = useFlagPickerStore((s) => s.chip);
  const grouped = useFlagPickerStore((s) => s.grouped);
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
  const regions = useMemo(() => regionIndex(defs), [defs]);
  const systems = useGalaxyStore((s) => s.systems);
  const counts = useMemo(
    () => (target.level === "system" ? systemsPerFlag(systems.values()) : null),
    [target.level, systems],
  );
  const holders = choosesOnly(target) ? null : target.holders;
  const held = useMemo(() => new Set(holders === null ? [] : heldByAll(holders)), [holders]);
  const groups = valueOf(grouped) ?? NO_GROUPS;
  return useTextMemo(() => {
    const at = { held, query, chip, regions, systems: counts, groups, freeRefusal };
    const rows = flagPickRows(target.level, choices, at);
    return choices === null && rows.length === 0 ? null : rows;
  }, [choices, target.level, held, query, chip, regions, counts, groups, freeRefusal]);
}

/** The chips, one to a group once the catalogue's are read. */
function useFlagChips() {
  const groups = useFlagPickerStore((s) => s.groups);
  return useTextMemo(() => flagChips(valueOf(groups) ?? []), [groups]);
}

/** The line over a list cut short. */
function useShownLine() {
  const count = useFlagPickerStore((s) => valueOf(s.choices)?.filter(addableFlag).length ?? 0);
  const line = flagsShownLine(count);
  return line === null ? null : <div className="flag-shown-line muted">{line}</div>;
}

/** The groups the chips and the rows' own lines name, for the line saying they couldn't be read. */
function useGroupReads(): PickerRead[] {
  const groups = useFlagPickerStore((s) => s.groups);
  const grouped = useFlagPickerStore((s) => s.grouped);
  const retry = useFlagPickerStore((s) => s.readGroups);
  const read = groups.kind === "failed" ? groups : grouped;
  return [{ read, waiting: null, retry }];
}

/** `card` with how many systems have the flag of `row` before what it does, and where it is from after. */
function withPlaces(card: CardItem, { systems, from }: FlagPickRow): CardItem {
  const line = (what: MessageKey, names: string) =>
    t("edits.flag_card.effect_line", { what: msg(what), names });
  return {
    ...card,
    effects: [
      ...(systems === null ? [] : [line("edits.flag_card.on", t("counts.system", { n: systems }))]),
      ...card.effects,
      ...(from === "" ? [] : [line("edits.flag_card.from", from)]),
    ],
  };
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
    return withPlaces({ label: row.name, category: row.label ?? undefined, effects: [] }, row);
  }
  return withPlaces(flagReadCard(row.name, view), row);
}

/** A row, its button saying Add or, where `paint`, Paint. */
function flagItem(row: FlagPickRow, paint = false): PickerItem {
  const button = flagButton(row, paint ? "Paint" : "Add");
  return {
    key: row.key,
    label: row.free
      ? t(paint ? "flags.picker.paint_new" : "flags.picker.add_new", { name: row.name })
      : row.name,
    mono: !row.free,
    tags: row.systems ? [t("counts.system", { n: row.systems })] : [],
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
        label: t(paint ? "flags.picker.paint_button" : "flags.picker.add_button", {
          name: row.name,
        }),
        title: button.title,
        disabled: button.disabled,
      },
    ],
  };
}

type FlagPickerKind = PickerKind<FlagPickRow, FlagChip, FlagRow, FlagPickTarget>;

/** The Add flag picker: search, the catalogue's groups as chips, and any name typed. */
export const FLAG_PICKER: FlagPickerKind = {
  store: useFlagPickerStore,
  window: "stay",
  words: {
    name: "flags.picker.name",
    searchName: "flags.picker.search_name",
    placeholder: "flags.picker.placeholder",
    chipsName: "flags.picker.chips_name",
    reading: "flags.picker.reading",
    noneMatch: "flags.picker.none_match",
    opener: {
      label: "flags.picker.opener_label",
      title: "flags.picker.opener_title",
      needsGameData: "flags.picker.opener_needs_game_data",
    },
  },
  chips: useFlagChips,
  idPrefix: (target) => `flag-pick-${target.key}`,
  useRows: useFlagRows,
  sections: (rows) => flagSections(rows),
  item: flagItem,
  onAdd: (row) => void useFlagPickerStore.getState().add(row),
  useControls: () => useShownLine(),
  useMore: useGroupReads,
  useCard: useFlagCard,
};

/**
 * The same picker choosing the flag the Flag brush paints: its rows hold nothing, and a pick hands
 * the name to the target and closes.
 */
export const FLAG_CHOICE_PICKER: FlagPickerKind = {
  ...FLAG_PICKER,
  window: "one",
  words: {
    ...FLAG_PICKER.words,
    name: "flags.picker.paint_name",
    act: "flags.picker.use",
    opener: {
      label: "flags.picker.paint_opener_label",
      title: "flags.picker.paint_opener_title",
      needsGameData: "flags.picker.paint_opener_needs_game_data",
    },
  },
  item: (row) => flagItem(row, true),
};

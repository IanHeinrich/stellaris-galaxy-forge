/**
 * The flag catalogue as the pages read it, one flag or one level's templates at a time, and the
 * flag edits the pages send.
 */
import { create } from "zustand";
import * as ipc from "../api/ipc";
import type { FlagHolder } from "../generated/FlagHolder";
import type { FlagLevel } from "../generated/FlagLevel";
import type { FlagRow } from "../generated/FlagRow";
import type { FlagView } from "../generated/FlagView";
import { addFlagOp, removeFlagOp } from "../lib/gameFlags";
import { useEditorStore } from "./editorStore";
import { useGameDataStore } from "./gameDataStore";
import { keyedReads } from "./reads";

export interface FlagState {
  /** Each flag read, by `flagKey`; `null` for one the catalogue does not hold. */
  views: ReadonlyMap<string, FlagView | null>;
  /** Each level's `name@scope` rows, which dynamic flags are read against. */
  templates: ReadonlyMap<FlagLevel, readonly FlagRow[]>;
  /** Reads flag `name` of `level`, once per game data. */
  requestView(level: FlagLevel, name: string): void;
  /** Reads the templates of `level`, once per game data. */
  requestTemplates(level: FlagLevel): void;
  clear(): void;
}

export function flagKey(level: FlagLevel, name: string): string {
  return `${level}|${name}`;
}

interface FlagAsk {
  level: FlagLevel;
  name: string;
}

const scope = () => useGameDataStore.getState().version;

const viewReads = keyedReads(([ask]: FlagAsk[]) => ipc.getFlag(ask.level, ask.name), {
  key: (ask: FlagAsk) => flagKey(ask.level, ask.name),
  batch: 1,
  scope,
  answered: ([ask], view) => landView(ask, view),
  failed: ([ask]) => landView(ask, null),
});

function landView(ask: FlagAsk, view: FlagView | null): void {
  const views = new Map(useFlagStore.getState().views);
  useFlagStore.setState({ views: views.set(flagKey(ask.level, ask.name), view) });
}

/** A `name@scope` flag's name holds the `@`, which nothing else the catalogue lists does. */
const SCOPED_MARK = "@";

const templateReads = keyedReads(
  async ([level]: FlagLevel[]) =>
    (await ipc.searchFlags(level, SCOPED_MARK)).filter((row) => row.template?.kind === "scoped"),
  {
    batch: 1,
    scope,
    answered: ([level], rows) => landTemplates(level, rows),
    failed: ([level]) => landTemplates(level, []),
  },
);

function landTemplates(level: FlagLevel, rows: readonly FlagRow[]): void {
  const templates = new Map(useFlagStore.getState().templates);
  useFlagStore.setState({ templates: templates.set(level, rows) });
}

export const useFlagStore = create<FlagState>((set, get) => ({
  views: new Map(),
  templates: new Map(),

  requestView(level, name) {
    const key = flagKey(level, name);
    if (get().views.has(key) || viewReads.asked(key)) return;
    void viewReads.read([{ level, name }]);
  },

  requestTemplates(level) {
    if (get().templates.has(level) || templateReads.asked(level)) return;
    void templateReads.read([level]);
  },

  clear() {
    viewReads.clear();
    templateReads.clear();
    set({ views: new Map(), templates: new Map() });
  },
}));

/** Adds flag `name` to `holder`, dated the save's date. */
export function addFlag(holder: FlagHolder, name: string): Promise<boolean> {
  return useEditorStore.getState().applyOp(addFlagOp(holder, name));
}

/** Takes flag `name` off `holder`. */
export function removeFlag(holder: FlagHolder, name: string): Promise<boolean> {
  return useEditorStore.getState().applyOp(removeFlagOp(holder, name));
}

/** Puts system `system` in the region of the precursor whose flag is `key`, or takes it out. */
export function setPrecursorRegion(system: number, key: string, on: boolean): Promise<boolean> {
  const holder: FlagHolder = { kind: "system", system };
  return on ? addFlag(holder, key) : removeFlag(holder, key);
}

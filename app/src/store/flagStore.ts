/**
 * The flag catalogue as the pages read it, one flag or one level's templates at a time, and the
 * flag edits the pages send, to one holder or to a selection.
 */
import { create } from "zustand";
import * as ipc from "../api/ipc";
import type { FlagHolder } from "../generated/FlagHolder";
import type { FlagLevel } from "../generated/FlagLevel";
import type { FlagRow } from "../generated/FlagRow";
import type { FlagView } from "../generated/FlagView";
import type { SystemNode } from "../generated/SystemNode";
import {
  addFlagOp,
  flagBatch,
  flagDone,
  flagHolders,
  removeFlagOp,
  systemHeld,
  systemsWithFlag,
  type FlagWords,
  type HeldFlags,
} from "../lib/gameFlags";
import { failed, ready, type Read } from "../lib/read";
import { applyOp } from "./editor/editorEdits";
import { useEditorStore } from "./editorStore";
import { useGalaxyStore } from "./galaxyStore";
import { useGameDataStore } from "./gameDataStore";
import { keyedReads } from "./reads";

export interface FlagState {
  /** Each flag read or that couldn't be, by `flagKey`; `null` for one the catalogue does not hold. */
  views: ReadonlyMap<string, Read<FlagView | null>>;
  /** Each level's `name@scope` rows, which dynamic flags are read against. */
  templates: ReadonlyMap<FlagLevel, Read<readonly FlagRow[]>>;
  /** Reads flag `name` of `level`, once per game data, or again after a read that failed. */
  requestView(level: FlagLevel, name: string): void;
  /** Reads the templates of `level`, once per game data, or again after a read that failed. */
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
  answered: ([ask], view) => landView(ask, ready(view)),
  failed: ([ask], message) => landView(ask, failed(message)),
});

function landView(ask: FlagAsk, view: Read<FlagView | null>): void {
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
    answered: ([level], rows) => landTemplates(level, ready(rows)),
    failed: ([level], message) => landTemplates(level, failed(message)),
  },
);

function landTemplates(level: FlagLevel, rows: Read<readonly FlagRow[]>): void {
  const templates = new Map(useFlagStore.getState().templates);
  useFlagStore.setState({ templates: templates.set(level, rows) });
}

export const useFlagStore = create<FlagState>((set, get) => ({
  views: new Map(),
  templates: new Map(),

  requestView(level, name) {
    const key = flagKey(level, name);
    if (get().views.get(key)?.kind === "ready" || viewReads.asked(key)) return;
    void viewReads.read([{ level, name }]);
  },

  requestTemplates(level) {
    if (get().templates.get(level)?.kind === "ready" || templateReads.asked(level)) return;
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
  return applyOp(addFlagOp(holder, name));
}

/** Takes flag `name` off `holder`. */
export function removeFlag(holder: FlagHolder, name: string): Promise<boolean> {
  return applyOp(removeFlagOp(holder, name));
}

/** How a block over several holders sends its flag edits: one at a time, each saying what it did. */
export interface FlagSends {
  /** Held while an edit is out, so a second click sends nothing. */
  lock: { sending: boolean };
  /** Where the holders are, for the edit's description; `null` to say nothing. */
  where: string | null;
  /** Hears what an applied edit did: "Added flag guardian to 15 systems." */
  report(note: string): void;
}

/**
 * Adds flag `name` to each of `held` that lacks it (`on`), or takes it off each that has it, as one
 * edit; `false` where none would change, or while `sends` has another edit out. The line `sends`
 * hears names the flag as `words` do.
 */
export async function setFlagOn(
  held: readonly HeldFlags[],
  name: string,
  on: boolean,
  sends: FlagSends | null = null,
  words: FlagWords = { flag: name },
): Promise<boolean> {
  if (sends?.lock.sending) return false;
  const change = on ? "add" : "remove";
  const { have, lack } = flagHolders(held, name);
  const holders = on ? lack : have;
  const op = flagBatch(change, name, holders, sends?.where ?? null);
  if (op === null) return false;
  if (sends !== null) sends.lock.sending = true;
  try {
    const applied = await applyOp(op);
    if (applied) sends?.report(flagDone(change, words, holders));
    return applied;
  } finally {
    if (sends !== null) sends.lock.sending = false;
  }
}

/** Puts `systems` in the precursor `region`, or takes them out, through `sends` where given. */
export function setPrecursorRegion(
  systems: readonly SystemNode[],
  region: { key: string; name: string },
  on: boolean,
  sends: FlagSends | null = null,
): Promise<boolean> {
  return setFlagOn(systems.map(systemHeld), region.key, on, sends, { what: region.name });
}

/** Replaces the selection with every system that has flag `name`. */
export function selectSystemsWithFlag(name: string): Promise<void> {
  const ids = systemsWithFlag(useGalaxyStore.getState().systems.values(), name);
  return useEditorStore.getState().setSelection(ids, "replace");
}

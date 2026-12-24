import type { StoreApi } from "zustand";
import * as ipc from "../api/ipc";
import type { EditResult } from "../generated/EditResult";
import type { GalaxyDelta } from "../generated/GalaxyDelta";
import type { Op } from "../generated/Op";
import type { SearchHit } from "../generated/SearchHit";
import type { SystemNode } from "../generated/SystemNode";
import { t } from "../lib/i18n";
import {
  renumberedId,
  renumberedIds,
  renumberedLane,
  renumbering,
  type Renumbering,
} from "../lib/renumber";
import { useClassRollsStore } from "./classRollsStore";
import { useDetailsStore } from "./detailsStore";
import { editsSettled, enqueue } from "./editQueue";
import type { EditorState } from "./editorStore";
import { useEmpirePrecursorStore } from "./empirePrecursorStore";
import { useEntityStore } from "./entityStore";
import { useFileSessionStore } from "./fileSessionStore";
import { linked, useGalaxyStore } from "./galaxyStore";
import { useGameDataStore } from "./gameDataStore";
import { refHome, useInspectorStore } from "./inspectorStore";
import { useKnownProblemsStore } from "./knownProblemsStore";
import { useOpCheckStore } from "./opCheckStore";
import { latest } from "./reads";
import { useSceneStore } from "./sceneStore";
import { useScriptsStore } from "./scriptsStore";
import { symmetricOp, symmetricSeat } from "./symmetricEdits";
import { useWatchlistStore } from "./watchlistStore";

/**
 * Runs one edit command through the queue and applies its result, resolving to it; null when
 * the edit was refused, dropped or sent nothing. An edit that reads the session to build its op
 * reads it inside `edit`, after every edit queued before it; one that answers null sent nothing.
 */
export type RunEdit = (edit: () => Promise<EditResult | null>) => Promise<EditResult | null>;

/**
 * An op, or what builds it inside the queue once every edit queued before it has landed; a
 * builder that reads the galaxy or asks the session for its op must be one. A builder answering
 * null sends nothing, and one that throws shows its error and sends nothing.
 */
export type OpSource = Op | (() => Op | null | Promise<Op | null>);

/** How many restores have put another version in place of the open document. */
let restores = 0;

/** Drops the edits still waiting: a restored version takes the place of what they were asked on. */
export function dropWaitingEdits(): void {
  restores++;
}

/**
 * Runs `run` in the edit queue. Answers null without running it when a restore or an open
 * replaced the document it was asked on first, where an id may be another thing's, and says so.
 */
function inDocument<T>(run: () => Promise<T>): Promise<T | null> {
  const mine = restores;
  let left = false;
  const unsubscribe = useFileSessionStore.subscribe((state, before) => {
    left ||= before.status === "ready" && state.status !== "ready";
  });
  return enqueue(async () => {
    unsubscribe();
    if (!left && mine === restores) return run();
    useFileSessionStore.getState().setNotice(t("status.edit_dropped"));
    return null;
  });
}

async function built(source: OpSource): Promise<Op | null> {
  return typeof source === "function" ? source() : source;
}

type EditActions = Pick<
  EditorState,
  "applyOp" | "applySymmetric" | "setSeat" | "undo" | "redo" | "undoTo" | "redoTo"
>;

export interface EditPipeline {
  actions: EditActions;
  runEdit: RunEdit;
}

/**
 * Every edit's one way onto the stores: ops queue one at a time, their results land on the
 * galaxy, the session and the editor, and a run of them reclassifies once. `reselect` re-reads
 * a selection an edit left stale, without moving the dock.
 */
export function editPipeline(
  set: StoreApi<EditorState>["setState"],
  get: StoreApi<EditorState>["getState"],
  reselect: (ids: number[]) => Promise<void>,
): EditPipeline {
  function applyEdit(result: EditResult): void {
    useGalaxyStore.getState().applyDelta(result.delta);
    const { issues, dirty, title, meta } = result;
    const { meta: held, noteEdit } = useFileSessionStore.getState();
    const redated = meta !== null && meta.date !== held?.date;
    noteEdit({ issues, dirty, title, meta });
    set({ history: result.history });
    const touched = touchedSystems(result);
    useScriptsStore.getState().invalidate([...touched]);
    if (redated) useEntityStore.getState().invalidateAll();
    else useEntityStore.getState().noteEdit(result);
    useEmpirePrecursorStore.getState().noteEdit(result);
    const before = get().selection;
    const pairs = renumbering(result.delta);
    if (pairs.length > 0) followRenumbering(pairs);
    const { selection, selectedLane } = get();
    const kept = selection.filter((id) => systems().has(id));
    // Only a single selection re-reads anything; a lane or the galaxy follows galaxyStore's version.
    const stale =
      selection !== before ||
      kept.length !== selection.length ||
      (kept.length === 1 && (touched.has(kept[0]) || showsTouched(touched, result.details_stale)));
    useOpCheckStore.getState().staled(result.details_stale);
    if (result.details_stale.length > 0) {
      useDetailsStore.getState().invalidate(result.details_stale);
    }
    // An edit of what a scenario system's effect block places leaves its rolled bodies as they were.
    if (result.details_stale.length > 0 && result.keeps_bodies !== true) {
      useInspectorStore.getState().dropPages({ bodies: restaled(result.details_stale, pairs) });
      useClassRollsStore.getState().forget(result.details_stale);
      useInspectorStore.getState().dropClassPicks(result.details_stale);
    }
    if (stale) void reselect(kept);
    if (selectedLane && !linked(systems(), selectedLane.a, selectedLane.b))
      set({ selectedLane: null });
    const { selectedNebula } = get();
    if (selectedNebula !== null && selectedNebula >= useGalaxyStore.getState().nebulae.length) {
      set({ selectedNebula: null });
    }
    const { hover } = get();
    if (hover !== null && !systems().has(hover)) set({ hover: null });
  }

  /**
   * Moves every system id the stores hold as the edit renumbered them; a removed system goes, with
   * the pages on its planets. The hover goes too: the pointer is on what the map drew before.
   */
  function followRenumbering(pairs: Renumbering): void {
    // Before the selection moves, so the scene following the selection sees the new id as its own.
    useSceneStore.getState().renumber(pairs);
    const { selection, selectedLane, searchRings, heldRings, recentHits } = get();
    set({
      selection: renumberedIds(pairs, selection),
      hover: null,
      selectedLane: selectedLane && renumberedLane(pairs, selectedLane),
      searchRings: renumberedIds(pairs, searchRings),
      heldRings: renumberedIds(pairs, heldRings),
      recentHits: renumberedHits(pairs, recentHits),
    });
    for (const tracked of trackers)
      tracked.id = tracked.id === null ? null : renumberedId(pairs, tracked.id);
    useInspectorStore.getState().renumber(pairs);
    useInspectorStore.getState().dropClassPicks();
    useClassRollsStore.getState().clear();
    useWatchlistStore.getState().renumber(pairs);
  }

  const runEdit: RunEdit = async (edit) => {
    const result = await inDocument(async () => {
      try {
        const answer = await edit();
        if (answer !== null) applyEdit(answer);
        if (answer?.warning) useKnownProblemsStore.getState().tell(answer.warning);
        return answer;
      } catch (e) {
        if (ipc.isSgfError(e) && e.problem) useKnownProblemsStore.getState().tell(e.problem);
        else useFileSessionStore.getState().setError(ipc.errorMessage(e));
        return null;
      }
    });
    if (result?.reclassifies) await reclassify();
    return result;
  };

  /** Applies one history step, answering whether it re-classifies; a step with nothing left to do leaves the session alone. */
  async function stepEdit(step: () => Promise<EditResult | null>): Promise<boolean> {
    try {
      const result = await step();
      if (!result) return false;
      const held = new Set(systems().keys());
      applyEdit(result);
      // An undone removal or a redone add brings its system back selected.
      const back = addedNear(result.delta, held);
      if (back?.added) void reselect([back.id]);
      return result.reclassifies;
    } catch (e) {
      useFileSessionStore.getState().setError(ipc.errorMessage(e));
      return false;
    }
  }

  /**
   * Repeats `step` until `done`, or until a step is dropped or leaves the history unchanged; the
   * run re-classifies once.
   */
  async function stepHistory(
    step: () => Promise<EditResult | null>,
    done: () => boolean,
  ): Promise<void> {
    let reclassifies = false;
    while (!done()) {
      const before = get().history;
      const stepped = await inDocument(() => stepEdit(step));
      if (stepped) reclassifies = true;
      if (stepped === null || get().history === before) break;
    }
    if (reclassifies) await reclassify();
  }

  const actions: EditActions = {
    async applyOp(source) {
      const result = await runEdit(async () => {
        const op = await built(source);
        return op === null ? null : ipc.applyOp(op);
      });
      return result !== null;
    },

    applySymmetric(source) {
      return get().applyOp(async () => {
        const op = await built(source);
        return op && symmetricOp(op);
      });
    },

    setSeat(id, seat) {
      return get().applyOp(() => {
        const system = systems().get(id);
        return (system && symmetricSeat(system, seat)) ?? null;
      });
    },

    async undo() {
      if (await inDocument(() => stepEdit(ipc.undo))) await reclassify();
    },

    async redo() {
      if (await inDocument(() => stepEdit(ipc.redo))) await reclassify();
    },

    async undoTo(seq) {
      await stepHistory(ipc.undo, () => get().history.undo.length <= seq);
    },

    async redoTo(seq) {
      await stepHistory(ipc.redo, () => get().history.undo.length >= seq);
    },
  };

  return {
    actions,
    runEdit,
  };
}

/** A system id held across queued edits: the renumberings that land before it runs move it. */
export interface TrackedSystem {
  /** The id the system has now; null once an edit removed it. */
  id: number | null;
}

const trackers = new Set<TrackedSystem>();

/** Follows `id` through every edit until `run` settles, handing `run` the id it has by then. */
export function withTrackedSystem<T>(
  id: number,
  run: (tracked: TrackedSystem) => Promise<T>,
): Promise<T> {
  return withTrackedSystems([id], ([tracked]) => run(tracked));
}

/** As `withTrackedSystem`, for each of `ids`. */
export async function withTrackedSystems<T>(
  ids: readonly number[],
  run: (tracked: TrackedSystem[]) => Promise<T>,
): Promise<T> {
  const tracked = ids.map((id): TrackedSystem => ({ id }));
  for (const t of tracked) trackers.add(t);
  try {
    return await run(tracked);
  } finally {
    for (const t of tracked) trackers.delete(t);
  }
}

/**
 * The stale systems whose own record changed: the core stales both ids of every system an edit
 * renumbered, which moves its pages rather than changing them.
 */
function restaled(stale: readonly number[], pairs: Renumbering): number[] {
  const moved = new Set(
    pairs.flatMap(([before, after]) => (after === null ? [] : [before, after])),
  );
  return stale.filter((id) => !moved.has(id));
}

/** Hits as the edit left them: one on a removed system, or in one, goes. */
function renumberedHits(pairs: Renumbering, hits: SearchHit[]): SearchHit[] {
  let moved = false;
  const next: SearchHit[] = [];
  for (const hit of hits) {
    const id = hit.kind === "system" ? renumberedId(pairs, hit.id) : hit.id;
    const system = hit.system_id === null ? null : renumberedId(pairs, hit.system_id);
    if (id === null || (hit.system_id !== null && system === null)) {
      moved = true;
      continue;
    }
    if (id === hit.id && system === hit.system_id) {
      next.push(hit);
      continue;
    }
    moved = true;
    next.push({ ...hit, id, system_id: system });
  }
  return moved ? next : hits;
}

/**
 * Of the systems `delta` brings that the galaxy did not hold before the edit (`held`, the ids it
 * held then), the one nearest `point`, or the first without one; null when the edit added none.
 */
export function addedNear(
  delta: GalaxyDelta,
  held: ReadonlySet<number>,
  point?: { x: number; y: number },
): SystemNode | null {
  const pairs = delta.renumbered ?? [];
  const before = new Set<number>();
  for (const id of held) {
    const after = renumberedId(pairs, id);
    if (after !== null) before.add(after);
  }
  const fresh = delta.systems.filter((s) => !before.has(s.id));
  return point === undefined ? (fresh[0] ?? null) : nearestSystem(point, fresh);
}

/** Runs `edit` as `runEdit` does, and the system it added nearest (x, y), or null for none. */
export async function runAdd(
  runEdit: RunEdit,
  x: number,
  y: number,
  edit: () => Promise<EditResult | null>,
): Promise<{ result: EditResult; added: SystemNode | null } | null> {
  let held: ReadonlySet<number> = new Set();
  const result = await runEdit(() => {
    held = new Set(systems().keys());
    return edit();
  });
  return result && { result, added: addedNear(result.delta, held, { x, y }) };
}

/**
 * Runs the edit `call` asks the core for through `runEdit`, and answers what the core answered
 * with it, edit included; null when the call answered null or the edit was refused.
 */
export async function runAnswered<T extends { edit: EditResult }>(
  runEdit: RunEdit,
  call: () => Promise<T | null>,
): Promise<T | null> {
  let answer: T | null = null;
  const result = await runEdit(async () => {
    answer = await call();
    return answer?.edit ?? null;
  });
  return result === null ? null : answer;
}

export function systems() {
  return useGalaxyStore.getState().systems;
}

/** Reports `refusal` and resolves false, or runs `apply` when there is none. */
export function refuseOr(refusal: string | null, apply: () => Promise<boolean>): Promise<boolean> {
  if (refusal === null) return apply();
  useFileSessionStore.getState().setError(refusal);
  return Promise.resolve(false);
}

/** The system nearest a world point, wherever it is; null for a galaxy with none. */
export function nearestSystem(
  point: { x: number; y: number },
  among: Iterable<SystemNode> = systems().values(),
): SystemNode | null {
  let best: SystemNode | null = null;
  let bestD2 = Infinity;
  for (const s of among) {
    const d2 = (s.x - point.x) ** 2 + (s.y - point.y) ** 2;
    if (d2 < bestD2) {
      bestD2 = d2;
      best = s;
    }
  }
  return best;
}

/** The reclassification that still counts; a later edit's takes it over. */
const reclassification = latest();

/** Leaves a reclassification still waiting to the document that asked for it, which is gone. */
export function forgetReclassify(): void {
  reclassification.next();
}

/** What an initializer change moves: how a system is classified, and who its scripts give it to. */
async function reclassify(): Promise<void> {
  const mine = reclassification.next();
  // It reads the whole galaxy, so it waits outside the queue and a run of edits reclassifies once.
  await editsSettled();
  const alive = () => reclassification.is(mine);
  if (!alive()) return;
  const data = useGameDataStore.getState();
  await data.refreshSpecial(alive);
  if (!alive()) return;
  await data.refreshScenarioOwners(alive);
}

/** What an edit touched: the systems it re-projected and the details it staled. */
function touchedSystems(result: EditResult): Set<number> {
  const touched = new Set<number>(result.details_stale);
  for (const node of result.delta.systems) touched.add(node.id);
  return touched;
}

/** True when what the inspector is looking at lives in a system the edit touched. */
function showsTouched(touched: Set<number>, detailsStale: number[]): boolean {
  const { stack } = useInspectorStore.getState();
  const home = refHome(stack[stack.length - 1].ref);
  if (home === null) return false;
  if ("systems" in home) return home.systems.some((id) => touched.has(id));
  const owner = owningSystem(home.listedIn, home.id);
  return owner === null ? detailsStale.length > 0 : detailsStale.includes(owner);
}

/** The system whose cached details list `id` under `listedIn`, or null while they are not cached. */
function owningSystem(listedIn: "fleets_present" | "megastructures", id: number): number | null {
  for (const details of useDetailsStore.getState().details.values()) {
    if (details[listedIn].some((m) => m.id === id)) return details.id;
  }
  return null;
}

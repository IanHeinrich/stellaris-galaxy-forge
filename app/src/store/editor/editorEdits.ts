import * as ipc from "../../api/ipc";
import type { EditResult } from "../../generated/EditResult";
import type { GalaxyDelta } from "../../generated/GalaxyDelta";
import type { Op } from "../../generated/Op";
import type { SearchHit } from "../../generated/SearchHit";
import type { SpawnScript } from "../../generated/SpawnScript";
import type { SystemNode } from "../../generated/SystemNode";
import { t } from "../../lib/i18n/index";
import {
  renumberedId,
  renumberedIds,
  renumberedLane,
  renumbering,
  type Renumbering,
} from "../../lib/renumber";
import type { GalaxyLayerId } from "../../lib/visual/layerIds";
import { useDetailsStore } from "../detailsStore";
import { editsSettled, enqueue } from "./editQueue";
import { askedAt, noteLanding } from "./landing";
import { selectSystems, useEditorStore } from "../editorStore";
import { useEmpirePrecursorStore } from "../empires/empirePrecursorStore";
import { useFileSessionStore } from "../fileSessionStore";
import { linked, useGalaxyStore } from "../galaxyStore";
import { useGameDataStore } from "../gameDataStore";
import { refHome, useInspectorStore } from "../inspectorStore";
import { issuesDocument } from "../issuesStore";
import { useKnownProblemsStore } from "../file/knownProblemsStore";
import { useMapChromeStore } from "../mapChromeStore";
import { useOpCheckStore } from "../app/opCheckStore";
import { latest } from "../reads";
import { shownPlace } from "../pages/pagePlace";
import { usePageStore } from "../pages/pageStore";
import { useSceneStore } from "../sceneStore";
import { symmetricOp, symmetricSeat, systemsOf, unmatchedPlaces } from "./symmetricEdits";
import { useWatchlistStore } from "../galaxy/watchlistStore";
import { listing } from "../../lib/details/listing";

/**
 * An op, or what builds it inside the queue once every edit queued before it has landed; a
 * builder that reads the galaxy or asks the session for its op must be one. A builder answering
 * null sends nothing, and one that throws shows its error and sends nothing.
 */
export type OpSource = Op | (() => Op | null | Promise<Op | null>);

/** What an edit leaves selected: a system or a nebula alone, or no longer the lane or nebula it took. */
export type Selected =
  { system: number } | { nebula: number } | { gone: "selectedLane" | "selectedNebula" };

/** What goes with an edit: why it can't be sent, and what shows once it has landed. */
export interface EditShown {
  /** Why the edit is refused before anything is sent; null when nothing stands in its way. */
  refusal?: string | null;
  /** The map layer that shows what the edit made, turned on once it lands. */
  layer?: GalaxyLayerId;
  /**
   * What the landed edit leaves selected, from its result and the systems `held` when it ran.
   * Null, as without one, keeps the selection.
   */
  select?(result: EditResult, held: ReadonlySet<number>): Selected | null;
}

/** Each restore puts another version in place of the open document. */
const restores = latest();

/** Drops the edits still waiting: a restored version takes the place of what they were asked on. */
export function dropWaitingEdits(): void {
  restores.next();
}

/**
 * Runs `run` in the edit queue. Answers null without running it when a restore or an open
 * replaced the document it was asked on first, where an id may be another thing's, and says so.
 */
function inDocument<T>(run: () => Promise<T>): Promise<T | null> {
  const mine = restores.current();
  const from = shownPlace();
  let left = useFileSessionStore.getState().status === "loading";
  const unsubscribe = useFileSessionStore.subscribe((state, before) => {
    left ||= before.status === "ready" && state.status !== "ready";
  });
  return enqueue(async () => {
    unsubscribe();
    if (!left && restores.is(mine)) return askedAt(from, run);
    useFileSessionStore.getState().setNotice(t("status.edit_dropped"));
    return null;
  });
}

async function built(source: OpSource): Promise<Op | null> {
  return typeof source === "function" ? source() : source;
}

/** Lands an applied edit or history step on every store that holds what it changed. */
function applyEdit(result: EditResult): void {
  noteLanding(result);
  useGalaxyStore.getState().applyDelta(result.delta);
  const { issues, dirty, title, meta } = result;
  const { meta: held, noteEdit } = useFileSessionStore.getState();
  const redated = meta !== null && meta.date !== held?.date;
  noteEdit({ issues, dirty, title, meta });
  useEditorStore.setState({ history: result.history });
  const touched = touchedSystems(result);
  useEmpirePrecursorStore.getState().noteEdit(result);
  const before = useEditorStore.getState().selection;
  const pairs = renumbering(result.delta);
  if (pairs.length > 0) followRenumbering(pairs);
  // After the pages follow the renumbering, so what is read again is asked for by the new ids.
  usePageStore.getState().noteEdit(result, redated);
  const { selection, selectedLane } = useEditorStore.getState();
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
    useInspectorStore.getState().dropClassPicks(result.details_stale);
  }
  if (stale) void selectSystems(kept, false);
  if (selectedLane && !linked(systems(), selectedLane.a, selectedLane.b))
    useEditorStore.setState({ selectedLane: null });
  const { selectedNebula } = useEditorStore.getState();
  if (selectedNebula !== null && selectedNebula >= useGalaxyStore.getState().nebulae.length) {
    useEditorStore.setState({ selectedNebula: null });
  }
  const { hover } = useEditorStore.getState();
  if (hover !== null && !systems().has(hover)) useEditorStore.setState({ hover: null });
}

/**
 * Moves every system id the stores hold as the edit renumbered them; a removed system goes, with
 * the pages on its planets. The hover goes too: the pointer is on what the map drew before.
 */
function followRenumbering(pairs: Renumbering): void {
  // Before the selection moves, so the scene following the selection sees the new id as its own.
  useSceneStore.getState().renumber(pairs);
  const { selection, selectedLane, searchRings, heldRings, recentHits } = useEditorStore.getState();
  useEditorStore.setState({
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
  useWatchlistStore.getState().renumber(pairs);
}

/**
 * The one way an edit is sent: `edit` runs in the queue, its result lands on the galaxy, the
 * session and the editor, and `shown` follows. Resolves to the result, or null when the edit was
 * refused, with the reason in the status bar, was dropped or sent nothing. An edit that reads the
 * session to build its op reads it inside `edit`, after every edit queued before it; one that
 * answers null sent nothing.
 */
export async function runEdit(
  edit: () => Promise<EditResult | null>,
  shown: EditShown = {},
): Promise<EditResult | null> {
  if (refused(shown.refusal ?? null)) return null;
  let held: ReadonlySet<number> = new Set();
  const result = await inDocument(async () => {
    if (shown.select) held = new Set(systems().keys());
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
  if (result === null) return null;
  if (result.reclassifies) await reclassify();
  if (shown.layer) useMapChromeStore.getState().setLayerQuietly(shown.layer, true);
  await select(shown.select?.(result, held) ?? null);
  return result;
}

async function select(selected: Selected | null): Promise<void> {
  if (selected === null) return;
  if ("system" in selected) await useEditorStore.getState().select(selected.system);
  else if ("nebula" in selected) useEditorStore.getState().selectNebula(selected.nebula);
  else useEditorStore.setState({ [selected.gone]: null });
}

/** Sends the op `source` is or builds, as `runEdit` does, and answers its result. */
export function runOp(source: OpSource, shown?: EditShown): Promise<EditResult | null> {
  return runEdit(async () => {
    const op = await built(source);
    return op === null ? null : ipc.applyOp(op);
  }, shown);
}

/**
 * Resolves true when the edit applied; a refused op sets the session error and resolves false,
 * and so does a builder that sends nothing. A reclassification a later edit takes over may
 * still be settling when it resolves.
 */
export async function applyOp(source: OpSource, shown?: EditShown): Promise<boolean> {
  return (await runOp(source, shown)) !== null;
}

/** Says at how many of the global symmetry's places an edit that landed found no system; nothing for none. */
export function noteUnmatched(places: number): void {
  if (places > 0) {
    useFileSessionStore.getState().setNotice(t("status.symmetry.unmatched", { n: places }));
  }
}

/**
 * Applies `source`, an edit already repeated under the global symmetry, and says at how many
 * places there was no system to repeat it on.
 */
export async function applyWidened(source: OpSource, shown?: EditShown): Promise<boolean> {
  let unmatched = 0;
  const applied = await applyOp(async () => {
    const op = await built(source);
    unmatched = op === null ? 0 : unmatchedPlaces(systemsOf(op));
    return op;
  }, shown);
  if (applied) noteUnmatched(unmatched);
  return applied;
}

/** Applies `source` and, under the global symmetry, the same edit to every counterpart, as one edit. */
export function applySymmetric(source: OpSource, shown?: EditShown): Promise<boolean> {
  return applyWidened(async () => {
    const op = await built(source);
    return op && symmetricOp(op);
  }, shown);
}

/**
 * Sets the seat `seat` makes of system `id` and, under the global symmetry, the one it makes of
 * each counterpart, as one edit. `seat` leaves a system it returns undefined for as it is, and
 * a seat reserved for one empire goes on `id` alone.
 */
export function setSeat(
  id: number,
  seat: (system: SystemNode) => SpawnScript | null | undefined,
): Promise<boolean> {
  return applyWidened(() => {
    const system = systems().get(id);
    return (system && symmetricSeat(system, seat)) ?? null;
  });
}

/** Applies one history step, answering whether it re-classifies; a step with nothing left to do leaves the session alone. */
async function stepEdit(step: () => Promise<EditResult | null>): Promise<boolean> {
  try {
    const result = await step();
    if (!result) return false;
    const held = new Set(systems().keys());
    applyEdit(result);
    // An undone removal or a redone add brings its system back selected.
    const back = addedNear(result.delta, held);
    if (back?.added) void selectSystems([back.id], false);
    return result.reclassifies;
  } catch (e) {
    useFileSessionStore.getState().setError(ipc.errorMessage(e));
    return false;
  }
}

/**
 * Repeats `step` in one turn of the queue until `done`, or until a step leaves the history
 * unchanged; the run re-classifies once.
 */
async function stepHistory(
  step: () => Promise<EditResult | null>,
  done: () => boolean,
): Promise<void> {
  const reclassifies = await inDocument(async () => {
    let any = false;
    while (!done()) {
      const before = useEditorStore.getState().history;
      if (await stepEdit(step)) any = true;
      if (useEditorStore.getState().history === before) break;
    }
    return any;
  });
  if (reclassifies) await reclassify();
}

/** Takes the last applied step back. */
export async function undoStep(): Promise<void> {
  if (await inDocument(() => stepEdit(ipc.undo))) await reclassify();
}

/** Applies the last undone step again. */
export async function redoStep(): Promise<void> {
  if (await inDocument(() => stepEdit(ipc.redo))) await reclassify();
}

/** Undoes until the entry with `seq` is the last applied one. */
export function undoStepsTo(seq: number): Promise<void> {
  return stepHistory(ipc.undo, () => useEditorStore.getState().history.undo.length <= seq);
}

/** Redoes until the entry with `seq` is the last applied one. */
export function redoStepsTo(seq: number): Promise<void> {
  return stepHistory(ipc.redo, () => useEditorStore.getState().history.undo.length >= seq);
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
 * What the edits on their way leave of `ids`, by the ids they have then; null when the document
 * they are of was closed, replaced or read again first.
 */
export async function settledSystems(ids: readonly number[]): Promise<number[] | null> {
  const opened = issuesDocument();
  return withTrackedSystems(ids, async (tracked) => {
    await editsSettled();
    return opened === issuesDocument() ? tracked.flatMap((t) => t.id ?? []) : null;
  });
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

/** Selects the system an edit added nearest (x, y), when it added one. */
export function selectAdded(x: number, y: number): NonNullable<EditShown["select"]> {
  return ({ delta }, held) => {
    const added = addedNear(delta, held, { x, y });
    return added && { system: added.id };
  };
}

/**
 * Runs the edit `call` asks the core for through `runEdit`, and answers what the core answered
 * with it, edit included; null when the call answered null or the edit was refused.
 */
export async function runAnswered<T extends { edit: EditResult }>(
  call: () => Promise<T | null>,
  shown?: EditShown,
): Promise<T | null> {
  let answer: T | null = null;
  const result = await runEdit(async () => {
    answer = await call();
    return answer?.edit ?? null;
  }, shown);
  return result === null ? null : answer;
}

export function systems() {
  return useGalaxyStore.getState().systems;
}

/** Whether there is a `refusal`, which it shows in the status bar. */
export function refused(refusal: string | null): boolean {
  if (refusal !== null) useFileSessionStore.getState().setError(refusal);
  return refusal !== null;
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
  await data.refreshSpecial();
  if (!alive()) return;
  await data.refreshScenarioOwners();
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
  const { details } = useDetailsStore.getState();
  const owner = listing(details, home.listedIn, home.id)?.system ?? null;
  return owner === null ? detailsStale.length > 0 : detailsStale.includes(owner);
}

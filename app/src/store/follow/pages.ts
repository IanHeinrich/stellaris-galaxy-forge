/** The inspector's pages, which follow what they show as edits move it or take it away. */
import { documentCapabilities } from "../../lib/capabilities";
import { fleetPlace } from "../../lib/details/fleets";
import { listing } from "../../lib/details/listing";
import { t } from "../../lib/i18n";
import {
  placedObjectRows,
  placedRuinRows,
  renumberedPlaced,
} from "../../lib/megastructures/placedRows";
import { useDetailsStore } from "../detailsStore";
import { useEditorStore } from "../editorStore";
import { useFileSessionStore } from "../fileSessionStore";
import { useGalaxyStore } from "../galaxyStore";
import { entityAddr, pageRead, refHome, useInspectorStore, type Entry } from "../inspectorStore";
import { sceneSystem, useSceneStore, type BodySelection } from "../sceneStore";
import {
  freshAnswer,
  heldPage,
  lastAnswer,
  pageKeyOf,
  pagesOf,
  requestPage,
  usePageStore,
  type HeldPage,
  type PageAsk,
} from "../pages/pageStore";

/** What the inspector's stack does to follow the body selection. */
export type SummaryStep =
  { kind: "open"; entry: Entry } | { kind: "pop" } | { kind: "clear" } | null;

/**
 * The step that keeps the summary above the shown system's page while two or more of its bodies
 * are selected, and takes it away once fewer are. Leaving the summary by its crumbs, with the
 * selection as it was `before`, clears the selection, since the summary would only come back.
 */
export function summaryStep(
  selection: BodySelection | null,
  shown: number | null,
  stack: readonly Entry[],
  before: { selection: BodySelection | null; stack: readonly Entry[] },
): SummaryStep {
  const root = stack[0].ref;
  const page = stack.length > 1 ? stack[1] : null;
  const summary = page !== null && page.ref.kind === "bodies";
  const wanted =
    selection !== null &&
    selection.ids.length > 1 &&
    selection.system === shown &&
    root.kind === "system" &&
    root.id === shown;
  if (!wanted) return summary ? { kind: "pop" } : null;
  const left =
    selection === before.selection && stack.length === 1 && before.stack[1]?.ref.kind === "bodies";
  if (left) return { kind: "clear" };
  const label = t("inspector.crumbs.n_selected", { n: selection.ids.length });
  if (summary && page.label === label) return null;
  return { kind: "open", entry: { ref: { kind: "bodies", system: selection.system }, label } };
}

// The summary of two or more selected bodies follows the selection, as `summaryStep` says.
export function followBodySelectionPage(): void {
  let seen = {
    selection: useSceneStore.getState().bodySelection,
    shown: sceneSystem(),
    stack: useInspectorStore.getState().stack,
  };
  const follow = () => {
    const now = {
      selection: useSceneStore.getState().bodySelection,
      shown: sceneSystem(),
      stack: useInspectorStore.getState().stack,
    };
    if (now.selection === seen.selection && now.shown === seen.shown && now.stack === seen.stack) {
      return;
    }
    const step = summaryStep(now.selection, now.shown, now.stack, seen);
    seen = now;
    if (step === null) return;
    if (step.kind === "open") useInspectorStore.getState().openFromMap(step.entry);
    else if (step.kind === "pop") useInspectorStore.getState().popTo(0);
    else useSceneStore.getState().clearBodies();
  };
  useSceneStore.subscribe(follow);
  useInspectorStore.subscribe(follow);
}

// A save body's page says which system its planet is in. A move, or the undo or redo of one,
// stales the page; `followReadPages` reads it again, and every inspector page on the planet follows that system.
export function followBodyPages(): void {
  usePageStore.subscribe((state, previous) => {
    if (state.held === previous.held) return;
    for (const { id, system } of pagesOn("body")) {
      const now = freshAnswer(state.held, "planet", id)?.system ?? null;
      if (now !== null && now !== system) useInspectorStore.getState().moveBodies([id], now);
    }
  });
}

// An undo or redo can take a fleet to another system while its page stands over the one it leaves.
// The map goes there with it, as it does for the move itself, and the page and those over it stay up.
// A page not read since it opened, as after the move, stands over the system its fleet was in: every
// way to open one there is from that system.
export function followFleetPages(): void {
  usePageStore.subscribe((state, previous) => {
    if (state.held === previous.held) return;
    const [root, page] = useInspectorStore.getState().stack;
    if (root.ref.kind !== "system" || page?.ref.kind !== "fleet") return;
    const ask = { addr: { kind: "fleet" as const, id: page.ref.id }, path: [] };
    const before = lastAnswer(previous.held, "view", ask);
    const now = freshAnswer(state.held, "view", ask);
    if (now === undefined || before === now) return;
    const stood = before === undefined ? root.ref.id : fleetPlace(before)?.link?.id;
    const to = fleetPlace(now)?.link?.id;
    if (to !== undefined && to !== root.ref.id && stood === root.ref.id) moveMapTo(to);
  });
}

/** Shows `system` on the map, or in the system view where one is open, under the pages that are up. */
function moveMapTo(system: number): void {
  const label = useGalaxyStore.getState().systemName(system);
  useInspectorStore.getState().moveRoot({ ref: { kind: "system", id: system }, label });
  if (sceneSystem() === null) void useEditorStore.getState().jumpTo(system);
  else useSceneStore.getState().enterSystem(system);
}

// An edit, undo or redo can move a leader to another empire or take them out of the save, and
// another document may not hold them. Once a fresh read of their empire's leaders comes without
// them, a page on one follows them to the empire that has them, or closes when none does. The
// crumbs name leaders whose page is not drawn, so a stale list is read again for any in the stack.
export function followLeaderPages(): void {
  usePageStore.subscribe((state, previous) => {
    if (state.held === previous.held) return;
    const leaders = pagesOn("leader").filter((ref) => {
      const list = heldPage(state.held, "leaders", ref.country);
      if (list?.at.kind === "stale") state.request("leaders", ref.country);
      if (list === undefined || !settled(list)) return false;
      if (list.at.kind === "fresh" && lists(list, ref.id)) return false;
      const country = empireOfLeader(ref.id);
      if (typeof country === "number") useInspectorStore.getState().moveLeader(ref.id, country);
      return country === null;
    });
    closePages(leaders);
  });
}

/** Whether `page` says how the document stands: an answer to date, or that it holds no such thing. */
function settled({ at }: HeldPage): boolean {
  return at.kind === "fresh" || (at.kind === "refused" && at.gone);
}

/** Whether leader `id` is among the last read `leaders`. */
function lists({ answer }: HeldPage<"leaders">, id: number): boolean {
  return answer?.value.some((leader) => leader.id === id) === true;
}

/**
 * The country whose leaders, as last read, have leader `id`: null for none, and undefined while a
 * stale list is read again.
 */
function empireOfLeader(id: number): number | null | undefined {
  const { held, request } = usePageStore.getState();
  const leaders = pagesOf(held, "leaders");
  const found = leaders.find((list) => list.at.kind === "fresh" && lists(list, id));
  if (found !== undefined) return found.ask;
  const unread = leaders.filter(({ at }) => at.kind === "stale" || at.kind === "reading");
  for (const { ask } of unread) request("leaders", ask);
  return unread.length > 0 ? undefined : null;
}

/** What the tabs of a page on `ref` read, the read it stands on first; none where no read closes it. */
function readsOf(ref: Entry["ref"]): PageAsk[] {
  const from = pageRead(ref);
  if (from === null) return [];
  const addr = entityAddr(ref);
  if (addr === null) return [from.page];
  return [from.page, { kind: "view", ask: { addr, path: [] } }, { kind: "source", ask: addr }];
}

// An edit, undo or redo can take what a page shows out of the save, so a page whose entity has been
// read while it was up closes once a fresh read finds none. One whose first read since it opened
// finds none stays, to say so, and so does one that couldn't be read for another reason. As with
// leaders, one under the page on top is read again too, but for a species.
export function followReadPages(): void {
  /** What each page in the stack stands on, by key, and which of those were answered while it was up. */
  let up = new Set<string>();
  let read = new Set<string>();
  useInspectorStore.subscribe(({ stack }, previous) => {
    if (stack === previous.stack) return;
    const { held, forgetStale } = usePageStore.getState();
    const pages = new Map(
      stack.flatMap(({ ref }) => {
        const asks = readsOf(ref);
        return asks.length === 0 ? [] : [[pageKeyOf(asks[0]), asks] as const];
      }),
    );
    const opened = [...pages].filter(([key]) => !up.has(key));
    const fresh = opened.map(([key]) => key).filter((key) => held.get(key)?.at.kind === "fresh");
    up = new Set(pages.keys());
    read = new Set([...[...read].filter((key) => up.has(key)), ...fresh]);
    forgetStale(opened.flatMap(([, asks]) => asks));
  });
  usePageStore.subscribe((state, previous) => {
    if (state.held === previous.held) return;
    const known = useInspectorStore.getState().stack.flatMap(({ ref }) => {
      const from = pageRead(ref);
      if (from === null) return [];
      const key = pageKeyOf(from.page);
      return read.has(key) || state.held.get(key)?.answer != null ? [{ ref, key, ...from }] : [];
    });
    read = new Set(known.map(({ key }) => key));
    const gone = known.filter(({ key }) => {
      const at = state.held.get(key)?.at;
      return at?.kind === "refused" && at.gone;
    });
    closePages(gone.map(({ ref }) => ref));
    if (useFileSessionStore.getState().status !== "ready") return;
    for (const { page, covered } of known) if (covered) requestPage(page);
  });
}

/**
 * The systems whose details say what `ref`'s page shows: for something keyed by its own id, the one
 * last read that lists it.
 */
function detailsBehind(ref: Entry["ref"]): readonly number[] {
  const home = refHome(ref);
  if (home === null) return [];
  if ("systems" in home) return home.systems;
  const listed = listing(useDetailsStore.getState().details, home.listedIn, home.id);
  return listed === null ? [] : [listed.system];
}

// An edit, undo, redo or change of the game data stales details, which stay shown until they are
// asked for again. The pages in the stack and the crumbs over them take names and types from
// details, so those of each are asked for whether or not its own page is drawn.
export function followStaleDetails(): void {
  const renew = () => {
    const { stale, request } = useDetailsStore.getState();
    if (stale.size === 0) return;
    const behind = useInspectorStore.getState().stack.flatMap(({ ref }) => detailsBehind(ref));
    request(behind.filter((system) => stale.has(system)));
  };
  useDetailsStore.subscribe((state, previous) => {
    if (state.stale !== previous.stale) renew();
  });
  useInspectorStore.subscribe((state, previous) => {
    if (state.stack !== previous.stack) renew();
  });
}

// A wormhole's page and a scenario body's are drawn from their system's details, so each closes
// once a fresh read of them no longer lists it: after the undo of an added pair, or a change of the
// game data that gives the system other bodies, or none.
export function followListedPages(): void {
  useDetailsStore.subscribe((state, previous) => {
    if (state.details === previous.details) return;
    const gone = (list: "wormholes" | "planets") => (ref: { system: number; id: number }) => {
      const listed = ({ details, missing }: typeof state) =>
        missing.has(ref.system)
          ? false
          : details.get(ref.system)?.[list].some(({ id }) => id === ref.id);
      return listed(previous) === true && listed(state) === false;
    };
    // A save's planet can have moved, and its own read says when it is gone.
    const rolled = documentCapabilities(useFileSessionStore.getState()).rolled_layout;
    closePages([
      ...pagesOn("wormhole").filter(gone("wormholes")),
      ...(rolled ? pagesOn("body").filter(gone("planets")) : []),
    ]);
  });
}

// The galaxy says which countries an edit, undo or redo took out of the save, so their pages close.
export function followCountryPages(): void {
  useGalaxyStore.subscribe((state, previous) => {
    const removed = state.lastDelta?.removed_countries;
    if (state.lastDelta === previous.lastDelta || removed === undefined) return;
    closePages(pagesOn("country").filter(({ id }) => removed.includes(id)));
  });
}

// A scenario's ruins and ambient objects are addressed by their place in their system's block, so an
// edit that adds or takes one out, undo and redo included, can leave an open page on another row.
export function followPlacedRows(): void {
  useDetailsStore.subscribe((state, previous) => {
    if (state.details === previous.details) return;
    const megastructures: number[] = [];
    const ambientObjects: number[] = [];
    for (const [id, before] of previous.details) {
      const after = state.details.get(id);
      if (after === undefined || after === before) continue;
      megastructures.push(...renumberedPlaced(placedRuinRows(before), placedRuinRows(after)));
      ambientObjects.push(...renumberedPlaced(placedObjectRows(before), placedObjectRows(after)));
    }
    if (megastructures.length > 0 || ambientObjects.length > 0) {
      useInspectorStore.getState().dropPages({ megastructures, ambientObjects });
    }
  });
}

/** The page of each entity of `kind` in the inspector's stack. */
function pagesOn<K extends Entry["ref"]["kind"]>(kind: K): Extract<Entry["ref"], { kind: K }>[] {
  type Ref = Extract<Entry["ref"], { kind: K }>;
  const refs = useInspectorStore.getState().stack.map((entry) => entry.ref);
  return refs.filter((ref): ref is Ref => ref.kind === kind);
}

/** Closes the pages on `refs`. */
function closePages(refs: readonly Entry["ref"][]): void {
  if (refs.length > 0) useInspectorStore.getState().closePages(refs);
}

/**
 * The precursors each human empire of the open save holds, read once per edit to an empire, the
 * planets a precursor's start can go on, read once per edit, and the edits that give one and
 * take one back. Every place that leads to the empire page's Precursors block opens it through
 * `openBlock`.
 */
import { useEffect } from "react";
import { create } from "zustand";
import * as ipc from "../../api/ipc";
import type { EditResult } from "../../generated/EditResult";
import type { EmpirePrecursors } from "../../generated/EmpirePrecursors";
import type { PlanetsRead } from "../../lib/empires/empirePrecursors";
import { failed, ready, WAITING } from "../../lib/read";
import { applyOp } from "../editor/editorEdits";
import { useGameDataStore, useLoadedNow } from "../gameDataStore";
import { useInspectorStore } from "../inspectorStore";
import { keyedReads } from "../reads";

/** The one read this store holds. */
const EMPIRES = "empires";

/** A request to show an empire's Precursors block, with a precursor waiting on one confirm click. */
export interface PrecursorFocus {
  country: number;
  /**
   * The precursor a link chose, or one the Add precursor picker chose that needs a planet, which
   * the block gives only once the player confirms it.
   */
  chosen: string | null;
  /** The system the link was in, whose planets the Planet row starts on; null for none. */
  system: number | null;
  /** The planet the player picked for `chosen`; null until one is picked. */
  body: number | null;
  /** Whether the block has yet to open and scroll into view for a link, which it does once. */
  arriving: boolean;
}

/** A change sent and not yet read back, which the block shows in place of the stale read. */
export interface PrecursorGiving {
  country: number;
  precursor: string;
  /** Whether `precursor` was given or taken back. */
  change: "add" | "remove";
}

/** One planets read: a country and a precursor. */
interface PlanetsAsk {
  country: number;
  precursor: string;
}

/** The key a planets read is held under. */
export function planetsKey(country: number, precursor: string): string {
  return `${country}/${precursor}`;
}

export interface EmpirePrecursorState {
  /** What the save's human empires hold; null until read. */
  read: EmpirePrecursors | null;
  /** Why the last read failed; null once one lands. */
  unread: string | null;
  /** Whether an edit to an empire has made `read` stale; it is kept until the fresh read lands. */
  stale: boolean;
  focus: PrecursorFocus | null;
  giving: PrecursorGiving | null;
  /** The planets each precursor's start can go on, by `planetsKey`, nearest the empire's capital first. */
  planets: ReadonlyMap<string, PlanetsRead>;
  /** Reads what the human empires hold, unless a fresh read or one in flight answers already. */
  request(): void;
  /** Reads the planets precursor `precursor` can go on for country `country`, unless read. */
  requestPlanets(country: number, precursor: string): void;
  /** Reads the planets again after a failed read. */
  retryPlanets(country: number, precursor: string): void;
  /**
   * Marks the read stale when an applied edit, undo or redo touched an empire, and forgets the
   * planets after any edit.
   */
  noteEdit(result: EditResult): void;
  /** Drops what the game data answered, as a reload of it does, so the reads run again. */
  dropReads(): void;
  /**
   * Opens country `country`'s page at its Precursors block, from outside the inspector; with
   * `chosen`, that precursor waits in the block for one confirm click, its planet first sought
   * in system `system`.
   */
  openBlock(country: number, label: string, chosen?: string | null, system?: number | null): void;
  /** Holds precursor `precursor`, chosen in country `country`'s block, until a planet is confirmed. */
  wait(country: number, precursor: string): void;
  /** Notes that the block has opened and scrolled into view for the link. */
  arrive(): void;
  /** Picks planet `body` for the precursor waiting. */
  pickPlanet(body: number): void;
  /** Forgets the request once the block has shown it, or the player has answered it. */
  settle(): void;
  clear(): void;
}

const reads = keyedReads(async () => ipc.getEmpirePrecursors(), {
  scope: () => useGameDataStore.getState().version,
  batch: 1,
  answered: (_, read) =>
    useEmpirePrecursorStore.setState({ read, unread: null, stale: false, giving: null }),
  failed: (_, message) =>
    useEmpirePrecursorStore.setState({ read: null, unread: message, stale: false, giving: null }),
});

const planetReads = keyedReads(
  async ([ask]: PlanetsAsk[]) => ipc.getPrecursorPlanets(ask.country, ask.precursor),
  {
    key: (ask) => planetsKey(ask.country, ask.precursor),
    scope: () => useGameDataStore.getState().version,
    batch: 1,
    answered: (asks, planets) => landPlanets(asks, ready(planets)),
    failed: (asks, message) => landPlanets(asks, failed(message)),
  },
);

function landPlanets(asks: PlanetsAsk[], read: PlanetsRead): void {
  const next = new Map(useEmpirePrecursorStore.getState().planets);
  for (const ask of asks) next.set(planetsKey(ask.country, ask.precursor), read);
  useEmpirePrecursorStore.setState({ planets: next });
}

const NO_PLANETS: ReadonlyMap<string, PlanetsRead> = new Map();

export const useEmpirePrecursorStore = create<EmpirePrecursorState>((set, get) => ({
  read: null,
  unread: null,
  stale: false,
  focus: null,
  giving: null,
  planets: NO_PLANETS,

  request() {
    const { read, stale } = get();
    if ((read !== null && !stale) || reads.asked(EMPIRES)) return;
    void reads.read([EMPIRES]);
  },

  requestPlanets(country, precursor) {
    const key = planetsKey(country, precursor);
    if (get().planets.has(key) || planetReads.asked(key)) return;
    void planetReads.read([{ country, precursor }]);
  },

  retryPlanets(country, precursor) {
    const next = new Map(get().planets);
    next.delete(planetsKey(country, precursor));
    set({ planets: next });
    get().requestPlanets(country, precursor);
  },

  noteEdit(result) {
    planetReads.clear();
    if (get().planets.size > 0) set({ planets: NO_PLANETS });
    if (!result.touched_entities.some((addr) => addr.kind === "country")) return;
    // A read already out would land on the pre-edit bytes: it is dropped, not kept.
    reads.drop([EMPIRES]);
    if (get().read !== null) set({ stale: true });
  },

  dropReads() {
    reads.clear();
    planetReads.clear();
    set({ stale: get().read !== null, planets: NO_PLANETS });
  },

  openBlock(country, label, chosen = null, system = null) {
    useInspectorStore.getState().openPage({ ref: { kind: "country", id: country }, label });
    set({ focus: { country, chosen, system, body: null, arriving: true } });
  },

  wait(country, precursor) {
    set({
      focus: { country, chosen: precursor, system: null, body: null, arriving: false },
    });
  },

  arrive() {
    const { focus } = get();
    if (focus !== null) set({ focus: { ...focus, arriving: false } });
  },

  pickPlanet(body) {
    const { focus } = get();
    if (focus !== null) set({ focus: { ...focus, body } });
  },

  settle() {
    if (get().focus !== null) set({ focus: null });
  },

  clear() {
    reads.clear();
    planetReads.clear();
    set({ read: null, unread: null, stale: false, focus: null, giving: null, planets: NO_PLANETS });
  },
}));

/**
 * What the save's human empires hold, read when first `wanted` and again after an edit to one;
 * unwanted, whatever was read last.
 */
export function useEmpirePrecursors(wanted = true): EmpirePrecursors | null {
  const read = useEmpirePrecursorStore((s) => s.read);
  const stale = useEmpirePrecursorStore((s) => s.stale);
  const loaded = useLoadedNow();
  const request = useEmpirePrecursorStore((s) => s.request);
  useEffect(() => {
    if (wanted) request();
  }, [request, wanted, stale, loaded]);
  return read;
}

/**
 * The planets precursor `precursor` can go on for country `country`, read when first wanted and
 * again after an edit; waiting with no precursor.
 */
export function usePrecursorPlanets(country: number, precursor: string | null): PlanetsRead {
  const key = precursor === null ? null : planetsKey(country, precursor);
  const planets = useEmpirePrecursorStore((s) => (key === null ? undefined : s.planets.get(key)));
  const requestPlanets = useEmpirePrecursorStore((s) => s.requestPlanets);
  const loaded = useLoadedNow();
  useEffect(() => {
    if (precursor !== null && planets === undefined) requestPlanets(country, precursor);
  }, [requestPlanets, country, precursor, planets, loaded]);
  return planets ?? WAITING;
}

/**
 * Gives country `country` precursor `precursor` beside any it holds, what its start places going
 * on planet `body`. Until the read comes back, the block shows it as given. Resolves whether it
 * applied.
 */
export function givePrecursor(
  country: number,
  precursor: string,
  body: number | null = null,
): Promise<boolean> {
  return showGiving({ country, precursor, change: "add" }, () =>
    applyOp(() => ipc.addPrecursorOp(country, precursor, body)),
  );
}

/**
 * Takes precursor `precursor` back from country `country`, leaving any other it holds. Until the
 * read comes back, the block shows it gone. Resolves whether it applied.
 */
export function removePrecursor(country: number, precursor: string): Promise<boolean> {
  return showGiving({ country, precursor, change: "remove" }, () =>
    applyOp(() => ipc.removePrecursorOp(country, precursor)),
  );
}

/** Shows `giving` until the read after `send`, or until it fails. */
async function showGiving(giving: PrecursorGiving, send: () => Promise<boolean>): Promise<boolean> {
  // A read already out would land on the bytes before the change and end the wait early.
  reads.drop([EMPIRES]);
  useEmpirePrecursorStore.setState({ giving });
  const applied = await send();
  if (!applied) useEmpirePrecursorStore.setState({ giving: null });
  return applied;
}

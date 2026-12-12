/**
 * The precursor each human empire of the open save holds, read once per edit to an empire, the
 * planets a precursor's start can go on, read once per edit, and the edits that give one and
 * take it back. Every place that leads to the empire page's Precursor block opens it through
 * `openBlock`.
 */
import { useEffect } from "react";
import { create } from "zustand";
import * as ipc from "../api/ipc";
import type { EditResult } from "../generated/EditResult";
import type { EmpirePrecursors } from "../generated/EmpirePrecursors";
import type { HeldPrecursor } from "../generated/HeldPrecursor";
import { heldKey, type PlanetsRead } from "../lib/empirePrecursors";
import { useEditorStore } from "./editorStore";
import { useGameDataStore } from "./gameDataStore";
import { useInspectorStore } from "./inspectorStore";
import { keyedReads } from "./reads";

/** The one read this store holds. */
const EMPIRES = "empires";

/** A request to show an empire's Precursor block, with a precursor waiting on one confirm click. */
export interface PrecursorFocus {
  country: number;
  /**
   * The precursor a link chose, or one the select chose that needs a planet, which the block
   * applies only once the player confirms it.
   */
  chosen: string | null;
  /** The system the link was in, whose planets the Planet row starts on; null for none. */
  system: number | null;
  /** The planet the player picked for `chosen`; null until one is picked. */
  body: number | null;
  /** Bumped on every request, so a second click on the same link scrolls the block again. */
  nonce: number;
}

/** A change sent and not yet read back, which the block shows in place of the stale read. */
export interface PrecursorGiving {
  country: number;
  /** The precursor given; null when it was taken away. */
  precursor: string | null;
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
   * Opens country `country`'s page at its Precursor block, from outside the inspector; with
   * `chosen`, that precursor waits in the block for one confirm click, its planet first sought
   * in system `system`.
   */
  openBlock(country: number, label: string, chosen?: string | null, system?: number | null): void;
  /** Holds precursor `precursor`, chosen in country `country`'s block, until a planet is confirmed. */
  wait(country: number, precursor: string): void;
  /** Picks planet `body` for the precursor waiting. */
  pickPlanet(body: number): void;
  /** Forgets the request once the block has shown it, or the player has answered it. */
  settle(): void;
  clear(): void;
}

const NO_EMPIRES: EmpirePrecursors = { empires: [], offers: [], taken: [] };

const reads = keyedReads(async () => ipc.getEmpirePrecursors(), {
  scope: () => useGameDataStore.getState().version,
  batch: 1,
  answered: (_, read) => useEmpirePrecursorStore.setState({ read, stale: false, giving: null }),
  failed: () => useEmpirePrecursorStore.setState({ read: NO_EMPIRES, stale: false, giving: null }),
});

const planetReads = keyedReads(
  async ([ask]: PlanetsAsk[]) => ipc.getPrecursorPlanets(ask.country, ask.precursor),
  {
    key: (ask) => planetsKey(ask.country, ask.precursor),
    scope: () => useGameDataStore.getState().version,
    batch: 1,
    answered: (asks, planets) => landPlanets(asks, { kind: "read", planets }),
    failed: (asks, message) => landPlanets(asks, { kind: "failed", message }),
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
    set({ focus: { country, chosen, system, body: null, nonce: (get().focus?.nonce ?? 0) + 1 } });
  },

  wait(country, precursor) {
    const nonce = get().focus?.nonce ?? 0;
    set({ focus: { country, chosen: precursor, system: null, body: null, nonce } });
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
    set({ read: null, stale: false, focus: null, giving: null, planets: NO_PLANETS });
  },
}));

/**
 * What the save's human empires hold, read when first `wanted` and again after an edit to one;
 * unwanted, whatever was read last.
 */
export function useEmpirePrecursors(wanted = true): EmpirePrecursors | null {
  const read = useEmpirePrecursorStore((s) => s.read);
  const stale = useEmpirePrecursorStore((s) => s.stale);
  const version = useGameDataStore((s) => s.version);
  const request = useEmpirePrecursorStore((s) => s.request);
  useEffect(() => {
    if (wanted) request();
  }, [request, wanted, stale, version]);
  return read;
}

/**
 * The planets precursor `precursor` can go on for country `country`, read when first wanted and
 * again after an edit; null while reading, or with no precursor.
 */
export function usePrecursorPlanets(country: number, precursor: string | null): PlanetsRead | null {
  const key = precursor === null ? null : planetsKey(country, precursor);
  const planets = useEmpirePrecursorStore((s) => (key === null ? undefined : s.planets.get(key)));
  const requestPlanets = useEmpirePrecursorStore((s) => s.requestPlanets);
  useEffect(() => {
    if (precursor !== null && planets === undefined) requestPlanets(country, precursor);
  }, [requestPlanets, country, precursor, planets]);
  return planets ?? null;
}

/**
 * Gives country `country` precursor `precursor`, what its start places going on planet `body`,
 * or with null takes away the one it was given; one that holds another given precursor changes
 * to it in one edit. Until the read comes back, the block shows the change as `giving`.
 * Resolves whether it applied.
 */
export function choosePrecursor(
  country: number,
  held: HeldPrecursor,
  precursor: string | null,
  describe: (from: string, to: string) => string,
  body: number | null = null,
): Promise<boolean> {
  const given = held.kind === "given" ? heldKey(held) : null;
  const editor = useEditorStore.getState();
  if (precursor === given) return Promise.resolve(false);
  if (given === null) {
    if (precursor === null || held.kind !== "none") return Promise.resolve(false);
    return showGiving(country, precursor, () =>
      editor.applyOp(() => ipc.addPrecursorOp(country, precursor, body)),
    );
  }
  if (precursor === null) {
    return showGiving(country, precursor, () =>
      editor.applyOp(() => ipc.removePrecursorOp(country, given)),
    );
  }
  return showGiving(country, precursor, () =>
    editor.applyOp(async () => ({
      type: "Batch",
      description: describe(given, precursor),
      ops: [
        await ipc.removePrecursorOp(country, given),
        await ipc.addPrecursorOp(country, precursor, body),
      ],
    })),
  );
}

/** Shows `precursor` as country `country`'s until the read after `send`, or until it fails. */
async function showGiving(
  country: number,
  precursor: string | null,
  send: () => Promise<boolean>,
): Promise<boolean> {
  // A read already out would land on the bytes before the change and end the wait early.
  reads.drop([EMPIRES]);
  useEmpirePrecursorStore.setState({ giving: { country, precursor } });
  const applied = await send();
  if (!applied) useEmpirePrecursorStore.setState({ giving: null });
  return applied;
}

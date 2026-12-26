import { useMemo, useSyncExternalStore } from "react";
import type { GalaxyView } from "../generated/GalaxyView";
import type { PrecursorView } from "../generated/PrecursorView";
import type { SystemNode } from "../generated/SystemNode";
import {
  composePrecursors,
  NO_PRECURSORS,
  precursorChoices,
  type PrecursorChoice,
  samePrecursors,
  type PrecursorRegions,
} from "../lib/empires/precursors";
import { useGalaxyStore } from "./galaxyStore";
import { useGameDataStore } from "./gameDataStore";

interface PrecursorsInput {
  readonly systems: ReadonlyMap<number, SystemNode>;
  readonly precursors: readonly PrecursorView[];
}

let composedFrom: PrecursorsInput | null = null;
let composed: PrecursorRegions = NO_PRECURSORS;

function inputNow(): PrecursorsInput {
  const galaxy = useGalaxyStore.getState();
  const data = useGameDataStore.getState();
  return { systems: galaxy.systems, precursors: data.precursors };
}

function sameInput(a: PrecursorsInput, b: PrecursorsInput): boolean {
  return a.systems === b.systems && a.precursors === b.precursors;
}

/**
 * Each system's precursors, as the stores stand: composed once per change to what it reads and
 * kept by identity while an edit leaves every system's precursors and the legend as they were.
 */
export function currentPrecursors(): PrecursorRegions {
  const input = inputNow();
  if (composedFrom === null || !sameInput(composedFrom, input)) {
    composedFrom = input;
    const next = composePrecursors(input.systems, input.precursors);
    if (!samePrecursors(next, composed)) composed = next;
  }
  return composed;
}

/** Calls `listener` whenever anything `currentPrecursors` is composed from changes. */
export function subscribePrecursors(listener: () => void): () => void {
  const offs = [
    useGalaxyStore.subscribe((s, prev) => {
      if (s.systems !== prev.systems) listener();
    }),
    useGameDataStore.subscribe((s, prev) => {
      if (s.precursors !== prev.precursors) listener();
    }),
  ];
  return () => {
    for (const off of offs) off();
  };
}

/** The same, re-rendered when anything it is composed from changes. */
export function usePrecursors(): PrecursorRegions {
  return useSyncExternalStore(subscribePrecursors, currentPrecursors, currentPrecursors);
}

/**
 * The precursors a system page or the Flag brush offers: those with a region in the galaxy as the
 * document was opened, which an edit of the regions leaves as they were.
 */
export function openedPrecursors(
  galaxy: GalaxyView | null = useGalaxyStore.getState().galaxy,
  defs: readonly PrecursorView[] = useGameDataStore.getState().precursors,
): PrecursorChoice[] {
  return galaxy === null ? [] : precursorChoices(galaxy.systems, defs);
}

/** The same, re-rendered when the opened galaxy or the definitions change. */
export function useOpenedPrecursors(): readonly PrecursorChoice[] {
  const galaxy = useGalaxyStore((s) => s.galaxy);
  const defs = useGameDataStore((s) => s.precursors);
  return useMemo(() => openedPrecursors(galaxy, defs), [galaxy, defs]);
}

/** Surveying bodies for a save empire and revealing systems to it; each whole-galaxy edit is one undo step. */
import * as ipc from "../api/ipc";
import type { Op } from "../generated/Op";
import { withTrackedSystems } from "./editorEdits";
import { useEditorStore } from "./editorStore";
import { useGalaxyStore } from "./galaxyStore";

const everySystem = () => [...useGalaxyStore.getState().systems.keys()];

/** Surveys save body `body` for `country`, or takes its survey off. */
export function surveyBody(country: number, body: number, surveyed: boolean): Promise<boolean> {
  const op = { type: "SetSurveyed", country, body, surveyed } as const;
  return useEditorStore.getState().applyOp(op);
}

/**
 * Applies the op `build` makes of those of `systems` still there when its turn comes, under the
 * ids they have by then; nothing when none is.
 */
function applyToSystems(
  systems: readonly number[],
  build: (ids: number[]) => Op | Promise<Op>,
): Promise<boolean> {
  return withTrackedSystems(systems, (tracked) =>
    useEditorStore.getState().applyOp(() => {
      const ids = tracked.flatMap((t) => t.id ?? []);
      return ids.length === 0 ? null : build(ids);
    }),
  );
}

/** Surveys every body of `systems` for `country`, or takes its surveys off them. */
export function surveySystems(
  country: number,
  systems: readonly number[],
  surveyed: boolean,
): Promise<boolean> {
  return applyToSystems(systems, (ids) => ipc.surveyOp(country, ids, surveyed));
}

export function surveyGalaxy(country: number): Promise<boolean> {
  return useEditorStore.getState().applyOp(() => ipc.surveyOp(country, everySystem(), true));
}

/** Makes `country` have visited each of `systems`. */
export function revealSystems(country: number, systems: readonly number[]): Promise<boolean> {
  return applyToSystems(systems, (ids) =>
    ids.length === 1
      ? { type: "AddVisitedSystem", country, system: ids[0] }
      : { type: "AddVisitedSystems", country, systems: ids },
  );
}

export function revealGalaxy(country: number): Promise<boolean> {
  return useEditorStore
    .getState()
    .applyOp(() => ({ type: "AddVisitedSystems", country, systems: everySystem() }));
}

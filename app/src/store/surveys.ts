/** Surveying bodies for a save empire and revealing systems to it; each whole-galaxy edit is one undo step. */
import * as ipc from "../api/ipc";
import { useEditorStore } from "./editorStore";
import { useGalaxyStore } from "./galaxyStore";

const everySystem = () => [...useGalaxyStore.getState().systems.keys()];

/** Surveys save body `body` for `country`, or takes its survey off. */
export function surveyBody(country: number, body: number, surveyed: boolean): Promise<boolean> {
  const op = { type: "SetSurveyed", country, body, surveyed } as const;
  return useEditorStore.getState().applyOp(op);
}

/** Surveys every body of `systems` for `country`, or takes its surveys off them. */
export function surveySystems(
  country: number,
  systems: readonly number[],
  surveyed: boolean,
): Promise<boolean> {
  return useEditorStore
    .getState()
    .applyOp(() => ipc.surveyOp(country, [...systems], surveyed));
}

export function surveyGalaxy(country: number): Promise<boolean> {
  return useEditorStore.getState().applyOp(() => ipc.surveyOp(country, everySystem(), true));
}

/** Makes `country` have visited each of `systems`. */
export function revealSystems(country: number, systems: readonly number[]): Promise<boolean> {
  return useEditorStore
    .getState()
    .applyOp(
      systems.length === 1
        ? { type: "AddVisitedSystem", country, system: systems[0] }
        : { type: "AddVisitedSystems", country, systems: [...systems] },
    );
}

export function revealGalaxy(country: number): Promise<boolean> {
  return useEditorStore
    .getState()
    .applyOp(() => ({ type: "AddVisitedSystems", country, systems: everySystem() }));
}

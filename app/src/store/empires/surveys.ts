/** Surveying bodies for a save empire and revealing systems to it; each whole-galaxy edit is one undo step. */
import * as ipc from "../../api/ipc";
import type { Op } from "../../generated/Op";
import { t } from "../../lib/i18n/index";
import { withTrackedSystems, applyOp } from "../editor/editorEdits";
import { useGalaxyStore } from "../galaxyStore";
import { askToGoOn } from "../questionStore";

const everySystem = () => [...useGalaxyStore.getState().systems.keys()];

/** Surveys save body `body` for `country`, or takes its survey off. */
export function surveyBody(country: number, body: number, surveyed: boolean): Promise<boolean> {
  const op = { type: "SetSurveyed", country, body, surveyed } as const;
  return applyOp(op);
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
    applyOp(() => {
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

/**
 * Surveys every body of the galaxy for `country`. Asks first where that leaves `anomalies` unfound,
 * which no later survey of the empire's would find.
 */
export function surveyGalaxy(country: number, anomalies: number): Promise<boolean> {
  const survey = () => applyOp(() => ipc.surveyOp(country, everySystem(), true));
  if (anomalies === 0) return survey();
  const asking = {
    title: t("entity.knowledge.survey_title"),
    text: [
      t("entity.knowledge.anomalies_wait", { n: anomalies }),
      t("entity.knowledge.anomalies_found"),
    ],
  };
  return askToGoOn(asking, t("entity.knowledge.survey_all"), survey);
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
  return applyOp(() => ({ type: "AddVisitedSystems", country, systems: everySystem() }));
}

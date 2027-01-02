/**
 * Changes to what an empire has researched. Each is made from its research as the edits queued
 * ahead of it leave it, so what it takes along is what is missing by then.
 */
import * as ipc from "../../api/ipc";
import type { AreaResearch } from "../../generated/AreaResearch";
import type { CurrentResearch } from "../../generated/CurrentResearch";
import type { Op } from "../../generated/Op";
import type { ResearchArea } from "../../generated/ResearchArea";
import type { ResearchView } from "../../generated/ResearchView";
import type { TechnologyStanding } from "../../generated/TechnologyStanding";
import type { TechnologyView } from "../../generated/TechnologyView";
import { valueOf } from "../../lib/read";
import { applyOp } from "../editor/editorEdits";
import { useGameDataStore } from "../gameDataStore";

/** Sends what `change` makes of the empire's research; `null` sends nothing. */
function edit(country: number, change: (research: ResearchView) => Op | null): Promise<boolean> {
  return applyOp(async () => {
    const research = await ipc.getResearch(country);
    return research === null ? null : change(research);
  });
}

/** `key` after the others that go with it: the one named where they are many. */
function setTogether(
  country: number,
  key: string,
  level: number,
  others: (standing: TechnologyStanding) => readonly number[],
): Promise<boolean> {
  return edit(country, ({ standings }) => {
    const catalogue: readonly TechnologyView[] =
      valueOf(useGameDataStore.getState().technologies) ?? [];
    const at = catalogue.findIndex((each) => each.key === key);
    if (at < 0 || standings.length !== catalogue.length) return null;
    const keys = [...others(standings[at]).map((place) => catalogue[place].key), key];
    return {
      type: "SetTechnologies",
      country,
      technologies: keys.map((technology) => ({ technology, level })),
    };
  });
}

/** Gives the empire `key` and everything it still needs for it. */
export function researchWithNeeds(country: number, key: string): Promise<boolean> {
  return setTogether(country, key, 1, (standing) => standing.needs);
}

/** Takes `key` from the empire, and everything that would be left without what it needs. */
export function removeWithDependents(country: number, key: string): Promise<boolean> {
  return setTogether(country, key, 0, (standing) => standing.dependents);
}

/** Sets how many times the empire has researched `technology`, and nothing else; 0 takes it. */
export function setTechnologyLevel(
  country: number,
  technology: string,
  level: number,
): Promise<boolean> {
  return applyOp({ type: "SetTechnologies", country, technologies: [{ technology, level }] });
}

export function setOnOffer(country: number, technology: string, keep: boolean): Promise<boolean> {
  return applyOp({ type: "SetTechnologyOnOffer", country, technology, keep });
}

/** Has the empire research `technology` next, from the start. */
export function startResearch(
  country: number,
  area: ResearchArea,
  technology: string,
): Promise<boolean> {
  return applyOp({
    type: "SetCurrentResearch",
    country,
    area,
    research: { technology, progress: 0 },
  });
}

/** Sets how far along `current` is, where the empire still researches it. */
export function setProgress(
  country: number,
  area: ResearchArea,
  current: CurrentResearch,
  progress: number,
): Promise<boolean> {
  return edit(country, ({ held }) => {
    const now = held.areas.find((each: AreaResearch) => each.area === area)?.current;
    if (now?.technology !== current.technology || now.progress === progress) return null;
    const research = { technology: now.technology, progress };
    return { type: "SetCurrentResearch", country, area, research };
  });
}

export function setStoredResearch(
  country: number,
  area: ResearchArea,
  points: number,
): Promise<boolean> {
  return applyOp({ type: "SetStoredResearch", country, area, points });
}

import type { BackupRow } from "../../generated/BackupRow";
import type { CampaignListing } from "../../generated/CampaignListing";
import type { SaveFile } from "../../generated/SaveFile";
import type { ScenarioListing } from "../../generated/ScenarioListing";
import type { CampaignRow, LatestRow, SaveRow, ScenarioRow } from "../../lib/openRows";
import { saveMeta, scenarioSummary, detail } from "./common";

/** The campaign folder every Open screen test lists. */
export const DIR = "C:/saves/terran";

export function saveFile(over: Partial<SaveFile> = {}): SaveFile {
  return {
    path: `${DIR}/2206.11.16.sav`,
    campaign: "terran_1",
    file_name: "2206.11.16.sav",
    meta: saveMeta({ name: "Terran Federation", planets: 1, fleets: 7 }),
    modified: 200,
    size: 4096,
    cloud: false,
    ...over,
  };
}

/** The Terran save's backup of 8 December 2020, made by a save that changed `edits`. */
export function backupRow(edits: string[] = [], over: Partial<BackupRow> = {}): BackupRow {
  const name = "2206.11.16.sav.bak-20201208-204000";
  return {
    path: `${DIR}/${name}`,
    file_name: name,
    replaced: "2020-12-08T20:40:00",
    size: 3 << 20,
    holds: { kind: "save", meta: saveMeta({ name: "Terran Federation" }) },
    kept: false,
    mark: null,
    record: { cause: { kind: "edits" }, changes: edits.map(detail), more: 0 },
    ...over,
  };
}

export function saveRow(over: Partial<SaveRow> = {}): SaveRow {
  return {
    kind: "save",
    key: "save:1",
    file: saveFile(),
    empire: "Terran Federation",
    title: "2206.11.16",
    sub: null,
    autosave: false,
    ...over,
  };
}

export function scenarioListing(over: Partial<ScenarioListing> = {}): ScenarioListing {
  return {
    path: "C:/mods/a/map/setup_scenarios/a.txt",
    name: "a_galaxy",
    systems: 100,
    source: "install",
    mod_name: null,
    enabled: true,
    shadowed_by: null,
    modified: 10,
    size: 1024,
    error: null,
    summary: scenarioSummary(),
    painted: false,
    ...over,
  };
}

export function scenarioRow(over: Partial<ScenarioRow> = {}): ScenarioRow {
  return {
    kind: "scenario",
    key: "scenario:1",
    listing: scenarioListing(),
    group: "Install",
    subtitle: "100 systems · Stellaris",
    disabled: false,
    ...over,
  };
}

export const CAMPAIGN: CampaignListing = {
  dir: DIR,
  name: "terran_1",
  empire: "Terran Federation",
  file_names: ["2206.11.16.sav", "2206.06.01.sav", "2206.01.01.sav"],
  newest: 200,
  meta: saveMeta({ name: "Terran Federation", date: "2206.11.16" }),
  cloud: false,
};

export function campaignRow(): CampaignRow {
  return {
    kind: "campaign",
    key: `campaign:${DIR}`,
    campaign: CAMPAIGN,
    empire: "Terran Federation",
    subtitle: "v4.4.6 · 2206.11.16",
    count: "3 saves",
    expanded: true,
    loading: false,
    error: null,
  };
}

/** The terran campaign as the lists show it: two files and no header of its own. */
export function campaignListing(over: Partial<CampaignListing> = {}): CampaignListing {
  return { ...CAMPAIGN, file_names: ["2206.11.16.sav", "2206.01.01.sav"], meta: null, ...over };
}

export const TERRAN = campaignListing();

/** The All tab's latest save card for the terran campaign's newest save. */
export function latestRow(over: Partial<LatestRow> = {}): LatestRow {
  const path = `${DIR}/2206.11.16.sav`;
  return {
    kind: "latest",
    key: `latest:${path}`,
    campaign: CAMPAIGN,
    path,
    empire: "Terran Federation",
    subtitle: "2206.11.16 · v4.4.6 · 2206.11.16.sav",
    modified: 200,
    ...over,
  };
}
export const VOID = campaignListing({
  dir: "C:/saves/void",
  name: "void_2",
  empire: "Void Compact",
  file_names: ["2230.01.01.sav", "2229.01.01.sav"],
  newest: 100,
});

/** A terran save whose header says four planets and a blue empire. */
export function campaignSave(over: Partial<SaveFile> = {}): SaveFile {
  const meta = saveMeta({ name: "Terran Federation", planets: 4, fleets: 7, color: "blue" });
  return saveFile({ meta, ...over });
}

/** A scenario a mod lists. */
export function modScenario(over: Partial<ScenarioListing> = {}): ScenarioListing {
  return scenarioListing({ source: "mod", mod_name: "A Mod", ...over });
}

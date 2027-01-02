/** The Open screen's view model: its sections and rows, as pure functions of what it has read. */
import type { BackupRow } from "../generated/BackupRow";
import type { CampaignListing } from "../generated/CampaignListing";
import type { PaintModView } from "../generated/PaintModView";
import type { SaveFile } from "../generated/SaveFile";
import type { SaveMeta } from "../generated/SaveMeta";
import type { ScenarioListing } from "../generated/ScenarioListing";
import type { ScenarioSource } from "../generated/ScenarioSource";
import type { DocumentKind } from "../generated/DocumentKind";
import type { Setting } from "../generated/Setting";
import type { OpenMode } from "../store/fileSessionStore";
import type { RecentDoc } from "../store/file/recentsStore";
import { msg, t, type MessageKey, type MessageRef } from "./i18n";
import { displayName, readableKey, type Names } from "./names";
import { scenarioForPaint } from "./scenario/paint";
import { fileName, joinPath, normalise, samePath } from "./paths";
import { searchText } from "./text";
import { versionShort } from "./version";

/** The All tab's latest save card, then one section per tab. */
export type SectionId = "latest" | "recent" | "saves" | "scenarios";

/** What the rail filters the list to: one section, or every one of them. */
export type OpenTab = "all" | Exclude<SectionId, "latest">;

export const OPEN_TABS: OpenTab[] = ["all", "recent", "saves", "scenarios"];

const TAB_LABEL: Record<OpenTab, MessageKey> = {
  all: "edits.open.tab_all",
  recent: "edits.open.tab_recent",
  saves: "edits.open.tab_saves",
  scenarios: "edits.open.tab_scenarios",
};

export interface RecentRow {
  kind: "recent";
  key: string;
  doc: RecentDoc;
  /** The file was gone the last time it was asked for. */
  missing: boolean;
}

export interface CampaignRow {
  kind: "campaign";
  key: string;
  campaign: CampaignListing;
  /** The empire of the newest save, localised, else the folder's name. */
  empire: string;
  /** "v4.4.6 · 2206.11.16", from the newest save's header. */
  subtitle: string;
  /** "3 saves". */
  count: string;
  expanded: boolean;
  loading: boolean;
  error: string | null;
}

export interface SaveRow {
  kind: "save";
  key: string;
  file: SaveFile;
  /** Localised empire name; null when the header could not be read. */
  empire: string | null;
  /** The name the save was given, or its in-game date for an autosave. */
  title: string;
  /** The in-game date under a title that is not the date; null when the title says it. */
  sub: string | null;
  autosave: boolean;
}

export interface ScenarioRow {
  kind: "scenario";
  key: string;
  listing: ScenarioListing;
  /** The heading this row sits under: where the file came from. */
  group: string;
  /** "100 systems · A Mod". */
  subtitle: string;
  /** The file could not be read as a scenario, so it cannot be opened. */
  disabled: boolean;
}

/** The newest save of every campaign, as the All tab's card shows it. */
export interface LatestRow {
  kind: "latest";
  key: string;
  campaign: CampaignListing;
  path: string;
  /** The empire of the newest save, localised, else the folder's name. */
  empire: string;
  /** "2231.01.01 · v4.5.0 · autosave_2231.01.01.sav". */
  subtitle: string;
  /** When the file was written, seconds since the Unix epoch. */
  modified: number;
}

export type Row = LatestRow | RecentRow | CampaignRow | SaveRow | ScenarioRow;

export interface Section {
  id: SectionId;
  label: string;
  rows: Row[];
  /** What the rail counts for it: documents, so a campaign counts its saves. */
  count: number;
  /** What the section says instead of rows: an error, or that it is still reading. */
  note: string | null;
  /** A line each for what went wrong beside the rows, which are listed all the same. */
  notices: MessageRef[];
  /** How many rows the tab leaves out of `rows`; the Recent section on the All tab. */
  more?: number;
}

export interface Tab {
  id: OpenTab;
  label: string;
  count: number;
}

export interface OpenLists {
  filter: string;
  tab: OpenTab;
  /** Null until the campaign folders have been read. */
  campaigns: CampaignListing[] | null;
  campaignsError: string | null;
  scenarios: ScenarioListing[] | null;
  scenariosError: string | null;
  /** What the mod descriptors behind the scenario list could not tell us. */
  scenarioNotices: MessageRef[];
  /** The saves of each campaign folder that has been expanded, by folder. */
  files: Record<string, SaveFile[]>;
  fileErrors: Record<string, string>;
  /** The one expanded campaign folder. */
  expanded: string | null;
  /** The campaign folders whose saves are being read. */
  loadingDirs: string[];
  /** Recently opened paths that were not there when they were last asked for. */
  missing: string[];
}

function haystack(fields: Array<string | null | undefined>): string {
  return searchText(fields.filter(Boolean).join(" "));
}

/** Every word of the filter has to be somewhere in the row's text. */
function matches(words: string[], text: string): boolean {
  return words.every((word) => text.includes(word));
}

/** What a save is found by: its file name, campaign and empire, and once read, its date and version. */
function saveText(
  fileName: string,
  campaign: string,
  empire: string | null,
  meta: SaveMeta | null = null,
): string {
  return haystack([fileName, campaign, empire, meta?.date, meta?.version]);
}

function empireOf(meta: { name: string } | null): string | null {
  return meta ? displayName(meta.name) : null;
}

/** A save's file name without `.sav`: the name the player gave it in the game's save dialog. */
export function saveStem(name: string): string {
  return name.replace(/\.sav$/i, "");
}

/** What a recent document is called: a save by the name it was given, a scenario by its own. */
export function recentTitle(doc: RecentDoc): string {
  return RECENT_TITLES[doc.kind](doc);
}

const RECENT_TITLES: Readonly<Record<DocumentKind, (doc: RecentDoc) => string>> = {
  save: (doc) => saveStem(fileName(doc.path)),
  scenario: (doc) => doc.title || fileName(doc.path),
};

function saveRow(file: SaveFile): SaveRow {
  const autosave = file.file_name.toLowerCase().startsWith("autosave");
  const date = file.meta?.date ?? "";
  const stem = saveStem(file.file_name);
  return {
    kind: "save",
    key: `save:${file.path}`,
    file,
    empire: empireOf(file.meta),
    title: autosave ? date || stem : stem,
    sub: !autosave && date !== "" && date !== stem ? date : null,
    autosave,
  };
}

/** What a recent document's row says under its title, in the language shown now. */
export function recentLine(doc: RecentDoc): string {
  return doc.subtitle || (doc.systems === undefined ? "" : t("counts.system", { n: doc.systems }));
}

/** The key of the row that lists the recent document at `path`. */
export function recentKey(path: string): string {
  return `recent:${path}`;
}

function recentSection(state: OpenLists, recents: RecentDoc[], words: string[]): Section {
  const rows: Row[] = [...recents]
    .sort((a, b) => b.openedAt - a.openedAt)
    .filter((doc) => matches(words, haystack([doc.title, recentLine(doc), fileName(doc.path)])))
    .map((doc) => ({
      kind: "recent" as const,
      key: recentKey(doc.path),
      doc,
      missing: state.missing.includes(doc.path),
    }));
  return {
    id: "recent",
    label: t("edits.open.tab_recent"),
    rows,
    count: rows.length,
    note: recents.length === 0 ? t("edits.open.nothing_opened") : null,
    notices: [],
  };
}

function campaignEmpire(campaign: CampaignListing): string {
  return campaign.empire ? displayName(campaign.empire) : campaign.name;
}

/** Whether the filter keeps the campaign by its own name, empire or folder. */
function keepsCampaign(campaign: CampaignListing, words: string[]): boolean {
  return matches(words, haystack([campaign.name, campaignEmpire(campaign), campaign.dir]));
}

/**
 * How many of a campaign's saves the filter keeps, and those of them already read: each save
 * by its whole text once the folder's saves are read, and before by what the listing knows.
 */
function keptSaves(
  state: OpenLists,
  campaign: CampaignListing,
  words: string[],
): { count: number; files: SaveFile[] } {
  const files = state.files[campaign.dir];
  if (keepsCampaign(campaign, words))
    return { count: campaign.file_names.length, files: files ?? [] };
  if (files === undefined) {
    const empire = campaignEmpire(campaign);
    const named = campaign.file_names.filter((name) =>
      matches(words, saveText(name, campaign.name, empire)),
    );
    return { count: named.length, files: [] };
  }
  const kept = files.filter((file) =>
    matches(words, saveText(file.file_name, file.campaign, empireOf(file.meta), file.meta)),
  );
  return { count: kept.length, files: kept };
}

/** The campaign folders the filter keeps only by their saves, whose saves are still to be read. */
export function campaignsToRead(state: OpenLists): string[] {
  const words = filterWords(state.filter);
  if (words.length === 0) return [];
  return (state.campaigns ?? [])
    .filter(
      (c) =>
        state.files[c.dir] === undefined &&
        !keepsCampaign(c, words) &&
        keptSaves(state, c, words).count > 0,
    )
    .map((c) => c.dir);
}

function savesSection(state: OpenLists, words: string[]): Section {
  const rows: Row[] = [];
  let count = 0;
  for (const campaign of state.campaigns ?? []) {
    const self = keepsCampaign(campaign, words);
    const kept = keptSaves(state, campaign, words);
    if (!self && kept.count === 0) continue;
    count += kept.count;
    const expanded = self ? state.expanded === campaign.dir : true;
    const meta = campaign.meta;
    rows.push({
      kind: "campaign",
      key: `campaign:${campaign.dir}`,
      campaign,
      empire: campaignEmpire(campaign),
      subtitle: meta ? [versionShort(meta.version), meta.date].filter(Boolean).join(" · ") : "",
      count: t("counts.save", { n: campaign.file_names.length }),
      expanded,
      loading: state.loadingDirs.includes(campaign.dir),
      error: state.fileErrors[campaign.dir] ?? null,
    });
    if (!expanded) continue;
    for (const file of kept.files) rows.push(saveRow(file));
  }
  return {
    id: "saves",
    label: t("edits.open.tab_saves"),
    rows,
    count,
    notices: [],
    note: state.campaignsError
      ? t("edits.open.saves_error", { why: state.campaignsError })
      : state.campaigns === null
        ? t("edits.open.finding_saves")
        : state.campaigns.length === 0
          ? t("edits.open.no_saves")
          : null,
  };
}

const SOURCE_ORDER: ScenarioSource[] = ["user_mod", "mod", "install"];

const SOURCE_LABEL: Record<ScenarioSource, MessageKey> = {
  user_mod: "edits.open.source_user_mod",
  mod: "edits.open.source_mod",
  install: "edits.open.source_install",
};

/** Workshop scenarios the playset leaves out come after the ones it carries. */
function inGroup(source: ScenarioSource, a: ScenarioListing, b: ScenarioListing): number {
  if (source === "mod" && a.enabled !== b.enabled) return a.enabled ? -1 : 1;
  return a.name.localeCompare(b.name);
}

function scenariosSection(state: OpenLists, words: string[]): Section {
  const shown = (state.scenarios ?? []).filter((s) =>
    matches(words, haystack([s.name, s.mod_name, fileName(s.path)])),
  );
  const rows: Row[] = [];
  for (const source of SOURCE_ORDER) {
    const group = shown.filter((s) => s.source === source).sort((a, b) => inGroup(source, a, b));
    for (const listing of group) {
      rows.push({
        kind: "scenario",
        key: `scenario:${listing.path}`,
        listing,
        group: t(SOURCE_LABEL[source]),
        subtitle: t("edits.open.scenario_subtitle", {
          systems: msg("counts.system", { n: listing.systems }),
          mod: listing.mod_name ?? "Stellaris",
        }),
        disabled: listing.error !== null,
      });
    }
  }
  return {
    id: "scenarios",
    label: t("edits.open.tab_scenarios"),
    rows,
    count: rows.length,
    notices: state.scenarioNotices,
    note: state.scenariosError
      ? t("edits.open.scenarios_error", { why: state.scenariosError })
      : state.scenarios === null
        ? t("edits.open.finding_scenarios")
        : null,
  };
}

/** The newest save of every campaign, from the campaign listing alone; null without a save. */
function latestRow(state: OpenLists): LatestRow | null {
  const campaigns = (state.campaigns ?? []).filter((c) => c.file_names.length > 0);
  if (campaigns.length === 0) return null;
  const campaign = campaigns.reduce((a, b) => (b.newest > a.newest ? b : a));
  const name = campaign.file_names[0];
  const path = joinPath(campaign.dir, name);
  const meta = campaign.meta;
  return {
    kind: "latest",
    key: `latest:${path}`,
    campaign,
    path,
    empire: campaignEmpire(campaign),
    subtitle: [meta?.date, meta && versionShort(meta.version), name].filter(Boolean).join(" · "),
    modified: campaign.newest,
  };
}

/**
 * The card on top of the All tab while the filter is empty, counting nothing the tabs count,
 * and Recent's rows without the save it shows, its count still the whole list's.
 */
function withLatest(state: OpenLists, sections: Section[]): Section[] {
  const row = filterWords(state.filter).length === 0 ? latestRow(state) : null;
  if (row === null) return sections;
  const shown = normalise(row.path);
  const latest: Section = {
    id: "latest",
    label: t("edits.open.latest_save"),
    rows: [row],
    count: 0,
    note: null,
    notices: [],
  };
  return [
    latest,
    ...sections.map((s) => {
      if (s.id !== "recent") return s;
      const rows = s.rows.filter((r) => r.kind !== "recent" || normalise(r.doc.path) !== shown);
      return { ...s, rows };
    }),
  ];
}

/** How many recent documents the All tab lists before it links to the Recent tab. */
export const ALL_TAB_RECENTS = 5;

/** The words a row has to hold for the filter to keep it; none keeps every row. */
export function filterWords(filter: string): string[] {
  return searchText(filter).split(/\s+/).filter(Boolean);
}

function everySection(state: OpenLists, recents: RecentDoc[]): Section[] {
  const words = filterWords(state.filter);
  return [
    recentSection(state, recents, words),
    savesSection(state, words),
    scenariosSection(state, words),
  ];
}

/**
 * What the chosen tab lists, in order, with the filter applied; All leaves out an empty Recent, and
 * a filter every section it leaves nothing to show in.
 */
export function openSections(state: OpenLists, recents: RecentDoc[]): Section[] {
  const filtered = filterWords(state.filter).length > 0;
  const all = everySection(state, recents).filter(
    (s) => !filtered || s.rows.length > 0 || s.note !== null || s.notices.length > 0,
  );
  if (state.tab !== "all") return all.filter((s) => s.id === state.tab);
  return withLatest(state, all)
    .filter((s) => s.id !== "recent" || s.rows.length > 0)
    .map((s) =>
      s.id === "recent" && s.rows.length > ALL_TAB_RECENTS
        ? { ...s, rows: s.rows.slice(0, ALL_TAB_RECENTS), more: s.rows.length - ALL_TAB_RECENTS }
        : s,
    );
}

/** Whether the filter leaves nothing in `sections`, and none of them says why it is empty. */
export function nothingMatches(state: OpenLists, sections: Section[]): boolean {
  return (
    filterWords(state.filter).length > 0 &&
    sections.every((s) => s.rows.length === 0 && s.note === null)
  );
}

/** The rail's tabs, each counting what the filter leaves whichever tab is chosen. */
export function openTabs(state: OpenLists, recents: RecentDoc[]): Tab[] {
  const all = everySection(state, recents);
  const count = (id: OpenTab) =>
    all.filter((s) => id === "all" || s.id === id).reduce((sum, s) => sum + s.count, 0);
  return OPEN_TABS.map((id) => ({ id, label: t(TAB_LABEL[id]), count: count(id) }));
}

/** The rows the keyboard walks, in one list across the sections. */
export function navigableRows(sections: Section[]): Row[] {
  return sections.flatMap((section) => section.rows);
}

/** The selected row: the one `key` names while it is still listed, else the first. */
export function selectedRow(rows: Row[], key: string | null): Row | undefined {
  return rows.find((row) => row.key === key) ?? rows[0];
}

/** The key an arrow press moves the selection to, `step` rows on and kept inside the list. */
export function steppedKey(rows: Row[], key: string | null, step: number): string | null {
  const current = selectedRow(rows, key);
  if (!current) return null;
  const at = rows.indexOf(current) + step;
  return rows[Math.min(Math.max(at, 0), rows.length - 1)].key;
}

/** What one press of the pointer on a row does. */
export interface Press {
  /** The row it selects. */
  select: string | null;
  /** The campaign folder it opens or closes. */
  toggle: string | null;
  /** The row it opens. */
  activate: Row | null;
}

/**
 * A press on `row`, the `detail`th of its click gesture. The first press selects the row and
 * toggles a campaign; the second opens the row the first one selected, which a campaign never
 * is, so a double-click on a campaign toggles it once and never opens a row the toggle moved
 * under the pointer.
 */
export function pressRow(rows: Row[], row: Row, detail: number, firstKey: string | null): Press {
  if (detail <= 1) {
    const toggle = row.kind === "campaign" ? row.campaign.dir : null;
    return { select: row.key, toggle, activate: null };
  }
  const first = detail === 2 ? rows.find((r) => r.key === firstKey) : undefined;
  return {
    select: null,
    toggle: null,
    activate: first && first.kind !== "campaign" ? first : null,
  };
}

/** What a recent document is on this machine now: a listed save or scenario, else unknown. */
export type RecentTarget =
  | { kind: "save"; file: SaveFile }
  | { kind: "scenario"; listing: ScenarioListing; group: string }
  | null;

export function recentTarget(
  doc: RecentDoc,
  state: Pick<OpenLists, "files" | "scenarios">,
): RecentTarget {
  if (doc.kind === "save") {
    for (const files of Object.values(state.files)) {
      const file = files.find((f) => f.path === doc.path);
      if (file) return { kind: "save", file };
    }
    return null;
  }
  const listing = state.scenarios?.find((s) => s.path === doc.path);
  return listing ? { kind: "scenario", listing, group: t(SOURCE_LABEL[listing.source]) } : null;
}

/** The save whose galaxy settings the details pane shows for `row`, when its path is known. */
export function detailsSave(row: Row | undefined, state: OpenLists): SaveFile | null {
  switch (row?.kind) {
    case "save":
      return row.file;
    case "latest":
      return state.files[row.campaign.dir]?.find((f) => samePath(f.path, row.path)) ?? null;
    case "campaign":
      return state.files[row.campaign.dir]?.[0] ?? null;
    case "recent": {
      const target = recentTarget(row.doc, state);
      return target?.kind === "save" ? target.file : null;
    }
    case "scenario":
    case undefined:
      return null;
    default:
      return row satisfies never;
  }
}

/** The header of the save a backup holds; null for a scenario and one that can't be read. */
export function backupMeta({ holds }: BackupRow): SaveMeta | null {
  return holds.kind === "save" ? holds.meta : null;
}

/** The file whose backups the details pane lists for `row`; a campaign is no one file. */
export function backedUpFile(row: Row | undefined): string | null {
  switch (row?.kind) {
    case "save":
      return row.file.path;
    case "latest":
      return row.path;
    case "recent":
      return row.doc.path;
    case "scenario":
      return row.listing.path;
    case "campaign":
    case undefined:
      return null;
    default:
      return row satisfies never;
  }
}

export interface FooterOpen {
  path: string;
  mode: OpenMode;
}

export interface FooterTargets {
  open: FooterOpen | null;
  asScenario: FooterOpen | null;
  /** A scenario file that isn't already for Paint a Galaxy, to open for the mod. */
  forPaint: string | null;
}

/**
 * What the footer's buttons open for the selected row. Open takes a file as it is, a
 * campaign's newest save once its saves are read; "Open as scenario" is there for a save, and
 * "Open for Paint a Galaxy" for a scenario that isn't for the mod already.
 */
export function footerOpens(
  row: Row | undefined,
  lists: OpenLists,
  paintMod: PaintModView | null = null,
): FooterTargets {
  const targets = baseFooterOpens(row, lists);
  const path = targets.open?.path ?? null;
  const listings = row?.kind === "scenario" ? [row.listing] : lists.scenarios;
  const scenario =
    row?.kind === "scenario" || (row?.kind === "recent" && row.doc.kind === "scenario");
  const forPaint =
    scenario && path !== null && scenarioForPaint(path, listings, paintMod) !== true ? path : null;
  return { ...targets, forPaint };
}

function baseFooterOpens(
  row: Row | undefined,
  lists: OpenLists,
): { open: FooterOpen | null; asScenario: FooterOpen | null } {
  const as = (path: string | null | undefined, mode: OpenMode) => (path ? { path, mode } : null);
  switch (row?.kind) {
    case "save":
      return { open: as(row.file.path, "save"), asScenario: as(row.file.path, "scenario") };
    case "latest":
      return { open: as(row.path, "save"), asScenario: as(row.path, "scenario") };
    case "recent": {
      const save = row.doc.kind === "save";
      return {
        open: as(row.doc.path, "save"),
        asScenario: save ? as(row.doc.path, "scenario") : null,
      };
    }
    case "campaign":
      return { open: as(detailsSave(row, lists)?.path, "save"), asScenario: null };
    case "scenario":
      return { open: row.disabled ? null : as(row.listing.path, "save"), asScenario: null };
    case undefined:
      return { open: null, asScenario: null };
    default:
      return row satisfies never;
  }
}

function plainNumber(n: number): string {
  return String(Number(n.toFixed(2)));
}

/** `1.5×`: a multiplier the galaxy settings write, or null when the file leaves it out. */
export function timesText(n: number | null): string | null {
  return n === null ? null : `${plainNumber(n)}×`;
}

/** A count the galaxy settings write, or null when the file leaves it out. */
export function countText(n: number | null): string | null {
  return n === null ? null : plainNumber(n);
}

/** The key the game's setup screen names a `crisis_type` by: `all` is `CRISIS_TYPE_ALL`. */
export function crisisTypeKey(type: string): string {
  return `CRISIS_TYPE_${type.toUpperCase()}`;
}

/** What a crisis type is called: the game's name, else the key made readable. */
export function crisisTypeName(type: string, names: Names): string {
  return names.get(crisisTypeKey(type)) || readableKey(type);
}

/** The localisation key of a difficulty, as `commodore` is written in a save. */
export function difficultyKey(difficulty: string): string {
  return `DIFFICULTY_${difficulty.toUpperCase()}`;
}

/** The localisation key of a difficulty scaling, as `scaling_off` is written in a save. */
export function scalingKey(scaling: string): string {
  return scaling.toUpperCase();
}

/** A word of a scaling setting as it reads without the game's name for it: `scaling_off` is "Off". */
export function readableScaling(word: string): string {
  return readableKey(word.replace(/^scaling_/, ""));
}

/** `2–4` for a range, the one number when its bounds agree, else its default; null with none. */
export function rangeText(setting: Setting | null): string | null {
  if (!setting) return null;
  const { min, max } = setting;
  if (min !== null && max !== null) {
    return min === max ? plainNumber(min) : `${plainNumber(min)}–${plainNumber(max)}`;
  }
  return setting.default === null ? null : plainNumber(setting.default);
}

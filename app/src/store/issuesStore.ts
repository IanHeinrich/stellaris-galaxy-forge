import { create } from "zustand";
import type { Issue } from "../generated/Issue";
import {
  damagedPlace,
  sameMessage,
  type AppIssue,
  type AppIssueCode,
  type NoteCode,
} from "../lib/issues";
import { useLayoutStore } from "./app/layoutStore";

/** Which issues the tab lists: the ones an edit introduced, the ones the save arrived with, or both. */
export type IssueFilter = "new" | "baseline" | "all";

/**
 * What makes two reports the same issue across edits: the code and the systems it names, and for
 * an entry that can't be read its place in the save, since several can name the same systems or
 * none.
 */
export function issueKey(issue: AppIssue): string {
  const place = damagedPlace(issue);
  return `${issue.code}:${place ?? issue.systems.join(",")}`;
}

export interface IssuesState {
  /** The links the last save found, then the validator's findings, then the notes the document opened with and the app's own. */
  issues: AppIssue[];
  /** Keys of the issues the save already had when it opened; the badge never counts them. */
  baseline: Set<string>;
  /** The notes the document opened with and the app's own, kept until it closes. */
  notes: AppIssue[];
  /** The links the edits broke, as the last save found them; kept until the next one. */
  links: AppIssue[];
  filter: IssueFilter;
  /** The one code the tab lists, or every code. */
  code: AppIssueCode | null;
  /** The list is flashing, to show a save that stopped for its issues where they are. */
  attention: boolean;
  setFilter(filter: IssueFilter): void;
  setCode(code: AppIssueCode | null): void;
  /** Takes the open document's issues: its findings as the baseline, its notes as the standing ones. */
  load(issues: AppIssue[]): void;
  /** Drops everything with the document. */
  clear(): void;
  /**
   * An edit's fresh findings, between the links and the notes that stand. An edit comes upon
   * damage and causes none, so what is damaged joins what the save arrived with.
   */
  setFindings(findings: Issue[]): void;
  /** The findings once the details are read, the first time after opening: what only they
   * show is added, and joins the baseline, since the save arrived with it. */
  warmed(findings: Issue[]): void;
  /**
   * Swaps the app's notes of one `code` for `notes`, touching nothing when they already stand.
   * `arrived` says the document opened with what they are about.
   */
  setNotes(code: NoteCode, notes: AppIssue[], arrived?: boolean): void;
  /** Takes the links a save found broken in place of the ones the save before it did. */
  setLinks(links: Issue[]): void;
  /** Flashes the list; it settles on its own shortly after. */
  flash(): void;
  /** Settles the flash, whether it ran its course or the user reached the list first. */
  settle(): void;
}

/** How long the flash lasts, matching the animation in `browser.css`. */
const FLASH_MS = 1200;

const EMPTY = {
  issues: [] as AppIssue[],
  baseline: new Set<string>(),
  notes: [] as AppIssue[],
  links: [] as AppIssue[],
  filter: "new" as IssueFilter,
  code: null as AppIssueCode | null,
  attention: false,
};

let flashTimer: ReturnType<typeof setTimeout> | null = null;

function stopFlash(): void {
  if (flashTimer !== null) clearTimeout(flashTimer);
  flashTimer = null;
}

/** The document a late answer still belongs to; a load or clear since leaves it to nobody. */
let documents = 0;

/** Which document the issues are of now, for an answer that has to know it is still the same one. */
export function issuesDocument(): number {
  return documents;
}

/** `baseline` with the keys of `issues`; itself when it holds them all. */
function withKeys(baseline: Set<string>, issues: AppIssue[]): Set<string> {
  const keys = issues.map(issueKey);
  return keys.every((key) => baseline.has(key)) ? baseline : new Set([...baseline, ...keys]);
}

export const useIssuesStore = create<IssuesState>((set, get) => ({
  ...EMPTY,

  setFilter(filter) {
    set({ filter });
  },

  setCode(code) {
    set({ code });
  },

  load(issues) {
    documents++;
    stopFlash();
    set({
      ...EMPTY,
      issues,
      baseline: new Set(issues.filter((issue) => !issue.note).map(issueKey)),
      notes: issues.filter((issue) => issue.note),
    });
  },

  clear() {
    documents++;
    stopFlash();
    set(EMPTY);
  },

  setFindings(findings) {
    const { baseline, links, notes } = get();
    const alone = links.length === 0 && notes.length === 0;
    const damaged = findings.filter((finding) => finding.code === "entry_skipped");
    set({
      issues: alone ? findings : [...links, ...findings, ...notes],
      baseline: withKeys(baseline, damaged),
    });
  },

  warmed(findings) {
    const { issues, baseline } = get();
    const shown = new Set(issues.map(issueKey));
    const added = findings.filter((finding) => !shown.has(issueKey(finding)));
    if (added.length === 0) return;
    set({
      issues: [...added, ...issues],
      baseline: withKeys(baseline, added),
    });
  },

  setNotes(code, notes, arrived = false) {
    const { notes: standing, issues, baseline } = get();
    const current = standing.filter((note) => note.code === code);
    const same =
      current.length === notes.length &&
      current.every(
        (note, i) => issueKey(note) === issueKey(notes[i]) && sameMessage(note, notes[i]),
      );
    if (same) return;
    set({
      notes: [...standing.filter((note) => note.code !== code), ...notes],
      issues: [...issues.filter((issue) => issue.code !== code), ...notes],
      baseline: arrived ? withKeys(baseline, notes) : baseline,
    });
  },

  setLinks(links) {
    const { links: standing, issues } = get();
    if (standing.length === 0 && links.length === 0) return;
    set({ links, issues: [...links, ...issues.filter((issue) => !standing.includes(issue))] });
  },

  flash() {
    stopFlash();
    set({ attention: true });
    flashTimer = setTimeout(() => {
      flashTimer = null;
      set({ attention: false });
    }, FLASH_MS);
  },

  settle() {
    stopFlash();
    if (get().attention) set({ attention: false });
  },
}));

/** The issues since load, and how many of them are errors, for the badge and the dock's tab. */
export function useFreshIssues(): { fresh: AppIssue[]; errors: number } {
  const issues = useIssuesStore((s) => s.issues);
  const baseline = useIssuesStore((s) => s.baseline);
  const fresh = newIssues(issues, baseline);
  return { fresh, errors: fresh.filter((i) => i.severity === "error").length };
}

/** The issues no edit is answerable for: they were there when the save opened. */
export function baselineIssues(issues: AppIssue[], baseline: ReadonlySet<string>): AppIssue[] {
  return issues.filter((issue) => baseline.has(issueKey(issue)));
}

/** The issues since load: everything the baseline does not hold. */
export function newIssues(issues: AppIssue[], baseline: ReadonlySet<string>): AppIssue[] {
  return issues.filter((issue) => !baseline.has(issueKey(issue)));
}

export function filteredIssues(
  issues: AppIssue[],
  baseline: ReadonlySet<string>,
  filter: IssueFilter,
  code: AppIssueCode | null,
): AppIssue[] {
  const byFilter =
    filter === "new"
      ? newIssues(issues, baseline)
      : filter === "baseline"
        ? baselineIssues(issues, baseline)
        : issues;
  return code === null ? byFilter : byFilter.filter((issue) => issue.code === code);
}

/** Opens the Issues tab on the list `filter` shows, of one `code` or every code, and flashes it. */
export function showIssues(filter: IssueFilter, code: AppIssueCode | null = null): void {
  const layout = useLayoutStore.getState();
  layout.setTab("issues");
  layout.expandDock();
  const issues = useIssuesStore.getState();
  issues.setFilter(filter);
  issues.setCode(code);
  issues.flash();
}

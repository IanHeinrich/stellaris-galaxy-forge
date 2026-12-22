import { create } from "zustand";
import { onCrashed } from "../api/events";
import * as ipc from "../api/ipc";
import { useFileSessionStore } from "./fileSessionStore";
import { useLanguageStore } from "./languageStore";
import { latest } from "./reads";

export interface ProblemReportState {
  /** Whether the dialog with the report is open. */
  open: boolean;
  /** The report as it is shown and copied; null until the shell has written it. */
  report: string | null;
  /** Why the report, or one of the dialog's buttons, failed. */
  error: string | null;
  /** Whether the report shown has been copied. */
  copied: boolean;
  /** A crash the app lives on from, until the player closes its dialog. */
  crash: { editIncomplete: boolean } | null;
  /** Whether the notice that the previous run crashed is up. */
  crashedLastTime: boolean;

  /** Follows the shell's crashes, and asks once whether the previous run crashed. */
  start(): Promise<void>;
  /** Tells the player of a crash, and whether it may have cut a change to the open document short. */
  noteCrash(): Promise<void>;
  closeCrash(): void;
  dismissCrashedLastTime(): void;
  /** Opens the dialog and has the shell write the report; the notice or dialog that led here closes. */
  openReport(): Promise<void>;
  closeReport(): void;
  copy(): Promise<void>;
  openLogFolder(): Promise<void>;
  /** Copies the report, then opens the Workshop page's bug reports to post it in. */
  openBugReports(): Promise<void>;
  /** Copies the report, then opens a new issue on GitHub to paste it into. */
  openNewIssue(): Promise<void>;
}

const reads = latest();

export const useProblemReportStore = create<ProblemReportState>((set, get) => {
  /** Runs what a button of the dialog asks for; a failure shows in the dialog. */
  const attempt = async (act: () => Promise<void>) => {
    set({ error: null });
    try {
      await act();
    } catch (e) {
      set({ error: ipc.errorMessage(e) });
    }
  };

  const copyReport = async () => {
    const { report } = get();
    if (report === null) return;
    await navigator.clipboard.writeText(report);
    set({ copied: true });
  };

  /** Copies the report where there is one, then runs `openPage`; without a report the page still opens. */
  const copyThenOpen = (openPage: () => Promise<void>) =>
    attempt(async () => {
      await copyReport();
      await openPage();
    });

  return {
    open: false,
    report: null,
    error: null,
    copied: false,
    crash: null,
    crashedLastTime: false,

    async start() {
      try {
        await onCrashed(() => void get().noteCrash());
        if (await ipc.crashedLastTime()) set({ crashedLastTime: true });
      } catch {
        // The Help menu's report still works.
      }
    },

    async noteCrash() {
      if (get().crash === null) set({ crash: { editIncomplete: false } });
      if (useFileSessionStore.getState().status !== "ready") return;
      const editIncomplete = await ipc.editCrashed().catch(() => false);
      if (editIncomplete && get().crash !== null) set({ crash: { editIncomplete } });
    },

    closeCrash() {
      set({ crash: null });
    },

    dismissCrashedLastTime() {
      set({ crashedLastTime: false });
    },

    async openReport() {
      const mine = reads.next();
      set({
        open: true,
        report: null,
        error: null,
        copied: false,
        crash: null,
        crashedLastTime: false,
      });
      try {
        const report = await ipc.problemReport(useLanguageStore.getState().text);
        if (reads.is(mine)) set({ report });
      } catch (e) {
        if (reads.is(mine)) set({ error: ipc.errorMessage(e) });
      }
    },

    closeReport() {
      reads.next();
      set({ open: false, report: null, error: null, copied: false });
    },

    async copy() {
      await attempt(copyReport);
    },

    openLogFolder: () => attempt(ipc.openLogFolder),
    openBugReports: () => copyThenOpen(() => ipc.openUrl(ipc.BUG_REPORTS_URL)),
    openNewIssue: () => copyThenOpen(ipc.openNewIssue),
  };
});

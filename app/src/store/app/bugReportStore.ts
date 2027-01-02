import { create, type StoreApi } from "zustand";
import { onBugReportPhase, onCrashed, onLink } from "../../api/events";
import * as ipc from "../../api/ipc";
import type { BugPlace } from "../../generated/BugPlace";
import type { BugReportFailure } from "../../generated/BugReportFailure";
import type { BugReportFile } from "../../generated/BugReportFile";
import type { BugReportFileKind } from "../../generated/BugReportFileKind";
import type { BugReportOutcome } from "../../generated/BugReportOutcome";
import type { BugReportPhase } from "../../generated/BugReportPhase";
import type { MissingFile } from "../../generated/MissingFile";
import { postedReport } from "../../lib/bugReportCopy";
import { t } from "../../lib/i18n/index";
import { useFileSessionStore } from "../fileSessionStore";
import { documentLoading } from "../file/fileSessionStore.saveGate";
import { chosenFolders } from "../gameDataStore";
import { useLanguageStore } from "./languageStore";
import { ask } from "../questionStore";
import { latest } from "../reads";
import { useUpdateStore } from "./updateStore";

/** What the player fills in. */
export interface BugForm {
  what: string;
  before: string;
  /** Null until the player says. */
  place: BugPlace | null;
  contact: string;
  /** The files the player unticked. */
  left: readonly BugReportFileKind[];
}

/** Where the report in the dialog has got to. */
export type BugReportStage =
  | { at: "form"; stopped: BugReportFailure | "cancelled" | null }
  | { at: "sending"; phase: BugReportPhase; cancelling: boolean }
  | { at: "sent"; number: string; missing: readonly MissingFile[] };

export interface BugReportState {
  /** Whether the dialog with the report is open. */
  open: boolean;
  /** Kept while the app runs, until a report with it is sent. */
  form: BugForm;
  stage: BugReportStage;
  /** Whether Send was pressed with an answer missing, which the form then points out. */
  incomplete: boolean;
  /** The files there are to send; null until the shell has looked. */
  files: readonly BugReportFile[] | null;
  /** Whether a file is open that the shell couldn't read, so the report goes without it. */
  openFileUnread: boolean;
  /** The report as it is shown and sent; null until the shell has written it. */
  report: string | null;
  /** Why the report, or one of the dialog's buttons, failed. */
  error: string | null;
  /** Whether what Copy copies now, the report or its number, has been copied. */
  copied: boolean;
  /** A crash the app lives on from, until the player closes its dialog. */
  crash: { editIncomplete: boolean } | null;
  /** Whether the notice that the previous run crashed is up. */
  crashedLastTime: boolean;

  /**
   * Follows the shell's crashes and the links opened, and asks once whether the previous run
   * crashed and whether a link started this one.
   */
  start(): Promise<void>;
  /** Tells the player of a crash, and whether it may have cut a change to the open document short. */
  noteCrash(): Promise<void>;
  closeCrash(): void;
  dismissCrashedLastTime(): void;
  /** Opens the dialog and has the shell write the report; the notice or dialog that led here closes. */
  openReport(): Promise<void>;
  closeReport(): void;
  fill(answers: Partial<Omit<BugForm, "left">>): void;
  /** Ticks or unticks a file. */
  setFile(kind: BugReportFileKind, sent: boolean): void;
  /** Sends the report and follows it; with an answer missing it only points that out. */
  send(): Promise<void>;
  /** Stops the report on its way. */
  cancelSend(): Promise<void>;
  /** Whether the app may close: true at once, or what the player says while a report is sent. */
  confirmLeave(): Promise<boolean>;
  /** Copies the report with what the player typed, and its number once it is sent. */
  copy(): Promise<void>;
  openLogFolder(): Promise<void>;
  /** Copies the report, then opens the Workshop page's bug reports to post it in. */
  openBugReports(): Promise<void>;
  /** Copies the report, then opens a new issue on GitHub to paste it into. */
  openNewIssue(): Promise<void>;
}

const reads = latest();

const EMPTY_FORM: BugForm = { what: "", before: "", place: null, contact: "", left: [] };
const UNSENT: BugReportStage = { at: "form", stopped: null };

/** Whether the shell is still writing the report or looking for its files. */
const isReading = ({ files, report, error }: BugReportState) =>
  files === null || (report === null && error === null);

/** Whether there is a report to send, whatever the player has yet to fill in. */
export const canSend = (s: BugReportState) => s.stage.at === "form" && !isReading(s);

/** The first answer the report can't go without that the player has yet to give. */
export const missingAnswer = ({ form }: Pick<BugReportState, "form">): "what" | "place" | null => {
  if (form.what.trim() === "") return "what";
  return form.place === null ? "place" : null;
};

/** The files the dialog offers: Stellaris's log only for a bug seen in Stellaris. */
export const offeredFiles = ({ files, form }: Pick<BugReportState, "files" | "form">) =>
  (files ?? []).filter((file) => file.kind !== "game-log" || form.place === "game");

/** Resolves once `holds` is true of `store`. */
const until = <T>(store: StoreApi<T>, holds: (state: T) => boolean) =>
  new Promise<void>((resolve) => {
    if (holds(store.getState())) return resolve();
    const stop = store.subscribe((state) => {
      if (!holds(state)) return;
      stop();
      resolve();
    });
  });

/** What the dialog shows once sending ended with `outcome`. */
function stageAfter(outcome: BugReportOutcome): BugReportStage {
  switch (outcome.outcome) {
    case "sent":
      return { at: "sent", number: outcome.number, missing: outcome.missing };
    case "cancelled":
      return { at: "form", stopped: "cancelled" };
    case "not_sent":
      return { at: "form", stopped: outcome.failure };
  }
}

export const useBugReportStore = create<BugReportState>((set, get) => {
  /** Runs what a button of the dialog asks for; a failure shows in the dialog. */
  const attempt = async (act: () => Promise<void>) => {
    set({ error: null });
    try {
      await act();
    } catch (e) {
      set({ error: ipc.errorMessage(e) });
    }
  };

  const copyShown = async () => {
    const { form, report, stage } = get();
    const text = stage.at === "sent" ? stage.number : postedReport(form, report);
    if (text === "") return;
    await navigator.clipboard.writeText(text);
    set({ copied: true });
  };

  /** Copies the report where there is one, then runs `openPage`; without a report the page still opens. */
  const copyThenOpen = (openPage: () => Promise<void>) =>
    attempt(async () => {
      await copyShown();
      await openPage();
    });

  /** Opens the form when a link asks for it, over whatever else is open. */
  const followLink = async () => {
    if (!(await ipc.takeLink().catch(() => false))) return;
    // An update ends the app, and with it what the player typed.
    await until(useUpdateStore, (s) => s.status !== "installing");
    // The report needs the document, which these keep from it.
    await until(
      useFileSessionStore,
      (s) => !(documentLoading(s) || s.settling || s.rereading || s.saving),
    );
    const { open, crash } = get();
    if (open) return;
    const opening = get().openReport();
    // The player didn't come from its dialog, so it waits under the form.
    set({ crash });
    await opening;
  };

  return {
    open: false,
    form: EMPTY_FORM,
    stage: UNSENT,
    incomplete: false,
    files: null,
    openFileUnread: false,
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
      await onLink(() => void followLink()).catch(() => undefined);
      await followLink();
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
      set({ open: true, crash: null, crashedLastTime: false });
      // The report on its way is the one to show.
      if (get().stage.at === "sending") return;
      const mine = reads.next();
      set({
        stage: UNSENT,
        incomplete: false,
        files: null,
        openFileUnread: false,
        report: null,
        error: null,
        copied: false,
      });
      const readFiles = async () => {
        // The report can go without files.
        const files = await ipc.bugReportFiles(chosenFolders()).catch(() => []);
        const { status, path } = useFileSessionStore.getState();
        const isOpen = status === "ready" && path !== null;
        const openFileUnread = isOpen && !files.some((file) => file.kind === "document");
        if (reads.is(mine)) set({ files, openFileUnread });
      };
      const reading = readFiles();
      try {
        const report = await ipc.bugReport(useLanguageStore.getState().text);
        if (reads.is(mine)) set({ report });
      } catch (e) {
        if (reads.is(mine)) set({ error: ipc.errorMessage(e) });
      }
      await reading;
    },

    closeReport() {
      reads.next();
      set({ open: false, files: null, report: null, error: null, copied: false });
    },

    fill(answers) {
      set(({ form }) => ({ form: { ...form, ...answers }, copied: false }));
    },

    setFile(kind, sent) {
      set(({ form }) => {
        const left = form.left.filter((other) => other !== kind);
        return { form: { ...form, left: sent ? left : [...left, kind] } };
      });
    },

    async send() {
      const before = get();
      const { form, report } = before;
      const { place, left, ...typed } = form;
      if (!canSend(before)) return;
      if (missingAnswer(before) !== null || place === null) {
        set({ incomplete: true });
        return;
      }
      const kinds = offeredFiles(before).map((file) => file.kind);
      set({
        stage: { at: "sending", phase: { phase: "connecting" }, cancelling: false },
        error: null,
        copied: false,
      });
      let stop = () => {};
      try {
        stop = await onBugReportPhase((phase) => {
          const { stage } = get();
          if (stage.at === "sending") set({ stage: { ...stage, phase } });
        });
        // The shell had nothing to cancel yet.
        const { stage } = get();
        if (stage.at === "sending" && stage.cancelling) {
          set({ stage: stageAfter({ outcome: "cancelled" }) });
          return;
        }
        const outcome = await ipc.sendBugReport(
          {
            ...typed,
            place,
            report: report ?? "",
            language: useLanguageStore.getState().text,
            files: kinds.filter((kind) => !left.includes(kind)),
          },
          chosenFolders(),
        );
        set({ stage: stageAfter(outcome) });
        if (outcome.outcome === "sent") set({ form: EMPTY_FORM, incomplete: false });
      } catch (e) {
        set({ stage: UNSENT, error: ipc.errorMessage(e) });
      } finally {
        stop();
      }
    },

    async cancelSend() {
      const { stage } = get();
      if (stage.at !== "sending" || stage.cancelling) return;
      set({ stage: { ...stage, cancelling: true } });
      try {
        await ipc.cancelBugReport();
      } catch {
        // The report goes on, and Cancel can be pressed again.
        const now = get().stage;
        if (now.at === "sending") set({ stage: { ...now, cancelling: false } });
      }
    },

    async confirmLeave() {
      if (get().stage.at !== "sending") return true;
      // It belongs to the app: another document opening leaves it up.
      const answer = await ask(
        {
          title: t("chrome.report.leave"),
          text: [t("chrome.report.leave_text")],
          cancel: t("chrome.report.leave_cancel"),
          answers: [{ answer: "stop", label: t("chrome.report.leave_ok") }],
        },
        "app",
      );
      return answer === "stop";
    },

    async copy() {
      await attempt(copyShown);
    },

    openLogFolder: () => attempt(ipc.openLogFolder),
    openBugReports: () => copyThenOpen(() => ipc.openUrl(ipc.BUG_REPORTS_URL)),
    openNewIssue: () => copyThenOpen(ipc.openNewIssue),
  };
});

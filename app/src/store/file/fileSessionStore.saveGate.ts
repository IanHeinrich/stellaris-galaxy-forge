import type { StoreApi } from "zustand";
import * as ipc from "../../api/ipc";
import { documentCapabilities } from "../../lib/capabilities";
import type { Issue } from "../../generated/Issue";
import { t, type MessageKey } from "../../lib/i18n/index";
import { blocksSave, issueMessage, type AppIssue } from "../../lib/issues";
import { turnedOffLines } from "../../lib/knownProblems";
import { CLOUD_SAVE_ANYWAY } from "../../lib/sessionCopy";
import type {
  ChangedOnDiskAnswer,
  FileSessionState,
  SaveAnywayPrompt,
  SaveIssuesAnswer,
} from "../fileSessionStore";
import { commitTyped, editsSettled } from "../editor/editQueue";
import { useLayoutStore } from "../app/layoutStore";
import { issueKey, issuesDocument, newIssues, showIssues, useIssuesStore } from "../issuesStore";
import { stillSo } from "../questionStore";
import { useKnownProblemsStore } from "./knownProblemsStore";

export type SessionApi = Pick<StoreApi<FileSessionState>, "getState" | "setState" | "subscribe"> & {
  /** What the player agreed to for the save under way, which starts its questions over after an edit. */
  agreed?: Set<string>;
};

type SaveGateActions = Pick<
  FileSessionState,
  | "answerSaveIssues"
  | "answerChangedOnDisk"
  | "answerSaveAnyway"
  | "resumePausedSave"
  | "dismissPausedSave"
>;

/** What the user says to the questions a save asks before it writes. */
export function saveGateActions({ getState, setState }: SessionApi): SaveGateActions {
  return {
    answerSaveIssues(answer) {
      const prompt = getState().saveIssuesPrompt;
      if (prompt === null) return;
      setState({ saveIssuesPrompt: null });
      prompt.resolve(answer);
    },

    answerChangedOnDisk(answer) {
      const prompt = getState().changedOnDiskPrompt;
      if (prompt === null) return;
      setState({ changedOnDiskPrompt: null });
      prompt.resolve(answer);
    },

    answerSaveAnyway(ok) {
      const prompt = getState().saveAnywayPrompt;
      if (prompt === null) return;
      prompt.resolve(ok);
      setState({ saveAnywayPrompt: null });
    },

    async resumePausedSave() {
      const { pausedSave, dismissedIssues } = getState();
      if (pausedSave === null) return;
      setState({
        pausedSave: null,
        dismissedIssues: [...new Set([...dismissedIssues, ...pausedSave.keys])],
      });
      await pausedSave.resume();
    },

    dismissPausedSave() {
      if (getState().pausedSave !== null) setState({ pausedSave: null });
    },
  };
}

/**
 * Resolves true when the document may be saved with the warnings and errors its edits caused: every
 * one of them was already agreed to, or the user agreed now. A scenario taken from a save has no
 * file until its first save, which asks about them all. `resume` is the save itself, kept for the bar
 * the Issues tab shows when the user goes to look at them instead.
 */
export async function confirmIssues(
  { getState, setState }: SessionApi,
  resume: () => Promise<void>,
): Promise<boolean> {
  const { dismissedIssues, saveIssuesPrompt, fromSave, path } = getState();
  if (saveIssuesPrompt !== null) return false;
  const { issues, baseline } = useIssuesStore.getState();
  const all = fromSave && path === null;
  const unresolved = (all ? issues : newIssues(issues, baseline)).filter(blocksSave);
  const keys = unresolved.map(issueKey);
  if (keys.every((key) => dismissedIssues.includes(key))) return true;
  const count = unresolved.length;
  const answer = await stillSo(
    new Promise<SaveIssuesAnswer>((resolve) => {
      setState({ saveIssuesPrompt: { count, issues: unresolved, resolve } });
    }),
  );
  if (answer === "save") {
    setState({ dismissedIssues: [...new Set([...dismissedIssues, ...keys])] });
    return true;
  }
  if (answer === "review") {
    // The player may be on the way out of the document from one of these, which cover the tab.
    useLayoutStore.getState().hideOpenDialog();
    useLayoutStore.getState().hideScenarioDialog();
    showIssues(all ? "all" : "new");
    setState({ pausedSave: { count, keys, resume } });
  }
  return false;
}

/**
 * Resolves true when the document may be saved with the edits it has had since the last save that
 * are turned off now: there are none, the user agreed to these, or agrees now. A check that fails
 * asks too.
 */
export async function confirmTurnedOff(session: SessionApi): Promise<boolean> {
  const { getState, setState } = session;
  const edits = await ipc.turnedOffEdits().catch(() => null);
  if (edits === null) return askUnchecked(session, "status.check_failed.turned_off");
  if (edits.length === 0) return true;
  const agreed = JSON.stringify([edits, useKnownProblemsStore.getState().problems]);
  if (getState().turnedOffAcknowledged === agreed) return true;
  const ok = await askSaveAnyway(session, {
    title: "status.turned_off.title",
    question: "status.turned_off.question",
    args: { n: edits.length, edits: turnedOffLines(edits).join("\n\n") },
  });
  if (ok) setState({ turnedOffAcknowledged: agreed });
  return ok;
}

/**
 * Resolves true when the document may be saved over its own file: no crash may have left it half
 * changed, or the user agrees now. A check that fails asks too.
 */
export async function confirmEditCrashed(session: SessionApi): Promise<boolean> {
  const crashed = await ipc.editCrashed().catch(() => null);
  if (crashed === null) return askUnchecked(session, "status.check_failed.edit_crashed");
  if (!crashed) return true;
  return askSaveAnyway(session, {
    title: "status.edit_crashed.title",
    question: "status.edit_crashed.question",
  });
}

/** Resolves true when `path` may be written: already acknowledged this session, or the user agreed now. */
export async function confirmCloudWrite(session: SessionApi, path: string): Promise<boolean> {
  const { getState, setState } = session;
  if (getState().cloudAcknowledged === path) return true;
  const ok = await askSaveAnyway(session, {
    title: "status.cloud_save.title",
    question: CLOUD_SAVE_ANYWAY,
  });
  if (ok) setState({ cloudAcknowledged: path });
  return ok;
}

/** Whether a document is on its way in: the open one has made room for it, or stays until it lands. */
export function documentLoading({
  status,
  loadingName,
  settling,
}: Pick<FileSessionState, "status" | "loadingName" | "settling">): boolean {
  return status === "loading" || (loadingName !== null && !settling);
}

/**
 * Whether a save or a restore has to wait: one is asking its questions, or the file is being read
 * again, or another document is loading.
 */
export function savesHeld(state: FileSessionState): boolean {
  return state.checkingSave || state.rereading || documentLoading(state);
}

/**
 * Runs `ask`, the questions a save asks before it writes, holding `checkingSave` meanwhile so a
 * second save does nothing until they are answered. Resolves what `ask` resolves, or null when
 * another save is still asking, or when the document was closed, replaced or read again meanwhile,
 * or is being read again now. It asks once the edits on their way have landed, since a question
 * goes when one lands under it.
 */
export async function checkSave<T>(
  { getState, setState }: SessionApi,
  ask: () => Promise<T>,
): Promise<T | null> {
  if (savesHeld(getState())) return null;
  const mine = issuesDocument();
  setState({ checkingSave: true });
  try {
    commitTyped();
    await editsSettled();
    if (mine !== issuesDocument()) return null;
    const answer = await ask();
    return mine === issuesDocument() && !getState().rereading ? answer : null;
  } finally {
    setState({ checkingSave: false });
  }
}

/**
 * Resolves true when the document may be written while Stellaris runs: it is not a file the game
 * writes, the game is not running, the user agreed for this run of the game, or agrees now.
 * A check that fails asks too.
 */
export async function confirmGameRunning(session: SessionApi): Promise<boolean> {
  const { getState, setState } = session;
  if (!documentCapabilities(getState()).game_writes) return true;
  const pid = await ipc.stellarisPid().catch(() => undefined);
  if (pid === undefined) return askUnchecked(session, "status.check_failed.game_running");
  if (pid === null || getState().gameAcknowledged === pid) return true;
  const ok = await askSaveAnyway(session, {
    title: "status.game_running.title",
    question: "status.game_running.question",
  });
  if (ok) setState({ gameAcknowledged: pid });
  return ok;
}

/** Resolves true when the document may be written though a check failed, as `question` says. */
export function askUnchecked(session: SessionApi, question: MessageKey): Promise<boolean> {
  return askSaveAnyway(session, { title: "status.check_failed.title", question });
}

/** Resolves true when the save may be written with `findings`, links its edits left disagreeing. */
export function confirmDisagreeingLinks(session: SessionApi, findings: Issue[]): Promise<boolean> {
  const asking = {
    title: "status.links_disagree.title",
    question: "status.links_disagree.question",
    args: { findings: listed(findings) },
  } as const;
  return askSaveAnyway(session, asking, findings);
}

/** Resolves true when a save refused for `findings` is to be written as a copy. */
export function confirmCopy(session: SessionApi, findings: Issue[]): Promise<boolean> {
  const broken = findings.filter((finding) => finding.severity === "error");
  const asking = {
    title: "status.links_broken.title",
    question: "status.links_broken.question",
    args: { findings: listed(broken) },
    ok: "status.links_broken.copy",
    focus: "ok",
  } as const;
  return askSaveAnyway(session, asking, broken);
}

/** How many findings a prompt spells out before it counts the rest. */
export const LISTED = 3;

/** What `findings` say, a line each. */
function listed(findings: AppIssue[]): string {
  const lines = findings.slice(0, LISTED).map(issueMessage);
  return [...lines, ...moreThanListed(findings.length)].join("\n");
}

/** The line that counts what a prompt over `n` findings leaves out, or none. */
export function moreThanListed(n: number): string[] {
  return n > LISTED ? [t("status.links.more", { n: n - LISTED })] : [];
}

type SaveAnywayQuestion = Pick<SaveAnywayPrompt, "title" | "question" | "more" | "args"> &
  Partial<Pick<SaveAnywayPrompt, "ok" | "focus">>;

/**
 * Asks before a write, offering Save anyway and Cancel, with Cancel in focus, unless `asking` says
 * otherwise. False while one is already asking, and when the prompt is cleared unanswered, as
 * another document, a reload of this one or an edit does. True without asking when this save has
 * asked it before and the player agreed, about the same `subject` when it names one.
 */
export async function askSaveAnyway(
  { getState, setState, subscribe, agreed }: SessionApi,
  asking: SaveAnywayQuestion,
  subject: Issue[] = [],
): Promise<boolean> {
  const key = JSON.stringify([asking, subject]);
  if (agreed?.has(key)) return true;
  if (getState().saveAnywayPrompt !== null) return false;
  const answered = new Promise<boolean>((resolve) => {
    const prompt: SaveAnywayPrompt = {
      ok: "status.save_anyway.ok",
      focus: "cancel",
      ...asking,
      resolve,
    };
    const unsubscribe = subscribe((state) => {
      if (state.saveAnywayPrompt === prompt) return;
      unsubscribe();
      resolve(false);
    });
    setState({ saveAnywayPrompt: prompt });
  });
  const ok = (await stillSo(answered)) === true;
  if (ok) agreed?.add(key);
  return ok;
}

/** What the user says to a save refused because something else wrote its file; cancel while one is already asking. */
export async function askChangedOnDisk({
  getState,
  setState,
}: SessionApi): Promise<ChangedOnDiskAnswer> {
  if (getState().changedOnDiskPrompt !== null) return "cancel";
  const answered = new Promise<ChangedOnDiskAnswer>((resolve) =>
    setState({ changedOnDiskPrompt: { resolve } }),
  );
  return (await stillSo(answered)) ?? "cancel";
}

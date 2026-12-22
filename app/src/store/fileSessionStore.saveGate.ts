import { confirm } from "@tauri-apps/plugin-dialog";
import type { StoreApi } from "zustand";
import * as ipc from "../api/ipc";
import { documentCapabilities } from "../lib/capabilities";
import type { Issue } from "../generated/Issue";
import { t, type MessageArgs, type MessageKey } from "../lib/i18n";
import { blocksSave, issueMessage } from "../lib/issues";
import { CLOUD_SAVE_ANYWAY } from "../lib/sessionCopy";
import type { ChangedOnDiskAnswer, FileSessionState, SaveIssuesAnswer } from "./fileSessionStore";
import { issueKey, useIssuesStore } from "./issuesStore";
import { useLayoutStore } from "./layoutStore";

export type SessionApi = Pick<StoreApi<FileSessionState>, "getState" | "setState">;

type SaveGateActions = Pick<
  FileSessionState,
  "answerSaveIssues" | "answerChangedOnDisk" | "resumePausedSave" | "dismissPausedSave"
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
 * Resolves true when the document may be saved with its warnings and errors: every one of them
 * was already agreed to, or the user agreed now. `resume` is the save itself, kept for the bar
 * the Issues tab shows when the user goes to look at them instead.
 */
export async function confirmIssues(
  { getState, setState }: SessionApi,
  resume: () => Promise<void>,
): Promise<boolean> {
  const { dismissedIssues, saveIssuesPrompt } = getState();
  if (saveIssuesPrompt !== null) return false;
  const unresolved = useIssuesStore.getState().issues.filter(blocksSave);
  const keys = unresolved.map(issueKey);
  if (keys.every((key) => dismissedIssues.includes(key))) return true;
  const count = unresolved.length;
  const answer = await new Promise<SaveIssuesAnswer>((resolve) => {
    setState({ saveIssuesPrompt: { count, resolve } });
  });
  if (answer === "save") {
    setState({ dismissedIssues: [...new Set([...dismissedIssues, ...keys])] });
    return true;
  }
  if (answer === "review") {
    const layout = useLayoutStore.getState();
    layout.setTab("issues");
    layout.expandDock();
    useIssuesStore.getState().flash();
    setState({ pausedSave: { count, keys, resume } });
  }
  return false;
}

/** Resolves true when `path` may be written: already acknowledged this session, or the user agreed now. */
export async function confirmCloudWrite(
  { getState, setState }: SessionApi,
  path: string,
): Promise<boolean> {
  if (getState().cloudAcknowledged === path) return true;
  const ok = await askSaveAnyway(CLOUD_SAVE_ANYWAY, "status.cloud_save.title");
  if (ok) setState({ cloudAcknowledged: path });
  return ok;
}

/**
 * Runs `ask`, the questions a save asks before it writes, holding `checkingSave` meanwhile so a
 * second save does nothing until they are answered. Resolves what `ask` resolves.
 */
export async function checkSave<T>({ setState }: SessionApi, ask: () => Promise<T>): Promise<T> {
  setState({ checkingSave: true });
  try {
    return await ask();
  } finally {
    setState({ checkingSave: false });
  }
}

/**
 * Resolves true when the document may be written while Stellaris runs: it is not a file the game
 * writes, the game is not running, the user agreed for this run of the game, or agrees now.
 */
export async function confirmGameRunning({ getState, setState }: SessionApi): Promise<boolean> {
  if (!documentCapabilities(getState()).game_writes) return true;
  const pid = await ipc.stellarisPid().catch(() => null);
  if (pid === null || getState().gameAcknowledged === pid) return true;
  const ok = await askSaveAnyway("status.game_running.question", "status.game_running.title");
  if (ok) setState({ gameAcknowledged: pid });
  return ok;
}

/** Resolves true when the save may be written with `findings`, links its edits left disagreeing. */
export function confirmDisagreeingLinks(findings: Issue[]): Promise<boolean> {
  return askSaveAnyway("status.links_disagree.question", "status.links_disagree.title", {
    findings: listed(findings),
  });
}

/** Resolves true when a save refused for `findings` is to be written as a copy. */
export function confirmCopy(findings: Issue[]): Promise<boolean> {
  const broken = findings.filter((finding) => finding.severity === "error");
  return askSaveAnyway(
    "status.links_broken.question",
    "status.links_broken.title",
    { findings: listed(broken) },
    "status.links_broken.copy",
  );
}

/** How many findings a prompt spells out before it counts the rest. */
const LISTED = 3;

/** What `findings` say, a line each. */
function listed(findings: Issue[]): string {
  const lines = findings.slice(0, LISTED).map(issueMessage);
  const more = findings.length - LISTED;
  return [...lines, ...(more > 0 ? [t("status.links.more", { n: more })] : [])].join("\n");
}

/** Asks `question` under `title` before a write, offering `ok` (Save anyway) and Cancel. */
function askSaveAnyway(
  question: MessageKey,
  title: MessageKey,
  args?: MessageArgs,
  ok: MessageKey = "status.save_anyway.ok",
): Promise<boolean> {
  return confirm(t(question, args), {
    title: t(title),
    kind: "warning",
    okLabel: t(ok),
    cancelLabel: t("status.save_anyway.cancel"),
  });
}

/** What the user says to a save refused because something else wrote its file; cancel while one is already asking. */
export function askChangedOnDisk({ getState, setState }: SessionApi): Promise<ChangedOnDiskAnswer> {
  if (getState().changedOnDiskPrompt !== null) return Promise.resolve("cancel");
  return new Promise((resolve) => setState({ changedOnDiskPrompt: { resolve } }));
}

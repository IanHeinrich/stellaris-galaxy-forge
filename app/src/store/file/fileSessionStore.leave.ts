import { documentName } from "../../lib/backups";
import { t } from "../../lib/i18n/index";
import { commitTyped, editsSettled, editsWaiting } from "../editor/editQueue";
import type { FileSessionState } from "../fileSessionStore";
import { issuesDocument } from "../issuesStore";
import { ask, documentMark } from "../questionStore";
import type { SessionApi } from "./fileSessionStore.saveGate";

/** One leaving of the open document, held across the steps it takes. */
export interface Leaving {
  /** The document as it stood when the player said to go without saving; null until they do. */
  without: number | null;
}

export const newLeaving = (): Leaving => ({ without: null });

type LeaveActions = Pick<FileSessionState, "confirmDiscard" | "leave">;

/** Resolves once no write of the open document is in flight. */
function saveSettled({ getState, subscribe }: SessionApi): Promise<void> {
  return new Promise((resolve) => {
    if (!getState().saving) {
      resolve();
      return;
    }
    const unsubscribe = subscribe((state) => {
      if (state.saving) return;
      unsubscribe();
      resolve();
    });
  });
}

/** The question everything that leaves the open document asks while it has unsaved changes. */
export function leaveActions(session: SessionApi): LeaveActions {
  const { getState, setState } = session;

  function askLeave(): Promise<"discard" | "save" | null> {
    const save = getState().path === null ? "status.leave.save_as" : "status.leave.save";
    return ask({
      title: t("status.leave.title", { name: documentName(getState()) }),
      text: [t("status.leave.text")],
      answers: [
        { answer: "discard", label: t("status.leave.discard") },
        { answer: "save", label: t(save) },
      ],
    });
  }

  /** Saves, and says why where that failed: the player is looking at the way out, not the status bar. */
  async function saveOnTheWay(): Promise<void> {
    const { saveError: standing } = getState();
    setState({ saveError: null });
    await getState().save();
    const { saveError, dirty } = getState();
    if (saveError === null) {
      // It was never written, so the failure before it stands.
      if (dirty) setState({ saveError: standing });
      return;
    }
    await ask({
      title: t("status.leave.not_saved", { name: documentName(getState()) }),
      text: [saveError],
      cancel: null,
      answers: [{ answer: "ok", label: t("chrome.known_problems.ok") }],
    });
  }

  return {
    async confirmDiscard(leaving) {
      return (await getState().leave(async () => undefined, leaving)) !== null;
    },

    async leave(go, leaving = newLeaving()) {
      commitTyped();
      let mine: number | null = null;
      let saved = false;
      for (;;) {
        await editsSettled();
        await saveSettled(session);
        // Nothing is awaited from here to `go`, so no edit or save lands between the two.
        if (editsWaiting() || getState().saving) continue;
        mine ??= issuesDocument();
        if (mine !== issuesDocument()) return null;
        if (!getState().dirty || leaving.without === documentMark()) return { left: await go() };
        if (saved) return null;
        const mark = documentMark();
        const answer = await askLeave();
        if (answer === null) return null;
        if (answer === "discard") {
          leaving.without = mark;
          continue;
        }
        if (getState().dirty) await saveOnTheWay();
        saved = true;
      }
    },
  };
}

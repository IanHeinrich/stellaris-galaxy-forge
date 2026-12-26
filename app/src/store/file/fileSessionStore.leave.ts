import { documentName } from "../../lib/backups";
import { t } from "../../lib/i18n/index";
import { editsSettled } from "../editor/editQueue";
import type { FileSessionState } from "../fileSessionStore";
import { issuesDocument } from "../issuesStore";
import { ask } from "../questionStore";
import type { SessionApi } from "./fileSessionStore.saveGate";

/** Resolves once no write of the open document is in flight. */
export function saveSettled({ getState, subscribe }: SessionApi): Promise<void> {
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
export function leaveActions(session: SessionApi): Pick<FileSessionState, "confirmDiscard"> {
  const { getState } = session;

  /** Saves as File > Save does, and answers whether every change is on disk. */
  async function saved(): Promise<boolean> {
    await saveSettled(session);
    if (getState().dirty) await getState().save();
    const { status, dirty, saving } = getState();
    return status === "ready" && !dirty && !saving;
  }

  return {
    async confirmDiscard() {
      // An edit the shell has yet to answer is not in `dirty`, and neither is a save on its way.
      await editsSettled();
      await saveSettled(session);
      if (!getState().dirty) return true;
      const mine = issuesDocument();
      const name = documentName(getState());
      const save = getState().path === null ? "status.leave.save_as" : "status.leave.save";
      const answer = await ask({
        title: t("status.leave.title", { name }),
        text: [t("status.leave.text")],
        answers: [
          { answer: "discard", label: t("status.leave.discard") },
          { answer: "save", label: t(save) },
        ],
      });
      if (answer === null || mine !== issuesDocument()) return false;
      if (answer === "discard") return true;
      return (await saved()) && mine === issuesDocument();
    },
  };
}

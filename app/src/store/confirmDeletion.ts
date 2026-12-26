import * as ipc from "../api/ipc";
import type { Asking } from "../lib/asking";
import { t } from "../lib/i18n";
import { useFileSessionStore } from "./fileSessionStore";
import { useInspectorStore, type Entry, type GonePages } from "./inspectorStore";
import { issuesDocument } from "./issuesStore";
import { editsSettled } from "./editor/editQueue";
import { askToEdit, documentMark, type Answer } from "./questionStore";

/** A failed read that knows which part it was: `stem` is the sentence the session error opens with. */
export class Unreadable extends Error {
  constructor(
    readonly stem: string,
    readonly reason: unknown,
  ) {
    super(stem);
  }
}

/**
 * Reads what a deletion takes, asks the user, applies it, and closes the inspector's pages on
 * what went. It answers whether the deletion was applied. A `read` that fails shows `unreadable`
 * with the reason and deletes nothing, and a `question` of null means there is nothing to delete.
 * Nothing is asked when the document it was pressed on was closed, replaced or read again before
 * the edits on their way landed, nor deleted once it has changed in any way since `read` began.
 */
export async function confirmDeletion<Loss, Way extends string = "yes">(deletion: {
  /** What goes, by name. */
  name: string;
  /**
   * The session error's opening when `read` fails without saying which part, such as "Couldn't
   * read Terra, so nothing was deleted"; that sentence about `name` when left out.
   */
  unreadable?: string;
  read: () => Promise<Loss>;
  question: (loss: Loss) => Asking | null;
  /** The buttons that go on, the yellow one last. */
  answers: (loss: Loss) => readonly Answer<Way>[];
  /** Queues the edit, without waiting for anything first. */
  apply: (way: Way) => Promise<boolean>;
  gone: (loss: Loss) => GonePages;
  /** Where a stack rooted on a page that went restarts; the Galaxy page when left out. */
  root?: Entry;
}): Promise<boolean> {
  if (useFileSessionStore.getState().status !== "ready") return false;
  const pressedOn = issuesDocument();
  await editsSettled();
  if (pressedOn !== issuesDocument()) return false;
  const mark = documentMark();
  let loss: Loss;
  try {
    loss = await deletion.read();
  } catch (e) {
    const stem =
      e instanceof Unreadable
        ? e.stem
        : (deletion.unreadable ?? t("status.deletion.unreadable", { name: deletion.name }));
    const why = ipc.errorMessage(e instanceof Unreadable ? e.reason : e);
    useFileSessionStore.getState().setError(t("status.deletion.failed", { stem, why }));
    return false;
  }
  const question = deletion.question(loss);
  if (question === null || mark !== documentMark()) return false;
  const answers = deletion.answers(loss);
  if (!(await askToEdit({ ...question, answers }, deletion.apply))) return false;
  useInspectorStore.getState().dropPages(deletion.gone(loss), deletion.root);
  return true;
}

/** The one button of a deletion that can be done one way, which `label` names. */
export function onlyWay(label: string): () => readonly Answer<"yes">[] {
  return () => [{ answer: "yes", label }];
}

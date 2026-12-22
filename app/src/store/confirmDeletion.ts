import { confirm, message } from "@tauri-apps/plugin-dialog";
import * as ipc from "../api/ipc";
import { t } from "../lib/i18n";
import { useFileSessionStore } from "./fileSessionStore";
import { useInspectorStore, type Entry, type GonePages } from "./inspectorStore";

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
 */
export async function confirmDeletion<Loss>(deletion: {
  title: string;
  /**
   * The session error's opening when `read` fails without saying which part, such as "Couldn't
   * read Terra, so nothing was deleted"; that sentence about `title` when left out.
   */
  unreadable?: string;
  read: () => Promise<Loss>;
  question: (loss: Loss) => string | null;
  /** The labels of the two ways it can be done, for the user to choose from; null for only one. */
  ways?: (loss: Loss) => readonly [string, string] | null;
  /** Given the place of the way chosen, 0 where there is only one. */
  apply: (way: number) => Promise<boolean>;
  gone: (loss: Loss) => GonePages;
  /** Where a stack rooted on a page that went restarts; the Galaxy page when left out. */
  root?: Entry;
}): Promise<boolean> {
  let loss: Loss;
  try {
    loss = await deletion.read();
  } catch (e) {
    const stem =
      e instanceof Unreadable
        ? e.stem
        : (deletion.unreadable ?? t("status.deletion.unreadable", { name: deletion.title }));
    const why = ipc.errorMessage(e instanceof Unreadable ? e.reason : e);
    useFileSessionStore.getState().setError(t("status.deletion.failed", { stem, why }));
    return false;
  }
  const question = deletion.question(loss);
  if (question === null) return false;
  const way = await askWay(question, deletion.title, deletion.ways?.(loss) ?? null);
  if (way === null || !(await deletion.apply(way))) return false;
  useInspectorStore.getState().dropPages(deletion.gone(loss), deletion.root);
  return true;
}

/** Asks `question`, and answers the place of the way the user chose, or null when they declined. */
async function askWay(
  question: string,
  title: string,
  ways: readonly [string, string] | null,
): Promise<number | null> {
  if (ways === null) return (await confirm(question, { title, kind: "warning" })) ? 0 : null;
  const [yes, no] = ways;
  const buttons = { yes, no, cancel: t("status.deletion.cancel") };
  const way = ways.indexOf(await message(question, { title, kind: "warning", buttons }));
  return way < 0 ? null : way;
}

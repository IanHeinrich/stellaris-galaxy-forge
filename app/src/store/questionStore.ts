import { create } from "zustand";
import type { Asking } from "../lib/asking";
import { editsSettled, sendAgreed } from "./editor/editQueue";

/** One answer to a question: what `ask` resolves, and what its button reads. */
export interface Answer<A extends string = string> {
  answer: A;
  label: string;
}

/** A question the app asks before it goes on, worded already. */
export interface Question<A extends string = string> extends Asking {
  /** What the button that changes nothing reads; "Cancel" when left out, and null for a notice, which has none. */
  cancel?: string | null;
  /** The buttons that go on, the yellow one last. */
  answers: readonly Answer<A>[];
}

/** What a question belongs to: one about the open document goes when that changes in any way. */
export type QuestionScope = "document" | "app";

interface Asked {
  question: Question;
  scope: QuestionScope;
  resolve(answer: string | null): void;
}

export interface QuestionState {
  /** The question on screen; null while there is none. */
  asked: Asked | null;
  /** Answers it; null cancels. */
  answer(answer: string | null): void;
  /**
   * Cancels a question about the document, which has had an edit, an undo or a redo, or is
   * another one now, or read again, or closed: what it says may no longer be so.
   */
  forgetDocument(): void;
}

let marks = 0;

/** The document as it stands, for a question to know whether it is still about the same thing. */
export function documentMark(): number {
  return marks;
}

export const useQuestionStore = create<QuestionState>((set, get) => ({
  asked: null,

  answer(answer) {
    const { asked } = get();
    if (asked === null) return;
    set({ asked: null });
    asked.resolve(answer);
  },

  forgetDocument() {
    marks++;
    if (get().asked?.scope === "document") get().answer(null);
  },
}));

/**
 * What the player `answered` to a question about the document, or null when that changed before
 * the answer could be acted on. It waits for the edits on their way, so such a question is never
 * asked from inside the edit queue.
 */
export async function stillSo<A>(answered: Promise<A>): Promise<A | null> {
  const mark = documentMark();
  const answer = await answered;
  await editsSettled();
  return mark === documentMark() ? answer : null;
}

function answerTo<A extends string>(
  question: Question<A>,
  scope: QuestionScope,
): Promise<A | null> {
  if (useQuestionStore.getState().asked !== null) return Promise.resolve(null);
  return new Promise<string | null>((resolve) =>
    useQuestionStore.setState({ asked: { question, scope, resolve } }),
  ) as Promise<A | null>;
}

/**
 * Asks `question` in a dialog over the whole window and resolves the answer chosen, or null when
 * the player cancelled, when the document it is about changed before the answer could be acted on,
 * or while another question is up. One whose answer makes an edit is asked with `askToEdit`.
 */
export function ask<A extends string>(
  question: Question<A>,
  scope: QuestionScope = "document",
): Promise<A | null> {
  const answered = answerTo(question, scope);
  return scope === "document" ? stillSo(answered) : answered;
}

/**
 * Asks `question` as `ask` does, and makes the edit `send` makes of the answer, which it queues
 * without waiting for anything. Answers whether it was made.
 */
export async function askToEdit<A extends string>(
  question: Question<A>,
  send: (answer: A) => Promise<boolean>,
): Promise<boolean> {
  const mark = documentMark();
  const answer = await answerTo(question, "document");
  if (answer === null) return false;
  return (
    (await sendAgreed(
      () => mark === documentMark(),
      () => send(answer),
    )) ?? false
  );
}

/** `askToEdit` with one way on, which `yes` names on its button. */
export function askToGoOn(
  asking: Asking,
  yes: string,
  send: () => Promise<boolean>,
): Promise<boolean> {
  return askToEdit({ ...asking, answers: [{ answer: "yes", label: yes }] }, send);
}

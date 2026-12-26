import { create } from "zustand";
import type { Asking } from "../lib/asking";

/** One answer to a question: what `ask` resolves, and what its button reads. */
export interface Answer<A extends string = string> {
  answer: A;
  label: string;
}

/** A question the app asks before it goes on, worded already. */
export interface Question<A extends string = string> extends Asking {
  /** What the button that changes nothing reads; "Cancel" when left out. */
  cancel?: string;
  /** The buttons that go on, the yellow one last. */
  answers: readonly Answer<A>[];
}

/** What a question belongs to: one about the open document goes when that document does. */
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
  /** Cancels a question about the document, which is another one now, or read again, or closed. */
  forgetDocument(): void;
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
    if (get().asked?.scope === "document") get().answer(null);
  },
}));

/**
 * Asks `question` in a dialog over the whole window and resolves the answer chosen, or null when
 * the player cancelled, when the document it is about went, or while another question is up.
 */
export function ask<A extends string>(
  question: Question<A>,
  scope: QuestionScope = "document",
): Promise<A | null> {
  if (useQuestionStore.getState().asked !== null) return Promise.resolve(null);
  return new Promise((resolve) => {
    const settle = (answer: string | null) => resolve(answer as A | null);
    useQuestionStore.setState({ asked: { question, scope, resolve: settle } });
  });
}

/** Asks `asking` with one way on, which `yes` names on its button, and answers whether it was taken. */
export async function askToGoOn(asking: Asking, yes: string): Promise<boolean> {
  return (await ask({ ...asking, answers: [{ answer: "yes", label: yes }] })) === "yes";
}

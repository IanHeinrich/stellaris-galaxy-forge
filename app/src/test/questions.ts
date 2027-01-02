import { vi } from "vitest";

import { useQuestionStore, type Question } from "../store/questionStore";

/** How a test answers a question: by a button's `answer`, or null for Cancel. */
type Reply = string | null;

/**
 * Stands in for the player at every question the app asks, and keeps each one it was asked. A
 * reply of undefined, which is what an unarmed one gives, leaves the question up.
 */
export const questions = vi.fn<(question: Question) => Reply | undefined | Promise<Reply>>();

/** Goes on with whatever is asked: the first way that is not Cancel, which leaves without saving. */
export const goOn = (question: Question): Reply => question.answers[0].answer;

useQuestionStore.subscribe(({ asked }, before) => {
  if (asked === null || asked === before.asked) return;
  const reply = questions(asked.question);
  if (reply === undefined) return;
  void Promise.resolve(reply).then((answer) => {
    if (useQuestionStore.getState().asked === asked) useQuestionStore.getState().answer(answer);
  });
});

/** The titles of the questions asked so far, in order. */
export const askedTitles = (): string[] => questions.mock.calls.map(([{ title }]) => title);

/** Every question asked so far, its title and text as one, in order. */
export const askedTexts = (): string[] =>
  questions.mock.calls.map(([{ title, text }]) => [title, ...text].join(" "));

/** What the buttons of each question asked so far read after Cancel, in order. */
export const askedButtons = (): string[][] =>
  questions.mock.calls.map(([{ answers }]) => answers.map(({ label }) => label));

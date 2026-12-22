import { vi } from "vitest";

type Wiring = typeof import("../panels/inspector/useHoverCard");
const actual = await vi.importActual<Wiring>("../panels/inspector/useHoverCard");

/** Shows every hover card while `shown`, as the pointer on each row would. */
export const hover = { shown: false };

/**
 * Stands in for the Inspector's hover card wiring, whose cards the static renderer never opens. A
 * test passes this to `vi.mock("../useHoverCard", () => import(...))`, and puts `hover.shown` back.
 */
export const useHoverCard: Wiring["useHoverCard"] = () => {
  const card = actual.useHoverCard();
  return hover.shown ? { ...card, shown: true, describedBy: card.cardId } : card;
};

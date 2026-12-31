/** Settling the linked systems of a pending Arrange once its shape is left alone for a moment. */
import { movesTo } from "../../lib/shapes/arrange";
import { SeatClient } from "../../lib/shapes/seatClient";
import { latest } from "../reads";
import { useToolStore } from "../toolStore";
import { settlingNow } from "./shapePreview";

/** How long the shape stays as it is before its systems settle, in milliseconds. */
export const SETTLE_PAUSE = 150;

const client = new SeatClient();
const turn = latest();
let timer: ReturnType<typeof setTimeout> | undefined;

/** Settles the pending Arrange after `SETTLE_PAUSE`, dropping any settling asked for before. */
export function settleSoon(): void {
  const token = turn.next();
  clearTimeout(timer);
  const purpose = useToolStore.getState().pendingShape?.purpose;
  if (purpose?.kind !== "arrange" || !purpose.together) return;
  timer = setTimeout(() => void settle(token, purpose.ids), SETTLE_PAUSE);
}

async function settle(token: number, arrange: readonly number[]): Promise<void> {
  const settling = settlingNow();
  if (settling === null) return;
  const { ids, request, stood } = settling;
  const seats = await client.settle(request);
  if (seats === null || !turn.is(token)) return;
  const moves = movesTo(ids, request.problem.points, seats);
  if (moves.every((m, j) => m.system === stood[j].system)) return;
  useToolStore.setState({ settledSeats: { ids: arrange, moves } });
}

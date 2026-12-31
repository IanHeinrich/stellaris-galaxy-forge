import { settledSeats, type SeatRequest } from "./seating";

// `tsconfig` has the DOM lib, not WebWorker, and the DOM `postMessage` is the window's.
const scope = self as unknown as {
  onmessage: ((e: MessageEvent<SeatRequest>) => void) | null;
  postMessage(reply: number[]): void;
};

scope.onmessage = ({ data }) =>
  scope.postMessage(settledSeats(data.problem, data.nearest, data.stood));

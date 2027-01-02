import { afterEach, describe, expect, it, vi } from "vitest";
import { SeatClient } from "./seatClient";
import { settledSeats, type SeatRequest } from "./seating";

/** Stands in for the module worker: keeps what is posted, and answers or fails when told. */
class FakeWorker {
  static made: FakeWorker[] = [];
  onmessage: ((e: MessageEvent<number[]>) => void) | null = null;
  onerror: (() => void) | null = null;
  readonly posted: SeatRequest[] = [];

  constructor() {
    FakeWorker.made.push(this);
  }

  postMessage(request: SeatRequest): void {
    this.posted.push(request);
  }

  terminate(): void {}
}

const request = (n: number): SeatRequest => {
  const points = Array.from({ length: n }, (_, i) => ({ x: 20 * i, y: 0 }));
  return {
    problem: {
      points,
      wants: points,
      inner: [[0, n - 1]],
      outer: [],
      territory: [],
      innerStays: true,
      fixedLanes: [],
      fixedSystems: [],
    },
    nearest: points.map((_, i) => i),
  };
};
const settled = ({ problem, nearest }: SeatRequest) => settledSeats(problem, nearest);

function client(): SeatClient {
  FakeWorker.made = [];
  vi.stubGlobal("Worker", FakeWorker);
  return new SeatClient();
}

describe("SeatClient", () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("sends one request at a time, the newest of those that waited", async () => {
    const seats = client();
    const [a, b, c] = [request(3), request(4), request(5)];
    const answers = [seats.settle(a), seats.settle(b), seats.settle(c)];
    const [worker] = FakeWorker.made;
    expect(await answers[1]).toBeNull();
    expect(worker.posted).toEqual([a]);
    worker.onmessage!({ data: [2, 1, 0] } as MessageEvent<number[]>);
    expect(await answers[0]).toEqual([2, 1, 0]);
    expect(worker.posted).toEqual([a, c]);
  });

  it("settles on the calling thread once a worker fails before it ever answered", async () => {
    const seats = client();
    const first = seats.settle(request(4));
    FakeWorker.made[0].onerror!();
    expect(await first).toEqual(settled(request(4)));
    expect(await seats.settle(request(6))).toEqual(settled(request(6)));
    expect(FakeWorker.made).toHaveLength(1);
  });

  it("answers null for a request that fails later, and goes on with the worker", async () => {
    const seats = client();
    const first = seats.settle(request(3));
    const [worker] = FakeWorker.made;
    worker.onmessage!({ data: [0, 1, 2] } as MessageEvent<number[]>);
    await first;
    const failing = seats.settle(request(4));
    worker.onerror!();
    expect(await failing).toBeNull();
    void seats.settle(request(5));
    expect(worker.posted).toHaveLength(3);
  });
});

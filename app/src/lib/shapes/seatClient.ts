import { settledSeats, type SeatRequest } from "./seating";

interface Asked {
  request: SeatRequest;
  answer(seats: number[] | null): void;
}

/**
 * Settles seats in a module worker, started when first asked, one request at a time. A request
 * made while another waits takes its place, and the one it replaced answers null. Should the
 * worker fail before it has ever answered, or there be none, the rest of the session settles on
 * the calling thread; a request that fails after that answers null.
 */
export class SeatClient {
  private worker: Worker | null = null;
  private inline = typeof Worker === "undefined";
  private answered = false;
  private inFlight: Asked | null = null;
  private waiting: Asked | null = null;

  settle(request: SeatRequest): Promise<number[] | null> {
    return new Promise((answer) => {
      this.waiting?.answer(null);
      this.waiting = { request, answer };
      this.next();
    });
  }

  private next(): void {
    if (this.inFlight !== null || this.waiting === null) return;
    const asked = this.waiting;
    this.waiting = null;
    if (this.inline) {
      const { problem, nearest, stood } = asked.request;
      asked.answer(settledSeats(problem, nearest, stood));
      return;
    }
    this.inFlight = asked;
    this.worker ??= this.start();
    this.worker.postMessage(asked.request);
  }

  private start(): Worker {
    const worker = new Worker(new URL("./seating.worker.ts", import.meta.url), { type: "module" });
    worker.onmessage = (e: MessageEvent<number[]>) => {
      this.answered = true;
      this.finish((asked) => asked.answer(e.data));
    };
    worker.onerror = () => {
      if (this.answered) {
        this.finish((asked) => asked.answer(null));
        return;
      }
      worker.terminate();
      this.worker = null;
      this.inline = true;
      // A newer request already waiting is the one worth settling.
      this.finish((asked) => (this.waiting === null ? (this.waiting = asked) : asked.answer(null)));
    };
    return worker;
  }

  private finish(end: (asked: Asked) => void): void {
    const asked = this.inFlight;
    this.inFlight = null;
    if (asked !== null) end(asked);
    this.next();
  }
}

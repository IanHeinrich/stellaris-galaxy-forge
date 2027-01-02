import { failed, ready, WAITING, type Read } from "../../lib/read";
import { keyedReads } from "../reads";

/** One answer kept for the ask last made, as an open picker's list is. */
export interface HeldRead<A> {
  /**
   * Reads what `ask` stands for, unless that is held or on its way; a read that failed is made
   * again. With `keep`, what is held stays until the new answer lands. Resolves once it has.
   */
  read(ask: A, keep?: boolean): Promise<void>;
  /** Whether a read is on its way, what is held being an earlier ask's. */
  reading(): boolean;
  /** Drops the read on its way: its reply lands nowhere, and the next ask reads again. */
  drop(): void;
  /** Drops the read on its way and what is held. */
  clear(): void;
}

/** Asks that `keyOf` gives one key share an answer; `land` hears each change of the read. */
export function heldRead<A, T>(
  fetch: (ask: A) => Promise<T>,
  keyOf: (ask: A) => string,
  land: (read: Read<T>) => void,
): HeldRead<A> {
  let held: string | null = null;
  let kind: Read<T>["kind"] = "waiting";
  let done = Promise.resolve();
  const hold = (read: Read<T>) => {
    kind = read.kind;
    land(read);
  };
  const reads = keyedReads(([ask]: A[]) => fetch(ask), {
    key: keyOf,
    batch: 1,
    answered: (_asks, value) => hold(ready(value)),
    failed: (_asks, message) => hold(failed(message)),
  });
  return {
    read(ask, keep = false) {
      const key = keyOf(ask);
      if (key === held && kind !== "failed") return done;
      reads.clear();
      held = key;
      if (!keep || kind !== "ready") hold(WAITING);
      done = reads.read([ask]);
      return done;
    },
    reading: () => reads.pending().size > 0,
    drop() {
      if (reads.pending().size === 0) return;
      reads.clear();
      held = null;
    },
    clear() {
      reads.clear();
      held = null;
      hold(WAITING);
    },
  };
}

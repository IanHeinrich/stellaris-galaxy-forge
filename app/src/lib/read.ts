/** Something read from the core: on its way, failed with why, or here. */
export type Read<T> =
  { kind: "waiting" } | { kind: "failed"; message: string } | { kind: "ready"; value: T };

export const WAITING: Read<never> = { kind: "waiting" };

export function ready<T>(value: T): Read<T> {
  return { kind: "ready", value };
}

export function failed(message: string): Read<never> {
  return { kind: "failed", message };
}

/** What was read, or null while it is on its way and where it failed. */
export function valueOf<T>(read: Read<T>): T | null {
  return read.kind === "ready" ? read.value : null;
}

/** Looks up the first entry of a list that passes `is`. */
export type Find<T> = (is: (entry: T) => boolean) => T | undefined;

/** Two reads shown as one: failed where either did, and here once both are. */
export function bothRead<A, B>(a: Read<A>, b: Read<B>): Read<[A, B]> {
  if (a.kind === "failed") return a;
  if (b.kind === "failed") return b;
  return a.kind === "ready" && b.kind === "ready" ? ready([a.value, b.value]) : WAITING;
}

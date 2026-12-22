import { vi } from "vitest";

/** `vi.waitFor` polling every millisecond: its default 50 ms poll made most of the slow tests slow. */
export function until<T>(check: () => T | Promise<T>): Promise<T> {
  return vi.waitFor(check, { interval: 1 });
}

/** A shell command that answers when the test lets it. */
export function later<T>() {
  let land: (answer: T) => void = () => undefined;
  const promise = new Promise<T>((resolve) => (land = resolve));
  return { promise, land };
}

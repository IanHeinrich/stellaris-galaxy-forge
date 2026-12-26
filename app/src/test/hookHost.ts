import { vi } from "vitest";

type React = typeof import("react");

/**
 * Runs a hook or a component's body through several renders and its effects, which the static
 * renderer does not do. `vi.mock("react", async () => (await import(...)).hostedReact())` puts its
 * `useState`, `useRef`, `useMemo` and `useEffect` in place of React's; every other hook stays React's own and
 * needs a renderer.
 */
export interface HookHost<T> {
  /** Renders again, with the state set since, then runs each effect whose deps changed. */
  render(): T;
  /** Runs what each effect left to clean up, as taking it off the screen does. */
  unmount(): void;
}

interface Slot {
  value?: unknown;
  deps?: readonly unknown[];
  cleanup?: void | (() => void);
}

let slots: Slot[] = [];
let at = 0;
let effects: (() => void)[] = [];

function slot(first: () => Slot): Slot {
  const mine = slots[at] ?? (slots[at] = first());
  at += 1;
  return mine;
}

const resolved = (next: unknown, before?: unknown) =>
  typeof next === "function" ? (next as (before: unknown) => unknown)(before) : next;

function useState(initial?: unknown) {
  const state = slot(() => ({ value: resolved(initial) }));
  return [state.value, (next: unknown) => (state.value = resolved(next, state.value))];
}

function useRef(initial: unknown) {
  return slot(() => ({ value: { current: initial } })).value;
}

const unchanged = (deps?: readonly unknown[], before?: readonly unknown[]) =>
  deps !== undefined &&
  before?.length === deps.length &&
  deps.every((dep, i) => Object.is(dep, before[i]));

function useMemo(make: () => unknown, deps?: readonly unknown[]) {
  const memo = slot(() => ({}));
  if (!unchanged(deps, memo.deps)) memo.value = make();
  memo.deps = deps;
  return memo.value;
}

function useEffect(run: () => void | (() => void), deps?: readonly unknown[]) {
  const effect = slot(() => ({}));
  if (unchanged(deps, effect.deps)) return;
  effect.deps = deps ?? [];
  effects.push(() => {
    effect.cleanup?.();
    effect.cleanup = run();
  });
}

export async function hostedReact(): Promise<object> {
  return { ...(await vi.importActual<React>("react")), useState, useRef, useMemo, useEffect };
}

export function hookHost<T>(body: () => T): HookHost<T> {
  const mine: Slot[] = [];
  return {
    render() {
      slots = mine;
      at = 0;
      effects = [];
      const result = body();
      for (const run of effects) run();
      return result;
    },
    unmount() {
      for (const effect of mine) effect.cleanup?.();
    },
  };
}

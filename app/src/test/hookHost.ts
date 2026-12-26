import { vi } from "vitest";

type React = typeof import("react");

/**
 * Runs a hook or a component's body through several renders and its effects, which the static
 * renderer does not do. `vi.mock("react", async () => (await import(...)).hostedReact())` puts its
 * `useState`, `useRef`, `useMemo` and `useEffect` in place of React's; every other hook stays React's own and
 * needs a renderer.
 *
 * State is kept by the order the hooks run in, which a row that comes or goes shifts for all after
 * it. `hostedReact("place")` keeps it by each component's place in the tree instead, for a body
 * that renders one.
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

let slots = new Map<string | number, Slot>();
let at = 0;
/** Names the hook about to run by its component's place; null where the order names it. */
let placeOf: (() => string) | null = null;
let effects: (() => void)[] = [];

function slot(first: () => Slot): Slot {
  const key = placeOf?.() ?? at++;
  const mine = slots.get(key) ?? first();
  slots.set(key, mine);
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

export async function hostedReact(by: "order" | "place" = "order"): Promise<object> {
  const react = await vi.importActual<React>("react");
  if (by === "place") placeOf = react.useId;
  return { ...react, useState, useRef, useMemo, useEffect };
}

export function hookHost<T>(body: () => T): HookHost<T> {
  const mine = new Map<string | number, Slot>();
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
      for (const effect of mine.values()) effect.cleanup?.();
    },
  };
}

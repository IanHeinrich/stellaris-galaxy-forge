import { expect } from "vitest";
import { until } from "../../test/wait";
import { detail } from "../../test/builders";
import type { AskOf, PageKind, ValueOf } from "./kinds";
import { pageKey, pagesOf, usePageStore, type HeldPage } from "./pageStore";

function hold<K extends PageKind>(page: HeldPage<K>): void {
  const { held } = usePageStore.getState();
  const next = new Map(held).set(pageKey(page.kind, page.ask), page as unknown as HeldPage);
  usePageStore.setState({ held: next });
}

/** Holds `value` as the fresh answer to `ask`. */
export function holdPage<K extends PageKind>(kind: K, ask: AskOf<K>, value: ValueOf<K>): void {
  hold({ kind, ask, answer: { value }, at: { kind: "fresh" } });
}

/** Holds `ask` as refused for `error`. */
export function refusePage<K extends PageKind>(kind: K, ask: AskOf<K>, error: string): void {
  const why = detail(error);
  hold({ kind, ask, answer: null, at: { kind: "refused", why, gone: false } });
}

/** Reads `ask`, as a page showing it does, and waits for every page read on its way. */
export async function readPage<K extends PageKind>(kind: K, ask: AskOf<K>): Promise<void> {
  usePageStore.getState().request(kind, ask);
  await pagesSettled();
}

/** Resolves once no page read is on its way. */
export function pagesSettled(): Promise<void> {
  return until(() =>
    expect([...usePageStore.getState().held.values()].filter(reading)).toEqual([]),
  );
}

const reading = ({ at }: HeldPage) => at.kind === "reading";

/** What is asked of `kind` whose answer is not to date. */
export function staleAsks<K extends PageKind>(kind: K): AskOf<K>[] {
  const held = pagesOf(usePageStore.getState().held, kind);
  return held.filter(({ at }) => at.kind === "stale" || at.kind === "reading").map((p) => p.ask);
}

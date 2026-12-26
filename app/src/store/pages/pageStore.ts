/**
 * What the pages read from the open document, kept as `PAGE_KINDS` says. An answer something made
 * stale stays until the fresh one lands, so a page keeps showing it rather than a line saying it is
 * being read.
 */
import { create } from "zustand";
import { errorRef, isSgfError } from "../../api/ipc";
import type { EditResult } from "../../generated/EditResult";
import type { MessageRef } from "../../generated/MessageRef";
import { messageText } from "../../lib/i18n";
import { failed, ready, WAITING, type Read } from "../../lib/read";
import { keyedReads } from "../reads";
import {
  PAGE_KINDS,
  pageEdit,
  type AskOf,
  type PageKind,
  type PageRow,
  type ValueOf,
} from "./kinds";

/** Where a page's read stands. A refused one waits to be asked again until something stales it. */
export type PageStanding =
  | { kind: "reading" }
  | { kind: "fresh" }
  | { kind: "stale" }
  /** `gone` where the document has no such thing, rather than one that couldn't be read. */
  | { kind: "refused"; why: MessageRef; gone: boolean };

export interface HeldPage<K extends PageKind = PageKind> {
  kind: K;
  ask: AskOf<K>;
  /** The last answer, fresh or not; null until there is one. */
  answer: { value: ValueOf<K> } | null;
  at: PageStanding;
}

type Held = ReadonlyMap<string, HeldPage>;

/** One thing a page reads, whichever kind it is. */
export type PageAsk = { [K in PageKind]: { kind: K; ask: AskOf<K> } }[PageKind];

export interface PageState {
  /** Everything read or on its way, by `pageKey`. */
  held: Held;
  /** Reads `ask`, unless a fresh answer, a refusal or a read on its way answers for it. */
  request<K extends PageKind>(kind: K, ask: AskOf<K>): void;
  /** Reads `ask` again after a refusal. */
  retry<K extends PageKind>(kind: K, ask: AskOf<K>): void;
  /**
   * What an applied edit, undo or redo leaves behind; `redated` when it moved the save's date.
   * Everything it may have changed is stale, and a read already out is dropped, since it would land
   * what the document held before.
   */
  noteEdit(result: EditResult, redated?: boolean): void;
  /** The core answers from other game data, or from none: what was read through it is stale. */
  noteGameData(): void;
  /**
   * Forgets the last answer to each of `pages` unless it is fresh. A page opened afresh waits for
   * its own read, since what it shows may have gone.
   */
  forgetStale(pages: readonly PageAsk[]): void;
  /** Forgets everything, as another document does. */
  clear(): void;
}

export function pageKey<K extends PageKind>(kind: K, ask: AskOf<K>): string {
  return `${kind}/${PAGE_KINDS[kind].key(ask)}`;
}

/** The row for `page`, which its ask and answer are always of. */
function rowOf(page: PageAsk | HeldPage): PageRow<unknown, unknown> {
  return PAGE_KINDS[page.kind] as unknown as PageRow<unknown, unknown>;
}

/** What `page` is held under, as `pageKey` says of a kind and an ask. */
export function pageKeyOf(page: PageAsk | HeldPage): string {
  return `${page.kind}/${rowOf(page).key(page.ask)}`;
}

const reads = keyedReads(([page]: PageAsk[]) => rowOf(page).read(page.ask), {
  key: pageKeyOf,
  batch: 1,
  answered: ([page], value) =>
    put(page, { answer: { value } as HeldPage["answer"], at: { kind: "fresh" } }),
  failed: ([page], _message, error) =>
    put(page, {
      at: {
        kind: "refused",
        why: errorRef(error),
        gone: isSgfError(error) && error.kind === "not_found",
      },
    }),
});

/** Lands `patch` on what is held for `page`. */
function put(page: PageAsk, patch: Partial<Pick<HeldPage, "answer" | "at">>): void {
  const key = pageKeyOf(page);
  const { held } = usePageStore.getState();
  const before = held.get(key) ?? { ...page, answer: null, at: { kind: "stale" } };
  usePageStore.setState({ held: new Map(held).set(key, { ...before, ...patch } as HeldPage) });
}

/**
 * Marks stale each page `stale` picks out and forgets each `gone` does. A read of either on its way
 * is dropped. What follows the pages hears of it either way, to ask for one stale since before.
 */
function dropAnswers(
  stale: (page: HeldPage) => boolean,
  gone: (page: HeldPage) => boolean = () => false,
  found: readonly PageAsk[] = [],
): void {
  const { held } = usePageStore.getState();
  const next = new Map(held);
  for (const [key, page] of held) {
    if (gone(page)) next.delete(key);
    else if (page.at.kind !== "stale" && stale(page)) {
      next.set(key, { ...page, at: { kind: "stale" } });
    } else continue;
    if (page.at.kind === "reading") reads.drop([key]);
  }
  for (const page of found) {
    const key = pageKeyOf(page);
    if (!next.has(key)) {
      next.set(key, { ...page, answer: null, at: { kind: "stale" } } as HeldPage);
    }
  }
  usePageStore.setState({ held: next });
}

export const usePageStore = create<PageState>((set, get) => ({
  held: new Map(),

  request(kind, ask) {
    requestPage({ kind, ask } as PageAsk);
  },

  retry(kind, ask) {
    if (get().held.get(pageKey(kind, ask))?.at.kind === "refused") send({ kind, ask } as PageAsk);
  },

  noteEdit(result, redated = false) {
    const edit = pageEdit(result, redated);
    dropAnswers(
      (page) => {
        const { edited } = rowOf(page);
        if (edited === null) return false;
        const fresh = page.at.kind === "fresh" ? page.answer?.value : undefined;
        return redated || edited(edit, page.ask, fresh);
      },
      (page) => (rowOf(page).systems?.(page.ask) ?? []).some((id) => edit.moved.has(id)),
      (Object.keys(PAGE_KINDS) as PageKind[]).flatMap((kind) =>
        (PAGE_KINDS[kind].finds?.(edit) ?? []).map((ask) => ({ kind, ask }) as PageAsk),
      ),
    );
  },

  noteGameData() {
    dropAnswers((page) => rowOf(page).gameData);
  },

  forgetStale(pages) {
    const { held } = get();
    const next = new Map(held);
    let forgot = false;
    for (const key of pages.map(pageKeyOf)) {
      const page = held.get(key);
      if (page === undefined || page.answer === null || page.at.kind === "fresh") continue;
      next.set(key, { ...page, answer: null });
      forgot = true;
    }
    if (forgot) set({ held: next });
  },

  clear() {
    reads.clear();
    set({ held: new Map() });
  },
}));

/** Asks for `page` as `request` does, for one whose kind is only known as it runs. */
export function requestPage(page: PageAsk): void {
  const { held } = usePageStore.getState();
  if ((held.get(pageKeyOf(page))?.at.kind ?? "stale") === "stale") send(page);
}

function send(page: PageAsk): void {
  const { replaces } = rowOf(page);
  if (replaces !== undefined) {
    const key = pageKeyOf(page);
    dropAnswers(
      () => false,
      (other) =>
        other.kind === page.kind && pageKeyOf(other) !== key && replaces(page.ask, other.ask),
    );
  }
  put(page, { at: { kind: "reading" } });
  void reads.read([page]);
}

/** What is held for `ask`; undefined for what no page has asked for. */
export function heldPage<K extends PageKind>(
  held: Held,
  kind: K,
  ask: AskOf<K>,
): HeldPage<K> | undefined {
  return held.get(pageKey(kind, ask)) as HeldPage<K> | undefined;
}

/** The last answer to `ask`, fresh or not; undefined until there is one. */
export function lastAnswer<K extends PageKind>(
  held: Held,
  kind: K,
  ask: AskOf<K>,
): ValueOf<K> | undefined {
  return heldPage(held, kind, ask)?.answer?.value;
}

/** The answer to `ask` as the document stands; undefined while none is here. */
export function freshAnswer<K extends PageKind>(
  held: Held,
  kind: K,
  ask: AskOf<K>,
): ValueOf<K> | undefined {
  const page = heldPage(held, kind, ask);
  return page?.at.kind === "fresh" ? page.answer?.value : undefined;
}

/** Everything of `kind` held. */
export function pagesOf<K extends PageKind>(held: Held, kind: K): HeldPage<K>[] {
  return [...held.values()].filter((page) => page.kind === kind) as unknown as HeldPage<K>[];
}

/** What a page draws of `held`: its last answer while a newer one is read, and why it was refused. */
export function readOf<K extends PageKind>(held: HeldPage<K> | undefined): Read<ValueOf<K>> {
  if (held?.at.kind === "refused") return failed(messageText(held.at.why));
  return held?.answer == null ? WAITING : ready(held.answer.value);
}

import { Fragment, useEffect, useRef, useState, type ReactNode } from "react";
import { sameIds } from "../../lib/ids";
import { useT } from "../../store/app/languageStore";
import { useLandedEdits } from "../../store/pages/landedEditsStore";
import { useSelectedOnPage } from "../../store/pages/pagePlace";
import { FilterField } from "../parts";
import { Empty, Group } from "./parts";
import { openPageFold, usePageFold, usePageKey } from "./usePageFold";

/** The rows a list shows before its button, where it names no number of its own. */
export const LIST_LIMIT = 8;
/** What a list of tall rows shows, under a heading on a page of many. */
export const TALL_LIST_LIMIT = 5;
/** A list this long has a filter. */
export const LIST_FILTER_FROM = 10;

type Key = string | number;

/** The filter of a long list. */
export interface ListFilter<T> {
  /** Says what the filter searches; "Filter by name" where it isn't given. */
  label?: string;
  /** The items `query` leaves, in their order. It is only called with something typed. */
  pick(items: readonly T[], query: string): readonly T[];
  /** Said when `query` leaves none. */
  none?: string;
}

/** Items of a list that stand under a heading of their own, after those of no group. */
export interface ListGroup<T> {
  id: string;
  title: string;
  has(item: T): boolean;
  /** Its heading opens it, and it starts folded. Otherwise its heading is plain. */
  folded?: boolean;
}

export interface ListProps<T> {
  /** Names the list on its page, which remembers under it what was opened. */
  id: string;
  items: readonly T[];
  itemKey(item: NoInfer<T>, index: number): Key;
  /**
   * The keys of this list and of those a row can move to it from as more is read of what the row
   * is. A row an edit added to any of them is an added one here too.
   */
  among?: readonly Key[];
  row(item: NoInfer<T>): ReactNode;
  limit?: number;
  filter?: ListFilter<NoInfer<T>>;
  groups?: readonly ListGroup<NoInfer<T>>[];
  /** What the button says of the items it hides, after their number. */
  hidden?(items: readonly NoInfer<T>[]): string | null;
  /** Stands in place of the rows of a list without items. */
  empty?: ReactNode;
  /** The Add button, at the foot of the list on the left. */
  add?: ReactNode;
}

/** An item with its key. */
interface Keyed<T> {
  key: Key;
  item: T;
}

/** The keys a list and those it shares rows with had, and those an edit brought them. */
interface Held {
  keys: readonly Key[];
  /** What was selected on its page. */
  selected: readonly number[];
  /** `brought` of `useLandedEdits` when it was last drawn. */
  brought: number;
  /** Those an edit brought since the selection or its filter last changed. */
  arrived: ReadonlySet<Key>;
  /** Those the last edit brought. */
  latest: ReadonlySet<Key>;
}

const NONE: ReadonlySet<Key> = new Set();

/** `held` as the list is drawn with `now`. Its new keys are an edit's if `brought` grew with them. */
function heldNow(held: Held, now: Pick<Held, "keys" | "selected" | "brought">): Held {
  const { keys, selected, brought } = now;
  const same = keys.length === held.keys.length && keys.every((key, i) => key === held.keys[i]);
  if (same && selected === held.selected && brought === held.brought) return held;
  if (!sameIds(selected, held.selected)) return { ...now, arrived: NONE, latest: NONE };
  if (same) return { ...held, selected, brought };
  const before = new Set(held.keys);
  const latest = brought <= held.brought ? NONE : new Set(keys.filter((key) => !before.has(key)));
  const kept = keys.filter((key) => held.arrived.has(key));
  return { ...now, arrived: new Set([...kept, ...latest]), latest };
}

/** A row an edit brought the list, which comes into view. */
function Arrived({ children }: { children: ReactNode }) {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => ref.current?.scrollIntoView({ block: "nearest" }), []);
  return <div ref={ref}>{children}</div>;
}

/** Brings `button` back into view once its list has folded, which leaves the page scrolled past it. */
function keepInView(button: Element): void {
  requestAnimationFrame(() => button.scrollIntoView({ block: "nearest" }));
}

/** The first rows of `keyed` and what was just added, with a button for the rest. */
function FoldedRows<T>({
  id,
  keyed,
  arrived,
  limit,
  row,
  hidden,
}: {
  id: string;
  keyed: readonly Keyed<T>[];
  arrived: ReadonlySet<Key>;
} & Required<Pick<ListProps<T>, "limit" | "row">> &
  Pick<ListProps<T>, "hidden">) {
  const t = useT();
  const [folded, toggle] = usePageFold(`${id}.rows`, true);
  const shown = folded ? keyed.filter(({ key }, i) => i < limit || arrived.has(key)) : keyed;
  const rest = shown === keyed ? [] : keyed.filter((each) => !shown.includes(each));
  const what = rest.length === 0 ? null : (hidden?.(rest.map(({ item }) => item)) ?? null);
  const count = String(rest.length);
  return (
    <>
      {shown.map(({ key, item }) =>
        arrived.has(key) ? (
          <Arrived key={key}>{row(item)}</Arrived>
        ) : (
          <Fragment key={key}>{row(item)}</Fragment>
        ),
      )}
      {(rest.length > 0 || (!folded && keyed.length > limit)) && (
        <button
          type="button"
          className="link ins-more"
          aria-expanded={!folded}
          onClick={(e) => {
            if (!folded) keepInView(e.currentTarget);
            toggle();
          }}
        >
          {!folded
            ? t("inspector.list.show_fewer")
            : what === null
              ? t("inspector.list.show_more", { count })
              : t("inspector.list.show_more_with", { count, what })}
        </button>
      )}
    </>
  );
}

/** The list of the page it is on; another page's is a new one. */
function PageList<T>({
  id,
  items,
  itemKey,
  among,
  row,
  limit = LIST_LIMIT,
  filter,
  groups = [],
  hidden,
  empty,
  add,
}: ListProps<T>) {
  const t = useT();
  const [query, setQuery] = useState("");
  const all = items.map((item, i): Keyed<T> => ({ key: itemKey(item, i), item }));
  const keys = among ?? all.map(({ key }) => key);
  const selected = useSelectedOnPage();
  const brought = useLandedEdits((s) => s.brought);
  const now = { keys, selected, brought };
  const [last, setLast] = useState<Held>(() => ({ ...now, arrived: NONE, latest: NONE }));
  const held = heldNow(last, now);
  if (held !== last) setLast(held);
  const { arrived, latest } = held;
  // An item an edit adds to a folded group opens it.
  const joined = all.filter(({ key }) => latest.has(key));
  const opened = groups
    .filter((group) => group.folded === true && joined.some(({ item }) => group.has(item)))
    .map((group) => `${id}.${group.id}`)
    .join("\n");
  useEffect(() => {
    if (opened !== "") opened.split("\n").forEach(openPageFold);
  }, [opened, latest]);

  const filtered = filter !== undefined && query.trim() !== "";
  const picked = filtered ? new Set(filter.pick(items, query)) : null;
  const listed =
    picked === null ? all : all.filter(({ key, item }) => picked.has(item) || arrived.has(key));
  const inGroup = groups.map((group) => ({
    group,
    keyed: listed.filter(({ item }) => group.has(item)),
  }));
  const loose = listed.filter(({ item }) => !groups.some((group) => group.has(item)));
  const rows = { arrived, limit, row, hidden };
  return (
    <>
      {filter !== undefined && (items.length >= LIST_FILTER_FROM || query !== "") && (
        <FilterField
          label={filter.label ?? t("inspector.list.filter")}
          value={query}
          onChange={(typed) => {
            setQuery(typed);
            setLast({ ...now, arrived: NONE, latest: NONE });
          }}
        />
      )}
      {items.length === 0 && empty}
      {items.length > 0 && listed.length === 0 && (
        <Empty>{filter?.none ?? t("inspector.list.none_match")}</Empty>
      )}
      <FoldedRows id={id} keyed={loose} {...rows} />
      {inGroup.map(({ group, keyed }) => {
        if (keyed.length === 0) return null;
        const body = <FoldedRows id={`${id}.${group.id}`} keyed={keyed} {...rows} />;
        if (group.folded !== true) {
          return (
            <div key={group.id}>
              <div className="muted ins-spawn-head">{group.title}</div>
              {body}
            </div>
          );
        }
        // What the filter finds shows whether or not its group is open.
        if (filtered) return <Fragment key={group.id}>{body}</Fragment>;
        return (
          <Group
            key={group.id}
            id={`${id}.${group.id}`}
            title={group.title}
            tail={String(keyed.length)}
            folded
          >
            {body}
          </Group>
        );
      })}
      {add}
    </>
  );
}

/**
 * The rows of an inspector page's list: the first `limit` with a button for the rest, a filter
 * once it is long, its groups under their headings, and Add at its foot. What was opened stays
 * open on its page, and an item an edit adds there shows whatever the button hides. Every list of
 * rows in the inspector is one of these.
 */
export function InspectorList<T>(props: ListProps<T>) {
  const page = usePageKey();
  return <PageList key={page} {...props} />;
}

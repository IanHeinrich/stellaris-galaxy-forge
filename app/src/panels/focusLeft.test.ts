import { beforeEach, expect, it, vi } from "vitest";
import { around, focusLeft } from "./focusLeft";

/** As much of an element as handing the focus on asks of one. */
class El {
  parentElement: El | null = null;
  attributes = new Set<string>();
  constructor(
    readonly name: string,
    readonly children: El[] = [],
    readonly button = false,
  ) {
    for (const child of children) child.parentElement = this;
  }
  get tabIndex() {
    return this.button ? 0 : -1;
  }
  get isConnected(): boolean {
    return this === body || this.parentElement?.isConnected === true;
  }
  get firstElementChild() {
    return this.children[0] ?? null;
  }
  get previousElementSibling() {
    return this.beside(-1);
  }
  get nextElementSibling() {
    return this.beside(1);
  }
  private beside(by: number): El | null {
    const among = this.parentElement?.children ?? [];
    return among[among.indexOf(this) + by] ?? null;
  }
  hasAttribute = (name: string) => this.attributes.has(name);
  setAttribute = (name: string) => void this.attributes.add(name);
  removeAttribute = (name: string) => void this.attributes.delete(name);
  addEventListener = () => undefined;
  closest = () => null;
  querySelector = () => null;
  focus = () => void (page.activeElement = this);
  /** Takes the element off the page, and puts `instead` in its place. */
  leave(...instead: El[]) {
    const among = this.parentElement!.children;
    for (const each of instead) each.parentElement = this.parentElement;
    among.splice(among.indexOf(this), 1, ...instead);
    this.parentElement = null;
  }
}

let body: El;
const page = {
  activeElement: null as El | null,
  get body() {
    return body;
  },
  addEventListener: () => undefined,
};

const remove = (name: string) => new El(`remove ${name}`, [], true);
const row = (name: string) => new El(name, [remove(name)]);
/** A section's rows, which stand in the page itself with its Add under them. */
const withRows = (...rows: El[]) => {
  body = new El("page", [new El("Back", [], true), ...rows, new El("Add", [remove("Add")])]);
  page.activeElement = body;
};
/** Where the focus goes as `gone` leaves, taking the button it had with it. */
function after(gone: El, ...instead: El[]) {
  const places = around(gone.children[0] as unknown as HTMLElement);
  gone.leave(...instead);
  focusLeft(places);
  return page.activeElement!;
}

beforeEach(() => vi.stubGlobal("document", page));

it("goes to the row that took the place of the one removed, without an outline round it", () => {
  const [a, b, c] = ["a", "b", "c"].map(row);
  withRows(a, b, c);
  const at = after(b);
  expect(at.name).toBe("c");
  expect(at.hasAttribute("data-lent-focus")).toBe(true);
});

it("goes to a row the list had no room for until then", () => {
  const [a, b] = ["a", "b"].map(row);
  withRows(a, b);
  expect(after(b, row("ninth")).name).toBe("ninth");
});

it("goes to the first row's place, and to Add where none is left", () => {
  const [a, b] = ["a", "b"].map(row);
  withRows(a, b);
  expect(after(a).name).toBe("b");
  page.activeElement = body;
  expect(after(b).name).toBe("Add");
});

it("goes to a button in the row's place itself, and past it where it opens the block", () => {
  const a = row("a");
  withRows(a);
  expect(after(a, new El("Show 3 more", [], true)).name).toBe("Show 3 more");

  const [add, others] = [new El("add", [remove("add")]), remove("others")];
  const block = new El("buttons", [add, others]);
  withRows(block);
  expect(after(add).name).toBe("buttons");
});

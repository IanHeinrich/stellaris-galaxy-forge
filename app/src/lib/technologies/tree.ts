/**
 * Where each technology of an area stands in the tree: tiers from left to right, categories from
 * top to bottom, and each technology right of what it is built on.
 */
import type { ResearchArea } from "../../generated/ResearchArea";
import type { TechnologyRow } from "./technologies";

/** The size of a card and the steps from one to the next, before the player zooms. */
export const CARD = { width: 210, height: 52, across: 262, down: 64 };
/** The space for the names of the tiers, over the first row of a category, and left of a tier. */
const TOP = 46;
const HEAD = 18;
const LEFT = 24;
/** On screen, the height of the names of the tiers, and the least of a lane that has its name. */
const TIERS = 32;
const LEAST_LANE = 20;

export interface TreeNode {
  row: TechnologyRow;
  x: number;
  y: number;
  /** What it needs from another category or area, whose lines would cross the tree. */
  elsewhere: readonly TechnologyRow[];
}

export interface TreeLink {
  from: string;
  to: string;
  /** The line from the right of the one to the left of the other. */
  path: string;
  /** It is the one the technology hangs from. The others cross the tree, so they show when asked. */
  main: boolean;
}

export interface TreeCategory {
  name: string;
  /** The texture of its picture. */
  icon: string | null;
  top: number;
  height: number;
}

export interface TreeTier {
  tier: number;
  left: number;
  width: number;
}

export interface TechnologyTree {
  nodes: ReadonlyMap<string, TreeNode>;
  links: readonly TreeLink[];
  categories: readonly TreeCategory[];
  tiers: readonly TreeTier[];
  width: number;
  height: number;
}

/** The column of each technology within its tier: one right of the last it needs in that tier. */
function depths(rows: ReadonlyMap<string, TechnologyRow>): Map<string, number> {
  const known = new Map<string, number>();
  const depth = (key: string, above: ReadonlySet<string>): number => {
    const held = known.get(key);
    if (held !== undefined) return held;
    const def = rows.get(key)?.def;
    if (def === undefined) return 0;
    const within = new Set(above).add(key);
    const before = def.requires
      .flat()
      .filter((need) => !within.has(need) && rows.get(need)?.def.tier === def.tier);
    const at = Math.max(0, ...before.map((need) => depth(need, within) + 1));
    known.set(key, at);
    return at;
  };
  for (const key of rows.keys()) depth(key, new Set());
  return known;
}

/** Which rows of one category are free, by column. */
class Shelf {
  private readonly taken: Set<number>[] = [];

  /** The first row from `from` down that is free in every column from `first` to `last`. */
  take(from: number, first: number, last: number): number {
    let row = from;
    while (this.holds(row, first, last)) row += 1;
    this.taken[row] ??= new Set();
    for (let column = first; column <= last; column += 1) this.taken[row].add(column);
    return row;
  }

  get rows(): number {
    return this.taken.length;
  }

  private holds(row: number, first: number, last: number): boolean {
    for (let column = first; column <= last; column += 1) {
      if (this.taken[row]?.has(column)) return true;
    }
    return false;
  }
}

/** The tree of `area`, out of `rows`, which are every technology by key. */
export function technologyTree(
  area: ResearchArea,
  rows: ReadonlyMap<string, TechnologyRow>,
): TechnologyTree {
  const own = new Map([...rows].filter(([, { def }]) => def.area === area));
  const depth = depths(own);

  const widths = new Map<number, number>();
  for (const [key, { def }] of own) {
    widths.set(def.tier, Math.max(widths.get(def.tier) ?? 0, (depth.get(key) ?? 0) + 1));
  }
  const first = new Map<number, number>();
  let columns = 0;
  const tiers = [...widths].sort(([a], [b]) => a - b);
  const bands = tiers.map(([tier, width]): TreeTier => {
    first.set(tier, columns);
    columns += width;
    return { tier, left: LEFT + (columns - width) * CARD.across, width: width * CARD.across };
  });
  const column = (key: string) => {
    const tier = own.get(key)?.def.tier ?? 0;
    return (first.get(tier) ?? 0) + (depth.get(key) ?? 0);
  };

  const categories: TreeCategory[] = [];
  const nodes = new Map<string, TreeNode>();
  const hangs = new Map<string, string>();
  let top = TOP;
  for (const name of [...new Set([...own.values()].map(({ def }) => def.category))].sort()) {
    const members = [...own.values()].filter(({ def }) => def.category === name);
    const keys = new Set(members.map(({ def }) => def.key));
    // Each hangs from the last of what it needs here, so its line is the shortest.
    const children = new Map<string, string[]>();
    const roots: string[] = [];
    for (const { def } of members) {
      const parent = def.requires
        .flat()
        .filter((need) => keys.has(need) && column(need) < column(def.key))
        .sort((a, b) => column(b) - column(a))[0];
      if (parent === undefined) roots.push(def.key);
      else {
        children.set(parent, [...(children.get(parent) ?? []), def.key]);
        hangs.set(def.key, parent);
      }
    }
    const order = (a: string, b: string) =>
      column(a) - column(b) ||
      (rows.get(a)?.def.name ?? "").localeCompare(rows.get(b)?.def.name ?? "");

    const shelf = new Shelf();
    const at = new Map<string, number>();
    const place = (key: string, from: number, after: number) => {
      const row = shelf.take(from, after, column(key));
      at.set(key, row);
      for (const child of (children.get(key) ?? []).sort(order)) {
        place(child, row, column(key) + 1);
      }
    };
    // What leads somewhere comes first, and what stands alone fills the room that is left.
    roots.sort((a, b) => Number(children.has(b)) - Number(children.has(a)) || order(a, b));
    for (const root of roots) place(root, 0, column(root));

    for (const { def } of members) {
      const row = rows.get(def.key);
      if (row === undefined) continue;
      nodes.set(def.key, {
        row,
        x: LEFT + column(def.key) * CARD.across,
        y: top + HEAD + (at.get(def.key) ?? 0) * CARD.down,
        elsewhere: def.requires.flat().flatMap((need) => {
          const other = keys.has(need) ? undefined : rows.get(need);
          return other === undefined ? [] : [other];
        }),
      });
    }
    const height = HEAD + shelf.rows * CARD.down + 6;
    categories.push({ name, icon: members[0].def.category_icon, top, height });
    top += height;
  }

  const links: TreeLink[] = [];
  for (const [to, node] of nodes) {
    for (const from of new Set(node.row.def.requires.flat())) {
      const source = nodes.get(from);
      if (source === undefined) continue;
      const main = hangs.get(to) === from;
      links.push({ from, to, main, path: (main ? bracket : curve)(source, node) });
    }
  }
  return {
    nodes,
    links,
    categories,
    tiers: bands,
    width: LEFT + columns * CARD.across,
    height: top,
  };
}

/**
 * Out of the one, up or down right beside it, then along the row of the other, which is kept free
 * up to its card: a line that crosses no card.
 */
function bracket(from: TreeNode, to: TreeNode): string {
  const [x1, y1] = [from.x + CARD.width, from.y + CARD.height / 2];
  const [x2, y2] = [to.x, to.y + CARD.height / 2];
  if (y1 === y2) return `M${x1} ${y1}H${x2}`;
  const turn = x1 + (CARD.across - CARD.width) / 2;
  const round = y2 > y1 ? 8 : -8;
  return (
    `M${x1} ${y1}H${turn - 8}Q${turn} ${y1} ${turn} ${y1 + round}` +
    `V${y2 - round}Q${turn} ${y2} ${turn + 8} ${y2}H${x2}`
  );
}

function curve(from: TreeNode, to: TreeNode): string {
  const [x1, y1] = [from.x + CARD.width, from.y + CARD.height / 2];
  const [x2, y2] = [to.x, to.y + CARD.height / 2];
  const bend = Math.max(26, Math.min(80, Math.abs(x2 - x1) / 2));
  return `M${x1} ${y1}C${x1 + bend} ${y1} ${x2 - bend} ${y2} ${x2} ${y2}`;
}

/** What to research before the technology `key`, and itself. A standing names them by place. */
export function wayTo(key: string, rows: readonly TechnologyRow[]): ReadonlySet<string> {
  const row = rows.find(({ def }) => def.key === key);
  const needs = new Set(row?.standing?.needs);
  return new Set([...rows.filter(({ at }) => needs.has(at)).map(({ def }) => def.key), key]);
}

/** What a technology stands between: all it is built on, back to the first, and what it leads to. */
export interface Chain {
  before: ReadonlySet<string>;
  after: ReadonlySet<string>;
}

/** The chain of `key`. Where any one of several will do, those the empire has or is to research. */
export function chainOf(
  key: string,
  rows: ReadonlyMap<string, TechnologyRow>,
  way: ReadonlySet<string>,
): Chain {
  const before = new Set<string>();
  const taken = (need: string) => way.has(need) || (rows.get(need)?.level ?? 0) > 0;
  const back = (from: string) => {
    for (const group of rows.get(from)?.def.requires ?? []) {
      const some = group.filter(taken);
      for (const need of some.length > 0 ? some : group) {
        if (need === key || before.has(need)) continue;
        before.add(need);
        back(need);
      }
    }
  };
  back(key);
  const after = [...rows.values()].filter(({ def }) => def.requires.flat().includes(key));
  return { before, after: new Set(after.map(({ def }) => def.key)) };
}

/** How the tree is seen: its top left corner in the pane, and how much larger than life it is. */
export interface TreeView {
  x: number;
  y: number;
  zoom: number;
}

export interface Size {
  width: number;
  height: number;
}

export const ZOOM = { least: 0.06, most: 1.6, readable: 0.9 };

const kept = (zoom: number, least = ZOOM.least) => Math.min(ZOOM.most, Math.max(least, zoom));

/** `view` with its zoom times `by`, the point of the pane at `x`, `y` staying where it is. */
export function zoomed(view: TreeView, by: number, x: number, y: number): TreeView {
  const zoom = kept(view.zoom * by);
  const share = zoom / view.zoom;
  return { zoom, x: x - (x - view.x) * share, y: y - (y - view.y) * share };
}

/** All of `tree` in a pane of `pane`, under the names of the tiers. */
export function fitted(tree: Size, pane: Size): TreeView {
  const room = pane.height - TIERS;
  const zoom = kept(Math.min(pane.width / tree.width, room / tree.height, 1));
  return {
    zoom,
    x: (pane.width - tree.width * zoom) / 2,
    y: TIERS + (room - tree.height * zoom) / 2,
  };
}

/** The start of `tree`, at its top left corner, at a size to read. */
export function atStart(tree: Size, pane: Size): TreeView {
  const all = fitted(tree, pane);
  return all.zoom >= ZOOM.readable ? all : { x: 0, y: 0, zoom: ZOOM.readable };
}

/** The card at `node` in the middle of `pane`, no smaller than can be read. */
export function centred(node: { x: number; y: number }, pane: Size, zoom: number): TreeView {
  const to = kept(zoom, ZOOM.readable);
  return {
    zoom: to,
    x: pane.width / 2 - (node.x + CARD.width / 2) * to,
    y: pane.height / 2 - (node.y + CARD.height / 2) * to,
  };
}

/** The part of a category's lane that is in sight, under the names of the tiers; null for none. */
export function laneInSight(
  lane: TreeCategory,
  view: TreeView,
  pane: Size,
): { top: number; height: number } | null {
  const top = Math.max(TIERS, view.y + lane.top * view.zoom);
  const end = Math.min(pane.height, view.y + (lane.top + lane.height) * view.zoom);
  return end - top < LEAST_LANE ? null : { top, height: end - top };
}

/** `view` moved no further than leaves some of `tree` in sight. */
export function held(view: TreeView, tree: Size, pane: Size): TreeView {
  const margin = 80;
  const within = (at: number, size: number, room: number) =>
    Math.min(room - margin, Math.max(margin - size * view.zoom, at));
  return {
    zoom: view.zoom,
    x: within(view.x, tree.width, pane.width),
    y: within(view.y, tree.height, pane.height),
  };
}

import type { MegastructureView } from "../../generated/MegastructureView";

export const VARIANT_WORDS = new Set([
  "permanently",
  "ruined",
  "restored",
  "destroyed",
  "derelict",
]);

/** Whether a type is a ruined, restored, destroyed or derelict variant of a working one. */
export function isVariant(type: MegastructureView): boolean {
  return type.variant_of !== null;
}

/** Whether the game data says the dialog leaves a type out, whatever the save. */
const offerHidden = (type: MegastructureView) => type.offer.offer === "hidden";

/**
 * What a row of a megastructure holds: its build chain, the ruined and restored versions, a
 * variant's chain, such as one star class's or one an event builds, or a ring world's site and
 * whole ring.
 */
export type MegastructureRowKind = "build" | "ruins" | "variant" | "ring";

/** The first of `type`'s `upgrade_from` that `pool` holds: the stage it is built over. */
function builtOver(type: MegastructureView, pool: ReadonlySet<string>): string | null {
  return type.upgrade_from.find((from) => pool.has(from)) ?? null;
}

/**
 * The groups `types` join into: each type with the stage it is built over, the working type it
 * is a variant of, and the types its build turns into. A later `upgrade_from`, such as a Dyson
 * Sphere stage built over a finished Dyson Swarm, joins nothing.
 */
export function linked(types: ReadonlyMap<string, MegastructureView>): MegastructureView[][] {
  const parent = new Map<string, string>();
  const root = (key: string): string => {
    let at = key;
    while (parent.get(at) !== at) at = parent.get(at)!;
    return at;
  };
  const join = (a: string | null, b: string | null) => {
    if (a === null || b === null || !types.has(a) || !types.has(b)) return;
    const [x, y] = [root(a), root(b)];
    if (x !== y) parent.set(x, y);
  };
  const keys = new Set(types.keys());
  for (const key of keys) parent.set(key, key);
  for (const type of types.values()) {
    join(type.key, builtOver(type, keys));
    join(type.key, type.variant_of);
    for (const into of type.turns_into) join(type.key, into);
  }
  const groups = new Map<string, MegastructureView[]>();
  for (const type of types.values()) {
    const group = groups.get(root(type.key));
    if (group) group.push(type);
    else groups.set(root(type.key), [type]);
  }
  return [...groups.values()];
}

/** A key's words with stage numbers left out: `ehof_megastructure_phase0` → ehof megastructure phase. */
export function stemWords(key: string): string[] {
  return key
    .split("_")
    .map((word) => word.replace(/\d+$/, ""))
    .filter((word) => word !== "");
}

export const stem = (key: string) => stemWords(key).join("_");

/** A ruin's stem without its variant words: `dyson_sphere_ruined_b_star` → dyson_sphere_b_star. */
export const bareStem = (key: string) =>
  stemWords(key)
    .filter((word) => !VARIANT_WORDS.has(word))
    .join("_");

export interface Row {
  kind: MegastructureRowKind;
  keys: string[];
  label: string | null;
  /** Whether its label names a star class its keys spell. */
  starClass?: boolean;
  /** For a ruins row, the label of the variant row whose star class or kind it shares. */
  attached: string | null;
  /** For a ruins row, what tells it apart from the others of its kind. */
  part?: string;
}

/** Whether a row holds only types the game makes from script and no localisation names. */
export function isInternal(
  row: Row,
  types: ReadonlyMap<string, MegastructureView>,
  named: (key: string) => boolean,
): boolean {
  return row.keys.every((key) => types.get(key)!.script_only && !named(key));
}

/**
 * The rows of one group, its main build chain first: from the first stage, each next stage
 * built over it with the same key words and built as a player builds it. Then each other
 * working chain, then each chain of ruined and restored versions.
 */
export function groupRows(
  group: readonly MegastructureView[],
  byStage: (a: MegastructureView, b: MegastructureView) => number,
  order: ReadonlyMap<string, number>,
): Row[] {
  const working = group.filter((type) => !isVariant(type)).sort(byStage);
  const variants = group.filter(isVariant).sort(byStage);
  const turnedInto = new Set(group.flatMap((type) => type.turns_into));
  const placed = new Set<string>();
  const chainFrom = (
    start: MegastructureView,
    pool: readonly MegastructureView[],
    main: boolean,
  ): string[] => {
    const keys = new Set(pool.map((type) => type.key));
    const row = [start.key];
    placed.add(start.key);
    for (let at = start; ;) {
      const next = pool.filter((type) => !placed.has(type.key) && builtOver(type, keys) === at.key);
      const same = next.filter((type) => stem(type.key) === stem(at.key) && !type.script_only);
      const pick = same[0] ?? (main && row.length > 1 ? undefined : next[0]);
      if (pick === undefined || (main && pick.script_only)) return row;
      row.push(pick.key);
      placed.add(pick.key);
      at = pick;
    }
  };
  const rows: Row[] = [];
  const workingKeys = new Set(working.map((type) => type.key));
  const roots = working
    .filter((type) => builtOver(type, workingKeys) === null)
    .sort(
      (a, b) =>
        Number(a.upgrade_from.length > 0) - Number(b.upgrade_from.length > 0) ||
        Number(a.script_only) - Number(b.script_only) ||
        Number(turnedInto.has(a.key)) - Number(turnedInto.has(b.key)) ||
        stemWords(a.key).length - stemWords(b.key).length ||
        order.get(a.key)! - order.get(b.key)!,
    );
  if (roots.length > 0) {
    rows.push({
      kind: "build",
      keys: chainFrom(roots[0], working, true),
      label: null,
      attached: null,
    });
  }
  for (const type of working) {
    if (placed.has(type.key)) continue;
    rows.push({
      kind: "variant",
      keys: chainFrom(type, working, false),
      label: null,
      attached: null,
    });
  }
  const ruins: Row[] = [];
  for (const type of variants) {
    if (placed.has(type.key)) continue;
    ruins.push({
      kind: "ruins",
      keys: chainFrom(type, variants, false),
      label: null,
      attached: null,
    });
  }
  ruins.sort((a, b) => a.keys[0].split("_").length - b.keys[0].split("_").length);
  return [...rows, ...ruins];
}

/**
 * The rows of one group the dialog shows: none when the game data offers no stage of its main
 * chain, else each row without its hidden stages, and without a row left empty.
 */
export function shownRows(
  rows: readonly Row[],
  types: ReadonlyMap<string, MegastructureView>,
): Row[] | null {
  const hidden = (key: string) => offerHidden(types.get(key)!);
  if (rows[0].keys.every(hidden)) return null;
  return rows
    .map((row) => ({ ...row, keys: row.keys.filter((key) => !hidden(key)) }))
    .filter((row) => row.keys.length > 0);
}

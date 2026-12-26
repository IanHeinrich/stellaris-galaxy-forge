import type { MegastructureView } from "../../generated/MegastructureView";
import { megastructureName } from "./megastructureLabels";
import { RING_STAGE, RING_WORLD_LABEL } from "./megastructureCopy";
import { t } from "../i18n";
import type { MegastructureStage, MegastructureChain } from "./megastructurePicks";
import type { Row } from "./megastructureRows";
import { plainWords } from "./megastructureRowNames";

/** Whether a type is a stage of a ring world past its site, which the dialog adds as the whole ring. */
export function isRingWorld(type: MegastructureView): boolean {
  return type.placement.place === "unsupported" && type.placement.why.kind === "ring_world";
}

/** One size of ring world the game data defines, told by the radius its ring stands at. */
export interface RingWorldSizeName {
  radius: number | null;
  /**
   * The game's name for it: its site's name without the words every size's site shares, such
   * as `Titanic Ringworld`. `Ring World` when the game data defines one size.
   */
  name: string;
  /** What the size choice calls it: its name without the ring world's own words, `Titanic`. */
  label: string;
}

/**
 * Each size of ring world among `types`, its ring world types grouped by the radius their ring
 * stands at, named from the site its chain starts from, else from its ring. A size's label leaves
 * out the words the base game's ring adds to the words every size shares, also run together, so
 * `Titanic Ringworld` beside `Ring World` reads `Titanic` in any language.
 */
export function ringWorldSizes(
  types: ReadonlyMap<string, MegastructureView>,
  names: ReadonlyMap<string, string>,
): RingWorldSizeName[] {
  const groups: { radius: number | null; keys: string[] }[] = [];
  for (const type of types.values()) {
    if (!isRingWorld(type)) continue;
    const group = groups.find((g) => g.radius === type.ring_world_radius);
    if (group) group.keys.push(type.key);
    else groups.push({ radius: type.ring_world_radius, keys: [type.key] });
  }
  if (groups.length < 2) {
    return groups.map(({ radius }) => ({
      radius,
      name: t(RING_WORLD_LABEL),
      label: t(RING_WORLD_LABEL),
    }));
  }
  const nameOf = (key: string) => megastructureName(key, names);
  const sources = groups.map(({ keys }) => {
    const site = keys
      .flatMap((key) => {
        const type = types.get(key)!;
        return type.variant_of === null
          ? type.upgrade_from
          : [...type.upgrade_from, type.variant_of];
      })
      .find((key) => types.has(key) && !isRingWorld(types.get(key)!));
    return nameOf(site ?? keys[0])
      .split(/\s+/)
      .filter((word) => word !== "");
  });
  const wordOf = (word: string) => plainWords(word)[0] ?? "";
  const shared = sources[0]
    .map(wordOf)
    .filter((word) => sources.every((words) => words.some((w) => wordOf(w) === word)));
  const owns = sources.map((words) => words.filter((word) => !shared.includes(wordOf(word))));
  const base = groups.findIndex(({ keys }) => keys.some((key) => types.get(key)!.base_game));
  const baseWords = base < 0 ? [] : owns[base].map(wordOf);
  const ringWords = new Set([...baseWords, baseWords.join("")]);
  return groups.map(({ radius }, i) => {
    const own = owns[i];
    const name = (own.length > 0 ? own : sources[i]).join(" ");
    const label = own.filter((word) => !ringWords.has(wordOf(word))).join(" ");
    return { radius, name, label: label === "" ? t(RING_WORLD_LABEL) : label };
  });
}

/** The ring world types of one size: those whose ring stands at `radius`, from any mod. */
export interface RingGroup {
  radius: number | null;
  /** The type Add sends: one the game data lays a ring out for, when one does. */
  ring: string;
  /** Its rows without its ring world types: its site's chain. */
  rows: Row[];
  /** The mod of its ring world type; null when the base game defines one. */
  section: string | null;
}

/**
 * Folds `ring`'s group, whose rows less its ring world types are `rows`, into the size of `rings`
 * whose ring stands where its does, else adds a size.
 */
export function foldRing(
  rings: RingGroup[],
  ring: string,
  rows: Row[],
  types: ReadonlyMap<string, MegastructureView>,
): void {
  const type = types.get(ring)!;
  const section = type.base_game ? null : type.source;
  const same = rings.find((group) => group.radius === type.ring_world_radius);
  if (same === undefined) {
    rings.push({ radius: type.ring_world_radius, ring, rows, section });
    return;
  }
  same.rows.push(...rows);
  same.rows.sort((a, b) => Number(a.kind !== "build") - Number(b.kind !== "build"));
  const laidOut = (key: string) => types.get(key)!.ring_world_refused === null;
  if (!laidOut(same.ring) && laidOut(ring)) same.ring = ring;
  if (section === null) same.section = null;
}

/**
 * A ring world's rows: its site's tiles and the Ring tile `ring`, which adds the ring whole, in
 * one row, then `rest`; the dialog opens the megastructure on the Ring tile.
 */
export function ringChains(
  site: readonly MegastructureStage[],
  rest: readonly MegastructureChain[],
  ring: Pick<MegastructureStage, "key" | "variant" | "label" | "refused">,
): MegastructureChain[] {
  const count = site.length + 1;
  const stage: MegastructureStage = {
    ...ring,
    short: t(RING_STAGE),
    index: count,
    count,
    ring: true,
  };
  const row: MegastructureChain = {
    label: null,
    kind: "ring",
    first: site[0]?.key ?? ring.key,
    stages: [...site.map((s) => ({ ...s, count })), stage],
    working: count,
    finished: ring.key,
  };
  return [row, ...rest];
}

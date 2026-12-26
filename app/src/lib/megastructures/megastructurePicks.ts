/**
 * What the Add megastructure dialog offers at a spot of the system view: the megastructures the
 * game data defines, grouped as the player knows them, each with its stages. What goes at the
 * spot, the type each stage writes and why the save would refuse it come from the shell.
 */
import type { MegastructureView } from "../../generated/MegastructureView";
import type { RingStage } from "../../generated/RingStage";
import {
  cleanName,
  isRuin,
  megastructureLabel,
  megastructureName,
  megastructureParts,
} from "./megastructureLabels";
import { modelThumbKey } from "./structures";
import { FINISHED, RING_WORLD_LABEL, RING_WORLD_SUMMARY } from "./megastructureCopy";
import { t } from "../i18n";
import { offeredStages } from "./ringWorldAdd";
import {
  isRingWorld,
  ringWorldSizes,
  type RingGroup,
  foldRing,
  ringChains,
} from "./ringWorldPicks";
import {
  isVariant,
  type MegastructureRowKind,
  type Row,
  familyRows,
  isInternal,
  shownRows,
  stem,
} from "./megastructureRows";
import {
  qualified,
  shortName,
  variantWords,
  labelRows,
  stageTitles,
  summaryOf,
} from "./megastructureRowNames";
import { type Offered, refusalOf } from "./megastructureFits";

/**
 * Where in the system view the Add megastructure menu was opened: on a body, with its class when
 * known, or in empty space.
 */
export type MegastructureSpot =
  | {
      readonly kind: "body";
      readonly body: number;
      readonly star: boolean;
      readonly class?: string | null;
    }
  | { readonly kind: "space"; readonly x: number; readonly y: number };

/** One stage the dialog offers, as a tile. */
export interface MegastructureStage {
  key: string;
  /** Its localised name, else the words of its key; with what tells it apart in brackets when
   * another stage of its megastructure has the same name. */
  label: string;
  /** Its name without the megastructure's: `Site`, `Nascency`, `Finished`. */
  short: string;
  /** Its place in its row, from 1. */
  index: number;
  /** How many stages its row has. */
  count: number;
  /** Why it can't be added here, such as a second relay in the system; null when it fits. */
  refused: string | null;
  /**
   * The type Add writes: the one the game swaps this stage for at the spot, such as a B-class
   * star's Dyson Swarm, else `key`.
   */
  variant: string;
  /** Whether `short` is the Finished stand-in, the stage's name being the megastructure's. */
  finishedShort?: boolean;
  /** Whether `short` is only its place, as `Stage 2`: its name says no more than the megastructure's. */
  numberedShort?: boolean;
  /** The tile that adds a ring world whole, with each quadrant at its own stage. */
  ring?: boolean;
}

/** One size of a ring world, as its size choice offers it. */
export interface RingWorldSize {
  /** The ring world type Add sends for the whole ring. */
  ring: string;
  /** What the size choice calls it: `Ring World`, `Titanic`. */
  label: string;
  /** Why the Ring tile is greyed out at this size; null when the ring fits. */
  refused: string | null;
  /** The stages a quadrant of its ring is offered at, in the grid's order. */
  stages: readonly RingStage[];
}

/** One chain of a megastructure, as a row of tiles. */
export interface MegastructureChain {
  /** What tells the row apart from the megastructure's other rows; null for a megastructure of one. */
  label: string | null;
  kind: MegastructureRowKind;
  /** The key of its first stage. */
  first: string;
  /** Its stages in chain order. */
  stages: MegastructureStage[];
  /** How many of `stages` are working stages. */
  working: number;
  /** The key of its finished stage: its last working one, else its last. */
  finished: string;
}

/** One megastructure as the player knows it, as the dialog's list shows it. */
export interface MegastructureEntry {
  /** Its section and name, unique in the list. */
  key: string;
  /** The localised name of its main chain's finished stage. */
  label: string;
  /** The mod it comes from; null for the base game's. */
  section: string | null;
  /** No type of it has a localised name: the list shows it only to a filter on its keys, last
   * in its section. */
  unnamed: boolean;
  /** How many stages its build chain has and what other rows it has: `4 stages · 2 variants`. */
  summary: string;
  chains: MegastructureChain[];
  /** The texture key of the game's picture of its main chain's finished stage, else of the last
   * stage before it that has one, or of a ruin's model where others share its picture; null when
   * there is none. */
  portrait: string | null;
  /** The kind and categories the game's build tooltip gives the first stage of its main chain
   * that has them, such as `Kilostructure · Science Production`; null when none has. */
  category: string | null;
  /** A ring world's sizes, the base game's first, then by radius; empty for any other megastructure. */
  sizes: RingWorldSize[];
  /** The size of ring world its Site and Ring tiles add; null for any other megastructure. */
  size: RingWorldSize | null;
}

/** What the list shows of a megastructure beside its name, read from its main chain's types. */
function cardOf(
  main: MegastructureChain,
  types: ReadonlyMap<string, MegastructureView>,
): Pick<MegastructureEntry, "portrait" | "category"> {
  const stages = main.stages.map((stage) => types.get(stage.key));
  const built = stages.slice(0, main.stages.findIndex((s) => s.key === main.finished) + 1);
  return {
    portrait: built.reverse().find((type) => type?.portrait)?.portrait ?? null,
    category: stages.find((type) => type?.category)?.category ?? null,
  };
}

/**
 * Gives each ruin whose card picture another megastructure of `entries` shares the picture of its
 * model: the game shows every ruin on one card.
 */
function picturedRuins(
  entries: MegastructureEntry[],
  types: ReadonlyMap<string, MegastructureView>,
): void {
  const cards = entries.map((entry) => entry.portrait);
  const shared = new Set(cards.filter((card, i) => cards.indexOf(card) !== i));
  for (const entry of entries) {
    const type = types.get(entry.chains[0].finished);
    if (type === undefined || !isRuin(type) || !shared.has(entry.portrait)) continue;
    entry.portrait = modelThumbKey(type, null) ?? entry.portrait;
  }
}

/** Whether some stage of `keys` swaps its row by the star's class. */
function swapsByStarClass(
  keys: readonly string[],
  types: ReadonlyMap<string, MegastructureView>,
): boolean {
  return keys.some((key) =>
    types.get(key)!.swaps.some((swap) => swap.classes !== null || swap.not_classes.length > 0),
  );
}

/**
 * The megastructures that go at the spot `fits` were read for. Each is a group of types joined
 * by the stages they are built over, the working type a ruin belongs to and the type a build
 * turns into, and the groups of one name in one section are one megastructure. Its main build
 * chain names it and comes first, then its other chains, then its ruined and restored versions.
 * The base game's come first, then each mod's under its name, each section by name, and a mod's
 * unnamed types last. A type `fits` does not offer is left out, and one it refuses is listed
 * greyed out with the reason. Every ring world chain is one Ring World megastructure, in the base
 * game's section when the base game defines a ring, with a size for each radius its chains' rings
 * stand at, the base game's first, then by radius. Its stages past its site are one Ring tile
 * after the site, which adds the ring whole; both add the size `ringSize` picks, else the first,
 * and keep the first size's keys. The Ring tile is greyed out with the reason `fits` gives for
 * the size's ring world type. A row of a megastructure whose types are all made from script and
 * have no localised name, such as the Gateway family's `blokkat_dummy_mega`, is left out.
 *
 * A type the game data does not offer is left out. A type the game makes only by swapping a
 * finished row, such as a star class's Dyson Sphere, is not listed: the stage it is swapped from
 * is, and its `variant` is the type `fits` says the game makes of it there. The ruins of a
 * star class's chain go with it.
 */
export function megastructureEntries(
  types: ReadonlyMap<string, MegastructureView>,
  names: ReadonlyMap<string, string>,
  fits: Offered,
  ringSize: string | null = null,
): MegastructureEntry[] {
  const named = (key: string) => cleanName(names.get(key) ?? "") !== "";
  const nameOf = (key: string) => megastructureName(key, names);
  /** What the words of `key` call it, its stage number and state left out. */
  const keyName = (key: string) => megastructureParts(key, types).name;
  const variantOf = (key: string) => types.get(key)!.variant;
  const fitting = [...types.values()].filter((type) => fits.has(type.key));
  const families = new Map<
    string,
    { label: string; section: string | null; unnamed: boolean; byClass: boolean; rows: Row[] }
  >();
  const rings: RingGroup[] = [];
  for (const { id, rows: built } of familyRows(fitting)) {
    const shown = shownRows(built, types);
    if (shown === null) continue;
    const byClass = swapsByStarClass(built[0].keys, types);
    const ring = shown.flatMap((row) => row.keys).find((k) => isRingWorld(types.get(k)!)) ?? null;
    if (ring !== null) {
      const rows = shown
        .map((row) => ({ ...row, keys: row.keys.filter((k) => !isRingWorld(types.get(k)!)) }))
        .filter((row) => row.keys.length > 0);
      foldRing(rings, ring, rows, types);
      continue;
    }
    const [mainRow, ...otherRows] = shown;
    const rows = [mainRow, ...otherRows.filter((row) => !isInternal(row, types, named))];
    const main = rows[0].keys;
    const finished = main[main.length - 1];
    const unnamed = !built.some((row) => row.keys.some(named));
    const namedStage =
      [...main].reverse().find(named) ?? built.flatMap((row) => row.keys).find(named);
    const label = unnamed ? megastructureLabel(stem(finished)) : nameOf(namedStage ?? finished);
    const top = types.get(finished)!;
    const section = top.base_game ? null : top.source;
    const key = `${section ?? ""}/${unnamed ? `?${id}` : label}`;
    const family = families.get(key);
    if (!family) {
      families.set(key, { label, section, unnamed, byClass, rows });
      continue;
    }
    family.byClass ||= byClass;
    const [first, ...rest] = rows;
    family.rows.push(first.kind === "ruins" ? first : { ...first, kind: "variant" }, ...rest);
    family.rows.sort((a, b) => Number(a.kind === "ruins") - Number(b.kind === "ruins"));
  }
  const chainsOf = (rows: Row[], label: string): MegastructureChain[] => {
    labelRows(rows, label, nameOf, named, variantOf);
    const titles = stageTitles(rows, label, nameOf, variantOf);
    return rows.map((row): MegastructureChain => {
      const working = row.keys.filter((k) => !isVariant(types.get(k)!)).length;
      const finishedAt = new Set<number>();
      const numberedAt = new Set<number>();
      const shorts = row.keys.map((k, i) => {
        const short = named(k)
          ? shortName(nameOf(k), label)
          : shortName(keyName(k), keyName(rows[0].keys[rows[0].keys.length - 1]));
        if (short !== "") return short;
        if (isVariant(types.get(k)!)) return variantWords(variantOf(k));
        if (i < row.keys.length - 1) {
          numberedAt.add(i);
          return t("megastructures.stage_number", { n: i + 1 });
        }
        finishedAt.add(i);
        return t(FINISHED);
      });
      return {
        label: row.label,
        kind: row.kind,
        first: row.keys[0],
        stages: row.keys.map((k, i) => ({
          key: k,
          label: titles.get(k)!,
          short:
            shorts.indexOf(shorts[i]) === shorts.lastIndexOf(shorts[i])
              ? shorts[i]
              : qualified(shorts[i], String(i + 1)),
          index: i + 1,
          count: row.keys.length,
          ...(finishedAt.has(i) ? { finishedShort: true } : {}),
          ...(numberedAt.has(i) ? { numberedShort: true } : {}),
          refused: refusalOf(fits, k),
          variant: fits.get(k)?.variant ?? k,
        })),
        working,
        finished: row.keys[Math.max(working, 1) - 1],
      };
    });
  };
  const entries: MegastructureEntry[] = [];
  for (const [key, family] of families) {
    const { label, section, unnamed, byClass, rows } = family;
    const chains = chainsOf(rows, label);
    const summary = summaryOf(rows, byClass);
    const card = cardOf(chains[0], types);
    entries.push({ key, label, section, unnamed, summary, chains, ...card, sizes: [], size: null });
  }
  if (rings.length > 0) {
    const sizeNames = ringWorldSizes(types, names);
    rings.sort(
      (a, b) =>
        Number(a.section !== null) - Number(b.section !== null) ||
        (a.radius ?? 0) - (b.radius ?? 0),
    );
    const sized = rings.map((group) => {
      const type = types.get(group.ring)!;
      const sizeName = sizeNames.find((s) => s.radius === group.radius);
      const name = rings.length > 1 ? (sizeName?.name ?? t(RING_WORLD_LABEL)) : t(RING_WORLD_LABEL);
      const chains = chainsOf(group.rows, name);
      const build = chains[0]?.kind === "build";
      const size: RingWorldSize = {
        ring: group.ring,
        label: sizeName?.label ?? t(RING_WORLD_LABEL),
        refused: refusalOf(fits, group.ring),
        stages: offeredStages(type.ring_world_refused_stages),
      };
      return {
        size,
        name,
        site: build ? chains[0].stages : [],
        rest: build ? chains.slice(1) : chains,
      };
    });
    const [base] = sized;
    const chosen = sized.find((s) => s.size.ring === ringSize) ?? base;
    const site = chosen.site.map((stage, i) => ({ ...stage, key: base.site[i]?.key ?? stage.key }));
    const chains = ringChains(site, chosen.rest, {
      key: base.size.ring,
      variant: chosen.size.ring,
      label: chosen.name,
      refused: chosen.size.refused,
    });
    const section = rings[0].section;
    entries.push({
      key: `${section ?? ""}/ring_world`,
      label: t(RING_WORLD_LABEL),
      section,
      unnamed: false,
      summary: t(RING_WORLD_SUMMARY),
      chains,
      ...cardOf(chains[0], types),
      sizes: sized.map((s) => s.size),
      size: chosen.size,
    });
  }
  picturedRuins(entries, types);
  return entries.sort(
    (a, b) =>
      Number(a.unnamed) - Number(b.unnamed) ||
      Number(a.section !== null) - Number(b.section !== null) ||
      (a.section ?? "").localeCompare(b.section ?? "") ||
      a.label.localeCompare(b.label),
  );
}

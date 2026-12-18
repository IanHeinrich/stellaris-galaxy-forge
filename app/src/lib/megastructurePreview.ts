/**
 * What the Add megastructure dialog shows of a type: its tile's picture in the chosen owner's
 * culture, and the preview beside the tiles with the game's description, what it produces, what
 * it gives its owner and what adding it also writes.
 */
import type { ConstructionLineView } from "../generated/ConstructionLineView";
import type { CountryNode } from "../generated/CountryNode";
import type { MegastructureView } from "../generated/MegastructureView";
import type { SummaryKind } from "../generated/SummaryKind";
import type { SystemDetails } from "../generated/SystemDetails";
import { MEGASTRUCTURE_ICON_KEY } from "./details/icons";
import { producedRows, type ResourceRow } from "./details/resources";
import { cleanName } from "./details/labels";
import { megastructureLook, modelKey } from "./details/structures";
import { plainGameText } from "./gameText";
import { t, type MessageKey } from "./i18n";
import { addLabel, stageLine } from "./megastructureCopy";
import {
  type MegastructureChain,
  type MegastructureEntry,
  type MegastructureStage,
} from "./megastructurePicks";

/**
 * The most pixels along a model's longer side in the dialog's tiles and its picture, the larger
 * at about 200 px: a model baked at the system view's size takes seconds.
 */
export const MEGASTRUCTURE_THUMB_PX = 256;

/**
 * The camera's degrees off straight down in the dialog's tiles and its picture, steeper than the
 * map's so a ring's side shows and a flat model reads as a ring rather than a line. The baker
 * also draws a model seen at its own tilt brighter.
 */
export const MEGASTRUCTURE_THUMB_TILT = 40;

/**
 * The textures a tile of `type` shows, the first that lands: its model in `culture`, bare for
 * no culture, else the game's megastructure icon when it has no model or the model fails.
 */
export function megastructureThumbKeys(
  type: MegastructureView | undefined,
  culture: string | null,
): string[] {
  const look = megastructureLook(type);
  if (look.kind !== "model") return [MEGASTRUCTURE_ICON_KEY];
  const key = modelKey(culture, look.entity, 0, {
    tilt: MEGASTRUCTURE_THUMB_TILT,
    px: MEGASTRUCTURE_THUMB_PX,
  });
  return [key, MEGASTRUCTURE_ICON_KEY];
}

/**
 * The graphical culture `owner` builds in: the one its country in `countries` names, else the
 * one the save shows on a station or megastructure it owns in `systems`; null for no owner,
 * or one with none read yet.
 */
export function ownerCulture(
  owner: number | null,
  systems: Iterable<SystemDetails>,
  countries?: ReadonlyMap<number, CountryNode>,
): string | null {
  if (owner === null) return null;
  const named = countries?.get(owner)?.graphical_culture;
  if (named) return named;
  const all = [...systems];
  const stations = all.flatMap((d) => [d.starbase, ...d.other_starbases]);
  const rows = [...stations, ...all.flatMap((d) => d.megastructures)];
  return rows.find((row) => row?.owner === owner && row.culture)?.culture ?? null;
}

/** Whether the editor has a model to draw a type with. */
export function hasModel(type: MegastructureView | undefined): boolean {
  return megastructureLook(type).kind === "model";
}

/**
 * The localisation keys a stage's description is read from, the first with any text: the
 * `_DESC` and `_MEGASTRUCTURE_DETAILS` of the type Add writes, `variant`, then the stage's own,
 * then the `_MEGASTRUCTURE_DETAILS` the build menu shows for the first stage of the
 * megastructure's main build chain.
 */
export function megastructureDescriptionKeys(
  key: string,
  entry: MegastructureEntry,
  variant: string = key,
): string[] {
  const keys = [
    `${variant}_DESC`,
    `${variant}_MEGASTRUCTURE_DETAILS`,
    `${key}_DESC`,
    `${key}_MEGASTRUCTURE_DETAILS`,
    `${entry.chains[0].first}_MEGASTRUCTURE_DETAILS`,
  ];
  return keys.filter((k, i) => keys.indexOf(k) === i);
}

const PLACES: Readonly<Record<ConstructionLineView["on"], MessageKey>> = {
  system: "megastructures.place_system",
  body: "megastructures.place_body",
  planets: "megastructures.place_planets",
  owner: "megastructures.place_owner",
};

const KINDS: readonly SummaryKind[] = ["modifier", "deposit"];

/** A line's words by the kinds it names and by the article its name takes. */
const LINES: Record<string, Record<"a" | "an", MessageKey>> = {
  modifier: { a: "megastructures.line_modifier_a", an: "megastructures.line_modifier_an" },
  deposit: { a: "megastructures.line_deposit_a", an: "megastructures.line_deposit_an" },
  modifier_and_deposit: {
    a: "megastructures.line_both_a",
    an: "megastructures.line_both_an",
  },
};

/** Where a line lands, in the player's words, with when it lands when that is not always. */
function placeOf(line: ConstructionLineView): string {
  if (!line.conditional || line.on === "owner") return t(PLACES[line.on]);
  if (line.on === "planets") return t("megastructures.place_some_planets");
  if (line.on === "system") return t("megastructures.place_system_owned");
  return t("megastructures.place_body_sometimes");
}

/**
 * What adding a type also writes, one sentence each: "An Arc Furnace modifier and deposit on
 * some planets in the system". A modifier and a deposit of one name in one place share a line,
 * and a modifier that runs out says so.
 */
export function constructionLines(summary: readonly ConstructionLineView[]): string[] {
  const lines = new Map<string, { name: string; place: string; kinds: Set<SummaryKind> }>();
  for (const line of summary) {
    const name = plainGameText(line.name) || line.key;
    const place = line.permanent
      ? placeOf(line)
      : t("megastructures.place_limited", { place: placeOf(line) });
    const at = `${name}|${place}`;
    const seen = lines.get(at);
    if (seen) seen.kinds.add(line.kind);
    else lines.set(at, { name, place, kinds: new Set([line.kind]) });
  }
  return [...lines.values()].map(({ name, place, kinds }) => {
    const what = KINDS.filter((kind) => kinds.has(kind)).join("_and_");
    const an = /^[aeiou]/i.test(name) ? "an" : "a";
    return t(LINES[what]?.[an] ?? LINES.modifier[an], { name, place });
  });
}

/** What the preview shows of the type the dialog has selected. */
export interface MegastructurePreview {
  /** The stage selected. */
  key: string;
  /** The type Add writes: the stage's, or the one the game swaps it for at the spot. */
  variant: string;
  /** Its full name: the variant's when it has one, else the stage's title. */
  label: string;
  /** `Stage 3 of 4: Maturity`; null for a chain of one, a ruins row or a variant's row. */
  stage: string | null;
  /** The Add button's text. */
  add: string;
  /** The keys the description is read from, the first with any text. */
  descriptionKeys: string[];
  /** The game's description with its markup kept; null when the game gives none. */
  description: string | null;
  /** What it produces each month, per resource. */
  produces: ResourceRow[];
  /** What it gives its owner, as the game's tooltip says it. */
  effects: string[];
  /** What adding it also writes to its system, planets and owner. */
  writes: string[];
  /** Whether the editor has a model to draw it with. */
  model: boolean;
  /** Why the save would refuse it here; null when it fits. */
  refused: string | null;
}

/**
 * The preview of `stage`, one of `chain`'s, a row of `entry`. `type` is the type Add writes,
 * `stage.variant`'s. Names come from `names`, and the description from `text`, which keeps the
 * game's markup, else from `names`.
 */
export function megastructurePreview(
  stage: MegastructureStage,
  chain: MegastructureChain,
  entry: MegastructureEntry,
  type: MegastructureView | undefined,
  names: ReadonlyMap<string, string>,
  icons: ReadonlyMap<string, string> = new Map(),
  text: (key: string) => string = (key) => names.get(key) ?? "",
): MegastructurePreview {
  const descriptionKeys = megastructureDescriptionKeys(stage.key, entry, stage.variant);
  const description = descriptionKeys.map(text).find((found) => found.trim() !== "") ?? null;
  const variantName = stage.variant === stage.key ? "" : cleanName(names.get(stage.variant) ?? "");
  return {
    key: stage.key,
    variant: stage.variant,
    label: variantName || stage.label,
    stage: stageLine(stage, chain),
    add: addLabel(stage, chain),
    descriptionKeys,
    description,
    produces: producedRows(type?.produces ?? [], icons),
    effects: (type?.country_effects ?? []).map((effect) => effect.text),
    writes: constructionLines(type?.construction_summary ?? []),
    model: hasModel(type),
    refused: stage.refused,
  };
}

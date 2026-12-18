import type { FlagIcon } from "../../generated/FlagIcon";
import type { MegastructureSummary } from "../../generated/MegastructureSummary";
import type { SpecialKind } from "../../generated/SpecialKind";
import type { SpecialSystem } from "../../generated/SpecialSystem";
import { megastructureName, shownMegastructures } from "../details/labels";
import { displayNameIn, type Names } from "../names";
import { KIND_ORDER, kindColor, kindIcon, kindLabel, kindNotable } from "../special";
import { titleCase } from "../text";
import type { LabelTier } from "./labels";

export const KIND_STYLE = Object.fromEntries(
  KIND_ORDER.map((kind) => [kind, { color: kindColor(kind) }]),
) as Record<SpecialKind, { color: number }>;

/** Kinds that own whole territories: the owners layer emphasises their borders instead of badging each system. */
export const TERRITORY_KINDS: ReadonlySet<SpecialKind> = new Set(["marauder", "fallen_empire"]);
/** One bright colour for every emphasised territory. */
export const EMPHASIS_COLOR = 0xffe08a;

/** Whether a kind's badge shows at the given zoom tier. */
export function badgeVisible(kind: SpecialKind, tier: LabelTier): boolean {
  if (TERRITORY_KINDS.has(kind)) return false;
  return kindNotable(kind) || tier !== "none";
}

/** Screen-pixel geometry of a badge plate: large on the whole-galaxy view, compact once names show. */
export interface BadgeGeometry {
  icon: number;
  font: number;
  pad: number;
  gap: number;
  radius: number;
  halo: number;
}

export const BADGE_FAR: BadgeGeometry = { icon: 26, font: 13, pad: 5, gap: 5, radius: 6, halo: 18 };
export const BADGE_NEAR: BadgeGeometry = { icon: 18, font: 11, pad: 4, gap: 4, radius: 5, halo: 0 };

export function badgeGeometry(tier: LabelTier): BadgeGeometry {
  return tier === "none" ? BADGE_FAR : BADGE_NEAR;
}

export type BadgeSide = "above" | "below";

/** Neighbouring badges on the whole-galaxy view alternate sides so they do not stack. */
export function badgeSide(id: number, tier: LabelTier): BadgeSide {
  return tier === "none" && id % 2 === 1 ? "below" : "above";
}

/** The game's name and art for each vanilla guardian, for when its definitions are not loaded. */
export const LEVIATHANS: Record<string, { name: string; icon: string }> = {
  guardians_init_dragon: {
    name: "NAME_Ether_Drake",
    icon: "symbol:zoological/flag_zoological_9.dds",
  },
  guardians_init_horror: {
    name: "NAME_Dimensional_Horror",
    icon: "symbol:zoological/flag_zoological_18.dds",
  },
  guardians_init_fortress: {
    name: "NAME_Enigmatic_Fortress",
    icon: "symbol:spherical/flag_spherical_1.dds",
  },
  guardians_init_dreadnought: {
    name: "NAME_Automated_Dreadnought",
    icon: "symbol:pointy/flag_pointy_15.dds",
  },
  guardians_init_stellarites: {
    name: "NAME_Stellarite_Devourer",
    icon: "symbol:ornate/flag_ornate_19.dds",
  },
  guardians_init_technosphere: {
    name: "NAME_Infinity_Machine",
    icon: "symbol:spherical/flag_spherical_2.dds",
  },
  guardians_init_hive: {
    name: "NAME_Hive_Asteroid",
    icon: "symbol:zoological/flag_zoological_1.dds",
  },
  guardians_init_hatchling: {
    name: "NAME_Voidspawn",
    icon: "symbol:zoological/flag_zoological_11.dds",
  },
  guardians_init_wraith: { name: "NAME_Wraith", icon: "symbol:ornate/flag_ornate_17.dds" },
  elderly_tiyanki_system: {
    name: "NAME_Elderly_Tiyanki",
    icon: "symbol:zoological/flag_zoological_4.dds",
  },
  scavenger_system: { name: "NAME_Scavenger_Bot", icon: "symbol:spherical/flag_spherical_16.dds" },
  toxic_knights_finish: {
    name: "NAME_Toxic_God",
    icon: "symbol:zoological/flag_zoological_24.dds",
  },
};

const INITIALIZER_PREFIX = /^(guardians_init_|mem_|the_)+/;
const INITIALIZER_SUFFIX = /(_initializer|_system|_init|_\d+)+$/;

/** `mem_mortis_system_initializer` → `Mortis`, `abandoned_gateways_01` → `Abandoned Gateways`. */
export function humaniseInitializer(initializer: string): string {
  const core = initializer.replace(INITIALIZER_PREFIX, "").replace(INITIALIZER_SUFFIX, "");
  return titleCase((core === "" ? initializer : core).split("_"));
}

/** The key the game names an initializer by where the empire creator offers it as a start. */
export function initializerNameKey(initializer: string): string {
  return `${initializer}_NAME`;
}

/** What an initializer is called: the game's name, else its key made readable. */
export function initializerName(initializer: string, names: Names): string {
  return names.get(initializerNameKey(initializer)) || humaniseInitializer(initializer);
}

/**
 * The vanilla stand-in for an initializer the loaded game data does not define, which is every
 * one of them when no game data is loaded.
 */
function vanilla<T>(special: SpecialSystem | undefined, table: Record<string, T>): T | undefined {
  return special && !special.initializer_known ? table[special.initializer] : undefined;
}

/** The classifier's name when it says more than the system's own. */
function classifierLabel(special: SpecialSystem | undefined, systemName: string): string | null {
  const label = special?.label ?? "";
  return label !== "" && label !== systemName ? label : null;
}

function initializerLabel(special: SpecialSystem | undefined, names: Names): string | null {
  return special && special.initializer !== "" ? initializerName(special.initializer, names) : null;
}

/** Vanilla enclaves whose country takes a random generated name, so the badge names the enclave. */
const GENERATED_NAME_HIDDEN: ReadonlySet<string> = new Set(["salvager_enclave"]);

function hidesGeneratedName(initializer: string): boolean {
  return GENERATED_NAME_HIDDEN.has(initializer.replace(INITIALIZER_SUFFIX, ""));
}

/**
 * The badge text, always saying what the system is: a leviathan by the country the classifier
 * found, a landmark by the megastructure standing there, an enclave by the classifier's name
 * unless that name is a generated one this map hides, hidden content by its kind alone, else
 * the classifier's name; a humanised initializer before the kind alone.
 */
export function badgeLabel(
  kind: SpecialKind,
  special: SpecialSystem | undefined,
  systemName: string,
  names: ReadonlyMap<string, string>,
  megastructures: readonly MegastructureSummary[] = [],
): string {
  switch (kind) {
    case "leviathan": {
      const key = vanilla(special, LEVIATHANS)?.name;
      const name = key === undefined ? undefined : displayNameIn(names, key);
      return (
        classifierLabel(special, systemName) ??
        name ??
        initializerLabel(special, names) ??
        kindLabel(kind)
      );
    }
    case "landmark": {
      const megastructure = shownMegastructures(megastructures)[0];
      return (
        (megastructure && megastructureName(megastructure.kind, names)) ??
        initializerLabel(special, names) ??
        classifierLabel(special, systemName) ??
        kindLabel(kind)
      );
    }
    case "enclave": {
      const hidden =
        special?.label_is_generated_name === true && hidesGeneratedName(special.initializer);
      const label = hidden ? null : classifierLabel(special, systemName);
      return label ?? initializerLabel(special, names) ?? kindLabel(kind);
    }
    case "holy_world":
    case "contingency":
    case "horizon_signal":
    case "cutholoid":
      return kindLabel(kind);
    case "marauder":
    case "fallen_empire":
    case "unique":
      return classifierLabel(special, systemName) ?? kindLabel(kind);
    default:
      return kind satisfies never;
  }
}

/** The texture key for a flag symbol, the game's white-on-transparent emblem art. */
export function symbolKey(icon: FlagIcon | null | undefined): string | null {
  return icon ? `symbol:${icon.category}/${icon.file}` : null;
}

/**
 * The texture key for a badge's icon: the spawned country's flag symbol for a leviathan, an
 * enclave, a fallen empire or its holy world, else the kind's icon.
 */
export function badgeIconKey(kind: SpecialKind, special: SpecialSystem | undefined): string {
  const countryIcon = symbolKey(special?.countries[0]?.icon);
  switch (kind) {
    case "leviathan":
      return countryIcon ?? vanilla(special, LEVIATHANS)?.icon ?? kindIcon(kind);
    case "enclave":
    case "holy_world":
    case "fallen_empire":
      return countryIcon ?? kindIcon(kind);
    case "marauder":
    case "landmark":
    case "unique":
    case "contingency":
    case "horizon_signal":
    case "cutholoid":
      return kindIcon(kind);
    default:
      return kind satisfies never;
  }
}

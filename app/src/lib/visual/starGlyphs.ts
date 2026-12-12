import type { StarClassView } from "../../generated/StarClassView";
import { starCount } from "../details/starBody";

export interface StarGlyph {
  tint: number;
  /** Nominal radius in screen pixels at the base zoom. */
  size: number;
  /** Draw a faint ring around the core (black holes). */
  ring: boolean;
}

const BASE = 4;

const CLASSES: Array<[prefix: string, glyph: StarGlyph]> = [
  ["sc_black_hole", { tint: 0x1a1020, size: BASE * 1.1, ring: true }],
  ["sc_neutron_star", { tint: 0xbfe0ff, size: BASE * 0.7, ring: false }],
  ["sc_pulsar", { tint: 0xbfe0ff, size: BASE * 0.7, ring: false }],
  ["sc_b", { tint: 0x9fc4ff, size: BASE * 1.2, ring: false }],
  ["sc_a", { tint: 0xf4f6ff, size: BASE * 1.1, ring: false }],
  ["sc_f", { tint: 0xfff4c2, size: BASE, ring: false }],
  ["sc_g", { tint: 0xffe066, size: BASE, ring: false }],
  ["sc_k", { tint: 0xffa64d, size: BASE * 0.9, ring: false }],
  ["sc_m", { tint: 0xff5c4d, size: BASE * 0.8, ring: false }],
  // Before the brown dwarf's `sc_t`, which would otherwise take it.
  ["sc_toxoid", { tint: 0x9aa3ad, size: BASE * 0.9, ring: false }],
  ["sc_t", { tint: 0xc0664e, size: BASE * 0.8, ring: false }],
];

const MULTI: StarGlyph = { tint: 0xfff0c8, size: BASE * 1.3, ring: false };
const OTHER: StarGlyph = { tint: 0x9aa3ad, size: BASE * 0.9, ring: false };

/**
 * Colour and size for a star class: one of several stars by its count in `classes`, else matched
 * by prefix so modded classes still get a colour.
 */
export function starGlyph(
  starClass: string,
  classes: ReadonlyMap<string, StarClassView>,
): StarGlyph {
  const sc = starClass.toLowerCase();
  const view = classes.get(starClass);
  // A class the install does not list has no count, and `sc_binary_*` would take `sc_b`'s colour.
  const multi = view
    ? starCount(view) > 1
    : sc.includes("binary") || sc.includes("trinary") || sc.includes("quaternary");
  if (multi) return MULTI;
  for (const [prefix, glyph] of CLASSES) {
    if (sc.startsWith(prefix)) return glyph;
  }
  return OTHER;
}

/** The light a neutron star or a pulsar throws off its poles, which other stars lack. */
export type StarFlare = "pulsar" | "neutron";

const FLARES: Array<[prefix: string, flare: StarFlare]> = [
  ["sc_pulsar", "pulsar"],
  ["sc_neutron_star", "neutron"],
];

/** The flare `starClass` draws in the system view, matched by prefix as its colour is. */
export function starFlare(starClass: string): StarFlare | null {
  const sc = starClass.toLowerCase();
  return FLARES.find(([prefix]) => sc.startsWith(prefix))?.[1] ?? null;
}

/** The game's own texture for `starClass`, keyed by an exact match in `classes`. */
export function starTextureKey(
  starClass: string,
  classes: ReadonlyMap<string, StarClassView>,
): { key: string; scale: number } | null {
  const view = classes.get(starClass);
  return view ? { key: view.texture_key, scale: view.icon_scale } : null;
}

/**
 * The class drawn for any system that names none: a scenario system whose initializer draws from
 * a random list, names none or is missing from the install, or any before game data loads.
 */
const RANDOM_STAR_CLASS = "sc_g";

/**
 * The class a system's art is chosen by: its own, which the core gives a scenario system from its
 * initializer, else the stand-in for a star the game picks only when it generates the galaxy.
 */
export function drawnStarClass(node: { star_class: string }): string {
  return node.star_class === "" ? RANDOM_STAR_CLASS : node.star_class;
}

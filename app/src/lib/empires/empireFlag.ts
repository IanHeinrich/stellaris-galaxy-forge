import type { CountryNode } from "../../generated/CountryNode";
import type { EmpireFlag } from "../../generated/EmpireFlag";
import type { FlagParts } from "../../generated/FlagParts";
import type { FlagRef } from "../../generated/FlagRef";
import type { MapColor } from "../../generated/MapColor";
import { flagKey } from "./flagKey";
import { t, type MessageKey } from "../i18n";
import { keyWords, numberedWords } from "../text";

/** Which of a palette colour's looks a swatch shows: on the map, or in the flag. */
export type PaletteUse = "map" | "flag";

/** One colour of the palette; one with no `color` is named without a swatch. */
export interface Swatch {
  key: string;
  label: string;
  color?: string;
}

/**
 * A palette colour as a swatch: its colour for `use`, and its name, or a note that it is not there.
 * Until a palette is read, its name in words alone.
 */
export function paletteSwatch(
  name: string,
  palette: ReadonlyMap<string, MapColor>,
  use: PaletteUse,
): Swatch {
  const color = palette.get(name);
  if (palette.size === 0) return { key: name, label: keyWords(name) };
  if (color === undefined) return { key: name, label: t("edits.flags.unknown_color", { name }) };
  return { key: name, label: color.label ?? keyWords(name), color: color[use] };
}

/** Why the flag is read-only until the install's emblems and backgrounds are read. */
export const FLAG_NEEDS_GAME_DATA: MessageKey = "edits.flags.needs_game_data";

/** Which palette the swatches come from, and what choosing from a mod's asks of the save. */
export function paletteLines(
  palette: ReadonlyMap<string, MapColor>,
  source: string | null,
): string[] {
  if (palette.size === 0) return [t("edits.flags.palette_needs_game_data")];
  if (source === null) return [t("edits.flags.palette_stellaris")];
  return [t("edits.flags.palette_mod", { source }), t("edits.flags.palette_needs_mod")];
}

/** The flag an empire has, as the op takes it; null when the save gives no complete flag. */
export function empireFlag(country: CountryNode): EmpireFlag | null {
  const icon = country.flag_icon;
  const background = country.flag_background;
  const [primary, secondary] = country.colors;
  if (!icon || !background || primary === undefined || secondary === undefined) return null;
  return {
    icon_category: icon.category,
    icon_file: icon.file,
    background: background.file,
    primary,
    secondary,
  };
}

/** Whether two flags are the same in every part. */
export function sameFlag(a: EmpireFlag, b: EmpireFlag): boolean {
  return (
    a.icon_category === b.icon_category &&
    a.icon_file === b.icon_file &&
    a.background === b.background &&
    a.primary === b.primary &&
    a.secondary === b.secondary
  );
}

/** An emblem or a background to choose, by the words of its file's name. */
export interface FlagTile {
  key: string;
  label: string;
  /** The texture keys of its picture. */
  art: readonly string[];
}

/** `flag_pointy_02.dds` as `Pointy 2`, `flag_BG_3.dds` as `Background 3` and `00_solid.dds` as `Solid`. */
export function flagWords(file: string): string {
  const name = file
    .replace(/\.dds$/i, "")
    .replace(/^(?:flag|\d+)_/i, "")
    .replace(/^bg(?=_)/i, "background");
  return numberedWords(name);
}

/** The key of an emblem's tile, which names its category and file. */
export function emblemKey(category: string, file: string): string {
  return `${category}/${file}`;
}

export function emblemTile(key: string): FlagTile {
  return { key, label: flagWords(key.slice(key.indexOf("/") + 1)), art: [`flag:${key}`] };
}

/** A folder of emblems, its label saying how many it holds and which mods they are from. */
export interface EmblemCategory {
  key: string;
  label: string;
  tiles: FlagTile[];
}

/** The install's emblem categories, the game's by name, then those only mods add. */
export function emblemCategories(parts: FlagParts): EmblemCategory[] {
  const categories = parts.emblems.map(({ name, files }) => {
    const mods = [...new Set(files.map((f) => f.source))];
    const modded = mods.every((mod) => mod !== null);
    const said = { name: keyWords(name), count: files.length };
    const from = mods.length === 1 ? mods[0] : t("counts.mod", { n: mods.length });
    return {
      key: name,
      label:
        modded && from !== null
          ? t("edits.flags.category_from_mod", { ...said, mod: from })
          : t("edits.flags.category", said),
      tiles: files.map((f) => emblemTile(emblemKey(name, f.file))),
      modded,
    };
  });
  return categories
    .sort((a, b) => Number(a.modded) - Number(b.modded) || a.label.localeCompare(b.label))
    .map(({ key, label, tiles }) => ({ key, label, tiles }));
}

/** A background in the colours `colors`, without the emblem. */
export function backgroundTile(
  file: string,
  background: FlagRef,
  colors: readonly string[],
): FlagTile {
  return {
    key: file,
    label: flagWords(file),
    art: [flagKey({ ...background, file }, null, colors)],
  };
}

/** `tiles` with `own`, what the empire has now, first where the install lacks it. */
export function withOwn<T extends { key: string }>(tiles: readonly T[], own: T): readonly T[] {
  return tiles.some((tile) => tile.key === own.key) ? tiles : [own, ...tiles];
}

/** The mods the flag's emblem and background come from, each once. */
export function flagMods(flag: EmpireFlag, parts: FlagParts): string[] {
  const emblem = parts.emblems
    .find((category) => category.name === flag.icon_category)
    ?.files.find((f) => f.file === flag.icon_file);
  const background = parts.backgrounds.find((f) => f.file === flag.background);
  const mods = [emblem?.source, background?.source].filter(
    (mod): mod is string => typeof mod === "string",
  );
  return [...new Set(mods)];
}

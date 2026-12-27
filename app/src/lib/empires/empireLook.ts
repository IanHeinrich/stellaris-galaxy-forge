/** What the window for an empire's name, flag and colours chooses, and the edit it makes. */
import type { CountryNode } from "../../generated/CountryNode";
import type { EmpireFlag } from "../../generated/EmpireFlag";
import type { MapColor } from "../../generated/MapColor";
import type { Op } from "../../generated/Op";
import { msg } from "../i18n";
import { entityName, kindAndId, templateName } from "../names";
import { oneStep } from "../systemsBatch";
import { fillName } from "../visual/ownerColors";
import { emblemKey, empireFlag, sameFlag } from "./empireFlag";

export interface EmpireLook {
  name: string;
  /** The emblem as `emblemKey` names it; like the background, empty where the save gives no complete flag. */
  emblem: string;
  background: string;
  /** The first two flag colours, empty where the flag has none. */
  primary: string;
  secondary: string;
  /** Whether the map takes `border` and `fill` in place of the flag's own two colours. */
  independent: boolean;
  border: string;
  fill: string;
}

/** What the player has chosen over the empire's own. */
export type LookDraft = Partial<EmpireLook>;

/** How `country` looks now. */
export function empireLook(country: CountryNode): EmpireLook {
  const flag = empireFlag(country);
  const [primary = "", secondary = ""] = country.colors;
  return {
    name: templateName(country),
    emblem: flag === null ? "" : emblemKey(flag.icon_category, flag.icon_file),
    background: flag?.background ?? "",
    primary,
    secondary,
    independent: country.use_map_color,
    border: country.painted_border ?? "",
    fill: country.painted_fill ?? "",
  };
}

/** `country`'s look with `draft` over it. */
export function lookWith(country: CountryNode, draft: LookDraft): EmpireLook {
  const look = { ...empireLook(country), ...draft };
  if (look.independent) return look;
  const { primary, secondary } = look;
  return { ...look, border: primary || secondary, fill: secondary || primary };
}

/**
 * The part of a draft that ticks or unticks the empire's own map colours. Ticked, they start as the
 * map paints them with `draft`, or as the empire has them already.
 */
export function independentPart(
  country: CountryNode,
  draft: LookDraft,
  on: boolean,
  palette: ReadonlyMap<string, MapColor>,
): LookDraft {
  const { border, fill } = empireLook(country);
  if (!on || country.use_map_color) return { independent: on, border, fill };
  const drafted = draftedCountry(country, draft);
  return {
    independent: on,
    border: drafted.painted_border ?? "",
    fill: fillName(drafted, palette) ?? "",
  };
}

function flagIn(look: EmpireLook): EmpireFlag {
  const cut = look.emblem.indexOf("/");
  return {
    icon_category: look.emblem.slice(0, cut),
    icon_file: look.emblem.slice(cut + 1),
    background: look.background,
    primary: look.primary,
    secondary: look.secondary,
  };
}

/** `country` as it would be read once `draft` is saved, for the pictures of it. */
export function draftedCountry(country: CountryNode, draft: LookDraft): CountryNode {
  if (Object.keys(draft).length === 0) return country;
  const look = lookWith(country, draft);
  const colors = [...country.colors];
  // A save with map colours keeps them last. While the map uses the flag's, each follows the flag
  // colour it matched.
  if (country.has_map_colors === true && colors.length >= 4) {
    const own = look.independent || country.use_map_color;
    const [border, fill] = colors.slice(-2);
    colors.splice(
      -2,
      2,
      own || border === colors[0] ? look.border : border,
      own || fill === colors[1] ? look.fill : fill,
    );
  }
  const drafted = {
    ...country,
    colors,
    use_map_color: look.independent,
    border_color: look.independent ? look.border : null,
    fill_color: look.independent ? look.fill : null,
    painted_border: look.border,
    painted_fill: look.fill,
  };
  if (empireFlag(country) === null || country.flag_background === null) return drafted;
  const flag = flagIn(look);
  colors.splice(0, 2, flag.primary, flag.secondary);
  return {
    ...drafted,
    flag_icon: { category: flag.icon_category, file: flag.icon_file },
    flag_background: { ...country.flag_background, file: flag.background },
  };
}

/** The one edit that gives `country` what `draft` changes; null when that is nothing. */
export function empireLookOp(country: CountryNode, draft: LookDraft): Op | null {
  const own = empireLook(country);
  const look = lookWith(country, draft);
  const ops: Op[] = [];
  const name = look.name.trim();
  const renamed = draft.name !== undefined && name !== "" && name !== own.name.trim();
  if (renamed) ops.push({ type: "RenameEmpire", country: country.id, name });

  const had = empireFlag(country);
  const flag = flagIn(look);
  if (had !== null && !sameFlag(flag, had)) {
    ops.push({ type: "SetEmpireFlag", country: country.id, flag });
  }

  const { border, fill, independent } = look;
  const repainted = independent && (border !== own.border || fill !== own.fill);
  if (country.has_map_colors === true && (independent !== own.independent || repainted)) {
    const colors = independent ? { border, fill } : null;
    ops.push({ type: "SetEmpireMapColors", country: country.id, colors });
  }
  if (ops.length === 0) return null;
  // The name can still be on its way, which the edit's sentence can't wait for.
  const empire = entityName("country", country) || kindAndId("country", country.id);
  return oneStep(
    ops,
    renamed
      ? msg("ops.renamed_empire_and_changed_look", { empire, name })
      : msg("ops.changed_empire_flag_and_colours", { empire }),
  );
}

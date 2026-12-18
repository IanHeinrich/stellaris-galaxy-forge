/**
 * The words of the Inspector page for several selected systems, and of the system menu's items
 * for them. Where the page and the menu word one action differently, both wordings sit side by
 * side, named for where each is shown.
 */

import { msg, t, type MessageKey } from "./i18n";

/** How Add lanes links the selection: each system to every other, or to its neighbours. */
export type LinkChoice = "every" | "nearby";

export const LINK_CHOICES: ReadonlyArray<{ choice: LinkChoice; label: MessageKey }> = [
  { choice: "every", label: "edits.selection.link_every" },
  { choice: "nearby", label: "edits.selection.link_nearby" },
];

/** Why Every pair is off for a selection of more than `max` systems. */
export function everyPairLimit(max: number): string {
  return t("edits.selection.every_pair_limit", { n: max });
}

/** The page's one Add button; `n` is null while the nearby lanes are not counted. */
export function addLanesLabel(n: number | null): string {
  return n === null
    ? t("edits.selection.add_lanes")
    : t("edits.selection.add_lanes_counted", { lanes: msg("counts.lane", { n }) });
}

/** The menu's two add items, before their counts. */
export const LINK_EVERY_PAIR_ITEM: MessageKey = "edits.selection.link_every_pair_item";
export const LINK_NEARBY_ITEM: MessageKey = "edits.selection.link_nearby_item";

/** The checkbox beside Lane density on the page, which the tools call Generate lanes like the game. */
export const LIKE_THE_GAME: MessageKey = "edits.selection.like_the_game";

export const CUT_BETWEEN: MessageKey = "edits.selection.cut_between";
export const ISOLATE_THEM: MessageKey = "edits.selection.isolate_them";
export const RESET_LENGTHS: MessageKey = "edits.selection.reset_lengths";

/** The Shape block's button on the page, and the menu's item. */
export const ARRANGE_IN_SHAPE: MessageKey = "edits.selection.arrange_in_shape";
export const ARRANGE_ITEM: MessageKey = "edits.selection.arrange_item";

/** The page's delete button for a selection the document deletes whole. */
export function deleteSystemsLabel(n: number): string {
  return t("edits.selection.delete_systems", { systems: msg("counts.system", { n }) });
}

export const ROTATE_NOTE: MessageKey = "edits.selection.rotate_note";

export const FLATTEN_TITLE: MessageKey = "edits.selection.flatten_title";

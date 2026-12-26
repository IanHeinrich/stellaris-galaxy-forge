/**
 * Prepare for a new game: every row label, choice name and line the Galaxy page's section shows,
 * one table per scenario profile, in the words of the game's galaxy setup screen. Each choice has
 * a tag for who places what the row holds in the new game, and one or two sentences, like a
 * tooltip. What the game does with a row depends on the scripts behind the map, so the two
 * profiles word some rows differently.
 */

import type { PrepareChoice } from "../../generated/PrepareChoice";
import type { PreparePreset } from "../../generated/PreparePreset";
import type { PrepareRow } from "../../generated/PrepareRow";
import type { ScenarioProfile } from "../../generated/ScenarioProfile";
import { msg, t, type MessageKey } from "../i18n";

/**
 * A line that may name the row's count: one message, or a plural message on `n` for a count that
 * is read and a plain one for the count that is not read yet (`null`, until the preview is read).
 */
export type Line = MessageKey | { counted: MessageKey; unread: MessageKey };

/**
 * Who places what a choice leaves in the new game: this map, where it shows now; the game, when
 * the game starts; or no one.
 */
export type Placer = "forge" | "game" | "none";

/** What a choice does: its tag, and its sentences. */
export interface Answers {
  placer: Placer;
  text: Line;
}

export interface RowCopy {
  label: MessageKey;
  /** What one of the row's systems is counted as: a plural message on `n`. */
  unit: MessageKey;
  /** What the row holds, the first line of its card. */
  holds: MessageKey;
  /** Each choice's name in the row's field, where it differs from `CHOICE_LABELS`. */
  choices?: Partial<Record<PrepareChoice, MessageKey>>;
  answers: Partial<Record<PrepareChoice, Answers>>;
}

/** Each tag's words. */
export const PLACER_LABELS: Record<Placer, MessageKey> = {
  forge: "prepare.placer.forge",
  game: "prepare.placer.game",
  none: "prepare.placer.none",
};

/** Each choice's name, unless the row names it its own way. */
export const CHOICE_LABELS: Record<PrepareChoice, MessageKey> = {
  keep: "prepare.choice.keep",
  generic_start: "prepare.choice.generic_start",
  plain: "prepare.choice.plain",
  game_decides: "prepare.choice.game_decides",
  none: "prepare.choice.none",
  game_names: "prepare.choice.game_names",
  pre_ftl_earth: "prepare.choice.pre_ftl_earth",
  une_seat: "prepare.choice.une_seat",
  random_seats: "prepare.choice.random_seats",
  random_zones: "prepare.choice.random_zones",
};

export const PRESET_LABELS: Record<PreparePreset | "custom", MessageKey> = {
  faithful: "prepare.preset.faithful",
  fresh_start: "prepare.preset.fresh_start",
  bare_shell: "prepare.preset.bare_shell",
  custom: "prepare.preset.custom",
};

export const PREPARE_TITLE: MessageKey = "prepare.title";
export const PREPARE_INTRO: MessageKey = "prepare.intro";
export const PREPARE_NEEDS_GAME_DATA: MessageKey = "prepare.needs_game_data";
export const PREPARE_MENU_ITEM: MessageKey = "prepare.menu_item";
export const APPLY_LABEL: MessageKey = "prepare.apply";
export const NOT_NOW_LABEL: MessageKey = "prepare.not_now";
export const CLOSE_LABEL: MessageKey = "prepare.close";
export const ONE_STEP: MessageKey = "prepare.one_step";
export const NOTHING_TO_CHANGE: MessageKey = "prepare.nothing_to_change";
export const COUNTING: MessageKey = "prepare.counting";
export const ROWS_LABEL: MessageKey = "prepare.rows";
export const REROLL_LABEL: MessageKey = "prepare.reroll";
export const REROLL_HINT: MessageKey = "prepare.reroll_hint";
export const CLEAR_AROUND_LABEL: MessageKey = "prepare.clear_around";
export const NO_FALLEN_EMPIRES: MessageKey = "prepare.no_fallen_empires";
export const FAITHFUL_PLAIN: MessageKey = "prepare.faithful_plain";
export const CURRENT_MARK: MessageKey = "prepare.current";
/** The two states of the option to keep threats away, as its card names them. */
export const CLEAR_AROUND_STATES = {
  on: "prepare.clear_around_on",
  off: "prepare.clear_around_off",
} as const satisfies Record<"on" | "off", MessageKey>;

/** `38 systems`: how many the option to keep threats away turns into normal systems. */
export function keptClearCount(n: number): string {
  return t("counts.system", { n });
}

/** What each preset does. A preset has no tag: each mixes who places what. */
export const PRESET_ANSWERS: Record<PreparePreset, MessageKey> = {
  faithful: "prepare.preset.faithful_text",
  fresh_start: "prepare.preset.fresh_start_text",
  bare_shell: "prepare.preset.bare_shell_text",
};

/** What keeping threats away from starting positions does while it is on. */
export const KEPT_CLEAR: Answers = {
  placer: "forge",
  text: { counted: "prepare.kept_clear", unread: "prepare.kept_clear_unread" },
};

/** The warning while threats are not kept away from starting positions. */
export const NOT_KEPT_CLEAR: Answers = {
  placer: "game",
  text: "prepare.not_kept_clear",
};

/** The warning under Wormhole pairs when taking them out strands part of the map. */
export function cutOffLine(systems: number, seats: number): string {
  const cut = msg("counts.system", { n: systems });
  return seats === 0
    ? t("prepare.cut_off", { systems: cut })
    : t("prepare.cut_off_seats", { systems: cut, n: seats });
}

/** `Changes 27 systems.` */
export function changesLine(changes: number): string {
  return t("prepare.changes", { systems: msg("counts.system", { n: changes }) });
}

/** `Custom: Keep the galaxy with 2 rows changed.` */
export function customLine(nearest: PreparePreset, differing: number): string {
  return t("prepare.custom_line", {
    preset: msg(PRESET_LABELS[nearest]),
    n: differing,
  });
}

/**
 * The closed section's summary: what the choices would change, else what the last Apply
 * changed. A count of none says nothing changed, and one not read yet leaves the preset alone.
 */
export function summaryLine(
  preset: PreparePreset | "custom",
  pending: number | null,
  applied: { preset: PreparePreset | "custom"; changed: number } | null,
): string {
  if (pending !== null && pending > 0) {
    return t("prepare.summary_pending", {
      preset: msg(PRESET_LABELS[preset]),
      systems: msg("counts.system", { n: pending }),
    });
  }
  if (applied !== null) {
    return t("prepare.summary_applied", {
      preset: msg(PRESET_LABELS[applied.preset]),
      n: applied.changed,
    });
  }
  if (pending === null) return t(PRESET_LABELS[preset]);
  return t("prepare.summary_unchanged", { preset: msg(PRESET_LABELS[preset]) });
}

/** A row's count: `9 positions`, `1 system`. */
export function rowCount(copy: RowCopy, n: number): string {
  return t(copy.unit, { n });
}

/** `line` with the row's count `n` in it. */
export function lineText(line: Line, n: number | null): string {
  if (typeof line === "string") return t(line);
  return n === null ? t(line.unread) : t(line.counted, { n });
}

/** Why `row` takes no choice on a map of `profile`; undefined while it takes one. */
export function rowDisabledReason(row: PrepareRow, profile: ScenarioProfile): string | undefined {
  return row === "fallen_empires" && profile === "plain" ? t(NO_FALLEN_EMPIRES) : undefined;
}

/** A line with a plural message for a count that is read and a plain one for one that is not. */
function byCount(counted: MessageKey, unread: MessageKey): Line {
  return { counted, unread };
}

const PLAIN_ROWS: Record<PrepareRow, RowCopy> = {
  empire_seats: {
    label: "prepare.empire_seats.label",
    unit: "prepare.unit.position",
    holds: "prepare.empire_seats.holds",
    answers: {
      keep: {
        placer: "forge",
        text: byCount("prepare.empire_seats.keep", "prepare.empire_seats.keep_unread"),
      },
      random_seats: {
        placer: "forge",
        text: byCount(
          "prepare.empire_seats.random_seats",
          "prepare.empire_seats.random_seats_unread",
        ),
      },
      none: { placer: "game", text: "prepare.empire_seats.none" },
    },
  },
  home_starts: {
    label: "prepare.home_starts.label",
    unit: "prepare.unit.position",
    holds: "prepare.home_starts.holds",
    answers: {
      keep: { placer: "forge", text: "prepare.home_starts.keep" },
      generic_start: { placer: "game", text: "prepare.home_starts.generic_start" },
    },
  },
  sol: {
    label: "prepare.sol.label",
    unit: "counts.system",
    holds: "prepare.sol.holds",
    choices: { plain: "prepare.sol.choice_plain" },
    answers: {
      keep: { placer: "forge", text: "prepare.sol.keep" },
      plain: { placer: "none", text: "prepare.sol.plain" },
      pre_ftl_earth: { placer: "forge", text: "prepare.sol.pre_ftl_earth" },
      une_seat: { placer: "forge", text: "prepare.sol.une_seat" },
      game_decides: { placer: "game", text: "prepare.sol.game_decides" },
    },
  },
  home_neighbours: {
    label: "prepare.home_neighbours.label",
    unit: "counts.system",
    holds: "prepare.home_neighbours.holds",
    answers: {
      keep: {
        placer: "forge",
        text: byCount("prepare.home_neighbours.keep", "prepare.home_neighbours.keep_unread"),
      },
      plain: { placer: "none", text: "prepare.home_neighbours.plain" },
      game_decides: { placer: "none", text: "prepare.home_neighbours.game_decides" },
    },
  },
  origin_and_event: {
    label: "prepare.origin_and_event.label",
    unit: "counts.system",
    holds: "prepare.origin_and_event.holds",
    answers: {
      keep: {
        placer: "forge",
        text: byCount("prepare.origin_and_event.keep", "prepare.origin_and_event.keep_unread"),
      },
      plain: { placer: "none", text: "prepare.origin_and_event.plain" },
      game_decides: { placer: "game", text: "prepare.origin_and_event.game_decides" },
    },
  },
  fallen_empires: {
    label: "prepare.fallen_empires.label",
    unit: "counts.system",
    holds: "prepare.fallen_empires.holds",
    answers: {},
  },
  marauder_clans: {
    label: "prepare.marauder_clans.label",
    unit: "prepare.unit.clan",
    holds: "prepare.marauder_clans.holds",
    answers: {
      keep: {
        placer: "forge",
        text: byCount("prepare.marauder_clans.keep", "prepare.marauder_clans.keep_unread"),
      },
      plain: { placer: "none", text: "prepare.marauder_clans.plain" },
      game_decides: { placer: "game", text: "prepare.marauder_clans.game_decides" },
    },
  },
  guardians: {
    label: "prepare.guardians.label",
    unit: "counts.system",
    holds: "prepare.guardians.holds",
    answers: {
      keep: {
        placer: "forge",
        text: byCount("prepare.guardians.keep", "prepare.guardians.keep_unread"),
      },
      plain: { placer: "game", text: "prepare.guardians.plain" },
      game_decides: { placer: "game", text: "prepare.guardians.game_decides" },
    },
  },
  enclaves: {
    label: "prepare.enclaves.label",
    unit: "counts.system",
    holds: "prepare.enclaves.holds",
    answers: {
      keep: {
        placer: "forge",
        text: byCount("prepare.enclaves.keep", "prepare.enclaves.keep_unread"),
      },
      plain: { placer: "game", text: "prepare.enclaves.plain" },
      game_decides: { placer: "game", text: "prepare.enclaves.game_decides" },
    },
  },
  primitives: {
    label: "prepare.primitives.label",
    unit: "counts.system",
    holds: "prepare.primitives.holds",
    answers: {
      keep: {
        placer: "forge",
        text: byCount("prepare.primitives.keep", "prepare.primitives.keep_unread"),
      },
      plain: { placer: "none", text: "prepare.primitives.plain" },
      game_decides: { placer: "game", text: "prepare.primitives.game_decides" },
    },
  },
  special_systems: {
    label: "prepare.special_systems.label",
    unit: "counts.system",
    holds: "prepare.special_systems.holds",
    answers: {
      keep: {
        placer: "forge",
        text: byCount("prepare.special_systems.keep", "prepare.special_systems.keep_unread"),
      },
      plain: { placer: "game", text: "prepare.special_systems.plain" },
      game_decides: { placer: "game", text: "prepare.special_systems.game_decides" },
    },
  },
  ordinary_systems: {
    label: "prepare.ordinary_systems.label",
    unit: "counts.system",
    holds: "prepare.ordinary_systems.holds",
    answers: {
      keep: {
        placer: "forge",
        text: byCount("prepare.ordinary_systems.keep", "prepare.ordinary_systems.keep_unread"),
      },
      game_decides: {
        placer: "game",
        text: byCount(
          "prepare.ordinary_systems.game_decides",
          "prepare.ordinary_systems.game_decides_unread",
        ),
      },
    },
  },
  wormhole_pairs: {
    label: "prepare.wormhole_pairs.label",
    unit: "counts.system",
    holds: "prepare.wormhole_pairs.holds",
    answers: {
      keep: {
        placer: "forge",
        text: byCount("prepare.wormhole_pairs.keep", "prepare.wormhole_pairs.keep_unread"),
      },
      none: { placer: "game", text: "prepare.wormhole_pairs.none" },
    },
  },
  system_names: {
    label: "prepare.system_names.label",
    unit: "counts.system",
    holds: "prepare.system_names.holds",
    answers: {
      keep: { placer: "forge", text: "prepare.system_names.keep" },
      game_names: { placer: "game", text: "prepare.system_names.game_names" },
    },
  },
};

const PAINT_ROWS: Record<PrepareRow, RowCopy> = {
  ...PLAIN_ROWS,
  home_starts: {
    ...PLAIN_ROWS.home_starts,
    holds: "prepare.home_starts.holds_paint",
    answers: {
      ...PLAIN_ROWS.home_starts.answers,
      generic_start: { placer: "game", text: "prepare.home_starts.generic_start_paint" },
    },
  },
  home_neighbours: {
    ...PLAIN_ROWS.home_neighbours,
    answers: {
      keep: {
        placer: "forge",
        text: byCount(
          "prepare.home_neighbours.keep_paint",
          "prepare.home_neighbours.keep_paint_unread",
        ),
      },
      plain: { placer: "game", text: "prepare.home_neighbours.plain_paint" },
      game_decides: { placer: "game", text: "prepare.home_neighbours.game_decides_paint" },
    },
  },
  fallen_empires: {
    label: "prepare.fallen_empires.label",
    unit: "counts.zone",
    holds: "prepare.fallen_empires.holds_paint",
    answers: {
      keep: {
        placer: "forge",
        text: byCount("prepare.fallen_empires.keep", "prepare.fallen_empires.keep_unread"),
      },
      random_zones: { placer: "forge", text: "prepare.fallen_empires.random_zones" },
      none: { placer: "none", text: "prepare.fallen_empires.none" },
    },
  },
};

export const PREPARE_COPY: Record<ScenarioProfile, Record<PrepareRow, RowCopy>> = {
  plain: PLAIN_ROWS,
  paint_a_galaxy: PAINT_ROWS,
};

/** The name `choice` takes in `row`'s field. */
export function choiceLabel(copy: RowCopy, choice: PrepareChoice): string {
  return t(copy.choices?.[choice] ?? CHOICE_LABELS[choice]);
}

/** What each colour of the map's marks says: only what Galaxy Forge places anew. */
export const OUTCOME_LABELS = {
  seat: "prepare.outcome.seat",
  zone: "prepare.outcome.zone",
} as const satisfies Record<string, MessageKey>;

/** What the map marks a system as: a new starting position or a new fallen empire zone. */
export type Outcome = keyof typeof OUTCOME_LABELS;

/** What the legend says while the map shows the galaxy as the choices leave it. */
export const MAP_PREVIEW_NOTE: MessageKey = "prepare.map_preview_note";

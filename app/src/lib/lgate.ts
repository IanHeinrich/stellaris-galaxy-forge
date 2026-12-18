import type { LGate } from "../generated/LGate";
import type { LGateModTouch } from "../generated/LGateModTouch";
import type { LGateOutcome } from "../generated/LGateOutcome";
import type { LGateTouchKind } from "../generated/LGateTouchKind";
import { msg, t, type MessageKey } from "./i18n";

/** What the game calls each outcome `distar.8000` can roll on day one. */
export const LGATE_OUTCOME_LABELS: Record<LGateOutcome, MessageKey> = {
  gray_tempest: "edits.lgate.outcome_gray_tempest",
  l_drakes: "edits.lgate.outcome_l_drakes",
  dessanu_consonance: "edits.lgate.outcome_dessanu_consonance",
  empty: "edits.lgate.outcome_empty",
};

/** The outcome's label, plus ", opened" once a gate has been used. */
export function lgateOutcomeLine(lgate: LGate): string {
  const label = LGATE_OUTCOME_LABELS[lgate.outcome];
  return lgate.opened ? t("edits.lgate.outcome_opened", { label: msg(label) }) : t(label);
}

/** The outcomes in the order the dropdown offers them. */
export const LGATE_OUTCOMES = Object.keys(LGATE_OUTCOME_LABELS) as LGateOutcome[];

export const LGATE_OPENED_TITLE: MessageKey = "edits.lgate.opened_title";

export const LGATE_TEMPEST_NOTE: MessageKey = "edits.lgate.tempest_note";

/** How many mods a `LGateModWarnings` list names before it folds the rest into "and N more". */
export const LGATE_MOD_WARNING_LIMIT = 3;

/** What one touch does, in plain words, with the definition or flag it names. */
function lgateTouchDescription(kind: LGateTouchKind): string {
  switch (kind.type) {
    case "overrides_roll":
      return t("edits.lgate.touch_overrides_roll");
    case "overrides_gate_opening":
      return t("edits.lgate.touch_overrides_opening");
    case "sets_flag":
      return t("edits.lgate.touch_sets", { flag: kind.flag });
    case "removes_flag":
      return t("edits.lgate.touch_removes", { flag: kind.flag });
    case "reads_flag":
      return t("edits.lgate.touch_reads", { flag: kind.flag });
  }
}

/** One mod's warning: the line to show and the title listing what each of its files does. */
export interface LGateModWarning {
  mod: string;
  title: string;
}

/** `touches` grouped by mod, in the order they first appear, for the row's warning lines. */
export function lgateModWarnings(touches: readonly LGateModTouch[]): LGateModWarning[] {
  const byMod = new Map<string, LGateModTouch[]>();
  for (const touch of touches) {
    const forMod = byMod.get(touch.mod_name);
    if (forMod) forMod.push(touch);
    else byMod.set(touch.mod_name, [touch]);
  }
  return [...byMod].map(([mod, touches]) => ({
    mod,
    title: touches
      .map((touch) =>
        t("edits.lgate.touch_line", { file: touch.file, what: lgateTouchDescription(touch.what) }),
      )
      .join("; "),
  }));
}

/** The line a mod's warning shows: the outcome may not be what the dropdown says. */
export function lgateModWarningLine(mod: string): string {
  return t("edits.lgate.mod_warning", { mod });
}

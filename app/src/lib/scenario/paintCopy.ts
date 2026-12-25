/**
 * Paint a Galaxy: every sentence the panels say about the mod, and the three states the mod can
 * be in on this machine. Where two screens word one idea differently, both wordings sit side by
 * side, named for the screen each is shown on.
 */

import type { PaintModView } from "../../generated/PaintModView";
import type { MessageKey } from "../i18n";

/** The checkbox the New scenario and Export dialogs share: its label and why it is on by default. */
export const PAINT_CHECK: MessageKey = "tools.paint_mod.check";
export const PAINT_CHOICE_WHY: MessageKey = "tools.paint_mod.choice_why";

/** The warning under the checkbox while it is off. */
export const PAINT_UNTICKED: MessageKey = "tools.paint_mod.unticked";

/** Why the mod, as the notice under the top bar says it for a scenario outside the mod. */
export const PAINT_NOTICE_WHY: MessageKey = "tools.paint_mod.notice_why";

/** A scenario row's tag in the Open list, and the line the details pane shows for it. */
export interface ScenarioKindCopy {
  tag: MessageKey;
  line: MessageKey;
}

export const SCENARIO_FOR_PAINT: ScenarioKindCopy = {
  tag: "tools.paint_mod.scenario_for_paint.tag",
  line: "tools.paint_mod.scenario_for_paint.line",
};
export const SCENARIO_PLAIN: ScenarioKindCopy = {
  tag: "tools.paint_mod.scenario_plain.tag",
  line: "tools.paint_mod.scenario_plain.line",
};

/** Why a scenario for the mod will not play right while the mod is off. */
export const PAINT_MOD_OFF_BREAKS: MessageKey = "tools.paint_mod.off_breaks";

/** Opening a scenario for the mod while the mod is off. */
export const OPEN_PAINT_MOD_OFF: MessageKey = "tools.paint_mod.open_mod_off";

/** Opening a plain scenario for the mod while the mod is off. */
export const OPEN_FOR_PAINT_MOD_OFF: MessageKey = "tools.paint_mod.open_for_mod_off";

/** Opening a scenario that is not for the mod, above the checkbox. */
export const OPEN_NOT_FOR_PAINT: MessageKey = "tools.paint_mod.open_not_for";

/** The checkbox that turns off the question above, and where to turn it back on. */
export const NEVER_WARN: MessageKey = "tools.paint_mod.never_warn";
export const NEVER_WARN_WHY: MessageKey = "tools.paint_mod.never_warn_why";

/** The Help menu's switch for that question. */
export const WARN_NOT_FOR_PAINT: MessageKey = "tools.paint_mod.warn_not_for";

/** The badge's tooltip for a scenario on the layer. */
export const PAINT_PROFILE_TITLE: MessageKey = "tools.paint_mod.profile_title";

/** The mod is not installed, as the badge's tooltip says it. */
export const PAINT_MOD_NOT_INSTALLED: MessageKey = "tools.paint_mod.not_installed";

/** The same, as the status line says it, with `{link}` for its link to the Workshop page. */
export const PAINT_MOD_NOT_INSTALLED_LINE: MessageKey = "tools.paint_mod.not_installed_line";
export const PAINT_MOD_NOT_INSTALLED_LINK: MessageKey = "tools.paint_mod.not_installed_link";

export const PAINT_MOD_NOT_ENABLED: MessageKey = "tools.paint_mod.not_enabled";
export const PAINT_MOD_ENABLED: MessageKey = "tools.paint_mod.enabled";

/** The mod on this machine, once the shell has answered. */
export type PaintModState = "missing" | "disabled" | "enabled";

/** What one state reads as, for each place that shows it to render in its own markup. */
export interface PaintModStatusCopy {
  state: PaintModState;
  /** The one sentence on the state: the status line's text, and the badge's tooltip when it warns. */
  headline: MessageKey;
  /** The badge's own words. */
  badge: MessageKey;
  /** The Workshop page is the next step, so the badge and the status line open it. */
  action: "subscribe" | null;
  warn: boolean;
}

/** Each state's words, by state. */
export const PAINT_MOD_STATUS: Record<PaintModState, PaintModStatusCopy> = {
  missing: {
    state: "missing",
    headline: PAINT_MOD_NOT_INSTALLED,
    badge: "tools.paint_mod.badge_missing",
    action: "subscribe",
    warn: true,
  },
  disabled: {
    state: "disabled",
    headline: PAINT_MOD_NOT_ENABLED,
    badge: "tools.paint_mod.badge_disabled",
    action: null,
    warn: true,
  },
  enabled: {
    state: "enabled",
    headline: PAINT_MOD_ENABLED,
    badge: "tools.paint_mod.badge_enabled",
    action: null,
    warn: false,
  },
};

/** The state the shell's answer puts the mod in, and its words. */
export function paintModStatusCopy(paintMod: PaintModView | null): PaintModStatusCopy {
  if (paintMod === null) return PAINT_MOD_STATUS.missing;
  return paintMod.enabled ? PAINT_MOD_STATUS.enabled : PAINT_MOD_STATUS.disabled;
}

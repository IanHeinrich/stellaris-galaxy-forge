/** Ending a war, or taking one empire out of it, asked before either is sent. */
import type { WarGoalRules } from "../../generated/WarGoalRules";
import { t } from "../../lib/i18n/index";
import { applyOp } from "../editor/editorEdits";
import { askToEdit } from "../questionStore";

/**
 * Ends war `war`, named `name` to the player, after asking whether the two sides get a truce. `rules`
 * are its war goal's, which say what to warn of.
 */
export function endWar(war: number, name: string, rules?: WarGoalRules): Promise<boolean> {
  const text = [t("diplomacy.war.end.text")];
  if (rules?.no_peace === true) text.push(t("diplomacy.war.end.no_peace_warning"));
  else if (rules?.runs_at_end === true) text.push(t("diplomacy.war.end.runs_at_end"));
  return askToEdit(
    {
      title: t("diplomacy.war.end.title", { name }),
      text,
      answers: [
        { answer: "plain", label: t("diplomacy.war.end.without_truce") },
        { answer: "truce", label: t("diplomacy.war.end.with_truce") },
      ],
    },
    (answer) => applyOp({ type: "DeleteWar", war, truce: answer === "truce" }),
  );
}

/** Takes `country`, named `name`, out of war `war`, after asking the same. */
export function leaveWar(war: number, country: number, name: string): Promise<boolean> {
  return askToEdit(
    {
      title: t("diplomacy.war.leave.title", { name }),
      text: [t("diplomacy.war.leave.text")],
      answers: [
        { answer: "plain", label: t("diplomacy.war.leave.without_truce") },
        { answer: "truce", label: t("diplomacy.war.leave.with_truce") },
      ],
    },
    (answer) => applyOp({ type: "RemoveFromWar", war, country, truce: answer === "truce" }),
  );
}

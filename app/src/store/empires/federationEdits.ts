/** The edits of a federation's page: who is in it, and who leads it. */
import { t } from "../../lib/i18n/index";
import { applyOp } from "../editor/editorEdits";
import { askToEdit } from "../questionStore";

export function setPresident(federation: number, country: number): Promise<boolean> {
  return applyOp({ type: "SetFederationPresident", federation, country });
}

export function leaveFederation(federation: number, country: number): Promise<boolean> {
  return applyOp({ type: "RemoveFromFederation", federation, country });
}

/** An empire asked into a federation. */
export interface Joiner {
  country: number;
  name: string;
  /** The members it gets on badly with, by name. */
  against: readonly string[];
}

/** Adds `joiner` to the federation, after a question where it gets on badly with a member. */
export function joinFederation(
  federation: number,
  { country, name, against }: Joiner,
): Promise<boolean> {
  const join = () => applyOp({ type: "AddToFederation", federation, country });
  if (against.length === 0) return join();
  return askToEdit(
    {
      title: t("diplomacy.federation.join.title", { name }),
      text: [t("diplomacy.federation.join.hostile", { name, members: against.join(", ") })],
      answers: [{ answer: "join", label: t("diplomacy.federation.join.anyway") }],
    },
    join,
  );
}

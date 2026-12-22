import { t } from "./i18n";
import type { MarkRefusal, Recipient } from "./territoryMarks";

/** An owner as the tool names it: the empire, or Unowned as the Owner field has it. */
export function ownerLabel(
  owner: number | null | Recipient,
  nameOf: (country: number) => string,
): string {
  return typeof owner === "number" ? nameOf(owner) : t("entity.empire_field.unowned");
}

/** What a mark does to a system's owner: `Blorg Commonality → Unowned`. */
export function ownerChange(
  from: number | null,
  to: Recipient,
  nameOf: (country: number) => string,
): string {
  return t("tools.territory.change", {
    from: ownerLabel(from, nameOf),
    to: ownerLabel(to, nameOf),
  });
}

/** Why a click can't mark `system`, for the status bar; `owner` is the empire that has it. */
export function refusalText(refusal: MarkRefusal, system: string, owner: string): string {
  switch (refusal) {
    case "owned":
      return t("tools.territory.owned", { system, empire: owner });
    case "unowned":
      return t("tools.territory.unowned", { system });
    case "colony":
      return t("tools.territory.colony", { system });
  }
}

import type { DepositGroup } from "../../../../../lib/details/planetPage";
import { t } from "../../../../../lib/i18n";

/** What a list of deposits says of the rows it hides: "3 blockers", or nothing without one. */
export function hiddenBlockers(rows: readonly DepositGroup[]): string | null {
  const n = rows.reduce((sum, { view, count }) => sum + (view?.blocker === true ? count : 0), 0);
  return n === 0 ? null : t("counts.blocker", { n });
}

import type { Pt } from "../lib/geometry/pt";
import { useT } from "../store/app/languageStore";
import { useRepeats } from "../store/editor/systemAddEdits";

/**
 * What the global symmetry does with a system added at `at`: how many it places in all, or that it leaves a
 * `special` one alone. Nothing where it makes no copies.
 */
export function SymmetryNote({
  at,
  special = false,
  className,
}: {
  at: Pt;
  special?: boolean;
  className: string;
}) {
  const t = useT();
  const n = useRepeats(at.x, at.y);
  if (n === 1) return null;
  return (
    <div className={className}>
      {special
        ? t("fields.add_system.symmetry_special")
        : t("fields.add_system.symmetry_adds", { n })}
    </div>
  );
}

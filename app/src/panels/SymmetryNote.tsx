import type { Pt } from "../lib/geometry/pt";
import { useT } from "../store/app/languageStore";
import { useRepeats } from "../store/editor/systemAddEdits";

/**
 * What the global symmetry does with a system added at `at`: how many it places in all and how many
 * have no room, or that it leaves a `special` one alone. Nothing where it makes no copies.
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
  const { placed, leftOut } = useRepeats(at.x, at.y);
  if (placed + leftOut === 1) return null;
  if (special) return <div className={className}>{t("fields.add_system.symmetry_special")}</div>;
  return (
    <>
      {placed > 1 && (
        <div className={className}>{t("fields.add_system.symmetry_adds", { n: placed })}</div>
      )}
      {leftOut > 0 && (
        <div className={className}>{t("fields.add_system.symmetry_left_out", { n: leftOut })}</div>
      )}
    </>
  );
}

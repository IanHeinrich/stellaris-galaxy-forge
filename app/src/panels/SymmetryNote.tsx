import type { Pt } from "../lib/geometry/pt";
import type { MessageKey } from "../lib/i18n";
import { useT } from "../store/app/languageStore";
import { useRepeats } from "../store/editor/repeats";

/** What each kind of system the symmetry adds once says of it. */
const UNCOPIED = {
  special: "fields.add_system.symmetry_special",
  cluster: "fields.add_system.symmetry_cluster",
  saved: "fields.add_system.symmetry_saved",
} satisfies Record<string, MessageKey>;

/**
 * What the global symmetry does with a system added at `at`: how many it places in all and how many
 * have no room, or that it adds an `uncopied` kind once. Nothing where it makes no copies.
 */
export function SymmetryNote({
  at,
  uncopied,
  className,
}: {
  at: Pt;
  uncopied?: keyof typeof UNCOPIED;
  className: string;
}) {
  const t = useT();
  const { placed, leftOut } = useRepeats(at.x, at.y);
  if (placed + leftOut === 1) return null;
  if (uncopied !== undefined) return <div className={className}>{t(UNCOPIED[uncopied])}</div>;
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

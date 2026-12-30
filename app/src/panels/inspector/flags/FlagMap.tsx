import { useMemo } from "react";
import { systemsWithFlag } from "../../../lib/gameFlags";
import { flaggedGalaxy, type FlaggedGalaxy } from "../../../map/still/flaggedGalaxy";
import { StillCanvas } from "../../../map/still/StillCanvas";
import { useT } from "../../../store/app/languageStore";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useSettled } from "../../useSettled";

/** How long the player rests on a flag before the galaxy is drawn for it. */
const DRAW_DELAY_MS = 150;

/**
 * The open galaxy with the `count` systems that have flag `name` marked. With none it is out of
 * sight but still drawn, so that the next flag's shows at once.
 */
export function FlagMap({ name, count }: { name: string; count: number }) {
  const t = useT();
  const systems = useGalaxyStore((s) => s.systems);
  const settled = useSettled<string | null>(name, DRAW_DELAY_MS, null);
  const galaxy = useMemo((): FlaggedGalaxy | null => {
    if (settled === null) return null;
    const having = new Set(systemsWithFlag(systems.values(), settled));
    const all = [...systems.values()];
    return {
      systems: all,
      marked: all.filter((s) => having.has(s.id)).map(({ x, y }) => ({ x, y })),
    };
  }, [systems, settled]);
  return (
    <div className={count === 0 ? "flag-map-none" : undefined}>
      <StillCanvas
        subject={galaxy}
        mount={flaggedGalaxy}
        className="flag-map"
        label={t("flags.picker.map_picture", { n: count })}
      />
    </div>
  );
}

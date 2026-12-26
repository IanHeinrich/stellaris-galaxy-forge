import type { RingWorldSize } from "../../lib/megastructures/megastructurePicks";
import {
  CLEAR_PLANETS,
  LEAVE_PLANETS,
  OTHER_SIZE,
  PLANETS_LABEL,
  QUADRANTS,
  QUADRANTS_LABEL,
  RING_STAGES,
  SET_ALL,
  SIZE_LABEL,
} from "../../lib/megastructures/ringWorldAdd";
import { useT } from "../../store/app/languageStore";
import { useMegastructureAddStore } from "../../store/megastructures/megastructureAdd";
import { RadioChoice } from "./RadioChoice";

/**
 * The picks of a ring world: its size, among `sizes` when there is more than one, and under it an
 * area that keeps one height whatever it shows. Where `size`'s ring is refused, the area says why,
 * and points to another size that fits. Otherwise, with `ring`, the Ring tile, it holds the stage
 * of each quadrant, A to D, at the stages `size` offers, with a line that sets them all, and
 * whether the system's planets stay or are cleared. Clear is off with `clearBlocked`'s reason
 * when the system can't be cleared or its clearing isn't read yet.
 */
export function RingWorldPicks({
  sizes,
  size,
  ring,
  clearBlocked,
}: {
  sizes: readonly RingWorldSize[];
  size: RingWorldSize;
  ring: boolean;
  clearBlocked: string | null;
}) {
  const t = useT();
  const stages = useMegastructureAddStore((s) => s.ringStages);
  const clear = useMegastructureAddStore((s) => s.ringClear);
  const setRingStage = useMegastructureAddStore((s) => s.setRingStage);
  const setRingStages = useMegastructureAddStore((s) => s.setRingStages);
  const setRingSize = useMegastructureAddStore((s) => s.setRingSize);
  const setRingClear = useMegastructureAddStore((s) => s.setRingClear);
  const clearing = clear && clearBlocked === null;
  const columns = RING_STAGES.filter(({ stage }) => size.stages.includes(stage));
  const otherFits = sizes.some((option) => option.ring !== size.ring && option.refused === null);

  return (
    <div className="ring-world-picks">
      {sizes.length > 1 && (
        <RadioChoice
          label={t(SIZE_LABEL)}
          name="ring-size"
          options={sizes.map((option) => ({
            key: option.ring,
            label: option.label,
            checked: option.ring === size.ring,
            onPick: () => setRingSize(option.ring, option.stages),
          }))}
        />
      )}
      {size.refused !== null ? (
        <div className="ring-world-picks-area ring-world-picks-refused">
          <p className="megastructure-add-refusal">{size.refused}</p>
          {otherFits && <p className="muted">{t(OTHER_SIZE)}</p>}
        </div>
      ) : (
        <div className="ring-world-picks-area">
          {ring && (
            <>
              <table className="ring-world-quadrants" aria-label={t(QUADRANTS_LABEL)}>
                <thead>
                  <tr>
                    <th scope="col">{t(QUADRANTS_LABEL)}</th>
                    {columns.map(({ stage, label }) => (
                      <th key={stage} scope="col">
                        {t(label)}
                      </th>
                    ))}
                  </tr>
                </thead>
                <tbody>
                  {QUADRANTS.map((quadrant, i) => (
                    <tr key={quadrant}>
                      <th scope="row">{quadrant}</th>
                      {columns.map(({ stage, label }) => (
                        <td key={stage}>
                          <input
                            type="radio"
                            name={`ring-quadrant-${quadrant}`}
                            aria-label={t("overlays.ring_world.cell", {
                              quadrant,
                              stage: t(label),
                            })}
                            checked={stages[i] === stage}
                            onChange={() => setRingStage(i, stage)}
                          />
                        </td>
                      ))}
                    </tr>
                  ))}
                </tbody>
              </table>
              <div className="ring-world-set-all">
                <span className="muted">{t(SET_ALL)}</span>
                {columns.map(({ stage, label }) => (
                  <button key={stage} type="button" onClick={() => setRingStages(stage)}>
                    {t(label)}
                  </button>
                ))}
              </div>
              <RadioChoice
                label={t(PLANETS_LABEL)}
                name="ring-planets"
                options={[
                  {
                    key: "leave",
                    label: t(LEAVE_PLANETS),
                    checked: !clearing,
                    onPick: () => setRingClear(false),
                  },
                  {
                    key: "clear",
                    label: t(CLEAR_PLANETS),
                    checked: clearing,
                    disabled: clearBlocked !== null,
                    onPick: () => setRingClear(true),
                  },
                ]}
                after={clearBlocked !== null && <span className="muted">{clearBlocked}</span>}
              />
            </>
          )}
        </div>
      )}
    </div>
  );
}

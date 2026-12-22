import type { Bounds } from "../../generated/Bounds";
import { rounded } from "../../lib/details/orbits";
import type { Sends } from "../../lib/knownProblems";
import { BoundsField } from "../BoundsField";
import { useT } from "../../store/languageStore";
import { EditRow } from "../EditField";

/**
 * The Radius row and the Angle row of a thing placed about a point: the radius in two decimals,
 * the angle in degrees, shown whole until focused. A commit names the field and the value typed.
 */
export function RadiusAngleFields({
  sends,
  radius,
  angle,
  radiusLabel,
  radiusTitle,
  angleTitle,
  ranges = false,
  disabledReason,
  onCommit,
}: {
  sends: Sends | null;
  radius: number;
  angle: number;
  radiusLabel: string;
  radiusTitle: string;
  angleTitle: string;
  /** Whether the source takes a range; a source that never does leaves it out. */
  ranges?: boolean;
  /** Set when neither field takes an edit: both show disabled, and say why on hover. */
  disabledReason?: string;
  onCommit: (field: "radius" | "angle", next: Bounds) => void;
}) {
  const t = useT();
  return (
    <>
      <EditRow label={radiusLabel}>
        <BoundsField
          sends={sends}
          label={radiusLabel}
          title={radiusTitle}
          value={{ min: radius, max: radius }}
          editAs={rounded}
          ranges={ranges}
          disabledReason={disabledReason}
          onCommit={(next) => onCommit("radius", next)}
        />
      </EditRow>
      <EditRow label={t("inspector.radius_angle.angle")}>
        <BoundsField
          sends={sends}
          label={t("inspector.radius_angle.angle")}
          title={angleTitle}
          value={{ min: angle, max: angle }}
          editAs={rounded}
          ranges={ranges}
          disabledReason={disabledReason}
          display={(n) => String(Math.round(n) % 360)}
          onCommit={(next) => onCommit("angle", next)}
        />
      </EditRow>
    </>
  );
}

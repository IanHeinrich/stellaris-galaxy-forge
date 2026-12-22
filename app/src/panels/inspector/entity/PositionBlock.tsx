import type { ReactNode } from "react";
import type { PositionField } from "../../../lib/details/orbitIntent";
import { polarAbout } from "../../../lib/details/orbits";
import type { MessageKey } from "../../../lib/i18n";
import type { Sends } from "../../../lib/knownProblems";
import { useT } from "../../../store/languageStore";
import { EditBlock } from "../../EditField";
import { RadiusAngleFields } from "../RadiusAngleFields";

type Point = { x: number; y: number };

/** What a position is measured from. */
type Origin = "main_star" | "centre" | "star";

/** What the fields say on hover, by what they measure from. */
const TITLES: Readonly<Record<Origin, { distance: MessageKey; angle: MessageKey }>> = {
  main_star: {
    distance: "entity.position.distance_title.main_star",
    angle: "entity.position.angle_title.main_star",
  },
  centre: {
    distance: "entity.position.distance_title.centre",
    angle: "entity.position.angle_title.centre",
  },
  star: {
    distance: "entity.position.distance_title.star",
    angle: "entity.position.angle_title.star",
  },
};

/**
 * Where a thing placed about a point stands, as a Position block of Distance and Angle fields. A
 * commit names the field and the value typed; the caller turns it into its move.
 */
export function PositionBlock({
  sends,
  centre,
  at,
  about,
  disabledReason,
  onCommit,
  children,
}: {
  sends: Sends;
  /** The point the distance and angle are measured from. */
  centre: Point;
  /** Where it stands now. */
  at: Point;
  /** What the fields' titles say it stands about. */
  about: Origin;
  /** Set when it can't be moved: the fields show disabled, and say why on hover. */
  disabledReason?: string;
  onCommit: (field: PositionField, typed: number) => void;
  /** What shows under the fields, such as the refusal of the last move. */
  children?: ReactNode;
}) {
  const t = useT();
  const { radius, angle } = polarAbout(at, centre);
  return (
    <EditBlock title={t("entity.position.title")}>
      <RadiusAngleFields
        sends={sends}
        radius={radius}
        angle={angle}
        radiusLabel={t("core.field.distance")}
        radiusTitle={t(TITLES[about].distance)}
        angleTitle={t(TITLES[about].angle)}
        disabledReason={disabledReason}
        onCommit={(field, { min }) => onCommit(field, min)}
      />
      {children}
    </EditBlock>
  );
}

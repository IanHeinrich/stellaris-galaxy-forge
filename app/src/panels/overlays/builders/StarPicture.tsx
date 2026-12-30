import { useMemo } from "react";
import type { PlanetSummary } from "../../../generated/PlanetSummary";
import type { SystemDetails } from "../../../generated/SystemDetails";
import { StillCanvas } from "../../../map/still/StillCanvas";
import { systemPicture } from "../../../map/system/picture/SystemPicture";
import { useT } from "../../../store/app/languageStore";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { aloneWith } from "./look";
import "./builders.css";

/** The large picture of `star` of the system of `details` with `model`, as the system view draws it. */
export function StarPicture({
  details,
  star,
  model,
}: {
  details: SystemDetails;
  star: PlanetSummary;
  model: string | null;
}) {
  const t = useT();
  const node = useGalaxyStore((s) => s.systems.get(details.id));
  const subject = useMemo(
    () => (node === undefined ? null : aloneWith(node, details, star, model)),
    [node, details, star, model],
  );
  return (
    <div className="look-planet">
      <StillCanvas
        subject={subject}
        mount={systemPicture}
        className="look-star"
        label={t("entity.look.in_system_view")}
      />
    </div>
  );
}

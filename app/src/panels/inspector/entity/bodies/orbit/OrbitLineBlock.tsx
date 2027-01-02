import type { PlanetSummary } from "../../../../../generated/PlanetSummary";
import type { PlanetEditAdapter } from "../../../../../lib/details/picker";
import { useT } from "../../../../../store/app/languageStore";
import { EditBlock, EditNote, EditRow, ToggleField } from "../../../../EditField";

/** A body's orbit line: whether its class has one, and the line the system keeps at its orbit. */
export function OrbitLineBlock({ body, edits }: { body: PlanetSummary; edits: PlanetEditAdapter }) {
  const t = useT();
  return (
    <EditBlock title={t("entity.orbit_line.title")}>
      <EditNote>{t("entity.orbit_line.what")}</EditNote>
      <EditRow label={t("entity.orbit_line.own_line")}>
        {body.own_line ? t("entity.orbit_line.has_one") : t("entity.orbit_line.has_none")}
      </EditRow>
      <ToggleField
        label={t("entity.orbit_line.keep")}
        title={t("entity.orbit_line.keep_hint")}
        checked={body.kept_line !== null}
        onChange={(keep) => void edits.setKeptLine(keep)}
      />
      {body.own_line && <EditNote>{t("entity.orbit_line.shows_only_if")}</EditNote>}
    </EditBlock>
  );
}

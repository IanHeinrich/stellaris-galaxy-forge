import type { PlanetSummary } from "../../../generated/PlanetSummary";
import type { PlanetEditAdapter } from "../../../lib/details/picker";
import { EditBlock, EditNote, EditRow, ToggleField } from "../../EditField";

/** A body's orbit line: whether its class has one, and the line the system keeps at its orbit. */
export function OrbitLineBlock({ body, edits }: { body: PlanetSummary; edits: PlanetEditAdapter }) {
  return (
    <EditBlock title="Orbit line">
      <EditRow label="Own line">
        {body.own_line ? "Its class has one" : "Its class has none"}
      </EditRow>
      <ToggleField
        label="Keep a line at this orbit"
        title="A line at this orbit that stays when the body changes class or goes"
        checked={body.kept_line !== null}
        onChange={(keep) => void edits.setKeptLine(keep)}
      />
      {body.own_line && <EditNote>Shows only if the body loses its own line.</EditNote>}
    </EditBlock>
  );
}

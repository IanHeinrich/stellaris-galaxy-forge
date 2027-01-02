import type { FleetSummary } from "../../generated/FleetSummary";
import { fleetPower, fleetsPower, POWER_ICON, powerCounts } from "../../lib/details/fleets";
import { useT } from "../../store/app/languageStore";
import { Icon } from "../parts";

const KEYS = [POWER_ICON];

/** The power of `fleets`, one or several together, after the game's mark for it; nothing where none fights. */
export function FleetPower({ fleets }: { fleets: readonly FleetSummary[] }) {
  const t = useT();
  const power = fleets.length === 1 ? fleetPower(fleets[0]) : fleetsPower(fleets);
  if (power === null || !fleets.some((f) => f.military)) return null;
  return (
    <span className="fleet-power" title={t("core.field.military_power")}>
      {fleets.some(powerCounts) && <Icon className="fleet-power-icon" keys={KEYS} glyph="⚔" />}
      {power}
    </span>
  );
}

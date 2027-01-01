import type { OtherEmpire } from "../../generated/OtherEmpire";
import { signed, tileLine } from "../../lib/empires/diplomacy";
import { messageText } from "../../lib/i18n";
import { useCountryLabel } from "../../store/browserRows";
import { EmpireSymbol } from "./EmpireSymbol";

/** Another empire as a tile: its symbol and name, their relations, and what binds or divides the two. */
export function EmpireTile({
  id,
  empire,
  active,
  onPick,
}: {
  id: string;
  empire: OtherEmpire;
  active: boolean;
  onPick: () => void;
}) {
  const name = useCountryLabel(empire.country);
  const line = tileLine(empire);
  return (
    <div
      id={id}
      role="option"
      aria-selected={active}
      className={`dip-tile dip-band-${empire.relations ?? "none"}${active ? " active" : ""}`}
      onClick={onPick}
    >
      <EmpireSymbol country={empire.country} />
      <span className="dip-tile-name">
        <span>{name}</span>
        {line !== null && <span className="muted dip-tile-tie">{messageText(line)}</span>}
      </span>
      {empire.level !== undefined && <span>{signed(empire.level)}</span>}
    </div>
  );
}

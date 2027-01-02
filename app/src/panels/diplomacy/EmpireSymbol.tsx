import { symbolKey } from "../../lib/visual/specialStyle";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useOwnerCss } from "../inspector/ownerCss";
import { Icon } from "../parts";

/** An empire's flag symbol alone, its map colour until the game data has drawn it. */
export function EmpireSymbol({ country }: { country: number }) {
  const key = useGalaxyStore((s) => symbolKey(s.countries.get(country)?.flag_icon));
  const color = useOwnerCss(country) ?? undefined;
  return (
    <Icon className="dip-symbol" keys={key === null ? [] : [key]} style={{ background: color }} />
  );
}

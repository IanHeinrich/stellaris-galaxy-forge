import type { ResearchArea } from "../../generated/ResearchArea";
import { resourceAbbrev } from "../../lib/details/resources";
import { AREA_RESOURCES } from "../../lib/technologies/technologies";
import { useGameDataStore } from "../../store/gameDataStore";
import { Icon } from "../parts";

/** The game's icon for an area's research, its abbreviation while the install has none. */
export function AreaIcon({ area }: { area: ResearchArea }) {
  const resource = AREA_RESOURCES[area];
  const icon = useGameDataStore(
    (s) => s.strategicResources.find((def) => def.key === resource)?.icon,
  );
  return <Icon className="gi" keys={icon ? [icon] : []} glyph={resourceAbbrev(resource)} />;
}

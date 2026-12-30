import {
  BODIES_NEED_GAME_DATA,
  CHOOSE_MOON_LABEL,
  CHOOSE_PLANET_LABEL,
  RANDOM_BODY_LABEL,
  sizeRange,
} from "../../../lib/addBody";
import { recentPicks } from "../../../lib/addBodyRows";
import { PLANET_ICON_KEYS, planetTint } from "../../../lib/details/icons";
import { valueOf } from "../../../lib/read";
import { toCss } from "../../../lib/visual/color";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useT } from "../../../store/app/languageStore";
import { useRegistry } from "../../../store/gameData/registryReads";
import { useAddBodyStore } from "../../../store/pickers/addBodyStore";

import { Icon } from "../../parts";
import { MenuItem } from "./MenuItem";
import { Submenu } from "./Submenu";

/** How many of the classes last added the menu lists. */
const RECENT_SHOWN = 3;

/** A class's art, as the game draws its planets in lists. */
function ClassArt({ planetClass }: { planetClass: string }) {
  const sprite = useGameDataStore((s) => s.planetClasses.get(planetClass)?.icon_sprite);
  return (
    <Icon
      className="body-pick-art"
      keys={sprite ? [`sprite:${sprite}`] : PLANET_ICON_KEYS}
      style={{ background: toCss(planetTint(planetClass)) }}
    />
  );
}

/**
 * A submenu of what a new planet, or with `moon` a new moon, can be: a random body, the classes
 * last added that it can take, and the window with every class, which `choose` opens. Picking one
 * of the others runs `add` with the class, or null for a random one. Without game data the entry
 * stays, disabled, with the reason under it.
 */
export function AddBodyItems({
  label,
  moon,
  className,
  add,
  choose,
}: {
  label: string;
  moon: boolean;
  className?: string;
  add: (planetClass: string | null) => Promise<boolean>;
  choose: () => void;
}) {
  const t = useT();
  const gameData = useGameDataStore((s) => s.status === "ready");
  const classes = useRegistry(moon ? "addedMoonClasses" : "addedPlanetClasses");
  const recent = useAddBodyStore((s) => s.recent);
  const picks = recentPicks(valueOf(classes) ?? [], recent).slice(0, RECENT_SHOWN);
  const addAgain = async (planetClass: string) => {
    if (await add(planetClass)) useAddBodyStore.getState().noteRecent(planetClass);
  };
  return (
    <Submenu
      label={label}
      className={className}
      hint={gameData ? undefined : t(BODIES_NEED_GAME_DATA)}
      disabled={!gameData}
    >
      <MenuItem className="menu-item" run={() => add(null)}>
        {t(RANDOM_BODY_LABEL)}
      </MenuItem>
      {picks.map((pick, i) => (
        <MenuItem
          key={pick.key}
          className={i === 0 ? "menu-item pick-row context-menu-separated" : "menu-item pick-row"}
          run={() => addAgain(pick.key)}
        >
          <ClassArt planetClass={pick.key} />
          {pick.name}
          <span className="count">{sizeRange(pick)}</span>
        </MenuItem>
      ))}
      <MenuItem className="menu-item context-menu-separated" run={choose}>
        {t(moon ? CHOOSE_MOON_LABEL : CHOOSE_PLANET_LABEL)}
      </MenuItem>
    </Submenu>
  );
}

import type { ReactNode } from "react";
import { bodyClassName } from "../../../lib/details/labels";
import type { PlanetLook } from "../../../lib/details/picker";
import { landscapeRow } from "../../../lib/details/planetLandscape";
import { valueOf } from "../../../lib/read";
import { useT } from "../../../store/app/languageStore";
import { useShownRegistry } from "../../../store/gameData/registryReads";
import { useGameDataStore } from "../../../store/gameDataStore";
import { landscapePicture, planetPictures, type LookParts, type LookPlanet } from "./look";
import { Picture } from "./Picture";
import "../../panels.css";
import "./builders.css";

/** What `planet` looks like with `value`: the planet or the star, whether it has a ring, and its landscape. */
export function LookResult({
  planet,
  parts,
  value,
  picture,
  note,
  onChange,
}: {
  planet: LookPlanet;
  parts: LookParts;
  value: PlanetLook;
  /** A star's large picture, shown in place of a planet's. */
  picture?: ReactNode;
  /** What the large picture leaves out. */
  note?: ReactNode;
  onChange: (part: Partial<PlanetLook>) => void;
}) {
  const t = useT();
  const view = useGameDataStore((s) => s.planetClasses.get(planet.class));
  const names = useGameDataStore((s) => s.names);
  const find = valueOf(useShownRegistry("planetLandscapes", false));
  const className = bodyClassName(planet.class, names);
  const { art } = landscapeRow(find, planet.class, className, value.landscape);
  const screen = t(picture ? "entity.look.on_star_screen" : "entity.look.on_planet_screen");
  return (
    <div className="look-result">
      {picture ?? (
        <Picture
          pictures={planetPictures(planet, view, value)}
          className="look-planet"
          alt={t("entity.look.in_system_view")}
        />
      )}
      <div className="look-under">
        <span className="muted">{t("entity.look.in_system_view")}</span>
        {note}
        {parts.ring && (
          <label title={t("entity.body_page.ring_hint")}>
            <input
              type="checkbox"
              checked={value.ring}
              onChange={(e) => onChange({ ring: e.currentTarget.checked })}
            />
            {t("entity.common.ring")}
          </label>
        )}
      </div>
      {parts.landscape && (
        <>
          <Picture pictures={[landscapePicture(art)]} className="look-landscape" alt={screen} />
          <div className="look-under muted">{screen}</div>
        </>
      )}
    </div>
  );
}

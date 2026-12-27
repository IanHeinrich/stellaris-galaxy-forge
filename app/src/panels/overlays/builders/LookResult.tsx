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

/** What `planet` looks like with `value`: the planet, whether it has a ring, and its landscape. */
export function LookResult({
  planet,
  parts,
  value,
  onChange,
}: {
  planet: LookPlanet;
  parts: LookParts;
  value: PlanetLook;
  onChange: (part: Partial<PlanetLook>) => void;
}) {
  const t = useT();
  const view = useGameDataStore((s) => s.planetClasses.get(planet.class));
  const names = useGameDataStore((s) => s.names);
  const find = valueOf(useShownRegistry("planetLandscapes", false));
  const className = bodyClassName(planet.class, names);
  const { art } = landscapeRow(find, planet.class, className, value.landscape);
  return (
    <div className="look-result">
      <Picture
        pictures={planetPictures(planet, view, value)}
        className="look-planet"
        alt={t("entity.look.in_system_view")}
      />
      <div className="look-under">
        <span className="muted">{t("entity.look.in_system_view")}</span>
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
          <Picture
            pictures={[landscapePicture(art)]}
            className="look-landscape"
            alt={t("entity.look.on_planet_screen")}
          />
          <div className="look-under muted">{t("entity.look.on_planet_screen")}</div>
        </>
      )}
    </div>
  );
}

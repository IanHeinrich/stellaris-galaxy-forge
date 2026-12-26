import { useState } from "react";
import { bodyClassName } from "../../../lib/details/labels";
import { landscapeRow } from "../../../lib/details/planetLandscape";
import { valueOf } from "../../../lib/read";
import { useT } from "../../../store/app/languageStore";
import { useShownRegistry } from "../../../store/gameData/registryReads";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useTextureFailed, useTextureUrl } from "../../useTextureUrl";
import { landscapePicture, planetPicture, type LookParts, type PlanetLook } from "./look";
import "../../panels.css";
import "./builders.css";

/** The large picture `art`, the one before it staying up while it is made. */
function Picture({ art, className, alt }: { art: string | null; className: string; alt: string }) {
  const t = useT();
  const url = useTextureUrl(art === null ? [] : [art]);
  const failed = useTextureFailed(art ?? "");
  const [held, setHeld] = useState({ url, className });
  if (url !== undefined && url !== held.url) setHeld({ url, className });
  const shown = url === undefined ? held : { url, className };
  if (art === null || failed) {
    return (
      <div className={`${className} none`}>
        <span className="muted">{t("entity.look.no_picture")}</span>
      </div>
    );
  }
  return <div className={shown.className}>{shown.url && <img src={shown.url} alt={alt} />}</div>;
}

/**
 * What a planet of `planetClass` looks like with `value`: the planet, whether it has a ring, and
 * its landscape. `seed` breaks a shattered world apart, as a planet's id does.
 */
export function LookResult({
  planetClass,
  seed,
  parts,
  value,
  onChange,
}: {
  planetClass: string;
  seed: number;
  parts: LookParts;
  value: PlanetLook;
  onChange: (value: PlanetLook) => void;
}) {
  const t = useT();
  const view = useGameDataStore((s) => s.planetClasses.get(planetClass));
  const names = useGameDataStore((s) => s.names);
  const find = valueOf(useShownRegistry("planetLandscapes", false));
  const planet = planetPicture(planetClass, view, seed, value);
  const className = bodyClassName(planetClass, names);
  const { art } = landscapeRow(find, planetClass, className, value.landscape);
  return (
    <div className="look-result">
      <Picture
        art={planet.art}
        className={planet.framed ? "look-planet framed" : "look-planet"}
        alt={t("entity.look.in_system_view")}
      />
      <div className="look-under">
        <span className="muted">{t("entity.look.in_system_view")}</span>
        {parts.ring && (
          <label title={t("entity.body_page.ring_hint")}>
            <input
              type="checkbox"
              checked={value.ring}
              onChange={(e) => onChange({ ...value, ring: e.currentTarget.checked })}
            />
            {t("entity.common.ring")}
          </label>
        )}
      </div>
      {parts.landscape && (
        <>
          <Picture
            art={landscapePicture(art)}
            className="look-landscape"
            alt={t("entity.look.on_planet_screen")}
          />
          <div className="look-under muted">{t("entity.look.on_planet_screen")}</div>
        </>
      )}
    </div>
  );
}

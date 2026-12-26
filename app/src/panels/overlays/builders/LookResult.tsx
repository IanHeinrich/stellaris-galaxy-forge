import { useEffect, useState } from "react";
import { RING_ART } from "../../../generated/constants";
import { bodyClassName } from "../../../lib/details/labels";
import type { PlanetLook } from "../../../lib/details/picker";
import { landscapeRow } from "../../../lib/details/planetLandscape";
import { valueOf } from "../../../lib/read";
import { useT } from "../../../store/app/languageStore";
import { useShownRegistry } from "../../../store/gameData/registryReads";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useTextureFailed, useTextureUrl } from "../../useTextureUrl";
import { landscapePicture, planetPicture, type LookParts, type LookPlanet } from "./look";
import "../../panels.css";
import "./builders.css";

/** How long a choice rests before its large picture is made, so an arrow key held down asks for one. */
const REST_MS = 100;

/** Whether `value` has stayed the same for `REST_MS`, as the first one has. */
function useRested(value: string): boolean {
  const [rested, setRested] = useState(value);
  useEffect(() => {
    if (value === rested) return;
    const timer = setTimeout(() => setRested(value), REST_MS);
    return () => clearTimeout(timer);
  }, [value, rested]);
  return value === rested;
}

const RING_TURN = (RING_ART.tilt * 180) / Math.PI;
/** The ring's bands, from its outer edge in, as shares of its outer radius. */
const BANDS = [
  [1, 0.94],
  [0.92, 0.84],
  [0.82, 0.77],
  [0.73, RING_ART.inner],
];
/** The near half of a ring about a planet of radius 1, seen from straight above it. */
const HALF_RING = BANDS.map(([from, to]) => {
  const [outer, inner] = [from * RING_ART.major, to * RING_ART.major];
  return `M${outer} 0A${outer} ${outer} 0 0 1 ${-outer} 0H${-inner}A${inner} ${inner} 0 0 0 ${inner} 0Z`;
}).join("");

/** Half of a ring as wide and as tilted as the system view's; the far half goes behind the planet. */
function HalfRing({ far = false }: { far?: boolean }) {
  const flat = far ? -RING_ART.flattening : RING_ART.flattening;
  return (
    <svg className="look-ring" viewBox="-1 -1 2 2" aria-hidden="true">
      <path d={HALF_RING} transform={`rotate(${RING_TURN}) scale(1 ${flat})`} />
    </svg>
  );
}

/** The large picture of the first of `keys` that can be made, blank while it is not `keys`' own. */
function Picture({
  keys,
  className,
  alt,
  ring = false,
}: {
  keys: readonly string[];
  className: string;
  alt: string;
  ring?: boolean;
}) {
  const t = useT();
  const rested = useRested(keys.join(" "));
  const url = useTextureUrl(rested ? keys : []);
  const firstFailed = useTextureFailed(keys[0] ?? "");
  const lastFailed = useTextureFailed(keys[keys.length - 1] ?? "");
  if (keys.length === 0 || (rested && url === undefined && firstFailed && lastFailed)) {
    return (
      <div className={`${className} none`}>
        <span className="muted">{t("entity.look.no_picture")}</span>
      </div>
    );
  }
  const shown = rested && url !== undefined;
  return (
    <div className={className}>
      {shown && ring && <HalfRing far />}
      {shown && <img src={url} alt={alt} />}
      {shown && ring && <HalfRing />}
    </div>
  );
}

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
  const { keys, framed, ring } = planetPicture(planet, view, value);
  const className = bodyClassName(planet.class, names);
  const { art } = landscapeRow(find, planet.class, className, value.landscape);
  return (
    <div className="look-result">
      <Picture
        keys={keys}
        className={framed ? "look-planet framed" : "look-planet"}
        alt={t("entity.look.in_system_view")}
        ring={ring}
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
            keys={[landscapePicture(art)]}
            className="look-landscape"
            alt={t("entity.look.on_planet_screen")}
          />
          <div className="look-under muted">{t("entity.look.on_planet_screen")}</div>
        </>
      )}
    </div>
  );
}

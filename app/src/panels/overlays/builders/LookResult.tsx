import { useEffect, useState, type ReactNode } from "react";
import { RING_ART } from "../../../generated/constants";
import { bodyClassName } from "../../../lib/details/labels";
import type { PlanetLook } from "../../../lib/details/picker";
import { landscapeRow } from "../../../lib/details/planetLandscape";
import { valueOf } from "../../../lib/read";
import { useT } from "../../../store/app/languageStore";
import { useShownRegistry } from "../../../store/gameData/registryReads";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useFirstMakeable, useTextureUrl } from "../../useTextureUrl";
import {
  landscapePicture,
  planetPictures,
  type LookParts,
  type LookPlanet,
  type PlanetPicture,
} from "./look";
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

/** The first of `pictures` that can be made. The one shown before it stays up until it lands. */
function Picture({
  pictures,
  className,
  alt,
}: {
  pictures: readonly PlanetPicture[];
  className: string;
  alt: string;
}) {
  const t = useT();
  const keys = pictures.map(({ key }) => key);
  const rested = useRested(keys.join(" "));
  const at = useFirstMakeable(keys);
  const url = useTextureUrl(rested && at >= 0 ? [keys[at]] : []);
  const landed = rested && at >= 0 && url !== undefined ? { ...pictures[at], url } : null;
  const [last, setLast] = useState(landed);
  if (landed !== null && (landed.url !== last?.url || landed.ring !== last.ring)) setLast(landed);
  // The next choice's picture doesn't follow one that has none.
  if (at < 0 && last !== null) setLast(null);
  if (at < 0) {
    return (
      <div className={`${className} none`}>
        <span className="muted">{t("entity.look.no_picture")}</span>
      </div>
    );
  }
  const shown = landed ?? last;
  if (shown === null) return <div className={className} />;
  return (
    <div className={shown.framed ? `${className} framed` : className}>
      {shown.ring && <HalfRing far />}
      <img src={shown.url} alt={alt} />
      {shown.ring && <HalfRing />}
    </div>
  );
}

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

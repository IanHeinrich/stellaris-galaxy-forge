import { useState } from "react";
import { RING_ART } from "../../../generated/constants";
import { useT } from "../../../store/app/languageStore";
import { useFirstMakeable, useTextureUrl } from "../../useTextureUrl";
import type { PlanetPicture } from "./look";
import { useRested } from "./useRested";
import "../../panels.css";
import "./builders.css";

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
export function Picture({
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
  const asked = keys.join(" ");
  const rested = useRested(asked) === asked;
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

import { useState } from "react";
import { RING_ART } from "../../../generated/constants";
import { useT } from "../../../store/app/languageStore";
import { useFirstMakeable, useTextureUrl } from "../../useTextureUrl";
import { REST_MS, type PlanetPicture } from "./look";
import { useSettled } from "../../useSettled";
import "../../panels.css";
import "./builders.css";

/** The game's ring as the system view wraps it about a planet. */
const RING_KEY = "planet_ring_wrapped";
const RING_TURN = (RING_ART.tilt * 180) / Math.PI;
/** How far the ring reaches from the middle of a planet of radius 1, and across. */
const REACH = RING_ART.major;
const ACROSS = 2 * REACH;

/** Half of the system view's ring, cut along its tilt; the far half goes behind the planet. */
function HalfRing({ far = false }: { far?: boolean }) {
  const url = useTextureUrl([RING_KEY]);
  if (url === undefined) return null;
  const half = { x: -REACH, y: far ? -REACH : 0, width: ACROSS, height: REACH };
  return (
    <svg className="look-ring" viewBox="-1 -1 2 2" aria-hidden="true">
      <g transform={`rotate(${RING_TURN})`}>
        <svg {...half} viewBox={`${half.x} ${half.y} ${half.width} ${half.height}`}>
          <image
            href={url}
            x={-REACH}
            y={-REACH}
            width={ACROSS}
            height={ACROSS}
            transform={`rotate(${-RING_TURN})`}
          />
        </svg>
      </g>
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
  const rested = useSettled(asked, REST_MS) === asked;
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

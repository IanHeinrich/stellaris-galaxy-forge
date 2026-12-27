import type { StarClassView } from "../generated/StarClassView";
import { useFirstMakeable, useTextureUrl } from "./useTextureUrl";
import "./panels.css";

/** A star icon's side in pixels at `icon_scale` 1, and the most any scale may make it. */
const ROW_ICON = { base: 22, max: 32 };
const TRIGGER_ICON = { base: 12, max: 18 };
const PALETTE_ICON = { base: 16, max: 20 };

/** The icon the map draws for `view`, sized by its `icon_scale`. */
function StarIcon({ view, size }: { view: StarClassView; size: { base: number; max: number } }) {
  const url = useTextureUrl([view.texture_key]);
  if (url === undefined) return null;
  const px = Math.min(size.max, Math.round(size.base * view.icon_scale));
  return <img className="star-class-icon" src={url} width={px} height={px} alt="" />;
}

/** The icon a star class picker's row shows for `view`. */
export function StarRowIcon({ view }: { view: StarClassView }) {
  return <StarIcon view={view} size={ROW_ICON} />;
}

/**
 * The row icon of the class `view`, or its star's `usual` one where the install has no picture of its
 * own, or a plain star for neither.
 */
export function OneStarIcon({
  view,
  usual,
}: {
  view: StarClassView | undefined;
  usual?: StarClassView;
}) {
  const looks = [view, usual].filter((look) => look !== undefined && look.placeholder !== true);
  const look = looks[useFirstMakeable(looks.map((each) => each!.texture_key))];
  return look === undefined ? <span className="muted">★</span> : <StarRowIcon view={look} />;
}

/** The icon a star class picker's button shows for `view`. */
export function StarTriggerIcon({ view }: { view: StarClassView }) {
  return <StarIcon view={view} size={TRIGGER_ICON} />;
}

/** The icon a search palette row shows for `view`. */
export function StarPaletteIcon({ view }: { view: StarClassView }) {
  return <StarIcon view={view} size={PALETTE_ICON} />;
}

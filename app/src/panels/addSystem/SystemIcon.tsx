import type { StarClassView } from "../../generated/StarClassView";
import type { AddEntry } from "../../lib/addSystemRows";
import { eachStarKeys } from "../../lib/details/starBody";
import { crisisVariantKeys } from "../../lib/details/starClass";
import { gameStarSets, specialStars } from "../../lib/multiStar";
import { clusterOffsets } from "../../lib/visual/starCluster";
import { useGameDataStore } from "../../store/gameDataStore";
import { StarRowIcon } from "../StarIcon";
import { useSingleStarClasses } from "../useSingleStarClasses";
import { useFirstMakeable, useTextureUrl } from "../useTextureUrl";

/** The side of a system's stars as the icon draws them, in pixels. */
const FOOTPRINT_PX = 34;

function ClusterStar({
  view,
  x,
  y,
  size,
}: {
  view: StarClassView;
  x: number;
  y: number;
  size: number;
}) {
  const url = useTextureUrl([view.texture_key]);
  if (url === undefined) return null;
  const px = Math.round(size * view.icon_scale);
  return (
    <img
      className="star-class-icon as-star"
      src={url}
      width={px}
      height={px}
      alt=""
      style={{ left: `calc(50% + ${x - px / 2}px)`, top: `calc(50% + ${y - px / 2}px)` }}
    />
  );
}

/** The icon of the class `view`, or its star's `usual` one where the install has no picture of its own. */
function OneStar({ view, usual }: { view: StarClassView; usual: StarClassView | undefined }) {
  const looks = [view, usual].filter((look) => look !== undefined && look.placeholder !== true);
  const look = looks[useFirstMakeable(looks.map((each) => each!.texture_key))];
  return look === undefined ? <span className="muted">★</span> : <StarRowIcon view={look} />;
}

/** The class a system of `entry` shows on the galaxy map, and its stars where there are several. */
function useIconStars(entry: AddEntry): { view: StarClassView | undefined; stars: string[] } {
  const views = useGameDataStore((s) => s.starClasses);
  switch (entry.kind) {
    case "star":
      return { view: entry.view, stars: eachStarKeys(entry.view) };
    case "stars": {
      const sets = gameStarSets(views.values(), entry.count, crisisVariantKeys(views.values()));
      const view = sets.find((set) => set.regular === true) ?? sets[0];
      return { view, stars: eachStarKeys(view) };
    }
    case "layout":
    case "cluster":
    case "saved": {
      const view = views.get(entry.pick.summary.star_classes[0]?.key ?? "");
      const drawn = entry.kind === "layout" ? (entry.pick.diagram?.stars.length ?? 1) : 1;
      return { view, stars: drawn > 1 ? specialStars(view, drawn) : eachStarKeys(view) };
    }
  }
}

/** A system's star as the galaxy map shows it, or its stars; a cluster's is its home's. */
export function SystemIcon({ entry }: { entry: AddEntry }) {
  return <StarsIcon {...useIconStars(entry)} />;
}

/** The star class `view` as the galaxy map shows it, or its `stars` where there are several. */
export function StarsIcon({ view, stars }: { view: StarClassView | undefined; stars: string[] }) {
  const singles = useSingleStarClasses();
  const places = clusterOffsets(stars.length);
  const each = stars.map((star) => singles.get(star));
  return (
    <span className="as-icon">
      {stars.length > 1 && each.every((single) => single !== undefined)
        ? places.map(({ dx, dy, diameter }, i) => (
            <ClusterStar
              key={i}
              view={each[i]!}
              x={dx * FOOTPRINT_PX}
              y={dy * FOOTPRINT_PX}
              size={diameter * FOOTPRINT_PX}
            />
          ))
        : view && <OneStar view={view} usual={singles.get(view.planet_keys[0])} />}
    </span>
  );
}

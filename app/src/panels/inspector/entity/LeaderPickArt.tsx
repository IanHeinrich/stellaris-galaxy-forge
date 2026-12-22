import type { LeaderPick } from "../../../lib/leaderRoster";
import { useGameDataStore } from "../../../store/gameDataStore";
import { Icon } from "../../parts";

/** A candidate's portrait, else their class's icon; a new leader's class icon. */
export function LeaderPickArt({ pick }: { pick: LeaderPick }) {
  const classes = useGameDataStore((s) => s.leaderClasses);
  const face = pick.kind === "candidate" ? pick.leader.face?.key : undefined;
  if (face !== undefined) return <Icon className="leader-pick-face" keys={[face]} lazy />;
  const view = pick.kind === "candidate" ? classes.get(pick.leader.class) : pick.view;
  return <Icon keys={view?.icon == null ? [] : [view.icon]} lazy />;
}

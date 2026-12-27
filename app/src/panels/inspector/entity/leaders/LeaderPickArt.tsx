import type { LeaderPick } from "../../../../lib/leaders/leaderRoster";
import { LeaderArt } from "./LeaderArt";

/** The portrait to draw for `pick`, and the class whose icon stands in for one. */
function artOf(pick: LeaderPick): { face?: string; class: string } {
  switch (pick.kind) {
    case "new":
      return { class: pick.view.key };
    case "candidate":
      return { face: pick.leader.face?.key, class: pick.leader.class };
    case "paragon": {
      const { face, state, version } = pick.choice;
      const alive = state.kind === "alive";
      return { face: face ?? undefined, class: alive ? state.leader.class : version.class };
    }
  }
}

/** A candidate's or a paragon's portrait, else their class's icon; a new leader's class icon. */
export function LeaderPickArt({ pick }: { pick: LeaderPick }) {
  const { face, class: leaderClass } = artOf(pick);
  return <LeaderArt face={face} leaderClass={leaderClass} className="leader-pick-face" />;
}

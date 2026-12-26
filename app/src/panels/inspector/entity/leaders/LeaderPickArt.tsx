import type { LeaderPick } from "../../../../lib/leaders/leaderRoster";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { Icon } from "../../../parts";
import { useTextureFailed } from "../../../useTextureUrl";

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
  const classes = useGameDataStore((s) => s.leaderClasses);
  const { face, class: leaderClass } = artOf(pick);
  const missing = useTextureFailed(face ?? "");
  if (face !== undefined && !missing) {
    return <Icon className="leader-pick-face" keys={[face]} lazy />;
  }
  const icon = classes.get(leaderClass)?.icon;
  return <Icon keys={icon == null ? [] : [icon]} lazy />;
}

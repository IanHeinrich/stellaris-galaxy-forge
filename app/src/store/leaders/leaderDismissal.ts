/** Dismissing a leader once the user confirms. */
import type { LeaderView } from "../../generated/LeaderView";
import { t } from "../../lib/i18n/index";
import { DISMISS_LEADER, dismissLeaderOp, dismissQuestion } from "../../lib/leaders/leaderRoster";
import { leaderName } from "../../lib/names";
import { confirmDeletion, onlyWay } from "../confirmDeletion";
import { applyOp } from "../editor/editorEdits";
import { useGameDataStore } from "../gameDataStore";

/** Dismisses `leader` of the empire named `empire`, once the user confirms. */
export async function dismissLeader(leader: LeaderView, empire: string): Promise<boolean> {
  const { status, leaderClasses, councilPositions, leaderTiers } = useGameDataStore.getState();
  const data = {
    ready: status === "ready",
    classes: leaderClasses,
    seats: councilPositions,
    tiers: leaderTiers,
  };
  return confirmDeletion({
    name: leaderName(leader),
    read: () => Promise.resolve(),
    question: () => dismissQuestion(leader, empire, data),
    answers: onlyWay(t(DISMISS_LEADER)),
    apply: () => applyOp(dismissLeaderOp(leader.id)),
    gone: () => ({}),
  });
}

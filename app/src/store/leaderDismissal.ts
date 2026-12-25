/** Dismissing a leader once the user confirms, which ends on their empire's page. */
import type { LeaderView } from "../generated/LeaderView";
import { dismissLeaderOp, dismissQuestion } from "../lib/leaders/leaderRoster";
import { leaderName } from "../lib/names";
import { openCountry } from "./commands";
import { confirmDeletion } from "./confirmDeletion";
import { useEditorStore } from "./editorStore";
import { useGameDataStore } from "./gameDataStore";

/** Dismisses `leader` of country `country`, named `empire`, once the user confirms. */
export async function dismissLeader(
  leader: LeaderView,
  country: number,
  empire: string,
): Promise<boolean> {
  const { status, leaderClasses, councilPositions } = useGameDataStore.getState();
  const data = { ready: status === "ready", classes: leaderClasses, seats: councilPositions };
  const dismissed = await confirmDeletion({
    title: leaderName(leader),
    read: () => Promise.resolve(),
    question: () => dismissQuestion(leader, empire, data),
    apply: () => useEditorStore.getState().applyOp(dismissLeaderOp(leader.id)),
    gone: () => ({ leaders: [leader.id] }),
  });
  if (dismissed) openCountry(country, empire);
  return dismissed;
}

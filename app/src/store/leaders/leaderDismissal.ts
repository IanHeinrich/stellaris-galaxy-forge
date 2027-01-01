/** Dismissing a leader once the user confirms, which ends where they were listed, or on their empire's page. */
import type { LeaderView } from "../../generated/LeaderView";
import { t } from "../../lib/i18n/index";
import { DISMISS_LEADER, dismissLeaderOp, dismissQuestion } from "../../lib/leaders/leaderRoster";
import { leaderName } from "../../lib/names";
import { openCountry } from "../commands";
import { confirmDeletion, onlyWay } from "../confirmDeletion";
import { applyOp } from "../editor/editorEdits";
import { countryPartEntry } from "../empires/countryParts";
import { useGameDataStore } from "../gameDataStore";
import { refKey, useInspectorStore } from "../inspectorStore";

/** Dismisses `leader` of country `country`, named `empire`, once the user confirms. */
export async function dismissLeader(
  leader: LeaderView,
  country: number,
  empire: string,
): Promise<boolean> {
  const { status, leaderClasses, councilPositions, leaderTiers } = useGameDataStore.getState();
  const data = {
    ready: status === "ready",
    classes: leaderClasses,
    seats: councilPositions,
    tiers: leaderTiers,
  };
  const dismissed = await confirmDeletion({
    name: leaderName(leader),
    read: () => Promise.resolve(),
    question: () => dismissQuestion(leader, empire, data),
    answers: onlyWay(t(DISMISS_LEADER)),
    apply: () => applyOp(dismissLeaderOp(leader.id)),
    gone: () => ({ leaders: [leader.id] }),
  });
  const listed = refKey(countryPartEntry(country, "leaders").ref);
  const top = useInspectorStore.getState().stack.at(-1);
  if (dismissed && (top === undefined || refKey(top.ref) !== listed)) openCountry(country, empire);
  return dismissed;
}

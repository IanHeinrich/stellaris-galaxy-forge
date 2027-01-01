import type { LeaderView } from "../../../../generated/LeaderView";
import { isEnvoy } from "../../../../lib/leaders/leaders";
import { useCanEdit } from "../../../../store/fileSessionStore";

/** Whether `leader` can be dismissed or given to another empire. */
export function useMovable(leader: LeaderView): boolean {
  const capable = useCanEdit("leader_roster");
  return capable && !isEnvoy(leader);
}

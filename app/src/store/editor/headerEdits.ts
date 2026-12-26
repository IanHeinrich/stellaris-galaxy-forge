/** A scenario's header keys the mod's formulas work out. */
import * as ipc from "../../api/ipc";
import { applyOp } from "./editorEdits";

/** Writes the empire-count header keys the mod's formulas give the scenario's seats. */
export function updateEmpireCounts(): Promise<boolean> {
  return applyOp(async () => ({ type: "SetHeaderKeys", entries: await ipc.headerEmpireCounts() }));
}

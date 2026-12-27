import * as ipc from "../../api/ipc";
import { runEdit } from "./editorEdits";
import { linksAt, spot } from "./systemAddEdits";

/**
 * Adds the system `id` of My systems at a world point of the open save in one edit, joined to the
 * systems near it when `join`, and selects it. It goes in once, whatever the global symmetry.
 */
export async function addSavedSystemAt(
  id: string,
  x: number,
  y: number,
  join: boolean,
): Promise<boolean> {
  const added = await runEdit(() => ipc.addSavedSystem(id, x, y, linksAt(x, y, join)), spot(x, y));
  return added !== null;
}

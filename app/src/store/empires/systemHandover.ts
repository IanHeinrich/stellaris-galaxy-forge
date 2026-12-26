/**
 * Giving save systems to an empire or making them unowned, one from the Inspector or several the
 * Territory tool has marked, asking first when an empire would have no colony left.
 */
import * as ipc from "../../api/ipc";
import type { Op } from "../../generated/Op";
import { t } from "../../lib/i18n/index";
import { coloniesOf, emptiedEmpires, marksOp, type Marks } from "../../lib/territoryMarks";
import { listed } from "../../lib/text";
import { applyOp } from "../editor/editorEdits";
import { editsSettled } from "../editor/editQueue";
import { useFileSessionStore } from "../fileSessionStore";
import { useGalaxyStore } from "../galaxyStore";
import { askToGoOn, documentMark } from "../questionStore";
import { useToolStore } from "../toolStore";

/**
 * The empires `marks` leave with no colony, whose colonies are read afresh; null when a reading
 * fails, with the reason shown. Systems becoming unowned take none, since the core refuses to
 * make one with a colony unowned.
 */
async function emptiedBy(marks: Marks): Promise<number[] | null> {
  const { systems, countries, systemName } = useGalaxyStore.getState();
  const held = [...marks].flatMap(([id, to]) => {
    const owner = systems.get(id)?.owner ?? null;
    const colonies = owner === null ? undefined : countries.get(owner)?.colony_count;
    return to !== "unowned" && colonies ? [id] : [];
  });
  if (held.length === 0) return [];
  try {
    const read = await ipc.getSystemDetails(held);
    const colonies = new Map(read.map((system) => [system.id, coloniesOf(system.planets)]));
    return emptiedEmpires(marks, systems, countries, (id) => colonies.get(id));
  } catch (e) {
    const [one] = marks.size === 1 ? marks.keys() : [];
    const stem =
      one === undefined
        ? t("status.handover.unreadable_systems")
        : t("status.handover.unreadable", { name: systemName(one) });
    const why = ipc.errorMessage(e);
    useFileSessionStore.getState().setError(t("status.deletion.failed", { stem, why }));
    return null;
  }
}

/** Asks before `marks` take the last colonies of `emptied`, and answers whether to go on. */
function askToEmpty(marks: Marks, emptied: readonly number[]): Promise<boolean> {
  const { systemName, countryName } = useGalaxyStore.getState();
  const [one] = marks.size === 1 ? marks.keys() : [];
  const empires = listed(emptied.map(countryName), "and");
  const asking =
    one === undefined
      ? {
          title: t("status.handover.ask_systems"),
          text: [t("status.handover.last_colonies", { empires, n: emptied.length })],
        }
      : {
          title: t("status.handover.ask_system", { system: systemName(one) }),
          text: [t("status.handover.last_colony", { system: systemName(one), empire: empires })],
        };
  return askToGoOn(asking, t("status.handover.give"));
}

/**
 * Sends the edit `build` makes of the marks `read` answers, once the player has agreed to the
 * empires they empty. It asks when the edits before it have landed and before its own is queued,
 * so nothing waits behind the question. The marks and what they empty are read again in the
 * queue, and nothing is sent when that is no longer what was agreed to.
 */
async function give(read: () => Marks, build: (marks: Marks) => Op | null): Promise<boolean> {
  await editsSettled();
  const mark = documentMark();
  const marks = read();
  const agreed = await emptiedBy(marks);
  if (agreed === null || mark !== documentMark()) return false;
  if (agreed.length > 0 && !(await askToEmpty(marks, agreed))) return false;
  return applyOp(async () => {
    const now = read();
    const emptied = await emptiedBy(now);
    return emptied !== null && sameIds(emptied, agreed) ? build(now) : null;
  });
}

const sameIds = (a: readonly number[], b: readonly number[]) =>
  a.length === b.length && a.every((id) => b.includes(id));

/** Gives `system` to `country`, or makes it unowned for null, and answers whether it was done. */
export function giveSystem(system: number, country: number | null): Promise<boolean> {
  const marks: Marks = new Map([[system, country ?? "unowned"]]);
  return give(
    () => marks,
    () => ({ type: "SetSystemOwner", system, country }),
  );
}

/**
 * Gives every system the Territory tool has marked to whom it is marked for, as one undo step, and
 * answers whether it was done. The marks stay when the user says no or the core refuses.
 */
export async function giveMarkedSystems(): Promise<boolean> {
  const { marks, givingMarks } = useToolStore.getState();
  if (givingMarks || marks.size === 0) return false;
  useToolStore.getState().endMarkStroke(false);
  useToolStore.setState({ givingMarks: true });
  let given = false;
  try {
    given = await give(
      () => useToolStore.getState().marks,
      (marks) => marksOp(marks, useGalaxyStore.getState().countryName),
    );
    return given;
  } finally {
    useToolStore.setState({ givingMarks: false });
    // Leaving the tool drops the marks, which Confirm held until now.
    if (given || useToolStore.getState().tool !== "territory") useToolStore.getState().clearMarks();
  }
}

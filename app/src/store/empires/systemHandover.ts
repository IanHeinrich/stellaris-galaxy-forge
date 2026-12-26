/**
 * Giving save systems to an empire or making them unowned, one from the Inspector or several the
 * Territory tool has marked, asking first when an empire would have no colony left.
 */
import * as ipc from "../../api/ipc";
import { t } from "../../lib/i18n/index";
import { coloniesOf, emptiedEmpires, marksOp, type Marks } from "../../lib/territoryMarks";
import { listed } from "../../lib/text";
import { applyOp } from "../editor/editorEdits";
import { useFileSessionStore } from "../fileSessionStore";
import { useGalaxyStore } from "../galaxyStore";
import { issuesDocument } from "../issuesStore";
import { askToGoOn } from "../questionStore";
import { useToolStore } from "../toolStore";

/**
 * Asks before `marks` take an empire's last colonies, and answers whether to go on. It runs in the
 * edit queue, so it counts what the edits before it left. The colonies are read afresh, and a reading that fails answers no with the reason. Systems becoming unowned
 * ask nothing, since the core refuses to make one with a colony unowned.
 */
async function mayTakeColonies(marks: Marks): Promise<boolean> {
  const { systems, countries, systemName, countryName } = useGalaxyStore.getState();
  const [one] = marks.size === 1 ? marks.keys() : [];
  const held = [...marks].flatMap(([id, to]) => {
    const owner = systems.get(id)?.owner ?? null;
    const colonies = owner === null ? undefined : countries.get(owner)?.colony_count;
    return to !== "unowned" && colonies ? [id] : [];
  });
  if (held.length === 0) return true;
  const mine = issuesDocument();
  let emptied: number[];
  try {
    const read = await ipc.getSystemDetails(held);
    const colonies = new Map(read.map((system) => [system.id, coloniesOf(system.planets)]));
    emptied = emptiedEmpires(marks, systems, countries, (id) => colonies.get(id));
  } catch (e) {
    const stem =
      one === undefined
        ? t("status.handover.unreadable_systems")
        : t("status.handover.unreadable", { name: systemName(one) });
    const why = ipc.errorMessage(e);
    useFileSessionStore.getState().setError(t("status.deletion.failed", { stem, why }));
    return false;
  }
  if (mine !== issuesDocument()) return false;
  if (emptied.length === 0) return true;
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

/** Gives `system` to `country`, or makes it unowned for null, and answers whether it was done. */
export async function giveSystem(system: number, country: number | null): Promise<boolean> {
  const marks: Marks = new Map([[system, country ?? "unowned"]]);
  return applyOp(async () =>
    (await mayTakeColonies(marks)) ? { type: "SetSystemOwner", system, country } : null,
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
    // Built in the queue, from the marks an edit sent before it leaves.
    given = await applyOp(async () => {
      const { marks } = useToolStore.getState();
      const go = await mayTakeColonies(marks);
      return go ? marksOp(marks, useGalaxyStore.getState().countryName) : null;
    });
    return given;
  } finally {
    useToolStore.setState({ givingMarks: false });
    // Leaving the tool drops the marks, which Confirm held until now.
    if (given || useToolStore.getState().tool !== "territory") useToolStore.getState().clearMarks();
  }
}

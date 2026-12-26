/**
 * Giving save systems to an empire or making them unowned, one from the Inspector or several the
 * Territory tool has marked, asking first when an empire would have no colony left.
 */
import * as ipc from "../../api/ipc";
import type { Op } from "../../generated/Op";
import { t } from "../../lib/i18n/index";
import { coloniesOf, emptiedEmpires, marksOp, type Marks } from "../../lib/territoryMarks";
import { listed } from "../../lib/text";
import type { Asking } from "../../lib/asking";
import { applyOp, withTrackedSystem } from "../editor/editorEdits";
import { useFileSessionStore } from "../fileSessionStore";
import { useGalaxyStore } from "../galaxyStore";
import { issuesDocument } from "../issuesStore";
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

/** What to ask before `marks` take the last colonies of `emptied`. */
function emptying(marks: Marks, emptied: readonly number[]): Asking {
  const { systemName, countryName } = useGalaxyStore.getState();
  const [one] = marks.size === 1 ? marks.keys() : [];
  const empires = listed(emptied.map(countryName), "and");
  return one === undefined
    ? {
        title: t("status.handover.ask_systems"),
        text: [t("status.handover.last_colonies", { empires, n: emptied.length })],
      }
    : {
        title: t("status.handover.ask_system", { system: systemName(one) }),
        text: [t("status.handover.last_colony", { system: systemName(one), empire: empires })],
      };
}

/**
 * Sends the edit `build` makes of the marks `read` answers, asking first about the empires they
 * empty. What they empty is read in the edit's own turn, which sends it at once when that is none.
 * Otherwise the turn ends without it, so nothing waits behind the question, and the player's yes
 * sends it. Nothing is asked or sent when the document was closed, replaced or read again since.
 */
async function give(
  read: () => Marks | null,
  build: (marks: Marks) => Op | null,
): Promise<boolean> {
  const pressedOn = issuesDocument();
  let ask = null as { marks: Marks; emptied: readonly number[]; mark: number } | null;
  const given = await applyOp(async () => {
    const marks = pressedOn === issuesDocument() ? read() : null;
    const emptied = marks && (await emptiedBy(marks));
    if (marks === null || emptied === null) return null;
    if (emptied.length === 0) return build(marks);
    ask = { marks, emptied, mark: documentMark() };
    return null;
  });
  if (ask === null) return given;
  const { marks, emptied, mark } = ask;
  if (mark !== documentMark()) return false;
  return askToGoOn(emptying(marks, emptied), t("status.handover.give"), () =>
    applyOp(() => build(marks)),
  );
}

/**
 * Gives `system` to `country`, or makes it unowned for null, and answers whether it was done. The
 * system is followed through the edits asked for before this one.
 */
export function giveSystem(system: number, country: number | null): Promise<boolean> {
  return withTrackedSystem(system, (tracked) =>
    give(
      () => (tracked.id === null ? null : new Map([[tracked.id, country ?? "unowned"]])),
      (marks) => ({ type: "SetSystemOwner", system: [...marks.keys()][0], country }),
    ),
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

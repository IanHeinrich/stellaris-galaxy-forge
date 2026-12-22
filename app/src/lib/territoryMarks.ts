/** The Territory tool's marks: which systems change owner, to whom, and what that leaves empires. */
import type { CountryNode } from "../generated/CountryNode";
import type { Op } from "../generated/Op";
import type { PlanetSummary } from "../generated/PlanetSummary";
import type { SystemNode } from "../generated/SystemNode";
import { msg } from "./i18n";
import { renumberedId, type Renumbering } from "./renumber";

/** Who a marked system goes to: an empire by its country's id, or no one. */
export type Recipient = number | "unowned";

/** Each marked system and who it goes to, in the order they were marked. */
export type Marks = ReadonlyMap<number, Recipient>;

export const NO_MARKS: Marks = new Map();

/** What a stroke does to the systems it reaches: `clear` takes off the marks for its recipient. */
export type MarkAction = "mark" | "clear";

/** Why a system can't be marked: it already is what the mark would make it, or it has a colony. */
export type MarkRefusal = "owned" | "unowned" | "colony";

/** A system's colonies by the country that owns them. */
export type Colonies = ReadonlyMap<number, number>;

type Owners = ReadonlyMap<number, Pick<SystemNode, "owner">>;

export function coloniesOf(
  planets: readonly Pick<PlanetSummary, "colonised" | "owner">[],
): Colonies {
  const colonies = new Map<number, number>();
  for (const { colonised, owner } of planets) {
    if (colonised && owner !== null) colonies.set(owner, (colonies.get(owner) ?? 0) + 1);
  }
  return colonies;
}

/** Why a system of `owner` can't go to `to`, or null; `colonies` is undefined until it is read. */
export function markRefusal(
  owner: number | null,
  to: Recipient,
  colonies: Colonies | undefined,
): MarkRefusal | null {
  if (to !== "unowned") return owner === to ? "owned" : null;
  if (owner === null) return "unowned";
  return (colonies?.get(owner) ?? 0) > 0 ? "colony" : null;
}

/**
 * `marks` once a stroke for `to` has reached `ids`, and what the stroke does. The first system
 * that isn't refused decides that where `action` is still null.
 */
export function sweptMarks(
  marks: Marks,
  action: MarkAction | null,
  ids: readonly number[],
  to: Recipient,
  refused: (id: number) => boolean,
): { marks: Marks; action: MarkAction | null } {
  const next = new Map(marks);
  let does = action;
  let changed = false;
  for (const id of ids) {
    if (refused(id)) continue;
    const marked = next.get(id) === to;
    does ??= marked ? "clear" : "mark";
    if (marked !== (does === "clear")) continue;
    if (marked) next.delete(id);
    else next.set(id, to);
    changed = true;
  }
  return { marks: changed ? next : marks, action: does };
}

/**
 * `marks` as an edit left them: each system under the id it has now, without the ones the edit
 * removed and the ones `refused` now; the same map when nothing changed.
 */
export function followedMarks(
  marks: Marks,
  pairs: Renumbering,
  refused: (id: number, to: Recipient) => boolean,
): Marks {
  const next = new Map<number, Recipient>();
  let changed = false;
  for (const [id, to] of marks) {
    const now = renumberedId(pairs, id);
    if (now === null || refused(now, to)) {
      changed = true;
      continue;
    }
    if (now !== id) changed = true;
    next.set(now, to);
  }
  return changed ? next : marks;
}

/** How many marked systems go from one owner, null for none, to one recipient. */
export interface MarkCount {
  from: number | null;
  to: Recipient;
  n: number;
}

/** The marks counted by where they come from and go to, in the order each pair was first marked. */
export function markCounts(marks: Marks, systems: Owners): MarkCount[] {
  const counts = new Map<string, MarkCount>();
  for (const [id, to] of marks) {
    const from = systems.get(id)?.owner ?? null;
    const key = `${from}>${to}`;
    const count = counts.get(key);
    if (count) count.n++;
    else counts.set(key, { from, to, n: 1 });
  }
  return [...counts.values()];
}

/**
 * The empires `marks` leave with no colony at all, by country id. A system takes its owner's
 * colonies to the empire it goes to, so what an empire gains counts for it. A system made unowned
 * takes none, since one with a colony can't be.
 */
export function emptiedEmpires(
  marks: Marks,
  systems: Owners,
  countries: ReadonlyMap<number, Pick<CountryNode, "colony_count">>,
  colonies: (system: number) => Colonies | undefined,
): number[] {
  const lost = new Map<number, number>();
  const change = new Map<number, number>();
  const add = (to: Map<number, number>, id: number, n: number) => to.set(id, (to.get(id) ?? 0) + n);
  for (const [id, to] of marks) {
    const owner = systems.get(id)?.owner ?? null;
    if (owner === null || to === "unowned") continue;
    const moved = colonies(id)?.get(owner) ?? 0;
    if (moved === 0) continue;
    add(lost, owner, moved);
    add(change, owner, -moved);
    add(change, to, moved);
  }
  return [...lost.keys()].filter((id) => {
    const before = countries.get(id)?.colony_count;
    return before !== undefined && before + (change.get(id) ?? 0) <= 0;
  });
}

/**
 * The one edit that settles `marks`, null for none; `nameOf` names an empire. Systems with one
 * recipient go together, because the core writes neighbours in a batch at once unless an empire
 * both gives and gets.
 */
export function marksOp(marks: Marks, nameOf: (country: number) => string): Op | null {
  const recipients = [...new Set(marks.values())];
  const ops = recipients.flatMap((to) =>
    [...marks]
      .filter(([, marked]) => marked === to)
      .map(([system]): Op => ({
        type: "SetSystemOwner",
        system,
        country: to === "unowned" ? null : to,
      })),
  );
  if (ops.length <= 1) return ops[0] ?? null;
  const systems = msg("counts.system", { n: ops.length });
  const [first, ...others] = recipients;
  const description =
    others.length > 0
      ? msg("ops.changed_owners", { systems })
      : first === "unowned"
        ? msg("ops.made_unowned", { systems })
        : msg("ops.gave_systems", { systems, to: nameOf(first) });
  return { type: "Batch", description, ops };
}

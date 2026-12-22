/** Leaders coming and going: the rows of the picker that hires or adds one, and dismissing one. */
import type { LeaderClassView } from "../generated/LeaderClassView";
import type { LeaderTraitView } from "../generated/LeaderTraitView";
import type { LeaderView } from "../generated/LeaderView";
import type { Op } from "../generated/Op";
import {
  byLabel,
  messageChip,
  searchText,
  type ChipItem,
  type PickerSection,
  type PickRow,
} from "./details/picker";
import { t, type MessageKey } from "./i18n";
import { classWords, ENVOY, leaderRole, leaderStanding, type LeaderData } from "./leaders";
import { traitWords } from "./leaderTraits";
import { leaderName } from "./names";

export const DISMISS_LEADER: MessageKey = "entity.leader.dismiss";

export function hireLeaderOp(leader: number): Op {
  return { type: "RecruitLeader", leader };
}

export function dismissLeaderOp(leader: number): Op {
  return { type: "RemoveLeader", leader };
}

export function moveLeaderOp(leader: number, country: number): Op {
  return { type: "SetLeaderEmpire", leader, country };
}

/** The confirm for dismissing `leader` of the empire named `empire`, with the post they leave. */
export function dismissQuestion(leader: LeaderView, empire: string, data: LeaderData): string {
  const name = leaderName(leader);
  if (leader.ruler) return t("entity.leader.dismiss_ruler_question", { name, empire });
  const posted = leader.heir || leader.council_seat !== null || leader.posting !== null;
  return posted
    ? t("entity.leader.dismiss_posted_question", { name, empire, role: leaderRole(leader, data) })
    : t("entity.leader.dismiss_question", { name, empire });
}

/** What the picker offers: a candidate to hire, or a class to add a new leader of. */
export type LeaderPick =
  { kind: "candidate"; leader: LeaderView } | { kind: "new"; view: LeaderClassView };

export type LeaderPickRow = PickRow & {
  pick: LeaderPick;
  /** The class's key, which the chips narrow by. */
  class: string;
  /** What stands under its name: a candidate's class, level, age and traits. */
  line: string;
};

/** The heading each kind of pick stands under, in their order. */
const GROUPS: Readonly<Record<LeaderPick["kind"], MessageKey>> = {
  new: "entity.leader_picker.new_leader",
  candidate: "entity.leader_picker.candidates",
};

/** A new leader of each class but envoys, by name, then the `candidates` in the order given. */
export function leaderPickRows(
  candidates: readonly LeaderView[],
  classes: ReadonlyMap<string, LeaderClassView>,
  traits: ReadonlyMap<string, LeaderTraitView>,
): LeaderPickRow[] {
  const hires = candidates.map((leader): LeaderPickRow => {
    const label = leaderName(leader);
    const names = leader.traits.map((key) => traits.get(key)?.name ?? traitWords(key));
    const line = [classWords(leader.class, classes), leaderStanding(leader), ...names].join(" · ");
    return {
      pick: { kind: "candidate", leader },
      class: leader.class,
      label,
      usual: true,
      line,
      search: searchText([label, line]),
    };
  });
  const hireable = [...classes.values()].filter(({ key }) => key !== ENVOY);
  const added = hireable.map((view): LeaderPickRow => ({
    pick: { kind: "new", view },
    class: view.key,
    label: view.name,
    usual: true,
    line: "",
    search: searchText([view.name, view.key]),
  }));
  return [...byLabel(added), ...hires];
}

/** A chip for every leader, and one for each class a new leader can be of. */
export function leaderPickChips(rows: readonly LeaderPickRow[]): ChipItem<string>[] {
  const classes = rows.flatMap(({ pick }) => (pick.kind === "new" ? [pick.view] : []));
  return [
    messageChip("All", "details.picker.chip_all"),
    ...classes.map(({ key, name }) => ({ chip: key, text: name })),
  ];
}

/** The rows `chip` and `query` leave, under their headings. */
export function leaderPickSections(
  rows: readonly LeaderPickRow[],
  chip: string,
  query: string,
): PickerSection<LeaderPickRow>[] {
  const words = query.trim().toLowerCase();
  const matching = rows.filter(
    (row) => (chip === "All" || row.class === chip) && row.search.includes(words),
  );
  const kinds = Object.keys(GROUPS) as LeaderPick["kind"][];
  return kinds
    .map((kind) => ({ title: t(GROUPS[kind]), rows: matching.filter((r) => r.pick.kind === kind) }))
    .filter((section) => section.rows.length > 0);
}

/** Leaders coming and going: the rows of the picker that hires or adds one, and dismissing one. */
import type { LeaderClassView } from "../generated/LeaderClassView";
import type { LeaderTraitView } from "../generated/LeaderTraitView";
import type { LeaderView } from "../generated/LeaderView";
import type { NewParagon } from "../generated/NewParagon";
import type { Op } from "../generated/Op";
import type { ParagonChoice } from "../generated/ParagonChoice";
import type { ParagonRefusal } from "../generated/ParagonRefusal";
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

/** A paragon in the picker, and what their row does. */
export interface ParagonPick {
  kind: "paragon";
  choice: ParagonChoice;
  act:
    | { kind: "add"; paragon: NewParagon }
    /** Another empire has them as `leader`, who moves. */
    | { kind: "move"; leader: LeaderView }
    /** The empire has them already. */
    | { kind: "here" }
    /** No empire has them, and they can't be added. */
    | { kind: "refused" };
  /** Where they are, why they can't be added and what an add leaves out, a sentence each. */
  notes: string[];
}

/** What the picker offers: a candidate to hire, a class to add a new leader of, or a paragon. */
export type LeaderPick =
  { kind: "candidate"; leader: LeaderView } | { kind: "new"; view: LeaderClassView } | ParagonPick;

export type LeaderPickRow = PickRow & {
  pick: LeaderPick;
  /** The class's key, which the chips narrow by. */
  class: string;
  /** What stands under its name: a candidate's or a paragon's class, level, age and traits. */
  line: string;
};

/** The heading each kind of pick stands under, in their order. */
const GROUPS: Readonly<Record<LeaderPick["kind"], MessageKey>> = {
  new: "entity.leader_picker.new_leader",
  candidate: "entity.leader_picker.candidates",
  paragon: "entity.leader_picker.paragons",
};

type LeaderClasses = ReadonlyMap<string, LeaderClassView>;
type LeaderTraits = ReadonlyMap<string, LeaderTraitView>;

/** A leader's class, level, age and traits, as the line under their name. */
function leaderLine(
  leader: Pick<LeaderView, "class" | "level" | "age"> & { traits?: readonly string[] },
  classes: LeaderClasses,
  traits: LeaderTraits,
  standing = leaderStanding(leader),
): string {
  const names = (leader.traits ?? []).map((key) => traits.get(key)?.name ?? traitWords(key));
  return [classWords(leader.class, classes), standing, ...names].join(" · ");
}

/** Why a paragon can't be added. */
const REFUSALS: Readonly<Record<ParagonRefusal, MessageKey>> = {
  changes_form: "entity.leader_picker.refused_changes_form",
  ship: "entity.leader_picker.refused_ship",
  story: "entity.leader_picker.refused_story",
  state: "entity.leader_picker.refused_state",
  looks_vary: "entity.leader_picker.refused_looks_vary",
  unreadable: "entity.leader_picker.refused_unreadable",
};

/** The order paragons stand in by what their row does. */
const PARAGON_RANKS: Readonly<Record<ParagonPick["act"]["kind"], number>> = {
  add: 0,
  move: 0,
  here: 1,
  refused: 2,
};

/** What `choice`'s row does and says in empire `country`; `empireName` names any other. */
function paragonPick(
  choice: ParagonChoice,
  country: number,
  empireName: (id: number) => string,
): Pick<ParagonPick, "act" | "notes"> {
  const { state, version } = choice;
  if (state.kind === "alive") {
    return state.country === country
      ? { act: { kind: "here" }, notes: [t("entity.leader_picker.already_here")] }
      : {
          act: { kind: "move", leader: state.leader },
          notes: [t("entity.leader_picker.serves", { empire: empireName(state.country) })],
        };
  }
  const { offer } = version;
  if (offer.kind === "refused") {
    return { act: { kind: "refused" }, notes: [t(REFUSALS[offer.reason])] };
  }
  const notes: MessageKey[] = [];
  if (state.kind === "gone") notes.push("entity.leader_picker.gone");
  if (offer.minds_ethics) notes.push("entity.leader_picker.minds_ethics");
  if (offer.left_out.length > 0) notes.push("entity.leader_picker.left_out");
  return { act: { kind: "add", paragon: offer.paragon }, notes: notes.map((key) => t(key)) };
}

/** What the script or the save says of the leader `choice` is, on one line. */
function paragonLine(
  { state, version }: ParagonChoice,
  classes: LeaderClasses,
  traits: LeaderTraits,
): string {
  if (state.kind === "alive") return leaderLine(state.leader, classes, traits);
  const { offer } = version;
  if (offer.kind === "refused") return classWords(version.class, classes);
  const { paragon } = offer;
  const standing = paragon.hide_age
    ? t("entity.leaders.level", { level: String(paragon.level) })
    : leaderStanding(paragon);
  return leaderLine(paragon, classes, traits, standing);
}

/**
 * The paragons `choices` lists, as they stand to empire `country`: those it can take by name, then
 * those it has, then those that can't be added.
 */
export function paragonPickRows(
  choices: readonly ParagonChoice[],
  country: number,
  empireName: (id: number) => string,
  classes: LeaderClasses,
  traits: LeaderTraits,
): LeaderPickRow[] {
  const rows = choices.map((choice) => {
    const pick: ParagonPick = {
      kind: "paragon",
      choice,
      ...paragonPick(choice, country, empireName),
    };
    const line = paragonLine(choice, classes, traits);
    return {
      pick,
      class: choice.state.kind === "alive" ? choice.state.leader.class : choice.version.class,
      label: choice.name,
      usual: true,
      line,
      search: searchText([choice.name, line]),
    };
  });
  return byLabel(rows).sort(
    (a, b) => PARAGON_RANKS[a.pick.act.kind] - PARAGON_RANKS[b.pick.act.kind],
  );
}

/** A new leader of each class but envoys, by name, then the `candidates` in the order given. */
export function leaderPickRows(
  candidates: readonly LeaderView[],
  classes: LeaderClasses,
  traits: LeaderTraits,
): LeaderPickRow[] {
  const hires = candidates.map((leader): LeaderPickRow => {
    const label = leaderName(leader);
    const line = leaderLine(leader, classes, traits);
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

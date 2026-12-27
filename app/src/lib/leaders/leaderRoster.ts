/** Leaders coming and going: the rows of the picker that hires or adds one, and dismissing one. */
import type { EmpireKind } from "../../generated/EmpireKind";
import type { LeaderClassView } from "../../generated/LeaderClassView";
import type { LeaderTierView } from "../../generated/LeaderTierView";
import type { LeaderTraitView } from "../../generated/LeaderTraitView";
import type { LeaderView } from "../../generated/LeaderView";
import type { NewParagon } from "../../generated/NewParagon";
import type { Op } from "../../generated/Op";
import type { ParagonChoice } from "../../generated/ParagonChoice";
import type { ParagonRefusal } from "../../generated/ParagonRefusal";
import type { ParagonStory } from "../../generated/ParagonStory";
import {
  byLabel,
  messageChip,
  searchText,
  type ChipItem,
  type ChipMenu,
  type PickerSection,
  type PickRow,
} from "../details/picker";
import type { Asking } from "../asking";
import { t, type MessageKey } from "../i18n";
import {
  ENVOY,
  leaderRank,
  leaderRole,
  leaderStanding,
  rankedClass,
  type LeaderData,
} from "./leaders";
import { traitWords } from "./leaderTraits";
import { leaderName } from "../names";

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

export function addGrayOp(country: number): Op {
  return { type: "AddGray", country };
}

/** The question before dismissing `leader` of the empire named `empire`, with the post they leave. */
export function dismissQuestion(leader: LeaderView, empire: string, data: LeaderData): Asking {
  const name = leaderName(leader);
  if (leader.ruler) {
    return {
      title: t("entity.leader.ask_ruler", { name, empire }),
      text: [t("entity.leader.goes_ruler")],
    };
  }
  const posted = leader.heir || leader.council_seat !== null || leader.posting !== null;
  return {
    title: t("entity.leader.dismiss_question", { name, empire }),
    text: posted ? [t("entity.leader.goes_posted", { role: leaderRole(leader, data) })] : [],
  };
}

/** A paragon in the picker, and what their row does. */
export interface ParagonPick {
  kind: "paragon";
  choice: ParagonChoice;
  act:
    | { kind: "add"; paragon: NewParagon }
    /** Gray, whom the game makes once the save is played on. */
    | { kind: "gray" }
    /** Another empire has them as `leader`, who moves. */
    | { kind: "move"; leader: LeaderView }
    /** The empire has them already. */
    | { kind: "here" }
    /** They can't be added, or the save has Gray already. */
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
  /** A candidate's or a paragon's rank above a new leader's; `null` for none. */
  rank: LeaderTierView | null;
  /** What stands under its name: a candidate's or a paragon's class, after any rank. */
  role: string;
  /** Their level and age, where the row knows them. */
  standing: string;
  /** The keys of the traits a candidate or a paragon has. */
  traits: readonly string[];
  /** The kind of empire they would join, `null` where it can't be told. */
  empire: EmpireKind | null;
};

/** The heading each kind of pick stands under, in their order. */
const GROUPS: Readonly<Record<LeaderPick["kind"], MessageKey>> = {
  new: "entity.leader_picker.new_leader",
  candidate: "entity.leader_picker.candidates",
  paragon: "entity.leader_picker.paragons",
};

/** What the rows read of the game's classes and ranks. */
type LeaderKinds = Pick<LeaderData, "classes" | "tiers">;
type LeaderTraits = ReadonlyMap<string, LeaderTraitView>;

/** What a row says of a leader. */
type LeaderWords = Pick<LeaderPickRow, "rank" | "role" | "standing" | "traits">;

function leaderWords(
  leader: Pick<LeaderView, "class" | "tier"> & { traits?: readonly string[] },
  kinds: LeaderKinds,
  standing: string,
): LeaderWords {
  return {
    rank: leaderRank(leader, kinds),
    role: rankedClass(leader, kinds),
    standing,
    traits: leader.traits ?? [],
  };
}

/** What a search finds the row of `label` by: also its rank's names, and that it is a paragon's. */
function rowSearch(label: string, words: LeaderWords, traits: LeaderTraits, paragon = false) {
  const { rank, role, standing } = words;
  return searchText([
    label,
    role,
    standing,
    ...(rank === null ? [] : [rank.name]),
    ...(paragon ? [t("entity.leader_picker.paragons")] : []),
    ...traitNames(words.traits, traits),
  ]);
}

/** The names of a row's traits, which it shows as icons and the search matches. */
function traitNames(keys: readonly string[], traits: LeaderTraits): string[] {
  return keys.map((key) => traits.get(key)?.name ?? traitWords(key));
}

/** Why a paragon can't be added. */
const REFUSALS: Readonly<Record<ParagonRefusal, MessageKey>> = {
  changes_form: "entity.leader_picker.refused_changes_form",
  ship: "entity.leader_picker.refused_ship",
  state: "entity.leader_picker.refused_state",
  looks_vary: "entity.leader_picker.refused_looks_vary",
  unreadable: "entity.leader_picker.refused_unreadable",
};

/** What a paragon's row says of the story hiring them starts. */
const STORIES: Readonly<Record<ParagonStory, readonly MessageKey[]>> = {
  none: [],
  not_started: ["entity.leader_picker.story"],
  sero: ["entity.leader_picker.story_sero"],
  seralune: ["entity.leader_picker.story_seralune", "entity.leader_picker.story_seralune_stays"],
};

/** The order paragons stand in by what their row does. */
const PARAGON_RANKS: Readonly<Record<ParagonPick["act"]["kind"], number>> = {
  add: 0,
  gray: 0,
  move: 0,
  here: 1,
  refused: 2,
};

/** What the paragons' rows are told of the open save. */
export interface ParagonPlace {
  /** The empire they would join. */
  country: number;
  /** The kind of it, `null` where it can't be told. */
  empire: EmpireKind | null;
  empireName: (id: number) => string;
  /** The empires players run. */
  players: readonly number[];
  /** Whether the galaxy has an L-Cluster. What waits there stays hidden until the player asks. */
  lCluster: boolean;
}

type ParagonAct = Pick<ParagonPick, "act" | "notes">;

const refused = (...notes: string[]): ParagonAct => ({ act: { kind: "refused" }, notes });

/** What Gray's row does and says in a save that has no Gray. */
function grayPick({ country, players, lCluster }: ParagonPlace): ParagonAct {
  if (!players.includes(country)) return refused(t("entity.leader_picker.gray_player_only"));
  const notes: MessageKey[] = [
    "entity.leader_picker.gray_arrives",
    "entity.leader_picker.gray_form",
  ];
  if (lCluster) notes.push("entity.leader_picker.gray_second");
  return { act: { kind: "gray" }, notes: notes.map((key) => t(key)) };
}

/** What `choice`'s row does and says in the empire of `place`. */
function paragonPick({ state, version }: ParagonChoice, place: ParagonPlace): ParagonAct {
  const { country, empireName } = place;
  switch (state.kind) {
    case "alive":
      return state.country === country
        ? { act: { kind: "here" }, notes: [t("entity.leader_picker.already_here")] }
        : {
            act: { kind: "move", leader: state.leader },
            notes: [
              t("entity.leader_picker.serves", { empire: empireName(state.country) }),
              ...(state.leaves_story ? [t("entity.leader_picker.story")] : []),
            ],
          };
    case "joined":
      if (state.country === null) return refused(t("entity.leader_picker.gray_present"));
      return refused(
        state.country === country
          ? t("entity.leader_picker.already_here")
          : t("entity.leader_picker.serves", { empire: empireName(state.country) }),
      );
    case "on_the_way":
      return state.country === country
        ? refused(t("entity.leader_picker.gray_on_the_way"), t("entity.leader_picker.gray_form"))
        : refused(
            t("entity.leader_picker.gray_on_the_way_to", { empire: empireName(state.country) }),
          );
    case "gone":
    case "absent":
      break;
  }
  const { offer } = version;
  switch (offer.kind) {
    case "refused":
      return refused(t(REFUSALS[offer.reason]));
    case "gray":
      return grayPick(place);
    case "add": {
      const notes: MessageKey[] = [];
      if (state.kind === "gone") notes.push("entity.leader_picker.gone");
      notes.push(...STORIES[offer.story]);
      if (offer.minds_ethics) notes.push("entity.leader_picker.minds_ethics");
      if (offer.rolls_traits) notes.push("entity.leader_picker.rolls_traits");
      if (offer.does_more) notes.push("entity.leader_picker.left_out");
      return { act: { kind: "add", paragon: offer.paragon }, notes: notes.map((key) => t(key)) };
    }
  }
}

/** What the script or the save says of the leader `choice` is. */
function paragonWords({ state, version }: ParagonChoice, kinds: LeaderKinds): LeaderWords {
  if (state.kind === "alive") {
    return leaderWords(state.leader, kinds, leaderStanding(state.leader));
  }
  const { offer } = version;
  if (offer.kind !== "add") return leaderWords(version, kinds, "");
  const { paragon } = offer;
  const standing = paragon.hide_age
    ? t("entity.leaders.level", { level: String(paragon.level) })
    : leaderStanding(paragon);
  return leaderWords(paragon, kinds, standing);
}

/**
 * The paragons `choices` lists, as they stand to the empire of `place`: those it can take by name, then
 * those it has, then those that can't be added.
 */
export function paragonPickRows(
  choices: readonly ParagonChoice[],
  place: ParagonPlace,
  kinds: LeaderKinds,
  traits: LeaderTraits,
): LeaderPickRow[] {
  const rows = choices.map((choice) => {
    const pick: ParagonPick = { kind: "paragon", choice, ...paragonPick(choice, place) };
    const words = paragonWords(choice, kinds);
    return {
      pick,
      class: choice.state.kind === "alive" ? choice.state.leader.class : choice.version.class,
      label: choice.name,
      usual: true,
      empire: place.empire,
      ...words,
      search: rowSearch(choice.name, words, traits, true),
    };
  });
  return byLabel(rows).sort(
    (a, b) => PARAGON_RANKS[a.pick.act.kind] - PARAGON_RANKS[b.pick.act.kind],
  );
}

/** A new leader of each class but envoys, by name, then the `candidates` in the order given. */
export function leaderPickRows(
  candidates: readonly LeaderView[],
  empire: EmpireKind | null,
  kinds: LeaderKinds,
  traits: LeaderTraits,
): LeaderPickRow[] {
  const hires = candidates.map((leader): LeaderPickRow => {
    const label = leaderName(leader);
    const words = leaderWords(leader, kinds, leaderStanding(leader));
    return {
      pick: { kind: "candidate", leader },
      class: leader.class,
      label,
      usual: true,
      empire,
      ...words,
      search: rowSearch(label, words, traits),
    };
  });
  const hireable = [...kinds.classes.values()].filter(({ key }) => key !== ENVOY);
  const added = hireable.map((view): LeaderPickRow => ({
    pick: { kind: "new", view },
    class: view.key,
    label: view.name,
    usual: true,
    rank: null,
    role: "",
    standing: "",
    traits: [],
    empire,
    search: searchText([view.name, view.key]),
  }));
  return [...byLabel(added), ...hires];
}

/** The chip that leaves the paragons and anyone of their ranks, which no leader class is called. */
const PARAGON_CHIP = "Paragons";
const PARAGONS: ChipMenu<string> = {
  label: "entity.leader_picker.paragons",
  any: messageChip("All", "details.picker.chip_all"),
};

/** The chip of one rank, by its key. */
const rankChip = (key: string) => `rank:${key}`;

const isParagon = ({ pick, rank }: LeaderPickRow) => pick.kind === "paragon" || rank !== null;

/**
 * A chip for every leader and one for each class a new leader can be of, then, where there are any
 * paragons, one for them all and one for each rank among them, the highest first.
 */
export function leaderPickChips(rows: readonly LeaderPickRow[]): ChipItem<string>[] {
  const classes = rows.flatMap(({ pick }) => (pick.kind === "new" ? [pick.view] : []));
  const ranks = new Map(rows.flatMap(({ rank }) => (rank === null ? [] : [[rank.key, rank]])));
  return [
    messageChip("All", "details.picker.chip_all"),
    ...classes.map(({ key, name }) => ({ chip: key, text: name })),
    ...(rows.some(isParagon)
      ? [messageChip(PARAGON_CHIP, "entity.leader_picker.all_paragons", PARAGONS)]
      : []),
    ...[...ranks.values()]
      .sort((a, b) => b.tier - a.tier)
      .map(({ key, rank }) => ({ chip: rankChip(key), text: rank, menu: PARAGONS })),
  ];
}

function inChip(row: LeaderPickRow, chip: string): boolean {
  if (chip === "All") return true;
  if (chip === PARAGON_CHIP) return isParagon(row);
  return row.class === chip || (row.rank !== null && chip === rankChip(row.rank.key));
}

/** The rows `chip` and `query` leave, under their headings. */
export function leaderPickSections(
  rows: readonly LeaderPickRow[],
  chip: string,
  query: string,
): PickerSection<LeaderPickRow>[] {
  const words = query.trim().toLowerCase();
  const matching = rows.filter((row) => inChip(row, chip) && row.search.includes(words));
  const kinds = Object.keys(GROUPS) as LeaderPick["kind"][];
  return kinds
    .map((kind) => ({ title: t(GROUPS[kind]), rows: matching.filter((r) => r.pick.kind === kind) }))
    .filter((section) => section.rows.length > 0);
}

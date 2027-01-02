import type { LeaderTraitView } from "../../../../generated/LeaderTraitView";
import type { LeaderView } from "../../../../generated/LeaderView";
import { t } from "../../../../lib/i18n";
import { valueOf } from "../../../../lib/read";
import {
  leaderPickChips,
  leaderPickRows,
  leaderPickSections,
  paragonPickRows,
  type LeaderPick,
  type LeaderPickRow,
  type ParagonPick,
} from "../../../../lib/leaders/leaderRoster";
import { countryNameIn, useCountryName } from "../../../../store/browserRows";
import { useGalaxyStore } from "../../../../store/galaxyStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useT, useTextMemo } from "../../../../store/app/languageStore";
import {
  useLeaderPickerStore,
  type LeaderTarget,
} from "../../../../store/leaders/leaderPickerStore";
import { Dotted } from "../../parts";
import { LeaderPickArt } from "./LeaderPickArt";
import { RankMark, RankWords } from "./LeaderRank";
import type { PickerButton, PickerItem, PickerPart } from "../picker/PickerMenu";
import type { PickerKind } from "../picker/EntityPicker";
import { traitCard } from "./traitCard";
import { TraitIcon } from "./TraitIcon";
import { useEmpireKind } from "../useEntity";

/** What a row's button says, and says of the leader it is for. */
const ADD = ["entity.picker.add", "entity.picker.add_named"] as const;
const HIRE = ["entity.leader_picker.hire", "entity.leader_picker.hire_named"] as const;
const MOVE = ["entity.leader_picker.move_here", "entity.leader_picker.move_named"] as const;

const NO_PLAYERS: readonly number[] = [];

/** The button for `pick`; `null` for a paragon the empire has or can't take. */
function buttonWords(pick: LeaderPick) {
  if (pick.kind === "candidate") return HIRE;
  if (pick.kind === "new") return ADD;
  switch (pick.act.kind) {
    case "add":
    case "gray":
      return ADD;
    case "move":
      return MOVE;
    case "here":
    case "refused":
      return null;
  }
}

function rowKey(pick: LeaderPick): string {
  switch (pick.kind) {
    case "candidate":
      return String(pick.leader.id);
    case "new":
      return pick.view.key;
    case "paragon":
      return `${pick.choice.key}|${pick.choice.version.class}`;
  }
}

/** What a paragon's card adds: their notes and their biography. */
function paragonCard({ choice, notes }: ParagonPick) {
  return {
    note: notes.length === 0 ? undefined : notes.join("\n"),
    description: choice.version.description ?? undefined,
  };
}

/** The views of a row's traits, those the game data defines. */
function traitViews(row: LeaderPickRow): LeaderTraitView[] {
  const views = useGameDataStore.getState().leaderTraits;
  return row.traits.flatMap((key) => views.get(key) ?? []);
}

/** The icons of a row's traits, each with a card of its own. */
function traitParts(row: LeaderPickRow): PickerPart[] {
  return traitViews(row)
    .filter(({ icon }) => icon !== null)
    .map((view) => ({
      key: view.key,
      art: <TraitIcon view={view} lazy />,
      card: traitCard(view, row.class, row.empire),
    }));
}

function leaderItem(row: LeaderPickRow): PickerItem {
  const { pick, label, rank, role, standing } = row;
  const words = buttonWords(pick);
  const buttons: PickerButton[] = [];
  if (words !== null) {
    const title = t(words[1], { name: label });
    buttons.push({ text: t(words[0]), label: title, title });
  }
  const paragon = pick.kind === "paragon" ? pick : null;
  const traits = traitViews(row).map(({ name }) => name);
  const who = [role !== "" && <RankWords rank={rank}>{role}</RankWords>, standing].filter(Boolean);
  const facts = [...who, paragon?.choice.source].filter(Boolean);
  return {
    ...(paragon !== null && paragonCard(paragon)),
    key: rowKey(pick),
    label,
    category: facts.length === 0 ? undefined : <Dotted parts={facts} />,
    effects: [],
    sections: traits.length === 0 ? [] : [{ heading: t("entity.leader.traits"), lines: traits }],
    parts: traitParts(row),
    line: (
      <span className="muted dp-line">
        <Dotted parts={who} />
      </span>
    ),
    notes: paragon?.notes,
    mark: rank !== null && <RankMark rank={rank} />,
    art: <LeaderPickArt pick={pick} />,
    off: paragon?.act.kind === "refused",
    buttons,
  };
}

/** The line saying the empire has no candidates, once a read finds none. */
function useNoCandidates() {
  const t = useT();
  const none = useLeaderPickerStore(
    ({ choices }) => choices.kind === "ready" && choices.value.length === 0,
  );
  return none && <div className="muted">{t("entity.leader_picker.no_candidates")}</div>;
}

const useLeaderChips = (rows: readonly LeaderPickRow[]) =>
  useTextMemo(() => leaderPickChips(rows), [rows]);

/**
 * The Add leader picker: a new leader of each class, the empire's candidates to hire, then the
 * paragons to add or move here.
 */
export const LEADER_PICKER: PickerKind<LeaderPickRow, string, LeaderView, LeaderTarget> = {
  store: useLeaderPickerStore,
  window: "stay",
  useTitle({ country }) {
    const t = useT();
    const empire = useCountryName(country) ?? `#${country}`;
    return t("entity.leader_picker.title", { name: empire });
  },
  words: {
    name: "entity.leader_picker.name",
    searchName: "entity.leader_picker.search_name",
    placeholder: "entity.leader_picker.placeholder",
    chipsName: "entity.leader_picker.chips_name",
    reading: "entity.leader_picker.reading",
    noneMatch: "entity.leaders.none_match",
    opener: {
      label: "entity.leader_picker.opener_label",
      title: "entity.leader_picker.opener_title",
      needsGameData: "entity.leader_picker.opener_needs_game_data",
    },
  },
  chips: useLeaderChips,
  idPrefix: (target) => `leader-pick-${target.key}`,
  useRows(choices, { country }) {
    const empire = useEmpireKind(country);
    const unread = useLeaderPickerStore((s) => s.choices.kind === "failed");
    const paragons = useLeaderPickerStore((s) => s.paragons);
    const countries = useGalaxyStore((s) => s.countries);
    const players = useGalaxyStore((s) => s.galaxy?.player_countries ?? NO_PLAYERS);
    const lCluster = useGalaxyStore((s) => s.lgate != null);
    const classes = useGameDataStore((s) => s.leaderClasses);
    const tiers = useGameDataStore((s) => s.leaderTiers);
    const traits = useGameDataStore((s) => s.leaderTraits);
    const names = useGameDataStore((s) => s.names);
    return useTextMemo(
      () => {
        if (choices === null && !unread) return null;
        const empireName = (id: number) => countryNameIn(countries, id);
        const kinds = { classes, tiers };
        const place = { country, empire, empireName, players, lCluster };
        return [
          ...leaderPickRows(choices ?? [], empire, kinds, traits),
          ...paragonPickRows(valueOf(paragons) ?? [], place, kinds, traits),
        ];
      },
      // eslint-disable-next-line react-hooks/exhaustive-deps -- a candidate's name lands in `names`
      [
        choices,
        unread,
        paragons,
        country,
        empire,
        countries,
        players,
        lCluster,
        classes,
        tiers,
        traits,
        names,
      ],
    );
  },
  sections: leaderPickSections,
  item: leaderItem,
  onAdd: (row) => void useLeaderPickerStore.getState().add(row),
  useControls: useNoCandidates,
  useMore: () => [
    {
      read: useLeaderPickerStore((s) => s.paragons),
      waiting: "entity.leader_picker.reading_paragons",
      retry: useLeaderPickerStore((s) => s.readParagons),
    },
  ],
};

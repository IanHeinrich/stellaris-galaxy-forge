import type { LeaderView } from "../../../generated/LeaderView";
import { t } from "../../../lib/i18n";
import {
  leaderPickChips,
  leaderPickRows,
  leaderPickSections,
  type LeaderPickRow,
} from "../../../lib/leaderRoster";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useT, useTextMemo } from "../../../store/languageStore";
import { useLeaderPickerStore, type LeaderTarget } from "../../../store/leaderPickerStore";
import { LeaderPickArt } from "./LeaderPickArt";
import type { PickerItem } from "./PickerMenu";
import type { PickerKind } from "./PlanetPicker";

function leaderItem(row: LeaderPickRow): PickerItem {
  const { pick, label } = row;
  const candidate = pick.kind === "candidate";
  const add = t(candidate ? "entity.leader_picker.hire_named" : "entity.picker.add_named", {
    name: label,
  });
  return {
    key: candidate ? String(pick.leader.id) : pick.view.key,
    label,
    effects: row.line === "" ? [] : [row.line],
    line: <span className="muted dp-line">{row.line}</span>,
    artClass: "pl-mod-icon",
    art: <LeaderPickArt pick={pick} />,
    buttons: [
      {
        text: t(candidate ? "entity.leader_picker.hire" : "entity.picker.add"),
        label: add,
        title: add,
        sends: candidate ? "RecruitLeader" : "AddLeader",
      },
    ],
  };
}

/** The line saying the empire has no candidates, once a read finds none. */
function useNoCandidates() {
  const t = useT();
  const none = useLeaderPickerStore(
    ({ choices }) => choices !== null && choices.failed !== true && choices.list.length === 0,
  );
  return none && <div className="muted">{t("entity.leader_picker.no_candidates")}</div>;
}

/** The Add leader picker: a new leader of each class, then the empire's candidates to hire. */
export const LEADER_PICKER: PickerKind<LeaderPickRow, string, LeaderView, undefined, LeaderTarget> =
  {
    store: useLeaderPickerStore,
    sends: { opens: ["AddLeader", "RecruitLeader"] },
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
    chips: leaderPickChips,
    idPrefix: (target) => `leader-pick-${target.key}`,
    useIsOpen: (target) => useLeaderPickerStore((s) => s.target?.key === target.key),
    open: (target) => useLeaderPickerStore.getState().open(target),
    useRows(choices) {
      const classes = useGameDataStore((s) => s.leaderClasses);
      const traits = useGameDataStore((s) => s.leaderTraits);
      const names = useGameDataStore((s) => s.names);
      return useTextMemo(
        () => (choices === null ? null : leaderPickRows(choices.list, classes, traits)),
        // eslint-disable-next-line react-hooks/exhaustive-deps -- a candidate's name lands in `names`
        [choices, classes, traits, names],
      );
    },
    sections: leaderPickSections,
    item: leaderItem,
    onAdd: (row) => void useLeaderPickerStore.getState().add(row),
    useControls: useNoCandidates,
  };

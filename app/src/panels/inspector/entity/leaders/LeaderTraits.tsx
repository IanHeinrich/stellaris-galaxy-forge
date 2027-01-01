import { useMemo } from "react";
import type { LeaderView as LeaderData } from "../../../../generated/LeaderView";
import { removeLeaderTraitOp } from "../../../../lib/leaders/leaderTraits";
import { applyOp } from "../../../../store/editor/editorEdits";
import { useCanEdit } from "../../../../store/fileSessionStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useT } from "../../../../store/app/languageStore";
import type { TraitTarget } from "../../../../store/leaders/traitPickerStore";
import { BlockTitle } from "../../parts";
import { EntityPicker } from "../picker/EntityPicker";
import { TRAIT_PICKER } from "./TraitPicker";
import { traitCard } from "./traitCard";
import { TraitList } from "./TraitList";
import { useEmpireKind } from "../useEntity";

/** A leader's traits; where the save takes trait edits, each with its remove button, and Add trait. */
export function LeaderTraits({ leader, country }: { leader: LeaderData; country: number }) {
  const t = useT();
  const editable = useCanEdit("leader_traits");
  const empire = useEmpireKind(country);
  const views = useGameDataStore((s) => s.leaderTraits);
  const target = useMemo(
    (): TraitTarget => ({ key: `traits:${leader.id}`, leader, country }),
    [leader, country],
  );
  const { id, traits } = leader;
  return (
    <>
      <BlockTitle>{t("entity.leader.traits")}</BlockTitle>
      <TraitList
        traits={traits}
        rowOf={(trait) => {
          const view = views.get(trait);
          return {
            known:
              view === undefined ? null : { view, card: traitCard(view, leader.class, empire) },
            onRemove: editable ? () => applyOp(removeLeaderTraitOp(id, trait)) : null,
          };
        }}
      />
      {editable && <EntityPicker kind={TRAIT_PICKER} target={target} />}
    </>
  );
}

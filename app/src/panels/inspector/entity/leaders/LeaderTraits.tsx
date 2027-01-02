import { useMemo } from "react";
import type { LeaderView as LeaderData } from "../../../../generated/LeaderView";
import { removeLeaderTraitOp } from "../../../../lib/leaders/leaderTraits";
import { traitTotals } from "../../../../lib/leaders/traitTotals";
import { applyOp } from "../../../../store/editor/editorEdits";
import { useCanEdit } from "../../../../store/fileSessionStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useT } from "../../../../store/app/languageStore";
import type { TraitTarget } from "../../../../store/leaders/traitPickerStore";
import type { CardItem } from "../../HoverCard";
import { BlockTitle } from "../../parts";
import { EntityPicker } from "../picker/EntityPicker";
import { TRAIT_PICKER } from "./TraitPicker";
import { traitCard } from "./traitCard";
import { TraitEffects } from "./TraitEffects";
import { TraitList } from "./TraitList";
import { useEmpireKind } from "../useEntity";

/** What a trait does for the leader, or why nothing is listed. */
function TraitDoes({ card: { sections = [], note } }: { card: CardItem }) {
  if (sections.length > 0) return <TraitEffects groups={sections} />;
  return note === undefined ? null : <span className="trait-where">{note}</span>;
}

/**
 * A leader's traits, what each does and what they add up to, with their veteran class apart as in
 * the game. Where the save takes trait edits, each has its remove button and Add trait is below.
 */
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
  const cards = new Map(
    traits.flatMap((trait) => {
      const view = views.get(trait);
      return view === undefined
        ? []
        : [[trait, { view, card: traitCard(view, leader.class, empire) }] as const];
    }),
  );
  const totals = traitTotals(traits.map((trait) => cards.get(trait)?.card.sections ?? []));
  const isClass = (trait: string) => views.get(trait)?.kind === "subclass";
  const classes = traits.filter(isClass);
  const others = traits.filter((trait) => !isClass(trait));
  const rowOf = (trait: string) => {
    const known = cards.get(trait) ?? null;
    return {
      known,
      does: known && <TraitDoes card={known.card} />,
      onRemove: editable ? () => applyOp(removeLeaderTraitOp(id, trait)) : null,
    };
  };
  return (
    <>
      {totals.length > 0 && (
        <section className="trait-totals">
          <BlockTitle>{t("entity.leader.trait_totals")}</BlockTitle>
          <TraitEffects groups={totals} />
        </section>
      )}
      {classes.length > 0 && (
        <div className="trait-class">
          <BlockTitle>{t("entity.leader.trait.subclass")}</BlockTitle>
          <div className="trait-cards">
            <TraitList traits={classes} rowOf={rowOf} />
          </div>
        </div>
      )}
      <BlockTitle>{t("entity.leader.traits")}</BlockTitle>
      <div className="trait-cards">
        <TraitList traits={others} rowOf={rowOf} />
      </div>
      {editable && <EntityPicker kind={TRAIT_PICKER} target={target} />}
    </>
  );
}

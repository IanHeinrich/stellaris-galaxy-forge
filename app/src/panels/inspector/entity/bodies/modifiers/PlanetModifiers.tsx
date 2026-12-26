import {
  bodyNoun,
  featuresTail,
  featuresWithClass,
  mergedByName,
  modifierLine,
} from "../../../../../lib/details/spawnFacts";
import { useGameDataStore } from "../../../../../store/gameDataStore";
import { useT } from "../../../../../store/app/languageStore";
import { InspectorList } from "../../../InspectorList";
import { byText } from "../../../listFilter";
import { Section } from "../../../parts";
import { MODIFIER_PICKER } from "./ModifierPicker";
import { ModifierRowView } from "./ModifierRowView";
import { EntityPicker } from "../../picker/EntityPicker";
import type { PlanetSectionProps } from "../planetSection";
import { FeaturePool, PoolLines } from "../rolls/Pools";
import { useFeatureNamer } from "../rolls/useFeatureNamer";

/**
 * The planet's modifiers; where the page offers them, each with its remove button and the picker
 * below, both through the target's adapter. A scenario body's initializer adds whether it stops
 * or clears the planet features the game rolls.
 */
export function PlanetModifiers({ read, offers }: PlanetSectionProps) {
  const t = useT();
  const editable = offers.modifiers;
  const { modifiers } = read.rows;
  const { target } = read;
  const spawn = read.summary.spawn;
  const planetClasses = useGameDataStore((s) => s.planetClasses);
  const noun = bodyNoun(read.summary, planetClasses);
  const line = spawn === undefined ? null : modifierLine(spawn.features, noun, modifiers.length);
  const named = useFeatureNamer();
  const pool = spawn?.rolled_features;
  const picked = read.pickedClass !== undefined;
  const folded = spawn !== undefined && featuresWithClass(spawn, modifiers.length, picked);
  const rolls = pool !== undefined && pool.state !== "fixed" && !folded;
  if (modifiers.length === 0 && !editable && line === null && !rolls) return null;
  return (
    <Section id="planet.modifiers" title={t("entity.modifiers.title")} count={modifiers.length}>
      {line !== null && <div className="muted ins-hint">{line}</div>}
      <InspectorList
        id="planet.modifiers"
        items={modifiers}
        itemKey={({ row }) => row.key}
        filter={{ pick: byText(({ row }) => [row.view?.name ?? row.key]) }}
        row={({ row, ref }) => (
          <ModifierRowView
            row={row}
            onRemove={editable ? () => void target.edits.removeModifier(ref) : null}
          />
        )}
      />
      <PoolLines
        pool={pool}
        stated={modifiers.length}
        noun={noun}
        tail={(picks) => featuresTail(mergedByName(picks, named).length)}
        body={(picks) => <FeaturePool picks={picks} picked={picked} />}
      />
      {editable && <EntityPicker kind={MODIFIER_PICKER} target={target} />}
    </Section>
  );
}

import { useMemo } from "react";
import type { EffectModifier } from "../../../../../generated/EffectModifier";
import { effectMark, NO_SYSTEM_MODIFIERS } from "../../../../../lib/megastructures/placedRows";
import {
  systemModifierRow,
  systemModifierTarget,
} from "../../../../../lib/details/systemModifiers";
import { useGalaxyStore } from "../../../../../store/galaxyStore";
import { useT } from "../../../../../store/app/languageStore";
import { usePlanetDataStore } from "../../../../../store/bodies/planetDataStore";
import { removeSystemModifier } from "../../../../../store/pickers/systemModifierPickerStore";
import { OriginMark } from "../../../../parts";
import { ModifierRowView } from "../../../entity/bodies/modifiers/ModifierRowView";
import { SYSTEM_MODIFIER_PICKER } from "../../../entity/bodies/modifiers/ModifierPicker";
import { EntityPicker } from "../../../entity/picker/EntityPicker";
import { usePlanetData } from "../../../entity/bodies/usePlanetData";
import { Empty, Section } from "../../../parts";

/**
 * The modifiers the scenario's own effect block adds to the system, each named from the game
 * data, in a document that edits them: each the editor wrote can be taken out, the rest are marked
 * as the file's, and the picker below adds one.
 */
export function SystemModifierSection({
  system,
  modifiers,
}: {
  system: number;
  modifiers: readonly EffectModifier[];
}) {
  const t = useT();
  const name = useGalaxyStore((s) => s.systemName(system));
  const views = usePlanetDataStore((s) => s.modifiers);
  const keys = useMemo(
    () => ({
      deposits: [],
      modifiers: modifiers.map((m) => m.modifier),
      colonyTypes: [],
      anomalies: [],
      digSites: [],
    }),
    [modifiers],
  );
  usePlanetData(keys);
  const target = useMemo(
    () => systemModifierTarget(system, name, modifiers),
    [system, name, modifiers],
  );
  return (
    <Section id="system.modifiers" title={t("system.modifiers.title")} count={modifiers.length}>
      {modifiers.length === 0 && <Empty>{t(NO_SYSTEM_MODIFIERS)}</Empty>}
      {modifiers.map((modifier, i) => {
        const mark = effectMark(modifier.editable, true);
        const row = systemModifierRow(modifier, views);
        return (
          <ModifierRowView
            key={`${modifier.modifier}-${i}`}
            row={row}
            mark={mark === null ? undefined : <OriginMark mark={mark} />}
            onRemove={
              mark === null ? () => void removeSystemModifier(system, modifier.modifier) : null
            }
          />
        );
      })}
      <EntityPicker kind={SYSTEM_MODIFIER_PICKER} target={target} />
    </Section>
  );
}

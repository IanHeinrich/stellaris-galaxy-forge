import type { CountryNode } from "../../../../generated/CountryNode";
import { AGES_NEED_GAME_DATA } from "../../../../lib/empires/preFtl";
import { readableKey, entityName } from "../../../../lib/names";
import { useCanEdit } from "../../../../store/fileSessionStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useT } from "../../../../store/app/languageStore";
import { setPreFtlAge } from "../../../../store/empires/preFtlEdits";
import { EditBlock, EditNote, EditRow, PickerField } from "../../../EditField";
import { useNamed } from "../../../useNamed";
import { FoldBlock } from "../../FoldBlock";
import { RemovalAction } from "../RemovalAction";

/** The age of `civilisations`, one or more: where they differ, a pick sets it for them all. */
function AgeField({ civilisations }: { civilisations: readonly CountryNode[] }) {
  const t = useT();
  const ages = useGameDataStore((s) => s.preFtlAges);
  const held = new Set(civilisations.flatMap((country) => country.preftl_age ?? []));
  const named = useNamed([...held, ...ages], readableKey);
  const item = (age: string) => ({ key: age, label: named(age) });
  const [shared] = held;
  return (
    <>
      <EditRow label={t("entity.pre_ftl.age")}>
        <PickerField
          label={t("entity.pre_ftl.set_age")}
          disabledReason={ages.length === 0 ? t(AGES_NEED_GAME_DATA) : undefined}
          current={held.size === 1 ? item(shared) : { key: "", label: t("entity.pre_ftl.choose") }}
          items={ages.map(item)}
          onPick={(age) =>
            void setPreFtlAge(
              civilisations.map((country) => country.id),
              age,
            )
          }
        />
      </EditRow>
      <EditNote>{t("entity.pre_ftl.buildings_note")}</EditNote>
    </>
  );
}

/** A pre-FTL civilisation's age and its removal; nothing for any other country. */
export function PreFtlBlock({ country }: { country: CountryNode }) {
  const t = useT();
  const ages = useCanEdit("pre_ftl_ages");
  const removes = useCanEdit("remove_pre_ftl");
  if (country.preftl_age === undefined || (!ages && !removes)) return null;
  return (
    <FoldBlock id="country.pre_ftl" title={t("entity.pre_ftl.title")}>
      {ages && <AgeField civilisations={[country]} />}
      {removes && (
        <RemovalAction
          target={{
            kind: "civilisation",
            system: country.capital_system,
            country: country.id,
            name: entityName("country", country),
          }}
        />
      )}
    </FoldBlock>
  );
}

/** One age for all of `civilisations`; nothing where there is none. */
export function PreFtlAgesBlock({ civilisations }: { civilisations: readonly CountryNode[] }) {
  const t = useT();
  if (civilisations.length === 0) return null;
  return (
    <EditBlock title={t("entity.pre_ftl.count", { n: civilisations.length })}>
      <AgeField civilisations={civilisations} />
    </EditBlock>
  );
}

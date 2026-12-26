import type { EmpireSpecies } from "../../../../generated/EmpireSpecies";
import { sharedNames, speciesName } from "../../../../lib/names";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useT } from "../../../../store/app/languageStore";
import { EditBlock } from "../../../EditField";
import { InspectorList, TALL_LIST_LIMIT } from "../../InspectorList";
import { byText } from "../../listFilter";
import { PageBlock } from "../PageBlock";
import { SpeciesRow } from "./SpeciesRow";

function Listed({ list }: { list: readonly EmpireSpecies[] }) {
  const t = useT();
  useGameDataStore((s) => s.names);
  const shared = sharedNames(list);
  return (
    <EditBlock title={t("entity.species.block_title", { count: String(list.length) })}>
      <div className="edit-wide">
        <InspectorList
          id="country.species"
          items={list}
          itemKey={(species) => species.id}
          limit={TALL_LIST_LIMIT}
          filter={{ pick: byText((species) => [speciesName(species)]) }}
          row={(species) => (
            <SpeciesRow
              species={species}
              shared={shared}
              line={species.founder ? t("entity.species.founder") : undefined}
            />
          )}
        />
      </div>
    </EditBlock>
  );
}

/** The species of an empire's pops, its founder species first, each a link to its page. */
export function SpeciesBlock({ country }: { country: number }) {
  const t = useT();
  return (
    <PageBlock
      kind="empireSpecies"
      ask={country}
      title={t("entity.species.heading")}
      failed={(error) => t("entity.species.list_unreadable", { error })}
    >
      {(list) => (list.length === 0 ? null : <Listed list={list} />)}
    </PageBlock>
  );
}

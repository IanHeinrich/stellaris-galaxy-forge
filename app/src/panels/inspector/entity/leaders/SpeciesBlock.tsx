import type { EmpireSpecies } from "../../../../generated/EmpireSpecies";
import { sharedNames } from "../../../../lib/names";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useT } from "../../../../store/languageStore";
import { EditBlock } from "../../../EditField";
import { FoldedRows } from "../FoldedRows";
import { SpeciesRow } from "./SpeciesRow";
import { useEmpireSpecies } from "../useEntity";

function Listed({ list }: { list: readonly EmpireSpecies[] }) {
  const t = useT();
  useGameDataStore((s) => s.names);
  const shared = sharedNames(list);
  return (
    <EditBlock title={t("entity.species.block_title", { count: String(list.length) })}>
      <div className="edit-wide">
        <FoldedRows
          list={list}
          row={(species) => (
            <SpeciesRow
              key={species.id}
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
  const list = useEmpireSpecies(country);
  if (list === undefined || list.length === 0) return null;
  return <Listed list={list} />;
}

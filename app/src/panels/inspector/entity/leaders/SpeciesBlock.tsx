import type { EmpireSpecies } from "../../../../generated/EmpireSpecies";
import { sharedNames } from "../../../../lib/names";
import { valueOf } from "../../../../lib/read";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useT } from "../../../../store/app/languageStore";
import { retryPage, usePage } from "../../../../store/pages/usePage";
import { EditBlock } from "../../../EditField";
import { ReadLine } from "../../../ReadLine";
import { FoldedRows } from "../FoldedRows";
import { SpeciesRow } from "./SpeciesRow";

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
  const t = useT();
  const read = usePage("empireSpecies", country);
  if (read.kind === "failed") {
    return (
      <ReadLine
        read={read}
        waiting=""
        failed={(error) => t("entity.species.list_unreadable", { error })}
        className="edit-note warn"
        onRetry={retryPage("empireSpecies", country)}
      />
    );
  }
  const list = valueOf(read);
  if (list === null || list.length === 0) return null;
  return <Listed list={list} />;
}

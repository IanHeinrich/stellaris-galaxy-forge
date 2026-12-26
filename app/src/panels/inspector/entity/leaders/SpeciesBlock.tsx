import { useMemo } from "react";
import type { EmpireSpecies } from "../../../../generated/EmpireSpecies";
import { speciesFamilies, type SpeciesFamily } from "../../../../lib/leaders/speciesFamilies";
import { speciesTraitName } from "../../../../lib/leaders/speciesTraits";
import { sharedNames, speciesName } from "../../../../lib/names";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useT } from "../../../../store/app/languageStore";
import { Icon } from "../../../parts";
import { FoldBlock } from "../../FoldBlock";
import { InspectorList, TALL_LIST_LIMIT } from "../../InspectorList";
import { byText } from "../../listFilter";
import { Dotted } from "../../parts";
import { usePageFold } from "../../usePageFold";
import { PageBlock } from "../PageBlock";
import { PopsRow, SpeciesRow } from "./SpeciesRow";
import { SpeciesVersions, VersionLine } from "./SpeciesVersions";

/** A family of species: the species itself where the empire has one of it, else a row that opens them. */
function FamilyRow({ family, numbered }: { family: SpeciesFamily; numbered: boolean }) {
  const t = useT();
  const { id, species, face, founder, subspecies, compared } = family;
  const fold = `country.species.${id}`;
  const [folded, toggle] = usePageFold(fold, true);
  const art = <Icon keys={face === null ? [] : [face.key]} lazy />;
  if (species.length === 1) {
    const [only] = species;
    const made = subspecies > 0;
    return (
      <SpeciesRow
        species={only}
        numbered={numbered}
        art={art}
        line={
          <VersionLine
            version={{ ...only, traits: undefined, base: false }}
            compared={compared && made}
          />
        }
      />
    );
  }
  const count = t("counts.subspecies", { n: subspecies });
  return (
    <>
      <PopsRow
        name={speciesName(family)}
        id={numbered ? id : undefined}
        art={art}
        line={<Dotted parts={founder ? [t("entity.species.founder"), count] : [count]} />}
        pops={t("counts.pop", { n: family.pops })}
        expanded={!folded}
        onOpen={toggle}
      />
      {!folded && (
        <div className="species-under">
          <SpeciesVersions id={fold} members={species} base={id} compared={compared} />
        </div>
      )}
    </>
  );
}

function Listed({ list }: { list: readonly EmpireSpecies[] }) {
  const t = useT();
  useGameDataStore((s) => s.names);
  const traits = useGameDataStore((s) => s.speciesTraits);
  const families = useMemo(() => speciesFamilies(list), [list]);
  const shared = sharedNames(families);
  return (
    <FoldBlock
      id="country.species"
      title={t("entity.species.block_title", { count: String(families.length) })}
      tail={
        families.length === list.length
          ? undefined
          : t("entity.species.with_subspecies", { n: list.length })
      }
    >
      <div className="edit-wide">
        <InspectorList
          id="country.species"
          items={families}
          itemKey={(family) => family.id}
          limit={TALL_LIST_LIMIT}
          filter={{
            label: t("entity.species.filter"),
            none: t("entity.species.none_match"),
            pick: byText((family) => [
              speciesName(family),
              ...family.species.flatMap((species) => [
                speciesName(species),
                ...species.traits.map((trait) => speciesTraitName(trait, traits)),
              ]),
            ]),
          }}
          row={(family) => <FamilyRow family={family} numbered={shared.has(speciesName(family))} />}
        />
      </div>
    </FoldBlock>
  );
}

/**
 * The species of an empire's pops, one row for each and those made from it, its founder species
 * first.
 */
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

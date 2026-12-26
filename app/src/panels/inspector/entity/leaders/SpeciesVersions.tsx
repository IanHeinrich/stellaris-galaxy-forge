import { Fragment, useMemo } from "react";
import {
  speciesVersions,
  type FamilyMember,
  type SpeciesVersion,
} from "../../../../lib/leaders/speciesFamilies";
import { speciesTraitName } from "../../../../lib/leaders/speciesTraits";
import { useT } from "../../../../store/app/languageStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { InspectorList, TALL_LIST_LIMIT } from "../../InspectorList";
import { byText } from "../../listFilter";
import { Dotted } from "../../parts";
import { usePageFold } from "../../usePageFold";
import { PopsRow, SpeciesRow } from "./SpeciesRow";

/** The traits a species gained and lost against the one its family comes from. */
function TraitChanges({ gained, lost }: Pick<FamilyMember, "gained" | "lost">) {
  const views = useGameDataStore((s) => s.speciesTraits);
  const changes = [
    ...gained.map((trait) => ({ trait, sign: "+", className: "trait-gained" })),
    ...lost.map((trait) => ({ trait, sign: "−", className: "trait-lost" })),
  ];
  return changes.map(({ trait, sign, className }, i) => (
    <Fragment key={i}>
      {i > 0 && " "}
      <span className={className}>
        {sign}
        {speciesTraitName(trait, views)}
      </span>
    </Fragment>
  ));
}

/** What a row says of `count` species of a family that differ from its base alike. */
export function VersionLine({
  version: { founder, base, gained, lost },
  compared,
  count = 1,
}: {
  version: Pick<SpeciesVersion, "founder" | "base" | "gained" | "lost">;
  compared: boolean;
  count?: number;
}) {
  const t = useT();
  const changed = gained.length + lost.length > 0;
  const parts = [
    founder && t("entity.species.founder"),
    base && t("entity.species.base"),
    changed && <TraitChanges gained={gained} lost={lost} />,
    !base && !changed && compared && t("entity.species.same_traits"),
    count > 1 && t("counts.subspecies", { n: count }),
  ];
  return <Dotted parts={parts.filter((part) => part !== false)} />;
}

/** Species with the same difference, as one row that opens a row for each. */
function AlikeRow({
  id,
  version,
  compared,
  alone,
}: {
  id: string;
  version: SpeciesVersion;
  compared: boolean;
  /** It is the only row, so it starts open. */
  alone: boolean;
}) {
  const t = useT();
  const [folded, toggle] = usePageFold(id, !alone);
  return (
    <>
      <PopsRow
        name={version.name}
        line={<VersionLine version={version} compared={compared} count={version.species.length} />}
        pops={t("counts.pop", { n: version.pops })}
        expanded={!folded}
        onOpen={toggle}
      />
      {!folded && (
        <div className="species-under">
          <InspectorList
            id={id}
            items={version.species}
            itemKey={(species) => species.id}
            limit={TALL_LIST_LIMIT}
            row={(species) => <SpeciesRow species={species} numbered />}
          />
        </div>
      )}
    </>
  );
}

/**
 * The species of a family, most pops first, each with how its traits differ from those of `base`,
 * the species the family comes from. Those that differ alike share a row.
 */
export function SpeciesVersions({
  id,
  members,
  base,
  compared,
}: {
  /** Names the list on its page. */
  id: string;
  members: readonly FamilyMember[];
  base: number;
  /** Whether the save holds `base`, so that a species without a difference is known to have none. */
  compared: boolean;
}) {
  const t = useT();
  const names = useGameDataStore((s) => s.names);
  const traits = useGameDataStore((s) => s.speciesTraits);
  // eslint-disable-next-line react-hooks/exhaustive-deps -- `names` words the names it groups by.
  const versions = useMemo(() => speciesVersions(members, base), [members, base, names]);
  return (
    <InspectorList
      id={id}
      items={versions}
      itemKey={(version) => version.key}
      limit={TALL_LIST_LIMIT}
      filter={{
        label: t("entity.species.filter"),
        none: t("entity.species.none_match"),
        pick: byText(({ name, gained, lost }) => [
          name,
          ...[...gained, ...lost].map((trait) => speciesTraitName(trait, traits)),
        ]),
      }}
      row={(version) =>
        version.species.length === 1 ? (
          <SpeciesRow
            species={version.species[0]}
            line={<VersionLine version={version} compared={compared} />}
          />
        ) : (
          <AlikeRow
            id={`${id}.${version.key}`}
            version={version}
            compared={compared}
            alone={versions.length === 1}
          />
        )
      }
    />
  );
}

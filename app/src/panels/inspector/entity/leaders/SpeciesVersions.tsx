import { Fragment, useMemo } from "react";
import {
  speciesVersions,
  type FamilyMember,
  type SpeciesVersion,
} from "../../../../lib/leaders/speciesFamilies";
import { speciesTraitName } from "../../../../lib/leaders/speciesTraits";
import { useT } from "../../../../store/app/languageStore";
import { listed } from "../../../../lib/text";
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
  version: { founder, base, gained, lost, traits = [] },
  compared,
  count = 1,
}: {
  version: Pick<SpeciesVersion, "founder" | "base" | "gained" | "lost" | "traits">;
  compared: boolean;
  count?: number;
}) {
  const t = useT();
  const views = useGameDataStore((s) => s.speciesTraits);
  const changed = gained.length + lost.length > 0;
  const parts = [
    founder && t("entity.species.founder"),
    base && t("entity.species.base"),
    changed && <TraitChanges gained={gained} lost={lost} />,
    !base && !changed && compared && t("entity.species.same_traits"),
    traits.length > 0 &&
      listed(
        traits.map((trait) => speciesTraitName(trait, views)),
        "comma",
      ),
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
 * the species the family comes from. Those that differ alike share a row. Without `base` to compare
 * with, a row lists the species' own traits, or has its id where they weren't read.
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
  /** Whether the save holds `base`, so that differences can be told. */
  compared: boolean;
}) {
  const t = useT();
  const names = useGameDataStore((s) => s.names);
  const traits = useGameDataStore((s) => s.speciesTraits);
  const versions = useMemo(
    () => speciesVersions(members, base, compared),
    // eslint-disable-next-line react-hooks/exhaustive-deps -- `names` words the names it groups by.
    [members, base, compared, names],
  );
  return (
    <InspectorList
      id={id}
      items={versions}
      itemKey={(version) => version.key}
      limit={TALL_LIST_LIMIT}
      filter={{
        label: t("entity.species.filter"),
        none: t("entity.species.none_match"),
        pick: byText(({ name, gained, lost, traits: all = [] }) => [
          name,
          ...[...gained, ...lost, ...all].map((trait) => speciesTraitName(trait, traits)),
        ]),
      }}
      row={(version) =>
        version.species.length === 1 ? (
          <SpeciesRow
            species={version.species[0]}
            numbered={!compared && version.traits === undefined}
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

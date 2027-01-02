import { bodyName } from "../../../../lib/details/labels";
import { capabilityFor } from "../../../../lib/entities";
import { msg } from "../../../../lib/i18n";
import { sharedNames, speciesName } from "../../../../lib/names";
import { useCountryLabel } from "../../../../store/browserRows";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useT } from "../../../../store/app/languageStore";
import { usePlanetDataStore } from "../../../../store/bodies/planetDataStore";
import { Icon } from "../../../parts";
import { InspectorList } from "../../InspectorList";
import { byText } from "../../listFilter";
import { LinkRow, Properties, PropertyRow, Section } from "../../parts";
import type { PlanetSectionProps } from "./planetSection";
import { RemovalAction } from "../RemovalAction";
import { ColonySpecies } from "../leaders/SpeciesRow";
import { CountryRow } from "../RowParts";
import { useOpenEntity } from "../useEntity";

function CivilisationRemoval({ system, country }: { system: number; country: number }) {
  const name = useCountryLabel(country);
  return <RemovalAction target={{ kind: "civilisation", system, country, name }} />;
}

/**
 * A save colony's facts, and its removal where the page offers it: a pre-FTL homeworld's takes the
 * civilisation with it.
 */
export function PlanetColony({ read, offers }: PlanetSectionProps) {
  const colonyTypes = usePlanetDataStore((s) => s.colonyTypes);
  const names = useGameDataStore((s) => s.names);
  const opener = useOpenEntity();
  const t = useT();
  const page = read.page;
  const colony = page?.colony ?? null;
  if (page === null || colony === null || page.owner === null) return null;
  const civilisation = offers.removeCivilisation && read.summary.pre_ftl && read.summary.capital;
  const designation = colony.final_designation ?? colony.designation;
  const type = designation === null ? undefined : colonyTypes.get(designation);
  const shared = sharedNames(colony.species);
  return (
    <Section id="planet.colony" title={t("entity.colony.title")}>
      <Properties>
        <CountryRow label={t("core.field.owner")} id={page.owner} />
        {designation !== null && (
          <PropertyRow label={t("entity.colony.designation")}>
            <span className="pl-designation">
              {type?.icon != null && <Icon className="gi" keys={[type.icon]} />}
              {type?.name ?? designation}
            </span>
          </PropertyRow>
        )}
        {colony.colonised !== null && (
          <PropertyRow label={t("core.field.colonised")}>{colony.colonised}</PropertyRow>
        )}
        <PropertyRow label={t("core.field.pops")}>
          {t("entity.colony.pop_count", { pops: colony.pops })}
          <InspectorList
            id="planet.species"
            items={colony.species}
            itemKey={(species) => species.id}
            filter={{ pick: byText((species) => [speciesName(species)]) }}
            row={(species) => <ColonySpecies species={species} shared={shared} />}
          />
        </PropertyRow>
        <LinkRow
          label={t("entity.colony.title")}
          requires={capabilityFor("colony")}
          title={t("entity.colony.open_colony")}
          onOpen={() =>
            opener.open(
              { kind: "colony", id: colony.id },
              msg("entity.colony.colony_label", { id: String(colony.id) }),
            )
          }
        >
          #{colony.id}
        </LinkRow>
      </Properties>
      {civilisation ? (
        <CivilisationRemoval system={read.details.id} country={page.owner} />
      ) : (
        offers.pageRemoval && (
          <RemovalAction
            target={{
              kind: "colony",
              system: read.details.id,
              id: read.summary.id,
              name: bodyName(read.summary, names),
            }}
          />
        )
      )}
    </Section>
  );
}

import { bodyName } from "../../../lib/details/labels";
import { capabilityFor } from "../../../lib/entities";
import { templateName } from "../../../lib/names";
import { useCountryLabel } from "../../../store/browserRows";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useT } from "../../../store/languageStore";
import { usePlanetDataStore } from "../../../store/planetDataStore";
import { Icon } from "../../parts";
import { DrillLink, LinkRow, Properties, PropertyRow, Section, Swatch } from "../parts";
import type { PlanetSectionProps } from "./planetSection";
import { RemovalAction } from "./PlanetRemoval";
import { useOpenEntity } from "./useEntity";

/** A row naming a country, whose name opens its page. */
export function CountryRow({ label, id }: { label: string; id: number }) {
  return (
    <PropertyRow label={label}>
      <span className="pl-country">
        <Swatch owner={id} />
        <CountryLink id={id} />
      </span>
    </PropertyRow>
  );
}

/** Country `id`'s name, opening its page. */
export function CountryLink({ id }: { id: number }) {
  const opener = useOpenEntity();
  const name = useCountryLabel(id);
  const t = useT();
  return (
    <DrillLink
      requires={capabilityFor("country")}
      title={t("entity.colony.open_empire")}
      onOpen={() => opener.open({ kind: "country", id }, name)}
    >
      {name}
    </DrillLink>
  );
}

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
  const split = colony.species.map((s) =>
    t("entity.colony.species_pops", {
      name:
        s.name.key === ""
          ? t("entity.colony.species_fallback", { id: String(s.id) })
          : templateName({ name: s.name, name_key: s.name.key }),
      pops: s.pops,
    }),
  );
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
          {[t("entity.colony.pop_count", { pops: colony.pops }), ...split].join(" · ")}
        </PropertyRow>
        <LinkRow
          label={t("entity.colony.title")}
          requires={capabilityFor("colony")}
          title={t("entity.colony.open_colony")}
          onOpen={() =>
            opener.open(
              { kind: "colony", id: colony.id },
              t("entity.colony.colony_label", { id: String(colony.id) }),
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

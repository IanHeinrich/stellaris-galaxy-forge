import { bodyName } from "../../../lib/details/labels";
import { capabilityFor } from "../../../lib/entities";
import { templateName } from "../../../lib/names";
import { useGalaxyStore } from "../../../store/galaxyStore";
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
  const opener = useOpenEntity();
  const country = useGalaxyStore((s) => s.countries.get(id));
  const t = useT();
  const name =
    country === undefined
      ? t("entity.common.country_fallback", { id: String(id) })
      : templateName(country);
  return (
    <PropertyRow label={label}>
      <span className="pl-country">
        <Swatch owner={id} />
        <DrillLink
          requires={capabilityFor("country")}
          title={t("entity.colony.open_empire")}
          onOpen={() => opener.open({ kind: "country", id }, name)}
        >
          {name}
        </DrillLink>
      </span>
    </PropertyRow>
  );
}

/** A save colony's facts, and its removal where the page offers it. */
export function PlanetColony({ read, offers }: PlanetSectionProps) {
  const colonyTypes = usePlanetDataStore((s) => s.colonyTypes);
  const names = useGameDataStore((s) => s.names);
  const opener = useOpenEntity();
  const t = useT();
  const page = read.page;
  const colony = page?.colony ?? null;
  if (page === null || colony === null || page.owner === null) return null;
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
        <CountryRow label={t("entity.colony.owner")} id={page.owner} />
        {designation !== null && (
          <PropertyRow label={t("entity.colony.designation")}>
            <span className="pl-designation">
              {type?.icon != null && <Icon className="gi" keys={[type.icon]} />}
              {type?.name ?? designation}
            </span>
          </PropertyRow>
        )}
        {colony.colonised !== null && (
          <PropertyRow label={t("entity.colony.colonised")}>{colony.colonised}</PropertyRow>
        )}
        <PropertyRow label={t("entity.colony.pops")}>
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
      {offers.pageRemoval && (
        <RemovalAction
          target={{
            kind: "colony",
            system: read.details.id,
            id: read.summary.id,
            name: bodyName(read.summary, names),
          }}
        />
      )}
    </Section>
  );
}

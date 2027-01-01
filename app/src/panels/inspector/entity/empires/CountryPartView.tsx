import type { ComponentType } from "react";
import type { CountryNode } from "../../../../generated/CountryNode";
import { entityName } from "../../../../lib/names";
import type { CountryPart } from "../../../../store/empires/countryParts";
import { useGalaxyStore } from "../../../../store/galaxyStore";
import type { Entry } from "../../../../store/inspectorStore";
import { FlagsBlock } from "../../flags/FlagsBlock";
import { LeadersBlock } from "../leaders/LeadersBlock";
import { SpeciesBlock } from "../leaders/SpeciesBlock";
import { AboutBlock } from "./AboutBlock";
import { GovernmentBlock } from "./GovernmentBlock";
import { MapKnowledgeBlock } from "./MapKnowledgeBlock";
import { PrecursorBlock } from "./PrecursorBlock";
import { RelicsBlock } from "./RelicsBlock";
import { StoredResourcesBlock } from "./StoredResourcesBlock";
import "../entity.css";

function Flags({ country }: { country: CountryNode }) {
  return (
    <FlagsBlock
      holder={{ kind: "country", country: country.id }}
      name={entityName("country", country)}
      flags={country.flags}
      system={null}
      alone
    />
  );
}

const PARTS: Record<CountryPart, ComponentType<{ country: CountryNode }>> = {
  resources: ({ country }) => <StoredResourcesBlock country={country.id} />,
  leaders: ({ country }) => <LeadersBlock country={country.id} />,
  relics: ({ country }) => <RelicsBlock country={country.id} />,
  government: ({ country }) => <GovernmentBlock country={country.id} />,
  species: ({ country }) => <SpeciesBlock country={country.id} />,
  precursors: PrecursorBlock,
  flags: Flags,
  knowledge: ({ country }) => <MapKnowledgeBlock country={country.id} />,
  about: AboutBlock,
};

/** One part of an empire's page, which its card or row there opens. */
export function CountryPartView({ entry: { ref } }: { entry: Entry }) {
  const countries = useGalaxyStore((s) => s.countries);
  if (ref.kind !== "country_part") return null;
  const country = countries.get(ref.country);
  const Part = PARTS[ref.part];
  return country && <Part key={`${ref.part}:${ref.country}`} country={country} />;
}

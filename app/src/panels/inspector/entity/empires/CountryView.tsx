import type { CountryNode } from "../../../../generated/CountryNode";
import { useGalaxyStore } from "../../../../store/galaxyStore";
import { useInspectorStore, type Entry } from "../../../../store/inspectorStore";
import { EntityView } from "../EntityView";
import { DiplomacyCard } from "./overview/DiplomacyCard";
import { EmpireHead } from "./overview/EmpireHead";
import { MapKnowledgeCard } from "./overview/MapKnowledgeCard";
import { LeadersCard, SpeciesCard } from "./overview/PeopleCards";
import { GovernmentCard, PrecursorsCard, RelicsCard } from "./overview/PartCards";
import { PartRows } from "./overview/PartRows";
import { ResearchCard } from "./overview/ResearchCard";
import { ResourcesCard } from "./overview/ResourcesCard";
import { PreFtlBlock } from "./PreFtlBlock";
import "../entity.css";
import "./overview/overview.css";

/** A save empire's own page: a card for each part of it, which shows what it has and opens the rest. */
function EmpireOverview({ country }: { country: CountryNode }) {
  const { id } = country;
  return (
    <>
      <EmpireHead country={country} />
      <PreFtlBlock country={country} />
      <div className="empire-cards">
        <ResourcesCard country={id} />
        <ResearchCard country={id} />
        <LeadersCard country={id} />
        <DiplomacyCard country={id} />
      </div>
      <div className="empire-cards halves">
        <RelicsCard country={id} />
        <GovernmentCard country={id} />
        <SpeciesCard country={id} />
        <PrecursorsCard country={id} />
      </div>
      <div className="empire-cards">
        <MapKnowledgeCard country={id} />
      </div>
      <PartRows country={country} />
    </>
  );
}

/**
 * A country: a save empire's Overview is its own page, and every other tab, or a country the
 * galaxy does not list, is the generic entity view.
 */
export function CountryView({ entry }: { entry: Entry }) {
  const tab = useInspectorStore((s) => s.tab);
  const id = entry.ref.kind === "country" ? entry.ref.id : null;
  const country = useGalaxyStore((s) => (id === null ? undefined : s.countries.get(id)));
  if (tab !== "overview" || country === undefined) return <EntityView entry={entry} />;
  return <EmpireOverview country={country} />;
}

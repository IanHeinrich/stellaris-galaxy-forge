import type { ComponentType } from "react";
import type { CapabilityFlag } from "../../../lib/capabilities";
import type { EntityKind } from "../../../generated/EntityKind";
import { capabilityFor } from "../../../lib/entities";
import type { EntityRef, Entry } from "../../../store/inspectorStore";
import { AmbientObjectView } from "./AmbientObjectView";
import { CountryView } from "./CountryView";
import { EntityView } from "./EntityView";
import { FleetView } from "./FleetView";
import { LaneEntry, NebulaEntry, SystemEntry } from "./entries";
import { LeaderView } from "./LeaderView";
import { MegastructureView } from "./MegastructureView";
import { PlanetView } from "./PlanetView";
import { SpeciesView } from "./SpeciesView";
import { WormholeView } from "./WormholeView";
import { GalaxyView } from "../galaxy/GalaxyView";
import { BodySelectionView } from "../selection/BodySelectionView";
import { SelectionView } from "../selection/SelectionView";

/** One entity's body, and the document capability it needs to be reachable. */
export interface InspectorView {
  readonly component: ComponentType<{ entry: Entry }>;
  readonly requires?: CapabilityFlag;
}

/** An entity of `kind` drawn by `component`, reachable where the document has what the kind needs. */
function entity(
  kind: EntityKind,
  component: InspectorView["component"] = EntityView,
): InspectorView {
  return { component, requires: capabilityFor(kind) };
}

/** Every entity the inspector draws a body for, by the kind it is opened on. */
export const INSPECTOR_VIEWS: Record<EntityRef["kind"], InspectorView> = {
  galaxy: { component: GalaxyView },
  selection: { component: SelectionView },
  bodies: { component: BodySelectionView, requires: "details" },
  lane: { component: LaneEntry },
  nebula: { component: NebulaEntry },
  system: { component: SystemEntry },
  colony: entity("colony"),
  fleet: entity("fleet", FleetView),
  ship: entity("ship"),
  starbase: entity("starbase"),
  // A scenario's own ruins open it too, so the page says what the document can show.
  megastructure: { component: MegastructureView },
  country: entity("country", CountryView),
  pop_group: entity("pop_group"),
  sector: entity("sector"),
  deposit: entity("deposit"),
  leader: entity("leader", LeaderView),
  species: entity("species", SpeciesView),
  wormhole: entity("wormhole", WormholeView),
  body: { component: PlanetView },
  ambient_object: {
    component: AmbientObjectView,
    requires: "ambient_objects",
  },
  nodelist: { component: EntityView },
};

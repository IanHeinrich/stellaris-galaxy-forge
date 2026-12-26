import type { StarbaseSummary } from "../../../generated/StarbaseSummary";
import { starbaseKeys, starbaseName } from "../../../lib/details/starbaseLabels";
import { capabilityFor } from "../../../lib/entities";
import { modelKey, starbaseLook } from "../../../lib/megastructures/structures";
import {
  artOf,
  AT_ITS_POINT,
  NOTHING,
  opensPage,
  placedTip,
  placeStructure,
  PLAIN_ICON,
  plateOf,
  structureChance,
  type SceneStructure,
  type StructureKindRow,
  type StructureScene,
} from "./structure";

/** What `station` is drawn as; null for one with no point, or whose level draws nothing. */
function oneOf({ src, bodyById }: StructureScene, station: StarbaseSummary): SceneStructure | null {
  const level = src.starbaseLevels.get(station.level);
  const look = starbaseLook(level);
  if (look.kind === "none" || station.at === null) return null;
  const grows = level?.scales_with_planet === true;
  // An orbital ring stands on the planet it rings; any other station keeps its own point.
  const body = grows && station.planet !== null ? bodyById.get(station.planet) : undefined;
  const placed = placeStructure(
    look,
    { body, at: station.at, offset: [0, 0], sizeBody: body },
    src.scales.body_scale,
  );
  if (placed === null) return null;
  const owner = station.owner === null ? undefined : src.countries.get(station.owner);
  const label = starbaseName(station.level, src.starbaseLevels, src.names);
  const art = artOf(station, {
    modelKey: look.kind === "model" ? modelKey(station.culture, look.entity) : null,
    iconKeys: starbaseKeys(station.level, src.starbaseLevels, owner),
    ...PLAIN_ICON,
    chance: structureChance(station.spawn),
  });
  const plate = plateOf(station, {
    name: src.templateName(station) || label,
    named: true,
    on: body?.placement.id ?? null,
    resources: NOTHING,
  });
  return {
    kind: "starbase",
    id: station.id,
    ...placed,
    ...art,
    ...plate,
    art,
    plate,
    level: label,
    move: null,
    minPx: 0,
    ...AT_ITS_POINT,
  };
}

/** The system's own starbase, then its other stations. */
function starbases(scene: StructureScene): SceneStructure[] {
  const { details } = scene.src;
  if (details === null) return NOTHING;
  const stations = details.starbase ? [details.starbase, ...details.other_starbases] : [];
  return stations.flatMap((station) => oneOf(scene, station) ?? []);
}

export const STARBASE: StructureKindRow = {
  build: starbases,
  tip: placedTip,
  open: opensPage((system, id, label) => ({ ref: { kind: "starbase", system, id }, label })),
  pageNeeds: () => capabilityFor("starbase"),
  menu: () => null,
  drag: null,
  plateTips: false,
};

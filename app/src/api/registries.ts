/**
 * What the loaded game data defines, a list for each registry.
 * Command and argument names match `app/src-tauri/src/commands/registries.rs`.
 */
import { invoke } from "./invoke";
import type { AmbientObjectView } from "../generated/AmbientObjectView";
import type { AuthorityView } from "../generated/AuthorityView";
import type { BypassView } from "../generated/BypassView";
import type { CivicView } from "../generated/CivicView";
import type { ColonyTypeView } from "../generated/ColonyTypeView";
import type { CouncilPositionView } from "../generated/CouncilPositionView";
import type { CountryTypeView } from "../generated/CountryTypeView";
import type { DepositTypeView } from "../generated/DepositTypeView";
import type { DepositView } from "../generated/DepositView";
import type { EthicView } from "../generated/EthicView";
import type { FlagParts } from "../generated/FlagParts";
import type { GalaxyShapeView } from "../generated/GalaxyShapeView";
import type { InitializerDefinition } from "../generated/InitializerDefinition";
import type { InitializerView } from "../generated/InitializerView";
import type { LeaderClassView } from "../generated/LeaderClassView";
import type { LeaderTierView } from "../generated/LeaderTierView";
import type { LeaderTraitView } from "../generated/LeaderTraitView";
import type { LGateModTouch } from "../generated/LGateModTouch";
import type { MapColor } from "../generated/MapColor";
import type { MegastructureView } from "../generated/MegastructureView";
import type { ModifierView } from "../generated/ModifierView";
import type { PlanetClassView } from "../generated/PlanetClassView";
import type { PrecursorView } from "../generated/PrecursorView";
import type { ResourceIcon } from "../generated/ResourceIcon";
import type { ShipSizeView } from "../generated/ShipSizeView";
import type { SpeciesTraitView } from "../generated/SpeciesTraitView";
import type { StarbaseLevelView } from "../generated/StarbaseLevelView";
import type { StarClassView } from "../generated/StarClassView";
import type { RelicView } from "../generated/RelicView";
import type { StrategicResourceView } from "../generated/StrategicResourceView";
import type { TechnologyView } from "../generated/TechnologyView";
import type { TerraformCandidateView } from "../generated/TerraformCandidateView";

/** Every star class of the loaded game data; empty without it. */
export function getStarClasses(): Promise<StarClassView[]> {
  return invoke<StarClassView[]>("get_star_classes");
}

/** Every deposit definition of the loaded game data; empty without it. */
export function getDeposits(): Promise<DepositView[]> {
  return invoke<DepositView[]>("get_deposits");
}

/** The planet page's view of each deposit type in `keys` the game data defines; empty without it. */
export function getDepositTypes(keys: string[]): Promise<DepositTypeView[]> {
  return invoke<DepositTypeView[]>("get_deposit_types", { keys });
}

/** Each planet (`pm_*`) or timed modifier in `keys` the game data defines; empty without it. */
export function getModifiers(keys: string[]): Promise<ModifierView[]> {
  return invoke<ModifierView[]>("get_modifiers", { keys });
}

/** Each colony designation in `keys` the game data defines; empty without it. */
export function getColonyTypes(keys: string[]): Promise<ColonyTypeView[]> {
  return invoke<ColonyTypeView[]>("get_colony_types", { keys });
}

/** Every bypass kind of the loaded game data with its map icon frame; empty without it. */
export function getBypasses(): Promise<BypassView[]> {
  return invoke<BypassView[]>("get_bypasses");
}

/** Every solar system initializer of the loaded game data; empty without it. */
export function getInitializers(): Promise<InitializerView[]> {
  return invoke<InitializerView[]>("get_initializers");
}

/** Initializer `name`'s definition as the file that won it writes it, with its file and line; refused without game data and for a name it lacks. */
export function getInitializerDefinition(name: string): Promise<InitializerDefinition> {
  return invoke<InitializerDefinition>("get_initializer_definition", { name });
}

/** Every galaxy shape a scenario can list itself under, in the loaded game data's order; empty without it. */
export function getGalaxyShapes(): Promise<GalaxyShapeView[]> {
  return invoke<GalaxyShapeView[]>("get_galaxy_shapes");
}

/** The keys of the ages a pre-FTL civilisation goes through, first to last; empty without game data. */
export function getPreFtlAges(): Promise<string[]> {
  return invoke<string[]>("get_pre_ftl_ages");
}

/** Every precursor definition of the loaded game data, in definition order; empty without it. */
export function getPrecursors(): Promise<PrecursorView[]> {
  return invoke<PrecursorView[]>("get_precursors");
}

/** Every named map colour of the loaded game data; empty without it. */
export function getMapColors(): Promise<MapColor[]> {
  return invoke<MapColor[]>("get_map_colors");
}

/** The mod whose palette the map colours come from; null for vanilla's, or without game data. */
export function getMapColorSource(): Promise<string | null> {
  return invoke<string | null>("get_map_color_source");
}

/** Every emblem category and background of the loaded game data's flags; empty without it. */
export function getFlagParts(): Promise<FlagParts> {
  return invoke<FlagParts>("get_flag_parts");
}

/** Every planet class of the loaded game data; empty without it. */
export function getPlanetClasses(): Promise<PlanetClassView[]> {
  return invoke<PlanetClassView[]>("get_planet_classes");
}

/** Every terraforming candidate modifier of the loaded game data; empty without it. */
export function getTerraformCandidates(): Promise<TerraformCandidateView[]> {
  return invoke<TerraformCandidateView[]>("get_terraform_candidates");
}

/** Every starbase level of the loaded game data; empty without it. */
export function getStarbaseLevels(): Promise<StarbaseLevelView[]> {
  return invoke<StarbaseLevelView[]>("get_starbase_levels");
}

/** Every megastructure type of the loaded game data, with its models; empty without it. */
export function getMegastructureTypes(): Promise<MegastructureView[]> {
  return invoke<MegastructureView[]>("get_megastructure_types");
}

/**
 * Every ambient object of the loaded game data, with its portrait and the initializers that place
 * it; empty without it.
 */
export function getAmbientObjectTypes(): Promise<AmbientObjectView[]> {
  return invoke<AmbientObjectView[]>("get_ambient_object_types");
}

/** Every ship size of the loaded game data with its map icon key; empty without it. */
export function getShipSizes(): Promise<ShipSizeView[]> {
  return invoke<ShipSizeView[]>("get_ship_sizes");
}

/** Every country type of the loaded game data, sorted by name; empty without it. */
export function getCountryTypes(): Promise<CountryTypeView[]> {
  return invoke<CountryTypeView[]>("get_country_types");
}

/** Every resource an empire can store, in definition order; empty without game data. */
export function getStrategicResources(): Promise<StrategicResourceView[]> {
  return invoke<StrategicResourceView[]>("get_strategic_resources");
}

/** Every leader class, in definition order; empty without game data. */
export function getLeaderClasses(): Promise<LeaderClassView[]> {
  return invoke<LeaderClassView[]>("get_leader_classes");
}

/** Every trait a leader can have, in definition order; empty without game data. */
export function getLeaderTraits(): Promise<LeaderTraitView[]> {
  return invoke<LeaderTraitView[]>("get_leader_traits");
}

/** Every trait a species can have, in definition order; empty without game data. */
export function getSpeciesTraits(): Promise<SpeciesTraitView[]> {
  return invoke<SpeciesTraitView[]>("get_species_traits");
}

/** Every leader tier, in definition order, whose first is a new leader's; empty without game data. */
export function getLeaderTiers(): Promise<LeaderTierView[]> {
  return invoke<LeaderTierView[]>("get_leader_tiers");
}

/** Every council seat, in definition order; empty without game data. */
export function getCouncilPositions(): Promise<CouncilPositionView[]> {
  return invoke<CouncilPositionView[]>("get_council_positions");
}

/** Every ethic of the loaded game data, in definition order; empty without it. */
export function getEthics(): Promise<EthicView[]> {
  return invoke<EthicView[]>("get_ethics");
}

/** Every authority of the loaded game data, in definition order; empty without it. */
export function getAuthorities(): Promise<AuthorityView[]> {
  return invoke<AuthorityView[]>("get_authorities");
}

/** Every civic and origin of the loaded game data, in definition order; empty without it. */
export function getCivics(): Promise<CivicView[]> {
  return invoke<CivicView[]>("get_civics");
}

/** Every technology of the loaded game data, in definition order; empty without it. */
export function getTechnologies(): Promise<TechnologyView[]> {
  return invoke<TechnologyView[]>("get_technologies");
}

export function getResourceIcons(): Promise<ResourceIcon[]> {
  return invoke<ResourceIcon[]>("get_resource_icons");
}

/** Every loaded mod file that could change the L-Cluster outcome; empty without game data. */
export function getLgateOutcomeMods(): Promise<LGateModTouch[]> {
  return invoke<LGateModTouch[]>("get_lgate_outcome_mods");
}

/** Every relic, in definition order. See `get_relic_defs`. */
export function getRelicDefs(): Promise<RelicView[]> {
  return invoke<RelicView[]>("get_relic_defs");
}

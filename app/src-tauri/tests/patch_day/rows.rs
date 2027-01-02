//! The table of every op: how the patch-day run tries it, or why it doesn't.

use super::run::{Run, Tried};
use super::{diplomacy, empires, leaders, map, planets, structures};

pub struct Row {
    pub op: &'static str,
    /// What sets this row apart from the op's first one, which has none.
    pub form: Option<&'static str>,
    pub how: How,
}

pub enum How {
    /// Tried by the function, under a topic of `compat/patch-topics.md`.
    Tried(&'static str, fn(&mut Run) -> Tried),
    /// No save takes it.
    Scenario,
    NotTried(&'static str),
}

const LEADERS: &str = "Leaders, traits and the council";
const GOVERNMENT: &str = "Ethics, civics, government and factions";
const EMPIRES: &str = "Empire names, flags and colours";
const TECHNOLOGY: &str = "Technology and research";
const RELICS: &str = "Relics";
const DIPLOMACY: &str = "Diplomacy";
const RESOURCES: &str = "Resources, trade and deposits";
const COLONIES: &str = "Pops, jobs, colonies, districts and zones";
const PLANETS: &str = "Planets, moons and terraforming";
const BELTS: &str = "Asteroid belts, orbits and the system view";
const STRUCTURES: &str = "Megastructures, orbitals, habitats and ring worlds";
const OWNERSHIP: &str = "Starbases, stations, borders and ownership";
const FLEETS: &str = "Fleets, ships and armies";
const WORMHOLES: &str = "Wormholes, gateways, hyper relays and the L-Cluster";
const EVENTS: &str = "Precursors, anomalies, archaeology and events";
const SURVEYS: &str = "Surveys, exploration and intel";
const SYSTEMS: &str = "Galaxy generation, stars and new systems";
const GALAXY_MAP: &str = "The galaxy map and hyperlanes";
const NEBULAE: &str = "Nebulae";
const SETTINGS: &str = "Dates, difficulty, crises and galaxy settings";

const fn tried(op: &'static str, topic: &'static str, edit: fn(&mut Run) -> Tried) -> Row {
    Row {
        op,
        form: None,
        how: How::Tried(topic, edit),
    }
}

/// Another form of the op of the row before, which writes a part of the save that one doesn't.
const fn form(
    op: &'static str,
    form: &'static str,
    topic: &'static str,
    edit: fn(&mut Run) -> Tried,
) -> Row {
    Row {
        op,
        form: Some(form),
        how: How::Tried(topic, edit),
    }
}

const fn scenario(op: &'static str) -> Row {
    Row {
        op,
        form: None,
        how: How::Scenario,
    }
}

/// Every op, in the order `Op` declares them. A new op takes `tried`, a topic that names it and a
/// function that picks a target with `Run` and sends the edit. Where it can write quite different
/// parts of the save, a `form` for each follows it.
pub const ROWS: &[Row] = &[
    tried("MoveSystem", GALAXY_MAP, map::move_system),
    tried("AddLane", GALAXY_MAP, map::add_lane),
    tried("AddLanes", GALAXY_MAP, map::add_lanes),
    tried("RemoveLane", GALAXY_MAP, map::remove_lane),
    tried("RemoveLanes", GALAXY_MAP, map::remove_lanes),
    tried("IsolateSystem", GALAXY_MAP, map::isolate_system),
    tried("MoveSystems", GALAXY_MAP, map::move_systems),
    tried("SwapSystems", GALAXY_MAP, map::swap_systems),
    tried("AddLanePairs", GALAXY_MAP, map::add_lane_pairs),
    tried("RemoveLanePairs", GALAXY_MAP, map::remove_lane_pairs),
    tried("IsolateSystems", GALAXY_MAP, map::isolate_systems),
    tried("NormaliseLaneLength", GALAXY_MAP, map::normalise_lane),
    tried("NormaliseLaneLengths", GALAXY_MAP, map::normalise_lanes),
    tried("MoveNebula", NEBULAE, map::move_nebula),
    tried("AddNebula", NEBULAE, map::add_nebula),
    tried("RemoveNebula", NEBULAE, map::remove_nebula),
    tried("SetNebulaRadius", NEBULAE, map::set_nebula_radius),
    tried("RenameNebula", NEBULAE, map::rename_nebula),
    tried("RotateSystems", GALAXY_MAP, map::rotate_systems),
    tried("RemoveSystem", SYSTEMS, map::remove_system),
    tried("RemoveSystems", SYSTEMS, map::remove_systems),
    tried("DeleteSystem", SYSTEMS, map::delete_system),
    form(
        "DeleteSystem",
        "with a colony",
        SYSTEMS,
        map::delete_settled_system,
    ),
    tried("SetSystemOwner", OWNERSHIP, structures::set_system_owner),
    form(
        "SetSystemOwner",
        "new outpost",
        OWNERSHIP,
        structures::claim_system,
    ),
    form(
        "SetSystemOwner",
        "no owner",
        OWNERSHIP,
        structures::disown_system,
    ),
    tried("RenameSystem", SYSTEMS, map::rename_system),
    tried("SetLGateOutcome", WORMHOLES, empires::set_lgate_outcome),
    tried("SetGalaxySetting", SETTINGS, empires::set_galaxy_setting),
    tried("SetDate", SETTINGS, empires::set_date),
    tried("AddSystemFromSpec", SYSTEMS, map::add_random_system),
    form(
        "AddSystemFromSpec",
        "special layout",
        SYSTEMS,
        map::add_special_system,
    ),
    tried("ReplaceSystemFromSpec", SYSTEMS, map::reroll_system),
    tried("SetNebulaTurbulent", NEBULAE, map::set_nebula_turbulent),
    tried("MoveWormhole", WORMHOLES, map::move_wormhole),
    tried("AddWormholePair", WORMHOLES, map::add_wormhole_pair),
    tried("RemoveWormholePair", WORMHOLES, map::remove_wormhole_pair),
    tried("MoveFleet", FLEETS, structures::move_fleet),
    tried("DeleteFleet", FLEETS, structures::delete_fleet),
    form("DeleteFleet", "station", FLEETS, structures::delete_station),
    tried("AddEventTarget", EVENTS, empires::add_event_target),
    tried("AddFlag", EVENTS, empires::add_flag),
    tried("RemoveFlag", EVENTS, empires::remove_flag),
    tried("SetSystemHeights", GALAXY_MAP, map::set_heights),
    tried("SetStarClass", SYSTEMS, map::set_star_class),
    tried("SetBodySize", PLANETS, planets::set_body_size),
    tried("AddBodyModifier", PLANETS, planets::add_modifier),
    tried("RemoveBodyModifier", PLANETS, planets::remove_modifier),
    tried("AddAnomaly", EVENTS, planets::add_anomaly),
    tried("RemoveAnomaly", EVENTS, planets::remove_anomaly),
    tried("AddDeposit", RESOURCES, planets::add_deposit),
    tried("RemoveDeposit", RESOURCES, planets::remove_deposit),
    tried("AddOrbitalLine", BELTS, planets::add_orbital_line),
    tried("RemoveOrbitalLine", BELTS, planets::remove_orbital_line),
    tried("MoveBody", BELTS, planets::move_body),
    tried("SetBodyParent", BELTS, planets::set_body_parent),
    tried("SetBodyRing", PLANETS, planets::set_body_ring),
    tried("SetBodyModel", PLANETS, planets::set_body_model),
    tried("SetBodyLandscape", PLANETS, planets::set_body_landscape),
    tried("SetBodyClass", PLANETS, planets::set_body_class),
    tried("AddBelt", BELTS, planets::add_belt),
    tried("RemoveBelt", BELTS, planets::remove_belt),
    tried("SetBeltRadius", BELTS, planets::set_belt_radius),
    tried("SetBeltKind", BELTS, planets::set_belt_kind),
    tried("SetInnerRadius", BELTS, planets::set_inner_radius),
    tried("MoveBodyToSystem", PLANETS, planets::move_body_to_system),
    form(
        "MoveBodyToSystem",
        "colony",
        COLONIES,
        planets::move_colony_to_system,
    ),
    tried("RenameBody", PLANETS, planets::rename_body),
    tried("RemoveColony", COLONIES, planets::remove_colony),
    form(
        "RemoveColony",
        "with a governor",
        COLONIES,
        planets::remove_governed_colony,
    ),
    tried("DeleteBody", PLANETS, planets::delete_body),
    form(
        "DeleteBody",
        "colony",
        COLONIES,
        planets::delete_colonised_body,
    ),
    form("DeleteBody", "added", PLANETS, planets::delete_added_body),
    tried("AddBody", PLANETS, planets::add_body),
    tried("AddDigSite", EVENTS, planets::add_dig_site),
    tried("RemoveDigSite", EVENTS, planets::remove_dig_site),
    tried(
        "DeleteMegastructure",
        STRUCTURES,
        structures::delete_megastructure,
    ),
    tried("DeleteRingWorld", STRUCTURES, structures::delete_ring_world),
    tried("AddHabitat", STRUCTURES, structures::add_habitat),
    tried("AddRingWorld", STRUCTURES, structures::add_ring_world),
    tried(
        "AddMegastructure",
        STRUCTURES,
        structures::add_megastructure,
    ),
    form(
        "AddMegastructure",
        "gateway",
        WORMHOLES,
        structures::add_gateway,
    ),
    tried(
        "RemoveMegastructure",
        STRUCTURES,
        structures::remove_megastructure,
    ),
    tried(
        "MoveMegastructure",
        STRUCTURES,
        structures::move_megastructure,
    ),
    tried(
        "SetMegastructureType",
        STRUCTURES,
        structures::set_megastructure_type,
    ),
    tried("SetSurveyed", SURVEYS, empires::set_surveyed),
    tried("SetSurveyedBodies", SURVEYS, empires::set_surveyed_bodies),
    tried("AddVisitedSystem", SURVEYS, empires::add_visited_system),
    tried("AddVisitedSystems", SURVEYS, empires::add_visited_systems),
    tried("SetEmpireMapColors", EMPIRES, empires::set_map_colors),
    tried("SetEmpireFlag", EMPIRES, empires::set_empire_flag),
    tried("SetPreFtlAge", GOVERNMENT, empires::set_pre_ftl_age),
    tried("DeletePreFtl", COLONIES, empires::delete_pre_ftl),
    form(
        "DeletePreFtl",
        "tomb world",
        COLONIES,
        empires::nuke_pre_ftl,
    ),
    tried("RenameEmpire", EMPIRES, empires::rename_empire),
    tried("SetStoredResource", RESOURCES, empires::set_stored_resource),
    tried("SetTechnologies", TECHNOLOGY, empires::set_technologies),
    tried(
        "SetCurrentResearch",
        TECHNOLOGY,
        empires::set_current_research,
    ),
    tried(
        "SetStoredResearch",
        TECHNOLOGY,
        empires::set_stored_research,
    ),
    tried(
        "SetTechnologyOnOffer",
        TECHNOLOGY,
        empires::set_technology_on_offer,
    ),
    tried("AddRelic", RELICS, empires::add_relic),
    tried("RemoveRelic", RELICS, empires::remove_relic),
    tried("MoveRelic", RELICS, empires::move_relic),
    tried("RemoveTruce", DIPLOMACY, diplomacy::end_truce),
    tried("DeleteWar", DIPLOMACY, diplomacy::end_war),
    tried("RemoveFromWar", DIPLOMACY, diplomacy::leave_war),
    tried("SetOverlord", DIPLOMACY, diplomacy::set_overlord),
    tried("AddToFederation", DIPLOMACY, diplomacy::join_federation),
    tried(
        "RemoveFromFederation",
        DIPLOMACY,
        diplomacy::leave_federation,
    ),
    tried(
        "SetFederationPresident",
        DIPLOMACY,
        diplomacy::set_president,
    ),
    tried("AddWarInHeaven", DIPLOMACY, diplomacy::start_war_in_heaven),
    tried("SetEmpireEthics", GOVERNMENT, empires::set_ethics),
    tried("AddCivic", GOVERNMENT, empires::add_civic),
    tried("RemoveCivic", GOVERNMENT, empires::remove_civic),
    tried("AddPrecursor", EVENTS, empires::add_precursor),
    tried("RemovePrecursor", EVENTS, empires::remove_precursor),
    tried("SetLeaderLevel", LEADERS, leaders::set_leader_level),
    tried("SetLeaderAge", LEADERS, leaders::set_leader_age),
    tried("SetLeaderTier", LEADERS, leaders::set_leader_tier),
    tried("SetLeaderImmortal", LEADERS, leaders::set_leader_immortal),
    tried("RenameLeader", LEADERS, leaders::rename_leader),
    tried("AddLeaderTrait", LEADERS, leaders::add_leader_trait),
    tried("RemoveLeaderTrait", LEADERS, leaders::remove_leader_trait),
    tried("AddSpeciesTrait", COLONIES, leaders::add_species_trait),
    tried(
        "RemoveSpeciesTrait",
        COLONIES,
        leaders::remove_species_trait,
    ),
    tried("RecruitLeader", LEADERS, leaders::recruit_leader),
    tried("AddLeader", LEADERS, leaders::add_leader),
    tried("AddParagon", LEADERS, leaders::add_paragon),
    form(
        "AddParagon",
        "counting",
        LEADERS,
        leaders::add_counting_paragon,
    ),
    form(
        "AddParagon",
        "deposit",
        LEADERS,
        leaders::add_paragon_with_deposit,
    ),
    form(
        "AddParagon",
        "held species",
        LEADERS,
        leaders::add_paragon_of_held_species,
    ),
    form(
        "AddParagon",
        "story",
        LEADERS,
        leaders::add_paragon_with_story,
    ),
    form(
        "AddParagon",
        "quest",
        LEADERS,
        leaders::add_paragon_with_quest,
    ),
    tried("AddGray", LEADERS, leaders::add_gray),
    tried("RemoveLeader", LEADERS, leaders::remove_leader),
    tried("SetLeaderEmpire", LEADERS, leaders::set_leader_empire),
    form(
        "SetLeaderEmpire",
        "counting",
        LEADERS,
        leaders::move_counting_paragon,
    ),
    scenario("AddSystem"),
    scenario("AddSystems"),
    scenario("SetInitializer"),
    scenario("SetHeaderField"),
    scenario("SetHeaderKeys"),
    scenario("SetHeaderList"),
    scenario("SetSpawnWeight"),
    scenario("SetSpawnScript"),
    scenario("SetFeZone"),
    scenario("SetWormholePair"),
    scenario("SetWormholeEnds"),
    scenario("SetFeLinks"),
    scenario("SetFeLinkFlags"),
    scenario("SetHomeSystem"),
    scenario("PreventLane"),
    scenario("AllowLane"),
    scenario("AddAmbientObject"),
    scenario("MoveAmbientObject"),
    scenario("RemoveAmbientObject"),
    scenario("AddSystemModifier"),
    scenario("RemoveSystemModifier"),
    Row {
        op: "Batch",
        form: None,
        how: How::NotTried("it holds other edits as one undo step and writes nothing of its own"),
    },
];

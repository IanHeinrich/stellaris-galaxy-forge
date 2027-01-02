//! What the loaded game data defines, a list for each registry.

use sgf_core::message::Message;
use sgf_core::views::{ErrorKind, SgfError};
use sgf_gamedata::ambient_object_views::AmbientObjectView;
use sgf_gamedata::choices::planet_views::{ColonyTypeView, DepositTypeView, ModifierView};
use sgf_gamedata::construction::megastructure_views::MegastructureView;
use sgf_gamedata::registries::bypasses::BypassDef;
use sgf_gamedata::scripts::LGateModTouch;
use sgf_gamedata::views::{
    AuthorityView, CivicView, CouncilPositionView, CountryTypeView, DepositView, EthicView,
    FlagParts, GalaxyShapeView, InitializerDefinition, InitializerView, LeaderClassView,
    LeaderTierView, LeaderTraitView, MapColor, PlanetClassView, PrecursorView, RelicView,
    ResourceIcon, ShipSizeView, SpeciesTraitView, StarClassView, StarbaseLevelView,
    StrategicResourceView, TechnologyView, TerraformCandidateView,
};
use tauri::State;

use super::listed;
use crate::state::game_data::GameDataState;

#[tauri::command(async)]
pub fn get_star_classes(game_data: State<'_, GameDataState>) -> Vec<StarClassView> {
    listed(&game_data, |gd| {
        gd.bodies
            .star_classes
            .iter()
            .map(|sc| StarClassView::new(sc, &gd.loc))
            .collect()
    })
}

#[tauri::command(async)]
pub fn get_deposits(game_data: State<'_, GameDataState>) -> Vec<DepositView> {
    listed(&game_data, |gd| {
        gd.bodies.deposits.iter().map(DepositView::from).collect()
    })
}

/// The planet page's row for each deposit type the install defines; empty without game data.
#[tauri::command(async)]
pub fn get_deposit_types(
    game_data: State<'_, GameDataState>,
    keys: Vec<String>,
) -> Vec<DepositTypeView> {
    listed(&game_data, |gd| gd.deposit_type_views(&keys))
}

/// Each planet (`pm_*`) or timed modifier the install defines; empty without game data.
#[tauri::command(async)]
pub fn get_modifiers(game_data: State<'_, GameDataState>, keys: Vec<String>) -> Vec<ModifierView> {
    listed(&game_data, |gd| gd.modifier_views(&keys))
}

/// Each colony designation the install defines; empty without game data.
#[tauri::command(async)]
pub fn get_colony_types(
    game_data: State<'_, GameDataState>,
    keys: Vec<String>,
) -> Vec<ColonyTypeView> {
    listed(&game_data, |gd| gd.colony_type_views(&keys))
}

#[tauri::command(async)]
pub fn get_bypasses(game_data: State<'_, GameDataState>) -> Vec<BypassDef> {
    listed(&game_data, |gd| {
        gd.structures.bypasses.iter().cloned().collect()
    })
}

#[tauri::command(async)]
pub fn get_initializers(game_data: State<'_, GameDataState>) -> Vec<InitializerView> {
    listed(&game_data, InitializerView::all)
}

/// Initializer `name`'s definition as the file that won it writes it, with its file and line.
#[tauri::command(async)]
pub fn get_initializer_definition(
    game_data: State<'_, GameDataState>,
    name: String,
) -> Result<InitializerDefinition, SgfError> {
    let gd = game_data
        .loaded()
        .ok_or_else(|| SgfError::no_game_data(Message::new("errors.action.show_initializer")))?;
    InitializerDefinition::read(&gd, &name).ok_or_else(|| {
        SgfError::new(
            ErrorKind::NotFound,
            Message::new("errors.app.no_initializer").arg("name", &name),
        )
    })
}

#[tauri::command(async)]
pub fn get_galaxy_shapes(game_data: State<'_, GameDataState>) -> Vec<GalaxyShapeView> {
    listed(&game_data, |gd| gd.galaxy_shape_views())
}

#[tauri::command(async)]
pub fn get_precursors(game_data: State<'_, GameDataState>) -> Vec<PrecursorView> {
    listed(&game_data, |gd| gd.precursor_views())
}

#[tauri::command(async)]
pub fn get_map_colors(game_data: State<'_, GameDataState>) -> Vec<MapColor> {
    listed(&game_data, |gd| {
        gd.empires
            .colors
            .entries
            .iter()
            .map(|c| MapColor::new(c, &gd.loc))
            .collect()
    })
}

/// The mod whose `flags/colors.txt` the palette comes from; `None` for vanilla's, or without
/// game data.
#[tauri::command(async)]
pub fn get_map_color_source(game_data: State<'_, GameDataState>) -> Option<String> {
    game_data
        .loaded()
        .and_then(|gd| gd.empires.colors.source.clone())
}

/// Every emblem category and background of the loaded game data's `flags/`; empty without it.
#[tauri::command(async)]
pub fn get_flag_parts(game_data: State<'_, GameDataState>) -> FlagParts {
    listed(&game_data, |gd| FlagParts::from(&*gd.empires.flags))
}

#[tauri::command(async)]
pub fn get_planet_classes(game_data: State<'_, GameDataState>) -> Vec<PlanetClassView> {
    listed(&game_data, |gd| gd.planet_class_views())
}

/// Every terraforming candidate modifier, with what terraforming a planet that has it needs.
#[tauri::command(async)]
pub fn get_terraform_candidates(
    game_data: State<'_, GameDataState>,
) -> Vec<TerraformCandidateView> {
    listed(&game_data, |gd| gd.terraform_candidate_views())
}

#[tauri::command(async)]
pub fn get_starbase_levels(game_data: State<'_, GameDataState>) -> Vec<StarbaseLevelView> {
    listed(&game_data, |gd| {
        gd.structures
            .starbase_levels
            .iter()
            .map(StarbaseLevelView::from)
            .collect()
    })
}

/// Every megastructure type, with its models, placement, offer, effects and construction
/// named.
#[tauri::command(async)]
pub fn get_megastructure_types(game_data: State<'_, GameDataState>) -> Vec<MegastructureView> {
    listed(&game_data, |gd| gd.megastructure_views())
}

/// Every ambient object, with its name, its model's portrait and the initializers that place
/// it. The first call reads each model to find its portrait.
#[tauri::command(async)]
pub fn get_ambient_object_types(game_data: State<'_, GameDataState>) -> Vec<AmbientObjectView> {
    listed(&game_data, |gd| gd.ambient_object_views())
}

#[tauri::command(async)]
pub fn get_ship_sizes(game_data: State<'_, GameDataState>) -> Vec<ShipSizeView> {
    listed(&game_data, |gd| {
        gd.structures
            .ship_sizes
            .iter()
            .map(ShipSizeView::from)
            .collect()
    })
}

#[tauri::command(async)]
pub fn get_country_types(game_data: State<'_, GameDataState>) -> Vec<CountryTypeView> {
    listed(&game_data, |gd| gd.country_type_views())
}

/// The keys of the ages a pre-FTL civilisation goes through, first to last.
#[tauri::command(async)]
pub fn get_pre_ftl_ages(game_data: State<'_, GameDataState>) -> Vec<String> {
    listed(&game_data, |gd| gd.pre_ftl_age_keys())
}

/// Every resource an empire can store, in definition order.
#[tauri::command(async)]
pub fn get_strategic_resources(game_data: State<'_, GameDataState>) -> Vec<StrategicResourceView> {
    listed(&game_data, |gd| gd.strategic_resource_views())
}

/// Every relic, in definition order.
#[tauri::command(async)]
pub fn get_relic_defs(game_data: State<'_, GameDataState>) -> Vec<RelicView> {
    listed(&game_data, |gd| gd.relic_views())
}

/// Every leader class, in definition order.
#[tauri::command(async)]
pub fn get_leader_classes(game_data: State<'_, GameDataState>) -> Vec<LeaderClassView> {
    listed(&game_data, |gd| gd.leader_class_views())
}

/// Every trait a leader can have, in definition order.
#[tauri::command(async)]
pub fn get_leader_traits(game_data: State<'_, GameDataState>) -> Vec<LeaderTraitView> {
    listed(&game_data, |gd| gd.leader_trait_views())
}

/// Every trait a species can have, in definition order.
#[tauri::command(async)]
pub fn get_species_traits(game_data: State<'_, GameDataState>) -> Vec<SpeciesTraitView> {
    listed(&game_data, |gd| gd.species_trait_views())
}

/// Every leader tier, in definition order, whose first is a new leader's.
#[tauri::command(async)]
pub fn get_leader_tiers(game_data: State<'_, GameDataState>) -> Vec<LeaderTierView> {
    listed(&game_data, |gd| gd.leader_tier_views())
}

/// Every council seat, in definition order.
#[tauri::command(async)]
pub fn get_council_positions(game_data: State<'_, GameDataState>) -> Vec<CouncilPositionView> {
    listed(&game_data, |gd| gd.council_position_views())
}

/// Every ethic, in definition order.
#[tauri::command(async)]
pub fn get_ethics(game_data: State<'_, GameDataState>) -> Vec<EthicView> {
    listed(&game_data, |gd| gd.ethic_views())
}

/// Every authority, in definition order.
#[tauri::command(async)]
pub fn get_authorities(game_data: State<'_, GameDataState>) -> Vec<AuthorityView> {
    listed(&game_data, |gd| gd.authority_views())
}

/// Every civic and origin, in definition order.
#[tauri::command(async)]
pub fn get_civics(game_data: State<'_, GameDataState>) -> Vec<CivicView> {
    listed(&game_data, |gd| gd.civic_views())
}

/// Every technology, in definition order.
#[tauri::command(async)]
pub fn get_technologies(game_data: State<'_, GameDataState>) -> Vec<TechnologyView> {
    listed(&game_data, |gd| gd.technology_views())
}

#[tauri::command(async)]
pub fn get_resource_icons(game_data: State<'_, GameDataState>) -> Vec<ResourceIcon> {
    listed(&game_data, |gd| gd.resource_icons())
}

#[tauri::command(async)]
pub fn get_lgate_outcome_mods(game_data: State<'_, GameDataState>) -> Vec<LGateModTouch> {
    listed(&game_data, |gd| gd.lgate_outcome_mods())
}

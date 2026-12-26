//! What the pickers offer from the loaded game data: deposits, modifiers, anomalies, dig sites,
//! models, landscapes and flags.

use sgf_gamedata::choices::AskedBody;
use sgf_gamedata::choices::anomaly::AnomalyChoice;
use sgf_gamedata::choices::deposit::DepositChoice;
use sgf_gamedata::choices::dig_site::DigSiteChoice;
use sgf_gamedata::choices::modifier::ModifierChoice;
use sgf_gamedata::choices::planet_landscapes::PlanetLandscapeChoice;
use sgf_gamedata::choices::planet_models::PlanetModelChoice;
use sgf_gamedata::flag_catalogue::view::{FlagGroupCount, FlagRow, FlagView};
use sgf_gamedata::flag_catalogue::{FlagGroup, FlagLevel};
use tauri::State;

use super::listed;
use crate::state::game_data::GameDataState;

/// Every deposit type but the null one, by key, with its family, its
/// category and whether the game's roll could place it on a body of planet class `class`
/// and `size`, a moon when `moon`, that holds the deposit types `deposits`; empty without
/// game data. Without a `class` none is usual, and without a `size` a type is usual when it
/// fits at any size the class draws.
#[tauri::command(async)]
pub fn get_deposit_choices(
    game_data: State<'_, GameDataState>,
    class: Option<String>,
    size: Option<u32>,
    moon: bool,
    deposits: Vec<String>,
) -> Vec<DepositChoice> {
    listed(&game_data, |gd| {
        let asked = AskedBody {
            class: class.as_deref(),
            size,
            moon,
        };
        gd.deposit_choices(&asked, &deposits)
    })
}

/// Every modifier a planet's page offers to add; empty without game data.
#[tauri::command(async)]
pub fn get_modifier_choices(game_data: State<'_, GameDataState>) -> Vec<ModifierChoice> {
    listed(&game_data, |gd| gd.modifier_choices())
}

/// Every modifier a scenario system's page offers to add, with each of `present`, the
/// modifiers its file already holds, that the install defines; empty without game data.
#[tauri::command(async)]
pub fn get_system_modifier_choices(
    game_data: State<'_, GameDataState>,
    present: Vec<String>,
) -> Vec<ModifierChoice> {
    listed(&game_data, |gd| gd.system_modifier_choices(&present))
}

/// Every anomaly category a planet's page offers to add, each usual when its spawn chance is
/// above zero for a body of `class`, `size` and `moon`; empty without game data.
#[tauri::command(async)]
pub fn get_anomaly_choices(
    game_data: State<'_, GameDataState>,
    class: Option<String>,
    size: Option<u32>,
    moon: bool,
) -> Vec<AnomalyChoice> {
    listed(&game_data, |gd| {
        gd.anomaly_choices(&AskedBody {
            class: class.as_deref(),
            size,
            moon,
        })
    })
}

/// Every archaeological dig site type a planet's page offers to add; empty without game data.
#[tauri::command(async)]
pub fn get_dig_site_choices(game_data: State<'_, GameDataState>) -> Vec<DigSiteChoice> {
    listed(&game_data, |gd| gd.dig_site_choices())
}

/// Every model a planet's page offers, with the classes each is used on; empty without game
/// data.
#[tauri::command(async)]
pub fn get_planet_models(game_data: State<'_, GameDataState>) -> Vec<PlanetModelChoice> {
    listed(&game_data, |gd| gd.planet_model_choices())
}

/// Every landscape a body's page offers, with the classes that show each on their own; empty
/// without game data.
#[tauri::command(async)]
pub fn get_planet_landscapes(game_data: State<'_, GameDataState>) -> Vec<PlanetLandscapeChoice> {
    listed(&game_data, |gd| gd.planet_landscape_choices())
}

/// The flag picker's groups for `level` that hold a flag, with how many each holds; empty
/// without game data.
#[tauri::command(async)]
pub fn get_flag_groups(
    game_data: State<'_, GameDataState>,
    level: FlagLevel,
) -> Vec<FlagGroupCount> {
    listed(&game_data, |gd| gd.flag_groups(level))
}

/// The flags of `level` in `group`, in name order; empty without game data.
#[tauri::command(async)]
pub fn get_flags_in(
    game_data: State<'_, GameDataState>,
    level: FlagLevel,
    group: FlagGroup,
) -> Vec<FlagRow> {
    listed(&game_data, |gd| gd.flags_in(level, &group))
}

/// The flags of `level` whose name or label holds `text`, those that start with it first;
/// empty without game data.
#[tauri::command(async)]
pub fn search_flags(
    game_data: State<'_, GameDataState>,
    level: FlagLevel,
    text: String,
) -> Vec<FlagRow> {
    listed(&game_data, |gd| gd.search_flags(level, &text))
}

/// The flag `name` of `level` with every script that sets, tests or removes it; `None`
/// without game data, and for a name nothing in the playset uses.
#[tauri::command(async)]
pub fn get_flag(
    game_data: State<'_, GameDataState>,
    level: FlagLevel,
    name: String,
) -> Option<FlagView> {
    game_data.loaded().and_then(|gd| gd.flag(level, &name))
}

//! The loaded localisation: the names and texts of keys and of the save's name templates.

use std::collections::HashMap;

use sgf_core::projections::name::NameTemplate;
use sgf_core::views::SgfError;
use tauri::State;

use super::{blocking, listed};
use crate::state::game_data::GameDataState;

/// The localised text of each key the loaded localisation knows; empty without game data.
#[tauri::command(async)]
pub fn get_names(
    game_data: State<'_, GameDataState>,
    keys: Vec<String>,
) -> HashMap<String, String> {
    listed(&game_data, |gd| {
        keys.into_iter()
            .filter_map(|key| gd.loc.get(&key).map(|name| (key, name)))
            .collect()
    })
}

/// The localised text of each key with the game's `£icon£` and `§X`…`§!` markup kept; empty
/// without game data.
#[tauri::command(async)]
pub fn get_game_texts(
    game_data: State<'_, GameDataState>,
    keys: Vec<String>,
) -> HashMap<String, String> {
    listed(&game_data, |gd| {
        keys.into_iter()
            .filter_map(|key| gd.loc.rich(&key).map(|text| (key, text)))
            .collect()
    })
}

/// Each key's localisation entry as written, its `$KEY$` references kept, for a name format
/// the app fills in itself; only the keys the loaded localisation has; empty without game data.
#[tauri::command(async)]
pub fn get_raw_names(
    game_data: State<'_, GameDataState>,
    keys: Vec<String>,
) -> HashMap<String, String> {
    listed(&game_data, |gd| {
        keys.into_iter()
            .filter_map(|key| gd.loc.raw(&key).map(|text| (key, text.to_owned())))
            .collect()
    })
}

/// Each templated name as the game shows it; without game data, its save stand-in.
#[tauri::command]
pub async fn resolve_names(
    game_data: State<'_, GameDataState>,
    names: Vec<NameTemplate>,
) -> Result<Vec<String>, SgfError> {
    let gd = game_data.loaded();
    blocking(move || match gd {
        Some(gd) => names.iter().map(|n| gd.loc.resolve_template(n)).collect(),
        None => names.iter().map(NameTemplate::stand_in).collect(),
    })
    .await
}

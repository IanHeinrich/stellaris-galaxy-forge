//! The save, campaign and scenario listings, and the directories they are found in.

use std::path::{Path, PathBuf};

use sgf_core::archive::{self, GalaxySettings};
use sgf_core::format::scenario::is_painted;
use sgf_core::format::scenario::listings::{self, ScenarioListings};
use sgf_core::library::{self, CampaignListing};
use sgf_core::views::{SaveFile, SgfError};
use sgf_gamedata::install::{discovery, scenarios};
use tauri::{AppHandle, Manager, Runtime};

use super::io_error;
use crate::state::GameDataState;

/// The save directory of the user folder `user_dir`, or of the one the loaded game data read,
/// else of the one the launcher settings of the install (`install_path`, else discovered)
/// name; empty when it has none.
#[tauri::command(async)]
pub fn save_dirs<R: Runtime>(
    app: AppHandle<R>,
    install_path: Option<String>,
    user_dir: Option<String>,
) -> Vec<String> {
    let user_dir = listed_user_dir(&app, install_path, user_dir);
    library::find_save_dirs(user_dir.as_deref())
        .into_iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect()
}

/// Every campaign folder under `dirs` when given, else under the save directory of the user
/// folder [`save_dirs`] finds from `install_path` and `user_dir`, and Steam Cloud's, newest
/// first. One archive is opened per folder, for its newest save.
#[tauri::command]
pub async fn list_campaigns<R: Runtime>(
    app: AppHandle<R>,
    dirs: Option<Vec<String>>,
    install_path: Option<String>,
    user_dir: Option<String>,
) -> Result<Vec<CampaignListing>, SgfError> {
    tauri::async_runtime::spawn_blocking(move || match dirs {
        Some(dirs) => {
            let roots: Vec<(PathBuf, bool)> = dirs
                .into_iter()
                .map(PathBuf::from)
                .map(|dir| {
                    let cloud = library::is_cloud_save(&dir);
                    (dir, cloud)
                })
                .collect();
            library::list_campaigns_in(&roots)
        }
        None => library::list_campaigns(listed_user_dir(&app, install_path, user_dir).as_deref()),
    })
    .await
    .map_err(io_error)
}

/// The user folder a listing reads: `user_dir` when given, else the loaded game data's, else
/// the one the launcher settings of the install (`install_path`, else discovered) name.
fn listed_user_dir<R: Runtime>(
    app: &AppHandle<R>,
    install_path: Option<String>,
    user_dir: Option<String>,
) -> Option<PathBuf> {
    let gd = app.state::<GameDataState>().loaded();
    discovery::user_dir(
        gd.as_deref(),
        user_dir.as_deref().map(Path::new),
        install_path.as_deref().map(Path::new),
    )
    .map(|d| d.path)
}

/// Whether `path` looks like a Stellaris user folder: it holds `mod/`, `dlc_load.json` or
/// `save games/`.
#[tauri::command(async)]
pub fn is_user_dir(path: String) -> bool {
    library::is_user_dir(Path::new(&path))
}

/// Every `.sav` directly in the campaign folder `dir`, newest first.
#[tauri::command]
pub async fn list_campaign_saves(dir: String) -> Result<Vec<SaveFile>, SgfError> {
    tauri::async_runtime::spawn_blocking(move || library::list_campaign_saves(Path::new(&dir)))
        .await
        .map_err(io_error)
}

/// Every static galaxy scenario the game could read, the user's own mods first, then the
/// enabled playset in load order, the installed mods it leaves out, and the install.
/// Without game data only the user's mods and the install are known; `install_path` and
/// `user_dir` override where those are looked for.
#[tauri::command]
pub async fn list_scenarios<R: Runtime>(
    app: AppHandle<R>,
    install_path: Option<String>,
    user_dir: Option<String>,
) -> Result<ScenarioListings, SgfError> {
    let gd = app.state::<GameDataState>().loaded();
    tauri::async_runtime::spawn_blocking(move || {
        let mut diagnostics = Vec::new();
        let roots = scenarios::scenario_roots(
            gd.as_deref(),
            install_path.map(PathBuf::from),
            user_dir.map(PathBuf::from),
            &mut diagnostics,
        );
        ScenarioListings {
            scenarios: listings::list_scenarios_in(&roots),
            diagnostics: diagnostics
                .iter()
                .map(sgf_gamedata::Diagnostic::message)
                .collect(),
        }
    })
    .await
    .map_err(io_error)
}

/// Whether the scenario file at `path` is for Paint a Galaxy, as its listing would say.
#[tauri::command]
pub async fn scenario_painted(path: String) -> Result<bool, SgfError> {
    tauri::async_runtime::spawn_blocking(move || {
        std::fs::read(&path).map(|bytes| is_painted(&bytes))
    })
    .await
    .map_err(io_error)?
    .map_err(io_error)
}

/// The setup screen the save at `path` was started with, read without opening it.
#[tauri::command]
pub async fn save_details(path: String) -> Result<GalaxySettings, SgfError> {
    tauri::async_runtime::spawn_blocking(move || {
        archive::read_galaxy_settings(&path).map_err(SgfError::from)
    })
    .await
    .map_err(io_error)?
}

/// The paths in `paths` that are not a file on disk.
#[tauri::command]
pub async fn missing_paths(paths: Vec<String>) -> Result<Vec<String>, SgfError> {
    tauri::async_runtime::spawn_blocking(move || {
        paths
            .into_iter()
            .filter(|path| !Path::new(path).is_file())
            .collect()
    })
    .await
    .map_err(io_error)
}

/// Whether `path` lies under a Steam Cloud save directory (see `SaveFile::cloud`).
#[tauri::command]
pub fn is_cloud_save(path: String) -> bool {
    library::is_cloud_save(Path::new(&path))
}

/// Every other scenario in the directory of `path`, as file name and header `name`.
#[tauri::command]
pub async fn sibling_scenario_names(path: String) -> Result<Vec<(String, String)>, SgfError> {
    tauri::async_runtime::spawn_blocking(move || listings::sibling_names(Path::new(&path)))
        .await
        .map_err(io_error)
}

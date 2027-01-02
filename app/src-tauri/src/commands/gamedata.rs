//! Loading, reloading and unloading the install's game data, what is known of it before it loads,
//! and the textures and the font read from it.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use sgf_core::message::Message;
use sgf_core::views::{ProgressPhase, SgfError};
use sgf_gamedata::install::discovery;
use sgf_gamedata::textures::TextureView;
use sgf_gamedata::views::{GameDataSummary, PaintModView};
use sgf_gamedata::{GameData, LoadOptions, Meter, Phase, Reading};
use tauri::{AppHandle, Manager, Runtime};

use super::{DONE, blocking, load_error, progress, refit_open_session};
use crate::state::game_data::{GameDataState, TextureState};
use crate::{known_problems, log, watch};

/// Read the install (discovered through Steam unless `install_path` is given) and the
/// mods the playset in the user folder enables (`user_dir`, else the one the install's
/// launcher settings name, else the default), replacing any loaded game data. Emits
/// `sgf://progress`.
#[tauri::command]
pub async fn load_game_data<R: Runtime>(
    app: AppHandle<R>,
    install_path: Option<String>,
    user_dir: Option<String>,
    language: Option<String>,
    mods: Option<bool>,
) -> Result<GameDataSummary, SgfError> {
    let opts = LoadOptions {
        install: install_path.map(PathBuf::from),
        user_dir: user_dir.map(PathBuf::from),
        language: language.unwrap_or_else(|| LoadOptions::default().language),
        mods: mods.unwrap_or(LoadOptions::default().mods),
    };
    let started = Instant::now();
    let task_app = app.clone();
    let gd = blocking(move || {
        let mut report = |reading: Reading| {
            let phase = match reading.phase {
                Phase::Discover => ProgressPhase::Discover,
                Phase::Definitions => ProgressPhase::Definitions,
                Phase::Localisation => ProgressPhase::Localisation,
            };
            progress(&task_app, phase, reading.fraction);
        };
        sgf_gamedata::load(&opts, Meter::new(&mut report)).map_err(load_error)
    })
    .await??;
    blocking(move || {
        let gd = Arc::new(gd);
        app.state::<GameDataState>().store(Some(Arc::clone(&gd)));
        refit_open_session(&app);
        known_problems::follow_install(&app);
        watch::start(&app, &gd);
        log::note(&app, &loaded_line(&gd, started.elapsed()));
        let summary = summary(&app, &gd);
        progress(&app, ProgressPhase::Done, DONE);
        summary
    })
    .await
}

fn loaded_line(gd: &GameData, took: Duration) -> String {
    let mods = log::mods(gd);
    format!(
        "Game data loaded, {:.1} s: {}, in {}, mods ({}){}{}",
        took.as_secs_f64(),
        log::game_version(gd),
        gd.loc.language,
        mods.len(),
        if mods.is_empty() { "" } else { ": " },
        mods.join(", ")
    )
}

#[tauri::command]
pub fn game_data_summary<R: Runtime>(app: AppHandle<R>) -> Option<GameDataSummary> {
    let gd = app.state::<GameDataState>().loaded()?;
    Some(summary(&app, &gd))
}

#[tauri::command]
pub async fn unload_game_data<R: Runtime>(app: AppHandle<R>) -> Result<(), SgfError> {
    blocking(move || {
        watch::stop(&app);
        app.state::<GameDataState>().store(None);
        refit_open_session(&app);
        known_problems::follow_install(&app);
    })
    .await
}

/// Rebuild again after the auto-reload breaker paused the watcher; nothing
/// when no game data is loaded.
#[tauri::command]
pub fn resume_auto_reload<R: Runtime>(app: AppHandle<R>) {
    watch::resume(&app);
}

/// The counts, plus what only the shell knows: the generation and the watcher.
fn summary<R: Runtime>(app: &AppHandle<R>, gd: &GameData) -> GameDataSummary {
    GameDataSummary {
        generation: app.state::<GameDataState>().generation(),
        watch: watch::view(app),
        ..GameDataSummary::from(gd)
    }
}

/// Where Paint a Galaxy is on this machine, from the launcher's files alone, so it is known
/// before game data loads. The files are read in `user_dir` when given, else in the loaded
/// game data's user folder, else in the one the launcher settings of the install
/// (`install_path`, else discovered) name. `None` when the launcher lists no copy, or there
/// is no user folder.
#[tauri::command]
pub async fn paint_mod<R: Runtime>(
    app: AppHandle<R>,
    install_path: Option<String>,
    user_dir: Option<String>,
) -> Result<Option<PaintModView>, SgfError> {
    let gd = app.state::<GameDataState>().loaded();
    blocking(move || {
        PaintModView::find(
            gd.as_deref(),
            user_dir.as_deref().map(Path::new),
            install_path.as_deref().map(Path::new),
        )
    })
    .await
}

/// The language Stellaris is set to: the folder name behind `l_russian` in
/// `pdx_settings.txt`, else `settings.txt`, of the user folder, as `russian`. The folder is
/// the one `load_game_data` would read for the same `install_path` and `user_dir`, never the
/// loaded game data's. `None` when there is no user folder or neither file names a language.
#[tauri::command]
pub async fn stellaris_language(
    install_path: Option<String>,
    user_dir: Option<String>,
) -> Result<Option<String>, SgfError> {
    blocking(move || {
        discovery::stellaris_language(
            user_dir.as_deref().map(Path::new),
            install_path.as_deref().map(Path::new),
        )
    })
    .await
}

/// The font file the map writes empire names in, as base64. `None` without game data, or when
/// the install names no TrueType file for it.
#[tauri::command]
pub async fn get_map_font<R: Runtime>(app: AppHandle<R>) -> Result<Option<String>, SgfError> {
    let gd = app.state::<GameDataState>().loaded();
    blocking(move || gd.and_then(|gd| sgf_gamedata::fonts::map_name_font_base64(&gd.layout))).await
}

/// One view per key, in order, the keys baked side by side; a key that fails carries its error
/// instead of failing the call.
#[tauri::command]
pub async fn get_textures<R: Runtime>(
    app: AppHandle<R>,
    keys: Vec<String>,
) -> Result<Vec<TextureView>, SgfError> {
    blocking(move || {
        let gd = app.state::<GameDataState>().loaded();
        let textures = app.state::<TextureState>();
        match &gd {
            Some(gd) => gd.textures(&textures.0, &keys),
            None => {
                let message = SgfError::no_game_data(Message::new("errors.action.show_art"))
                    .message
                    .to_string();
                keys.iter()
                    .map(|key| TextureView::failed(key, message.clone()))
                    .collect()
            }
        }
    })
    .await
}

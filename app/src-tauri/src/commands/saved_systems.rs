//! My systems: the systems the player saved to a list of the app's own, kept from the open save
//! and added to it or another.

use std::path::PathBuf;
use std::sync::Arc;

use sgf_core::message::Message;
use sgf_core::ops::{BodyName, LaneEnd, Op, OpError};
use sgf_core::saved_system::library::{Library, LibraryError, Skipped, file_name};
use sgf_core::saved_system::{LeftBehind, SavedSystem, today};
use sgf_core::session::Session;
use sgf_core::views::{EditResult, ErrorKind, SgfError};
use sgf_gamedata::GameData;
use sgf_gamedata::generate::{PlacedSystem, shown};
use sgf_gamedata::saved_systems::{self, SavedSystemPick, name_text};
use tauri::{AppHandle, Manager, Runtime};

use super::{applied, blocking, game_data, require, with_capable, with_open, with_session};
use crate::log;
use crate::state::game_data::GameDataState;
use crate::state::saved_systems::SavedSystems;
use crate::views::{ImportedSystem, SavedSystemList, SavedSystemPreview};

const ADD_A_SYSTEM: &str = "errors.action.add_system";
const NO_SAVED_SYSTEMS: &str = "errors.app.no_saved_systems";

/// The player's list, and the loaded game data to read its names with.
struct Listed {
    library: Arc<Library>,
    gd: Option<Arc<GameData>>,
}

impl Listed {
    fn reads(&self) -> impl Fn(&BodyName) -> String {
        |name| name_text(self.gd.as_deref(), name)
    }

    fn pick(&self, id: String, saved: &SavedSystem) -> SavedSystemPick {
        SavedSystemPick::of(self.gd.as_deref(), id, saved)
    }
}

/// Run `f` over the player's list on the blocking pool, without the session lock.
async fn with_list<R: Runtime, T: Send + 'static>(
    app: &AppHandle<R>,
    f: impl FnOnce(&Listed) -> Result<T, LibraryError> + Send + 'static,
) -> Result<T, SgfError> {
    let no_folder = || Message::new("errors.app.no_settings_folder");
    let library = app.state::<SavedSystems>().library();
    let list = Listed {
        library: library.ok_or_else(|| SgfError::new(ErrorKind::Io, no_folder()))?,
        gd: app.state::<GameDataState>().loaded(),
    };
    Ok(blocking(move || f(&list)).await??)
}

/// Every system the player saved, and why each file that can't be read is not among them. Such a
/// file is left alone, and logged once a run for each reason.
/// Without game data, none has anything missing and each class reads as its key.
#[tauri::command]
pub async fn get_saved_systems<R: Runtime>(app: AppHandle<R>) -> Result<SavedSystemList, SgfError> {
    let (systems, skipped) = with_list(&app, |list| {
        let listing = list.library.list()?;
        let systems = listing.systems.into_iter();
        let picks = systems.map(|system| list.pick(system.id, &system.saved));
        Ok((picks.collect(), listing.skipped))
    })
    .await?;
    for new in app.state::<SavedSystems>().newly_skipped(&skipped) {
        log::note(&app, &format!("My systems: {}", new.message()));
    }
    let unread = skipped.iter().map(Skipped::message).collect();
    Ok(SavedSystemList { systems, unread })
}

/// System `system` of the open save, with its unsaved edits, as a file keeps it, and what the
/// file leaves behind.
async fn kept<R: Runtime>(
    app: AppHandle<R>,
    system: u32,
) -> Result<(SavedSystem, Vec<LeftBehind>), SgfError> {
    let gd = app.state::<GameDataState>().loaded();
    with_open(app, move |session| {
        Ok(saved_systems::keep(
            gd.as_deref(),
            session,
            system,
            today(),
        )?)
    })
    .await
}

/// What `save_system` would keep of system `system` of the open save and what it would not.
/// Refused in a scenario or a save from before 4.0, and for a system no file can hold.
#[tauri::command]
pub async fn preview_saved_system<R: Runtime>(
    app: AppHandle<R>,
    system: u32,
) -> Result<SavedSystemPreview, SgfError> {
    let (saved, left) = kept(app.clone(), system).await?;
    let gd = app.state::<GameDataState>().loaded();
    blocking(move || SavedSystemPreview {
        summary: saved_systems::summary(gd.as_deref(), &saved.system),
        name: saved.system.name,
        left,
    })
    .await
}

/// Save system `system` of the open save, with its unsaved edits, to the player's list, named
/// `name` when given, in place of the saved system `replace` when given. When another saved
/// system has its name, it gets the next number. Refused as `preview_saved_system` refuses, for a
/// name no system can have, and when `replace` is gone or its file can no longer be read.
#[tauri::command]
pub async fn save_system<R: Runtime>(
    app: AppHandle<R>,
    system: u32,
    name: Option<String>,
    replace: Option<String>,
) -> Result<SavedSystemPick, SgfError> {
    let (saved, _) = kept(app.clone(), system).await?;
    with_list(&app, move |list| {
        let (name, replace) = (name.as_deref(), replace.as_deref());
        let listed = (list.library).save(saved, name, replace, list.reads())?;
        Ok(list.pick(listed.id, &listed.saved))
    })
    .await
}

/// Name the saved system `id` `name`; its id stays. Refused when another saved system has that
/// name, and for one no system can have.
#[tauri::command]
pub async fn rename_saved_system<R: Runtime>(
    app: AppHandle<R>,
    id: String,
    name: String,
) -> Result<(), SgfError> {
    with_list(&app, move |list| {
        list.library.rename(&id, &name, list.reads())
    })
    .await
}

/// Delete the saved system `id` and its file, refused when that can no longer be read.
#[tauri::command]
pub async fn delete_saved_system<R: Runtime>(
    app: AppHandle<R>,
    id: String,
) -> Result<(), SgfError> {
    with_list(&app, move |list| list.library.delete(&id)).await
}

/// Write the saved system `id` to the file the player picked at `path`, over one already there.
/// Refused in the folder of the list.
#[tauri::command]
pub async fn export_saved_system<R: Runtime>(
    app: AppHandle<R>,
    id: String,
    path: PathBuf,
) -> Result<(), SgfError> {
    with_list(&app, move |list| list.library.export(&id, &path)).await
}

/// Add the system in each file of `paths` to the player's list, one answer a file, in their
/// order. One whose name another saved system has gets the next number. A file that can't be
/// added stops none of the others.
#[tauri::command]
pub async fn import_saved_systems<R: Runtime>(
    app: AppHandle<R>,
    paths: Vec<PathBuf>,
) -> Result<Vec<ImportedSystem>, SgfError> {
    with_list(&app, move |list| {
        let import = |path: &PathBuf| {
            let file = file_name(path);
            match list.library.import(path, list.reads()) {
                Ok(added) => ImportedSystem::Added { file, id: added.id },
                Err(e) => ImportedSystem::Refused {
                    file,
                    reason: e.message(),
                },
            }
        };
        Ok(paths.iter().map(import).collect())
    })
    .await
}

/// The op that adds `saved` to `session`'s save at `at`, joined by a lane to each of `links`.
fn add_op(
    gd: &GameData,
    session: &Session,
    saved: &SavedSystem,
    at: (f64, f64),
    links: &[u32],
) -> Result<Op, OpError> {
    let lanes: Vec<(LaneEnd, LaneEnd)> = links
        .iter()
        .map(|&system| (LaneEnd::New { index: 0 }, LaneEnd::Held { system }))
        .collect();
    saved_systems::add_op(Some(gd), session, saved, at, None, &lanes)
}

/// The system `add_saved_system` adds from the same arguments, as the open save shows it once it
/// is added. Nothing is written.
#[tauri::command]
pub async fn show_saved_system<R: Runtime>(
    app: AppHandle<R>,
    id: String,
    x: f64,
    y: f64,
) -> Result<Vec<PlacedSystem>, SgfError> {
    let gd = game_data(&app, ADD_A_SYSTEM)?;
    let saved = with_list(&app, move |list| list.library.read(&id)).await?;
    with_session(app, move |guard| {
        let session = require(guard.as_ref(), |c| c.added_systems, NO_SAVED_SYSTEMS)?;
        let op = add_op(&gd, session, &saved, (x, y), &[])?;
        Ok(shown(&gd, session, op)?)
    })
    .await
}

/// Add the saved system `id` to the open save at (`x`, `y`), joined by a lane to each of `links`,
/// systems the save holds, as one step. An id naming no system refuses the add with nothing
/// applied. What of it the install lacks is added all the same.
#[tauri::command]
pub async fn add_saved_system<R: Runtime>(
    app: AppHandle<R>,
    id: String,
    x: f64,
    y: f64,
    links: Vec<u32>,
) -> Result<EditResult, SgfError> {
    let gd = game_data(&app, ADD_A_SYSTEM)?;
    let saved = with_list(&app, move |list| list.library.read(&id)).await?;
    with_capable(
        app,
        |c| c.added_systems,
        NO_SAVED_SYSTEMS,
        move |mut session| {
            let op = add_op(&gd, &session, &saved, (x, y), &links)?;
            applied(&mut session, op)
        },
    )
    .await
}

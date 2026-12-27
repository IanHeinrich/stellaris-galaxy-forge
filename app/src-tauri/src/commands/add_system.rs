//! Rolling a star system from the install's rules and writing it into the open save, and
//! deleting the systems added this session.

use sgf_core::message::Message;
use sgf_core::ops::{LaneEnd, Op};
use sgf_core::views::{EditResult, ErrorKind, SgfError};
use sgf_gamedata::generate::multi_star::{self, Arrangement, StarType};
use sgf_gamedata::generate::picks::StarClassPick;
use sgf_gamedata::generate::summary::{self, AddSystemPicks, ClusterPick, SpecialPick};
use sgf_gamedata::generate::{
    self, BuiltSystem, ClusterRoll, ForSaveError, Pick, PlacedSystem, Placing, SystemAsk,
    SystemPick,
};
use tauri::{AppHandle, Runtime, State};

use super::{applied, blocking, game_data, listed, require, with_capable, with_session};
use crate::state::game_data::GameDataState;

const ADD_A_SYSTEM: &str = "errors.action.add_system";
const NO_ROLLS: &str = "errors.app.no_rolls";
const NO_BULK_ADD: &str = "errors.app.no_bulk_add";
const NO_SPECIAL: &str = "errors.app.no_special";
const NO_ADDED: &str = "errors.app.no_added";
const NONE_ADDED: &str = "errors.app.none_added";
const NO_BUILT: &str = "errors.app.no_built";

/// Roll a system at (`x`, `y`) from `seed` as `pick` asks, named from the save's pool of unused
/// star names, and add it to the open save in one step, joined by a lane to each of `links`,
/// systems the save holds. An id naming no system refuses the add with nothing applied.
#[tauri::command]
pub async fn add_random_system<R: Runtime>(
    app: AppHandle<R>,
    seed: u64,
    x: f64,
    y: f64,
    pick: SystemPick,
    links: Vec<u32>,
) -> Result<EditResult, SgfError> {
    let gd = game_data(&app, ADD_A_SYSTEM)?;
    with_capable(
        app,
        |c| c.added_systems,
        NO_ROLLS,
        move |mut session| {
            let placing = Placing::System { pick };
            let op = placing.op(&gd, &session, seed, (x, y), false, &of_one(links))?;
            applied(&mut session, op)
        },
    )
    .await
}

/// `links` as lanes from the one system an add makes.
fn of_one(links: Vec<u32>) -> Vec<(usize, u32)> {
    links.into_iter().map(|system| (0, system)).collect()
}

/// The systems the Add a system window's choice `placing` adds at (`x`, `y`) from `seed`, a
/// cluster's home first, as the document shows each once they are added: what
/// `add_random_system`, `add_special_system` and `add_special_cluster` add from the same
/// arguments. Nothing is written.
#[tauri::command]
pub async fn show_new_systems<R: Runtime>(
    app: AppHandle<R>,
    seed: u64,
    x: f64,
    y: f64,
    placing: Placing,
    extras: bool,
) -> Result<Vec<PlacedSystem>, SgfError> {
    let gd = game_data(&app, ADD_A_SYSTEM)?;
    with_session(app, move |guard| {
        let session = require(guard.as_ref(), |c| c.bulk_add_systems, NO_SPECIAL)?;
        Ok(placing.shown(&gd, session, seed, (x, y), extras)?)
    })
    .await
}

/// Roll a system at each of `systems` as its pick asks, all from `seed`, named from one draw so
/// no two share a name, and add them with `lanes` to the open save as one `Batch` described as
/// `description`. The first is the system `add_random_system` rolls from the same seed.
#[tauri::command]
pub async fn add_random_systems<R: Runtime>(
    app: AppHandle<R>,
    seed: u64,
    systems: Vec<SystemAsk>,
    lanes: Vec<(LaneEnd, LaneEnd)>,
    description: Message,
) -> Result<EditResult, SgfError> {
    let gd = game_data(&app, ADD_A_SYSTEM)?;
    with_capable(
        app,
        |c| c.bulk_add_systems,
        NO_BULK_ADD,
        move |mut session| {
            let op = generate::systems_op(&gd, &session, seed, &systems, &lanes, description)?;
            applied(&mut session, op)
        },
    )
    .await
}

/// Build a system of the special layout `layout` at (`x`, `y`) from `seed`, and add it to the
/// open save with what its script plants beside its bodies, as one `Batch`: the planet flags
/// and global event targets always, the anomalies and dig sites when `extras`. It takes the
/// layout's fixed name unless a system of the save holds it, and a name from the pool
/// otherwise. A capped layout the galaxy already has is placed all the same. A scenario takes
/// a system statement naming the layout as its initializer, and `extras` says nothing. Each
/// of `links`, a system the document holds, is joined to the new one by a lane in the same
/// step; an id naming no system refuses the add with nothing applied.
#[tauri::command]
pub async fn add_special_system<R: Runtime>(
    app: AppHandle<R>,
    seed: u64,
    x: f64,
    y: f64,
    layout: String,
    extras: bool,
    links: Vec<u32>,
) -> Result<EditResult, SgfError> {
    let gd = game_data(&app, ADD_A_SYSTEM)?;
    with_capable(
        app,
        |c| c.bulk_add_systems,
        NO_SPECIAL,
        move |mut session| {
            let pick = SystemPick::Layout { layout };
            let placing = Placing::System { pick };
            let op = placing.op(&gd, &session, seed, (x, y), extras, &of_one(links))?;
            applied(&mut session, op)
        },
    )
    .await
}

/// The Special menu's cluster `cluster` rolled from `seed` with its home at (`x`, `y`), as
/// `add_special_cluster` adds it from the same arguments: each system's layout, name, place
/// and star class, why the add refuses its place, and the lanes between them. Nothing is
/// written; another seed places and rolls them again.
#[tauri::command]
pub async fn roll_special_cluster<R: Runtime>(
    app: AppHandle<R>,
    seed: u64,
    x: f64,
    y: f64,
    cluster: String,
) -> Result<ClusterRoll, SgfError> {
    let gd = game_data(&app, ADD_A_SYSTEM)?;
    with_session(app, move |guard| {
        let session = require(guard.as_ref(), |c| c.bulk_add_systems, NO_SPECIAL)?;
        let rolled = generate::roll_cluster(&gd, session, seed, (x, y), &cluster)?;
        Ok(rolled.view(&gd))
    })
    .await
}

/// Add the Special menu's cluster `cluster`, rolled from `seed` with its home at (`x`, `y`)
/// as `roll_special_cluster` previews it, as one `Batch` with the lanes between its systems.
/// A save takes each system as `add_special_system` does, with the anomalies, dig sites and
/// megastructures of all of them when `extras`; a scenario takes a statement naming each
/// one's initializer, and `extras` says nothing. Each of `links`, an index into the roll's
/// systems and a system the document holds, is a lane laid after the cluster's own. Refused
/// with nothing applied when a system's place is refused, or a link names no system.
#[tauri::command]
pub async fn add_special_cluster<R: Runtime>(
    app: AppHandle<R>,
    seed: u64,
    x: f64,
    y: f64,
    cluster: String,
    extras: bool,
    links: Vec<(usize, u32)>,
) -> Result<EditResult, SgfError> {
    let gd = game_data(&app, ADD_A_SYSTEM)?;
    with_capable(
        app,
        |c| c.bulk_add_systems,
        NO_SPECIAL,
        move |mut session| {
            let placing = Placing::Cluster { cluster };
            let op = placing.op(&gd, &session, seed, (x, y), extras, &links)?;
            applied(&mut session, op)
        },
    )
    .await
}

/// The Special menu's layouts for the open document, each with its card, in a scenario as in a
/// save: what `get_add_system_picks` lists as its `special`.
#[tauri::command]
pub async fn get_special_layouts<R: Runtime>(
    app: AppHandle<R>,
) -> Result<Vec<SpecialPick>, SgfError> {
    let gd = game_data(&app, ADD_A_SYSTEM)?;
    with_session(app, move |guard| {
        let session = require(guard.as_ref(), |c| c.bulk_add_systems, NO_SPECIAL)?;
        Ok(summary::special_picks(&gd, session))
    })
    .await
}

/// The Special menu's clusters for the open document, each with its card, in a scenario as
/// in a save: what `get_add_system_picks` lists as its `clusters`.
#[tauri::command]
pub async fn get_special_clusters<R: Runtime>(
    app: AppHandle<R>,
) -> Result<Vec<ClusterPick>, SgfError> {
    let gd = game_data(&app, ADD_A_SYSTEM)?;
    with_session(app, move |guard| {
        let session = require(guard.as_ref(), |c| c.bulk_add_systems, NO_SPECIAL)?;
        Ok(summary::cluster_picks(&gd, session))
    })
    .await
}

/// Roll the added save system `system` again from `seed` as `pick` asks, keeping its name,
/// position and lanes: one `ReplaceSystemFromSpec`.
#[tauri::command]
pub async fn reroll_system<R: Runtime>(
    app: AppHandle<R>,
    system: u32,
    seed: u64,
    pick: SystemPick,
) -> Result<EditResult, SgfError> {
    let gd = game_data(&app, ADD_A_SYSTEM)?;
    with_capable(
        app,
        |c| c.added_systems,
        NO_ROLLS,
        move |mut session| {
            let pick = pick.for_reroll(&gd, &session, system)?;
            let spec = generate::reroll(&gd, &session, seed, system, &pick)?;
            applied(&mut session, Op::ReplaceSystemFromSpec { system, spec })
        },
    )
    .await
}

/// Refuses a document that takes no built systems. The session is free again after it, so what
/// only the game data answers holds nothing up.
async fn takes_built<R: Runtime>(app: AppHandle<R>) -> Result<(), SgfError> {
    with_session(app, |guard| {
        require(guard.as_ref(), |c| c.added_systems, NO_BUILT).map(drop)
    })
    .await
}

/// The plain layouts of more than one star the builder arranges stars in, each with its
/// shape, its share of the draw among the layouts of as many stars, and where its stars stand.
#[tauri::command]
pub async fn get_star_arrangements<R: Runtime>(
    app: AppHandle<R>,
) -> Result<Vec<Arrangement>, SgfError> {
    let gd = game_data(&app, ADD_A_SYSTEM)?;
    takes_built(app).await?;
    blocking(move || multi_star::arrangements(&gd)).await
}

/// Every star type a slot of the builder offers, the ones a galaxy draws first.
#[tauri::command]
pub async fn get_star_types<R: Runtime>(app: AppHandle<R>) -> Result<Vec<StarType>, SgfError> {
    let gd = game_data(&app, ADD_A_SYSTEM)?;
    takes_built(app).await?;
    blocking(move || multi_star::star_types(&gd)).await
}

/// The star class a system of `stars`, in slot order, is filed under. Refused for no stars and
/// for a slot that is no star.
#[tauri::command]
pub async fn file_star_class<R: Runtime>(
    app: AppHandle<R>,
    stars: Vec<String>,
) -> Result<String, SgfError> {
    let gd = game_data(&app, ADD_A_SYSTEM)?;
    takes_built(app).await?;
    blocking(move || {
        let filed = multi_star::file_star_class(&gd, &stars, None)
            .map_err(|e| SgfError::from(ForSaveError::from(e)))?;
        Ok(filed.class)
    })
    .await?
}

/// Build a system at (`x`, `y`) from `seed` in the plain layout `layout` with the planet
/// classes `stars` in its star slots, in order, filed under `star_class` when given and else
/// as `file_star_class` files the stars, with planets rolled at that class's odds when
/// `planets`, and add it to the open save as one step, named from the save's pool.
/// Each of `links`, a system the save holds, is joined to the new one by a lane in the same
/// step. Refused with nothing applied in a scenario, for a layout that is not plain, a count
/// of stars other than its slots, and a link naming no system.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn add_built_system<R: Runtime>(
    app: AppHandle<R>,
    seed: u64,
    x: f64,
    y: f64,
    layout: String,
    stars: Vec<String>,
    star_class: Option<String>,
    planets: bool,
    links: Vec<u32>,
) -> Result<EditResult, SgfError> {
    let gd = game_data(&app, ADD_A_SYSTEM)?;
    with_capable(
        app,
        |c| c.added_systems,
        NO_BUILT,
        move |mut session| {
            let pick = Pick::Built(BuiltSystem {
                layout,
                stars,
                star_class,
                planets,
            });
            let op = generate::joined_op(&gd, &session, seed, (x, y), &pick, false, &links)?;
            applied(&mut session, op)
        },
    )
    .await
}

/// Delete the systems among `ids` added to the open save this session as one `RemoveSystems`,
/// leaving the file's own systems among them alone.
#[tauri::command]
pub async fn remove_added_systems<R: Runtime>(
    app: AppHandle<R>,
    ids: Vec<u32>,
) -> Result<EditResult, SgfError> {
    with_capable(
        app,
        |c| c.added_systems,
        NO_ADDED,
        move |mut session| {
            let added = generate::added_among(&session, ids);
            if added.is_empty() {
                return Err(SgfError::new(ErrorKind::Op, Message::new(NONE_ADDED)));
            }
            applied(&mut session, Op::RemoveSystems { systems: added })
        },
    )
    .await
}

/// Everything the Add system menu offers for the open save, each with what it can produce:
/// Random, each star class, and the Special menu's layouts with their marks.
#[tauri::command]
pub async fn get_add_system_picks<R: Runtime>(
    app: AppHandle<R>,
) -> Result<AddSystemPicks, SgfError> {
    let gd = game_data(&app, ADD_A_SYSTEM)?;
    with_session(app, move |guard| {
        let session = require(guard.as_ref(), |c| c.added_systems, NO_ROLLS)?;
        Ok(summary::add_system_picks(&gd, session))
    })
    .await
}

/// The star classes a rolled system can have, each with its localised name, in the order the
/// install's layouts name them; empty without game data.
#[tauri::command(async)]
pub fn get_generator_star_classes(game_data: State<'_, GameDataState>) -> Vec<StarClassPick> {
    listed(&game_data, |gd| gd.star_class_picks())
}

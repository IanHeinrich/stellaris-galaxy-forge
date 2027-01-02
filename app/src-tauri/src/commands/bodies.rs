//! The planets and moons of the open save: a body's own page, where planets may move and copies
//! of them to paste.

use sgf_core::entity::{self, PlanetPage};
use sgf_core::ops::{NewBody, Op};
use sgf_core::session::SessionError;
use sgf_core::views::details::SystemDetails;
use sgf_core::views::{OrbitPlacement, PlanetMoveCheck, PlanetMoveTargets, SgfError};
use tauri::{AppHandle, Manager, Runtime};

use super::{opened, with_open, with_session};
use crate::state::game_data::GameDataState;

/// A save body's own Overview; `not_found` on a scenario, whose planets have no entities. With
/// game data loaded it says what the body's colony loses in each class it may become.
#[tauri::command]
pub async fn get_planet_page<R: Runtime>(
    app: AppHandle<R>,
    id: u32,
) -> Result<PlanetPage, SgfError> {
    let gd = app.state::<GameDataState>().loaded();
    with_open(app, move |session| {
        let mut page = entity::get_planet_page(session.doc(), id)?;
        if let Some(gd) = gd {
            page.class_losses = gd.class_losses(session.doc(), &page)?;
        }
        Ok(page)
    })
    .await
}

/// Save body `id` and its moons as the details of a system that lists only them, for a body
/// its system's details don't list: the system the body names, else `system`. Resolved
/// through the install's definitions when game data is loaded, else by guessing from the
/// keys. `None` for a scenario, and for a planet the save doesn't hold.
#[tauri::command]
pub async fn get_unlisted_body<R: Runtime>(
    app: AppHandle<R>,
    id: u32,
    system: u32,
) -> Result<Option<SystemDetails>, SgfError> {
    with_session(app.clone(), move |guard| {
        let session = opened(&guard)?;
        let gd = app.state::<GameDataState>().loaded();
        let resolver = sgf_gamedata::resolver(gd.as_deref());
        let Some(mut alone) = session
            .unlisted_body(id, system, resolver, gd.is_some())
            .map_err(SessionError::from)?
        else {
            return Ok(None);
        };
        let star = session
            .system(alone.id)
            .map(|s| s.star_class.clone())
            .unwrap_or_default();
        drop(guard);
        if let Some(gd) = gd.as_deref() {
            gd.resolve_save_bodies(&mut alone, &star);
        }
        Ok(Some(alone))
    })
    .await
}

/// Where the save planets `planets` may move together, and which of them cannot move.
#[tauri::command]
pub async fn planet_move_targets<R: Runtime>(
    app: AppHandle<R>,
    planets: Vec<u32>,
) -> Result<PlanetMoveTargets, SgfError> {
    with_open(app, move |session| {
        Ok(session
            .save("errors.doing.move_planets")?
            .planet_move_targets(&planets))
    })
    .await
}

/// Why moving `planets` to system `to` would be refused, or else the colonies and stations
/// it takes into another country's system. The session is left as it was.
#[tauri::command]
pub async fn planet_move_check<R: Runtime>(
    app: AppHandle<R>,
    planets: Vec<u32>,
    to: u32,
    at: Option<OrbitPlacement>,
) -> Result<PlanetMoveCheck, SgfError> {
    with_open(app, move |session| {
        Ok(session
            .save("errors.doing.move_planets")?
            .planet_move_check(&planets, to, at))
    })
    .await
}

/// The op that moves `planets` to system `to`, for `apply_op`.
#[tauri::command]
pub async fn planet_move_op<R: Runtime>(
    app: AppHandle<R>,
    planets: Vec<u32>,
    to: u32,
    at: Option<OrbitPlacement>,
) -> Result<Op, SgfError> {
    with_open(app, move |session| {
        Ok(session
            .save("errors.doing.move_planets")?
            .planet_move_op(&planets, to, at)?)
    })
    .await
}

/// The save bodies `bodies` as specs the app keeps to paste, each planet with its moons.
#[tauri::command]
pub async fn copy_bodies<R: Runtime>(
    app: AppHandle<R>,
    bodies: Vec<u32>,
) -> Result<Vec<NewBody>, SgfError> {
    with_open(app, move |session| {
        Ok(session
            .save("errors.doing.copy_planets")?
            .copy_bodies(&bodies)?)
    })
    .await
}

/// The op that pastes `copies` into system `system`, a single copy at `at` when given, for
/// `apply_op`.
#[tauri::command]
pub async fn paste_bodies_op<R: Runtime>(
    app: AppHandle<R>,
    system: u32,
    copies: Vec<NewBody>,
    at: Option<OrbitPlacement>,
) -> Result<Op, SgfError> {
    with_open(app, move |session| {
        Ok(session
            .save("errors.doing.paste_planets")?
            .paste_bodies_op(system, &copies, at)?)
    })
    .await
}

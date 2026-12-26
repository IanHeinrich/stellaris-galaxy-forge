//! The planets and moons of the open save: a body's own page, where planets may move, copies of
//! them to paste, and rolling a new one from the install's rules.

use sgf_core::entity::{self, PlanetPage};
use sgf_core::ops::{NewBody, Op};
use sgf_core::session::SessionError;
use sgf_core::views::details::SystemDetails;
use sgf_core::views::{OrbitPlacement, PlanetMoveCheck, PlanetMoveTargets, SgfError};
use sgf_gamedata::generate::picks::BodyClassPick;
use sgf_gamedata::generate::{self, BodyAsk};
use tauri::{AppHandle, Manager, Runtime, State};

use super::{game_data, listed, opened, with_capable, with_open, with_session};
use crate::state::game_data::GameDataState;
use crate::views::Added;

const NO_ADDED_BODIES: &str = "errors.app.no_added_bodies";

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

/// Roll a body from `seed` and add it to system `system` of the open save as one
/// `AddBody`, `radius` from what it orbits at `angle` degrees: a moon of `parent` when
/// given, else a planet. It is of `class` when given and a class drawn at its orbit when not,
/// of `size` when given and one drawn from its class's range when not, with the deposits it
/// rolls at the save's Resource Abundance.
#[allow(clippy::too_many_arguments)]
#[tauri::command]
pub async fn add_body<R: Runtime>(
    app: AppHandle<R>,
    system: u32,
    parent: Option<u32>,
    class: Option<String>,
    size: Option<u32>,
    radius: f64,
    angle: f64,
    seed: u64,
) -> Result<Added, SgfError> {
    let gd = game_data(
        &app,
        if parent.is_some() {
            "errors.action.add_moon"
        } else {
            "errors.action.add_planet"
        },
    );
    let ask = BodyAsk {
        system,
        parent,
        class,
        size,
        at: OrbitPlacement { radius, angle },
        name: None,
    };
    with_capable(
        app,
        |c| c.add_bodies,
        NO_ADDED_BODIES,
        move |mut session| {
            let gd = gd?;
            let op = generate::body_for_save(&gd, &session, seed, ask)?;
            let result = session.apply(op)?;
            Ok(Added::of(&session, result))
        },
    )
    .await
}

/// The classes a planet, or with `moon` a moon, added to a save may take, each with its
/// localised name and the sizes a random one is drawn from, by name; empty without game data.
#[tauri::command(async)]
pub fn get_body_classes(game_data: State<'_, GameDataState>, moon: bool) -> Vec<BodyClassPick> {
    listed(&game_data, |gd| gd.body_class_picks(moon))
}

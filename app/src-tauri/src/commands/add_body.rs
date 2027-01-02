//! Rolling a planet or moon from the install's rules: the classes it may take, a look at it in
//! its system, and writing it into the open save.

use sgf_core::views::{OrbitPlacement, SgfError};
use sgf_gamedata::generate::picks::BodyClassPick;
use sgf_gamedata::generate::{self, BodyAsk, BodyLook, PlacedBody};
use tauri::{AppHandle, Runtime, State};

use super::{game_data, listed, require, with_capable, with_session};
use crate::state::game_data::GameDataState;
use crate::views::Added;

const NO_ADDED_BODIES: &str = "errors.app.no_added_bodies";

/// What an add is called where game data is missing, a moon's with `parent`.
fn action(parent: Option<u32>) -> &'static str {
    if parent.is_some() {
        "errors.action.add_moon"
    } else {
        "errors.action.add_planet"
    }
}

/// Roll a body from `seed` and add it to system `system` of the open save as one
/// `AddBody`, `radius` from what it orbits at `angle` degrees: a moon of `parent` when
/// given, else a planet. It is of `class` when given and a class drawn at its orbit when not,
/// of `size` when given and one drawn from its class's range when not, with the deposits it
/// rolls at the save's Resource Abundance, and looks as `look` says.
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
    look: Option<BodyLook>,
) -> Result<Added, SgfError> {
    let gd = game_data(&app, action(parent));
    let ask = BodyAsk {
        system,
        parent,
        class,
        size,
        at: OrbitPlacement { radius, angle },
        name: None,
        look,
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

/// The system with the body `add_body` adds from the same arguments, as the save shows it once
/// the body is added. Nothing is written.
#[allow(clippy::too_many_arguments)]
#[tauri::command]
pub async fn show_new_body<R: Runtime>(
    app: AppHandle<R>,
    system: u32,
    parent: Option<u32>,
    class: Option<String>,
    size: Option<u32>,
    radius: f64,
    angle: f64,
    seed: u64,
    look: Option<BodyLook>,
) -> Result<PlacedBody, SgfError> {
    let gd = game_data(&app, action(parent));
    let ask = BodyAsk {
        system,
        parent,
        class,
        size,
        at: OrbitPlacement { radius, angle },
        name: None,
        look,
    };
    with_session(app, move |guard| {
        let session = require(guard.as_ref(), |c| c.add_bodies, NO_ADDED_BODIES)?;
        Ok(generate::body_shown(&*gd?, session, seed, ask)?)
    })
    .await
}

/// The classes a planet, or with `moon` a moon, added to a save may take, each with its
/// localised name and the sizes a random one is drawn from, by name; empty without game data.
#[tauri::command(async)]
pub fn get_body_classes(game_data: State<'_, GameDataState>, moon: bool) -> Vec<BodyClassPick> {
    listed(&game_data, |gd| gd.body_class_picks(moon))
}

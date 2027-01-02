//! Placing a nebula in the open document, named as the game names a galaxy's own.

use sgf_core::ops::Op;
use sgf_core::views::{EditResult, SgfError};
use sgf_gamedata::generate::naming;
use tauri::{AppHandle, Manager, Runtime};

use super::{applied, with_open_mut};
use crate::state::game_data::GameDataState;

/// Add a nebula at (`x`, `y`) with `radius` as one `AddNebula`, named from `seed` as
/// [`naming::nebula_name`] names it.
#[tauri::command]
pub async fn add_nebula<R: Runtime>(
    app: AppHandle<R>,
    seed: u64,
    x: f64,
    y: f64,
    radius: f64,
) -> Result<EditResult, SgfError> {
    let gd = app.state::<GameDataState>().loaded();
    with_open_mut(app, move |mut session| {
        let name = naming::nebula_name(&session, gd.as_deref(), seed);
        applied(
            &mut session,
            Op::AddNebula {
                x,
                y,
                radius,
                name: Some(name),
            },
        )
    })
    .await
}

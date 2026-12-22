//! A pre-FTL civilisation of the open save: the ops that move it to another age and take it
//! out of the galaxy, built from the game's scripts.

use sgf_core::ops::Op;
use sgf_core::views::SgfError;
use tauri::{AppHandle, Runtime};

use super::{game_data, with_open};

/// The `SetPreFtlAge` moving country `country` to `age` with what the game brings with that
/// age, for `apply_op`. See `Op::SetPreFtlAge` for what applying it refuses.
#[tauri::command]
pub async fn pre_ftl_age_op<R: Runtime>(
    app: AppHandle<R>,
    country: u32,
    age: String,
) -> Result<Op, SgfError> {
    let gd = game_data(&app, "errors.action.set_pre_ftl_age")?;
    with_open(app, move |session| {
        Ok(gd.set_pre_ftl_age(session, country, &age).op)
    })
    .await
}

/// The `DeletePreFtl` taking country `country` out of the galaxy and leaving its homeworld as a
/// civilisation that destroys itself does, for `apply_op`. See `Op::DeletePreFtl` for what
/// applying it refuses.
#[tauri::command]
pub async fn nuke_pre_ftl_op<R: Runtime>(app: AppHandle<R>, country: u32) -> Result<Op, SgfError> {
    let gd = game_data(&app, "errors.action.leave_tomb_world")?;
    with_open(app, move |session| {
        Ok(gd.delete_pre_ftl(session, country, true).op)
    })
    .await
}

//! Adding a ring world round the star of a system of the open save, whole, with each quadrant
//! at the stage the player picks, and what clearing the system for it would take.

use sgf_core::views::{MegastructureAdds, RingWorldClearing, SgfError};
use sgf_gamedata::construction::ring_world::RingStage;
use sgf_gamedata::generate;
use tauri::{AppHandle, Runtime};

use super::{game_data, require, with_session};
use crate::views::Added;

const NO_RING_WORLDS: &str = "errors.app.no_ring_worlds";

/// Add the ring world of megastructure type `kind`, any stage of its chain, round the star of
/// system `system`, each quadrant at its stage in `stages`, clearing the system first with
/// `clear`, as `sgf_gamedata::generate::ring_world_op` builds it. Answers the planets and
/// rows it wrote, in the quadrants' order.
#[tauri::command]
pub async fn add_ring_world<R: Runtime>(
    app: AppHandle<R>,
    system: u32,
    kind: String,
    stages: Vec<RingStage>,
    clear: bool,
) -> Result<Added, SgfError> {
    let gd = game_data(&app, "errors.action.add_ring_world");
    with_session(app, move |mut guard| {
        let mut session = require(
            guard.as_mut(),
            |c| c.add_megastructures == MegastructureAdds::Rows,
            NO_RING_WORLDS,
        )?;
        let gd = gd?;
        let planned = generate::ring_world_op(&gd, &session, system, &kind, &stages, clear)?;
        let result = session.apply(planned.op)?;
        Ok(Added::of(&session, result))
    })
    .await
}

/// What clearing system `system` of the open save for a ring world would take: every body
/// that is not a star, with the colonies on them, and every belt.
#[tauri::command]
pub async fn get_ring_world_clearing<R: Runtime>(
    app: AppHandle<R>,
    system: u32,
) -> Result<RingWorldClearing, SgfError> {
    with_session(app, move |guard| {
        let session = require(
            guard.as_ref(),
            |c| c.add_megastructures == MegastructureAdds::Rows,
            NO_RING_WORLDS,
        )?;
        Ok(session
            .save("errors.doing.clear_for_ring_world")?
            .ring_world_clearing(system)?)
    })
    .await
}

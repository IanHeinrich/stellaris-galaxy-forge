//! Adding a megastructure of any type the install and its mods define to a system of the
//! open save, placed as its type says, or a ruin to a system of the open scenario.

use sgf_core::ops::MegastructurePlace;
use sgf_core::views::{MegastructureAdds, SgfError};
use sgf_gamedata::generate::{self, HostMoons};
use tauri::{AppHandle, Runtime};

use super::{game_data, require, with_session};
use crate::views::{Added, AddedMegastructure};

pub(super) const NO_MEGASTRUCTURES: &str = "errors.app.no_megastructures";

/// Add a finished megastructure of type `kind` to system `system` of the open document at
/// `place`, as `sgf_gamedata::generate::megastructure_op` builds it, changing its planet as
/// its build does unless `keep_planet`, and deleting the planet's moons first when its build
/// removes them and `moons` asks. Answers what it created and the effects of its construction
/// left out.
#[tauri::command]
pub async fn add_megastructure<R: Runtime>(
    app: AppHandle<R>,
    system: u32,
    kind: String,
    place: MegastructurePlace,
    keep_planet: bool,
    moons: HostMoons,
) -> Result<AddedMegastructure, SgfError> {
    let gd = game_data(&app, "errors.action.add_megastructure");
    with_session(app, move |mut guard| {
        let mut session = require(
            guard.as_mut(),
            |c| c.add_megastructures != MegastructureAdds::None,
            NO_MEGASTRUCTURES,
        )?;
        let gd = gd?;
        let planned =
            generate::megastructure_op(&gd, &session, system, &kind, place, keep_planet, moons)?;
        let result = session.apply(planned.op)?;
        Ok(AddedMegastructure {
            added: Added::of(&session, result),
            unsure: planned.unsure,
            unwritten: planned.unwritten,
        })
    })
    .await
}

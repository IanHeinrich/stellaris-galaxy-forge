//! Adding the habitat a megastructure type's finished stage is to a body of the open save,
//! as a planet in place of the type's row.

use sgf_core::views::{MegastructureAdds, SgfError};
use sgf_gamedata::generate;
use tauri::{AppHandle, Runtime};

use super::{game_data, require, with_session};
use crate::views::Added;

const NO_HABITATS: &str = "errors.app.no_habitats";

/// Add the habitat finishing a megastructure of type `kind` at body `body` of system `system`
/// leaves, as `sgf_gamedata::generate::habitat_op` builds it, and answer what it created.
#[tauri::command]
pub async fn add_habitat<R: Runtime>(
    app: AppHandle<R>,
    system: u32,
    body: u32,
    kind: String,
) -> Result<Added, SgfError> {
    let gd = game_data(&app, "errors.action.add_habitat");
    with_session(app, move |mut guard| {
        let mut session = require(
            guard.as_mut(),
            |c| c.add_megastructures == MegastructureAdds::Rows,
            NO_HABITATS,
        )?;
        let gd = gd?;
        let planned = generate::habitat_op(&gd, &session, system, body, &kind)?;
        let result = session.apply(planned.op)?;
        Ok(Added::of(&session, result))
    })
    .await
}

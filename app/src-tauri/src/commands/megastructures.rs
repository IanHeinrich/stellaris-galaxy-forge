//! Megastructures: adding one of any type the install and its mods define, the habitat a finished
//! stage is and a ring world, what goes at a spot, deleting them with what the install says their
//! dismantle takes back, and the types one may change to. A ruin and an ambient object go into a
//! scenario.

use sgf_core::ops::{BodyMarks, MegastructurePlace, Op};
use sgf_core::views::{EditResult, MegastructureAdds, RingWorldClearing, SgfError};
use sgf_gamedata::construction::body_marks::{type_choices, with_body_marks};
use sgf_gamedata::construction::ring_world::RingStage;
use sgf_gamedata::generate::{self, AddSpot, HostMoons, MegastructureFit};
use tauri::{AppHandle, Manager, Runtime};

use super::{applied, game_data, require, with_capable, with_open, with_open_mut, with_session};
use crate::state::game_data::GameDataState;
use crate::views::{Added, AddedMegastructure};

const NO_MEGASTRUCTURES: &str = "errors.app.no_megastructures";
const NO_HABITATS: &str = "errors.app.no_habitats";
const NO_RING_WORLDS: &str = "errors.app.no_ring_worlds";
const NO_AMBIENT_OBJECTS: &str = "errors.app.no_ambient_objects";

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
    with_capable(
        app,
        |c| c.add_megastructures != MegastructureAdds::None,
        NO_MEGASTRUCTURES,
        move |mut session| {
            let gd = gd?;
            let planned = generate::megastructure_op(
                &gd,
                &session,
                system,
                &kind,
                place,
                keep_planet,
                moons,
            )?;
            let result = session.apply(planned.op)?;
            Ok(AddedMegastructure {
                added: Added::of(&session, result),
                unsure: planned.unsure,
                unwritten: planned.unwritten,
            })
        },
    )
    .await
}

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
    with_capable(
        app,
        |c| c.add_megastructures == MegastructureAdds::Rows,
        NO_HABITATS,
        move |mut session| {
            let gd = gd?;
            let planned = generate::habitat_op(&gd, &session, system, body, &kind)?;
            let result = session.apply(planned.op)?;
            Ok(Added::of(&session, result))
        },
    )
    .await
}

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
    with_capable(
        app,
        |c| c.add_megastructures == MegastructureAdds::Rows,
        NO_RING_WORLDS,
        move |mut session| {
            let gd = gd?;
            let planned = generate::ring_world_op(&gd, &session, system, &kind, &stages, clear)?;
            let result = session.apply(planned.op)?;
            Ok(Added::of(&session, result))
        },
    )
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

/// Delete megastructure row `megastructure` of the open save as one `DeleteMegastructure`,
/// taking back the modifiers, deposits and owner counters its type's dismantle removes.
/// Without game data, or for a type the install does not define, it is deleted with nothing
/// taken back.
#[tauri::command]
pub async fn delete_megastructure<R: Runtime>(
    app: AppHandle<R>,
    megastructure: u32,
) -> Result<EditResult, SgfError> {
    let gd = app.state::<GameDataState>().loaded();
    with_open_mut(app, move |mut session| {
        let dismantle = gd.as_ref().and_then(|gd| {
            let kind = session
                .save("errors.doing.read_megastructure_type")
                .ok()?
                .megastructure_kind(megastructure)?;
            let dismantle = gd.megastructures.get(&kind)?.dismantle.clone();
            (!dismantle.is_empty()).then_some(dismantle)
        });
        let op = Op::DeleteMegastructure {
            megastructure,
            dismantle,
            marks: BodyMarks::default(),
        };
        let op = with_body_marks(gd.as_deref(), &session, op);
        applied(&mut session, op)
    })
    .await
}

/// Delete every ring world of system `system` of the open save as one `DeleteRingWorld`,
/// taking the flags each ring's chain sets as the install lays it out. Without game data the
/// system loses the base game's ring's flags.
#[tauri::command]
pub async fn delete_ring_world<R: Runtime>(
    app: AppHandle<R>,
    system: u32,
) -> Result<EditResult, SgfError> {
    let rings = app
        .state::<GameDataState>()
        .loaded()
        .map(|gd| gd.ring_flags().to_vec());
    with_open_mut(app, move |mut session| {
        applied(
            &mut session,
            Op::DeleteRingWorld {
                system,
                radius: None,
                rings,
            },
        )
    })
    .await
}

/// The types megastructure row `megastructure` of the open save may change to, its own
/// included: every stage of its type's build chain and of the chains linked to it. Empty
/// without game data, in a document that is not a save, or for a row the save does not hold.
#[tauri::command]
pub async fn get_megastructure_type_choices<R: Runtime>(
    app: AppHandle<R>,
    megastructure: u32,
) -> Result<Vec<String>, SgfError> {
    let gd = app.state::<GameDataState>().loaded();
    with_open(app, move |session| {
        Ok(gd
            .map(|gd| type_choices(&gd, session, megastructure))
            .unwrap_or_default())
    })
    .await
}

/// Each type that goes at `spot` of system `system` of the open document, with the type Add
/// writes there, where its row stands and why the document would refuse it, as
/// `sgf_gamedata::generate::megastructure_fits` answers: any type the install defines in a save,
/// the ruins a scenario places in a scenario.
#[tauri::command]
pub async fn get_megastructure_fits<R: Runtime>(
    app: AppHandle<R>,
    system: u32,
    spot: AddSpot,
) -> Result<Vec<MegastructureFit>, SgfError> {
    let gd = game_data(&app, "errors.action.add_megastructure");
    with_open(app, move |session| {
        let session = require(
            Some(session),
            |c| c.add_megastructures != MegastructureAdds::None,
            NO_MEGASTRUCTURES,
        )?;
        let gd = gd?;
        Ok(generate::megastructure_fits(&gd, session, system, spot)?)
    })
    .await
}

/// Add an ambient object of type `kind` to system `system` of the open document, at `x`, `y`
/// about the system's main star, as one [`Op::AddAmbientObject`], whose doc says what it
/// refuses. Answers the edit and the id of the object it created.
#[tauri::command]
pub async fn add_ambient_object<R: Runtime>(
    app: AppHandle<R>,
    system: u32,
    kind: String,
    x: f64,
    y: f64,
) -> Result<Added, SgfError> {
    with_capable(
        app,
        |c| c.ambient_objects,
        NO_AMBIENT_OBJECTS,
        move |mut session| {
            let result = session.apply(Op::AddAmbientObject { system, kind, x, y })?;
            Ok(Added::of(&session, result))
        },
    )
    .await
}

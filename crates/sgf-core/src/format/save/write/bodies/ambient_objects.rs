//! The ambient objects a moved body takes along, such as the debris round a ruined orbital ring,
//! which the game clears when the ring is repaired.

use crate::emit::coord;
use crate::format::save::added::{Table, row};
use crate::format::save::read::megastructures::tied_in;
use crate::format::save::write::game_tables::is_cloud_kind;
use crate::format::save::write::id_list::{Emptied, append_past_planets, unlist};
use crate::format::save::write::place;
use crate::format::save::{entity, planet_entity, system_statement};
use crate::keys;
use crate::ops::{OpError, Plan, Subject};
use crate::projections::read;
use crate::session::Session;

/// The `type` of an `attach` block that names a planet.
const PLANET: &str = "2";
/// How far apart two points an edit rounded may be and still be one.
const SAME_POINT: f64 = 0.001;

/// Take the ambient objects of system `from` that stand at a body of `steps` or at a megastructure
/// tied to one, or are attached to one, along to system `to`, which may be `from`: both points of
/// each move by the body's step and take `to` as their `origin`, and its id goes to `to`'s list. An
/// object stands where either of its points is. A nebula's cloud stands at the star and stays, as it
/// is the system's.
pub(crate) fn carry_ambient_objects(
    plan: &mut Plan,
    s: &Session,
    [from, to]: [u32; 2],
    steps: &[(u32, (f64, f64))],
) -> Result<(), OpError> {
    let ids: Vec<u32> = steps.iter().map(|&(id, _)| id).collect();
    let mut places: Vec<(u32, (f64, f64))> = Vec::new();
    for &id in &ids {
        let (node, src) = planet_entity(&s.doc, id)?;
        places.extend(read::coordinate(&node, src).ok().map(|at| (id, at)));
    }
    for (row, body) in tied_in(&s.doc, from, &ids)? {
        places.extend(
            read::coordinate(&row.node, row.src)
                .ok()
                .map(|at| (body, at)),
        );
    }
    let mut going = Vec::new();
    for id in listed(s, from)? {
        let Some(row) = row(&s.doc, Table::AmbientObject, id)? else {
            continue;
        };
        if is_cloud_kind(&read::text(&row.node, keys::DATA, row.src)) {
            continue;
        }
        let properties = row.node.find(keys::PROPERTIES, row.src);
        let points =
            [Some(&row.node), properties].map(|block| read::coordinate(block?, row.src).ok());
        let attached = properties
            .and_then(|block| block.find(keys::ATTACH, row.src))
            .filter(|attach| read::scalar(attach, keys::TYPE, row.src) == Some(PLANET))
            .and_then(|attach| read::scalar_u32(attach, keys::ID, row.src));
        let stands_at = || {
            let near = |(x, y): (f64, f64)| {
                let here = points.iter().flatten();
                here.clone()
                    .any(|at| (at.0 - x).hypot(at.1 - y) < SAME_POINT)
            };
            places.iter().find(|&&(_, at)| near(at)).map(|&(id, _)| id)
        };
        let step = attached
            .or_else(stands_at)
            .and_then(|body| steps.iter().find(|&&(id, _)| id == body));
        if let Some(&(_, step)) = step {
            going.push((id, row.anchor, points, step));
        }
    }
    for &(_, anchor, points, step) in &going {
        let edit = plan.edit_record(&s.doc, anchor)?;
        for (point, path) in points.iter().zip([&[][..], &[keys::PROPERTIES][..]]) {
            let Some((x, y)) = point else { continue };
            let mut set = |key, text: String| {
                edit.set_scalar(&[path, &[keys::COORDINATE, key]].concat(), text)
            };
            set(keys::X, coord(x + step.0))?;
            set(keys::Y, coord(y + step.1))?;
            if to != from {
                set(keys::ORIGIN, to.to_string())?;
            }
        }
    }
    if to == from || going.is_empty() {
        return Ok(());
    }
    let ids: Vec<u32> = going.iter().map(|&(id, ..)| id).collect();
    unlist(
        plan.edit(&s.doc, from)?,
        keys::AMBIENT_OBJECT,
        &ids,
        Emptied::Drop,
    )?;
    append_past_planets(plan.edit(&s.doc, to)?, &place::system::AMBIENT_OBJECT, &ids)
}

/// The ambient objects system `id` lists.
fn listed(s: &Session, id: u32) -> Result<Vec<u32>, OpError> {
    let anchor = system_statement(&s.doc, id).ok_or(OpError::UnknownSystem(id))?;
    let (node, src) = entity(&s.doc, Subject::System(id), anchor)?;
    Ok(read::ids(&node, keys::AMBIENT_OBJECT, src))
}

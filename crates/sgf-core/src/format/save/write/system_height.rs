//! `SetSystemHeights`: each system's `coordinate.visual_height`, how far above or below the
//! galactic plane the map draws its star. Lanes are drawn between the stars where they
//! stand, so nothing else is written.

use crate::cst::Node;
use crate::emit::coord;
use crate::format::save::write::place::{self, insert_key};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::bulk_description;
use crate::ops::rules::named;
use crate::ops::rules::systems::decide_heights;
use crate::ops::{Edit, Op, OpError, Plan, Planned, SystemHeight};
use crate::session::Session;

/// The game reads `visual_height=0` as unset and puts a height of its own in its place,
/// so a height that would be written as 0 is written as the smallest one five decimals
/// hold.
const LEAST_HEIGHT: &str = "0.00001";

/// A system without one, as 3.x saves write them, gets it last in its `coordinate` block. A height
/// that would be written as 0 is written as 0.00001, because the game reads 0 as unset and puts a
/// height of its own in its place.
pub(crate) fn plan_set(
    plan: &mut Plan,
    s: &Session,
    heights: &[SystemHeight],
) -> Result<Planned, OpError> {
    let restore = decide_heights(&s.graph, heights)?;
    let mut one = None;
    for (new, old) in heights.iter().zip(&restore) {
        let text = new.height.map(height_text);
        write_height(plan.edit(&s.doc, new.system)?, text.as_deref())?;
        let name = named(&s.graph, new.system);
        let set = match (old.height, &text) {
            (Some(old), Some(text)) => Message::new("ops.set_height_from")
                .arg("old", coord(old))
                .arg("new", text),
            (None, Some(text)) => Message::new("ops.set_height").arg("new", text),
            (_, None) => Message::new("ops.cleared_height"),
        };
        one = Some(set.arg("system", name));
    }
    let one = one.ok_or(OpError::NoEntries)?;
    Ok(Planned {
        description: bulk_description(heights.len(), one, "ops.set_heights"),
        inverse: Op::SetSystemHeights { heights: restore },
    })
}

fn height_text(height: f64) -> String {
    match coord(height) {
        text if text == "0" => LEAST_HEIGHT.to_owned(),
        text => text,
    }
}

/// Makes the system's `coordinate.visual_height` read `text`: rewritten where it is
/// written, put after the last key of `coordinate` where it is not, and taken out for
/// `None`.
pub(crate) fn write_height(edit: &mut Edit, text: Option<&str>) -> Result<(), OpError> {
    let coordinate = edit
        .entity()?
        .find(keys::COORDINATE, &edit.buf)
        .ok_or_else(|| edit.parse_error(0, format!("missing {}", keys::COORDINATE)))?;
    let written = coordinate
        .find(keys::VISUAL_HEIGHT, &edit.buf)
        .map(Node::span);
    match (written, text) {
        (Some(span), None) => edit.bytes().remove_statement(span),
        (Some(_), Some(text)) => {
            edit.set_scalar(&[keys::COORDINATE, keys::VISUAL_HEIGHT], text)?;
        }
        (None, Some(text)) => {
            let text = format!("{}={text}", keys::VISUAL_HEIGHT);
            insert_key(
                edit,
                &[keys::COORDINATE],
                &place::system::VISUAL_HEIGHT,
                |_| text,
            )?;
        }
        (None, None) => {}
    }
    Ok(())
}

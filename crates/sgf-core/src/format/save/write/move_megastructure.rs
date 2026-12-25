//! `MoveMegastructure`, which inverts to `RestoreEntities`: a `megastructures` row moved
//! within its system, to a point of its own or onto another body.
//!
//! The game keeps whatever x and y a row is given, and a row tied to a body stands at the
//! body's point. What marks a tied structure on its body, the row the body names, the flags its
//! type leaves and an Arc Furnace's hiding model, goes to the new body with it; a star keeps its
//! own model. The old body keeps what another row on it leaves.

use crate::cst::Node;
use crate::entity::facts::planet;
use crate::format::save::added::{Table, row};
use crate::format::save::write::add_megastructure::same_point;
use crate::format::save::write::bodies::frame;
use crate::format::save::write::flags::add_flags;
use crate::format::save::write::megastructure_links::{
    self, BYPASS_KINDS, HAS_ORBITAL, Takes, Tied, hides, leaves, left_flags, takes_orbital,
    typed_rows_on, unlink_body,
};
use crate::format::save::write::move_system::splice_coordinate;
use crate::format::save::write::place;
use crate::format::save::write::planet_entity::write_entity_name;
use crate::format::save::write::planet_entry::{body_is_star, named_entity, named_planet};
use crate::format::save::write::restore::Saved;
use crate::format::save::write::shared::name_row;
use crate::format::save::{planet_entity, planet_statement, planet_system};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{FURNACE_ENTITY, FURNACE_FLAG, named, polar};
use crate::ops::{
    BodyMarks, MegastructureEdit, MegastructurePlace, OpError, ParseAt, Plan, Planned, SavedTable,
    Subject,
};
use crate::projections::read;
use crate::session::Session;

/// A save `megastructures` row moved within its system, the file's own or one `AddMegastructure`
/// added. A row standing at a point of its own, such as a gateway, a Hyper Relay, an L-Gate or the
/// Shroud Seal, goes to `MegastructurePlace::Free`: only its `coordinate.x` and `.y` are written,
/// and its bypass and every link stay. A row tied to a body goes to `MegastructurePlace::Body`, at
/// the body's point, or to `MegastructurePlace::Beside`, at a point of its own; the game keeps
/// either point. Its own body again only changes its coordinate. Another body of the system becomes
/// the row's `planet`, whatever other rows it holds: the old body loses the row's place in its
/// `megastructures` list, or its `megastructure` key, which names the newest row left, and the
/// flags and the model `DeleteMegastructure` takes with the same `marks`. The new body gets the
/// key, in place of one naming another row, or a place last in the list, each of those flags on the
/// old body that `marks` don't rule out for the row's type, with its date, unless the new body has
/// it already, and an Arc Furnace's model in place of any of its own when the row hid its old body,
/// unless the new body is a star, which keeps its model. An Arc Furnace is a row whose planet has
/// that model and the flag `has_arc_furnace`, or on a star the flag alone. A row with no system, a
/// ring world's row, a bypass other than a gateway, a relay or an L-Gate, a row at a point sent to
/// a body or a row on a body sent to a free point, a row on the body it made, which has the planet
/// flag `megastructure` without `has_galactic_hall_megastructure`, a row whose planet has the
/// furnace's model without its flag sent to a star, a body outside the system, a row that leaves
/// `has_orbital` sent to a body that has it, a move onto or off a body another row holds unless
/// `marks` hold the type of every row on both bodies, a point that is not finite and the place it
/// stands at already are refused.
pub(crate) fn plan_move(
    plan: &mut Plan,
    s: &Session,
    id: u32,
    at: MegastructurePlace,
    marks: &BodyMarks,
) -> Result<Planned, OpError> {
    let doc = &s.doc;
    let tied = megastructure_links::read(doc, id)?.ok_or(OpError::UnknownEntity {
        table: SavedTable::Megastructure,
        id,
    })?;
    if s.ring_world_types().is_ring_row(&tied.kind) {
        return Err(refused(id, Message::new("errors.reason.ring_row_stays")));
    }
    let system = tied
        .system
        .ok_or_else(|| refused(id, Message::new("errors.reason.in_no_system")))?;
    if let Some(bypass) = tied.bypass
        && let Some(found) = row(doc, Table::Bypass, bypass)?
    {
        let kind = read::text(&found.node, keys::TYPE, found.src);
        if !BYPASS_KINDS.contains(&kind.as_str()) {
            return Err(refused(id, Message::new("errors.reason.move_untested")));
        }
    }
    let mut saved = Saved::default();
    saved.keep(doc, SavedTable::Megastructure, id, tied.anchor)?;
    plan.stale(Subject::System(system));
    let description = match (tied.planet, at) {
        (None, MegastructurePlace::Free { x, y }) => to_point(plan, s, &tied, system, (x, y))?,
        (Some(from), MegastructurePlace::Body { body }) => to_body(
            plan,
            s,
            &mut saved,
            &tied,
            (system, from),
            (body, None),
            marks,
        )?,
        (Some(from), MegastructurePlace::Beside { body, x, y }) => {
            if !(x.is_finite() && y.is_finite()) {
                return Err(OpError::NotFinite);
            }
            to_body(
                plan,
                s,
                &mut saved,
                &tied,
                (system, from),
                (body, Some((x, y))),
                marks,
            )?
        }
        (None, MegastructurePlace::Body { .. } | MegastructurePlace::Beside { .. }) => {
            return Err(refused(id, Message::new("errors.reason.stays_in_space")));
        }
        (Some(from), MegastructurePlace::Free { .. }) => {
            return Err(refused(
                id,
                Message::new("errors.reason.stays_at_a_body").arg("body", named_planet(s, from)?),
            ));
        }
    };
    Ok(Planned {
        inverse: saved.undoing(&description),
        description,
    })
}

fn refused(megastructure: u32, reason: Message) -> OpError {
    OpError::MegastructureKept {
        megastructure,
        edit: MegastructureEdit::Move,
        reason,
    }
}

/// Write row `tied`'s new point, and say what moved.
fn to_point(
    plan: &mut Plan,
    s: &Session,
    tied: &Tied,
    system: u32,
    to: (f64, f64),
) -> Result<Message, OpError> {
    if !(to.0.is_finite() && to.1.is_finite()) {
        return Err(OpError::NotFinite);
    }
    let id = tied.id;
    let edit = plan.edit_record(&s.doc, tied.anchor)?;
    let from = read::coordinate(edit.entity()?, &edit.buf)
        .map_err(|reason| OpError::parse(ParseAt::Record, 0, reason))?;
    if same_point(from, to) {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.megastructure_stands_there").arg("id", id.to_string()),
        ));
    }
    splice_coordinate(edit, to.0, to.1)?;
    Ok(Message::new("ops.moved_megastructure")
        .arg("id", id.to_string())
        .arg("kind", &tied.kind)
        .arg("system", named(&s.graph, system))
        .arg("from", polar(from))
        .arg("to", polar(to)))
}

/// "459.55 at 89.48°": a point's distance and angle about the star.
/// Tie row `tied` to `body` in place of `from`, standing at `point` or at the body's point,
/// keeping each entity rewritten in `saved`, and say what moved.
fn to_body(
    plan: &mut Plan,
    s: &Session,
    saved: &mut Saved,
    tied: &Tied,
    (system, from): (u32, u32),
    (body, point): (u32, Option<(f64, f64)>),
    marks: &BodyMarks,
) -> Result<Message, OpError> {
    let doc = &s.doc;
    let id = tied.id;
    let (target, src) = planet_entity(doc, body)?;
    if planet_system(&target, src, body)? != system {
        return Err(OpError::NotABody { body, system });
    }
    let to_at = read::coordinate(&target, src)
        .map_err(|reason| OpError::parse(ParseAt::Body(body), 0, reason))?;
    let (old, old_src) = planet_entity(doc, from)?;
    if planet::made_by_structure(&old, old_src) {
        return Err(refused(
            id,
            Message::new("errors.reason.stays_with_its_planet")
                .arg("body", named_entity(&old, old_src, from)),
        ));
    }
    if body == from {
        return beside(plan, s, tied, system, body, point.unwrap_or(to_at), to_at);
    }
    let besides = |on: u32| -> Result<Vec<(u32, String)>, OpError> {
        Ok(typed_rows_on(doc, on)?
            .into_iter()
            .filter(|(row, _)| *row != id)
            .collect())
    };
    let (held, sharing) = (besides(body)?, besides(from)?);
    let unknown = |rows: &[(u32, String)]| rows.iter().any(|(_, kind)| marks.of(kind).is_none());
    if let Some((other, _)) = held.first()
        && (marks.of(&tied.kind).is_none() || unknown(&held) || unknown(&sharing))
    {
        return Err(refused(
            id,
            Message::new("errors.reason.flags_unknown_target")
                .arg("body", named_entity(&target, src, body))
                .arg("other", other.to_string()),
        ));
    }
    if !sharing.is_empty() && (marks.of(&tied.kind).is_none() || unknown(&sharing)) {
        return Err(refused(
            id,
            Message::new("errors.reason.flags_unknown_source")
                .arg("body", named_entity(&old, old_src, from))
                .arg("other", sharing[0].0.to_string()),
        ));
    }
    if leaves(marks, &tied.kind, HAS_ORBITAL) == Some(true) && !takes_orbital(&target, src) {
        return Err(refused(
            id,
            Message::new("errors.refusal.holds_orbital")
                .arg("planet", named_entity(&target, src, body)),
        ));
    }
    let target_flags = flags_of(&target, src);
    let target_model = read::scalar(&target, keys::ENTITY_NAME, src).map(str::to_owned);

    let left = left_flags(doc, &old, old_src, &[id]);
    let old_flags = flags_of(&old, old_src);
    let carried: Vec<(&str, String)> = old_flags
        .iter()
        .map(|(flag, date)| (flag.as_str(), date.clone()))
        .filter(|(flag, _)| {
            left(flag)
                && leaves(marks, &tied.kind, flag) != Some(false)
                && !target_flags.iter().any(|(held, _)| held == flag)
        })
        .collect();
    let stored = frame(s, system)?;
    let onto_star = body_is_star(s, &stored, body)?;
    let hidden = hides(marks, &tied.kind) != Some(false)
        && read::scalar(&old, keys::ENTITY_NAME, old_src) == Some(FURNACE_ENTITY);
    let flagged = leaves(marks, &tied.kind, FURNACE_FLAG) != Some(false)
        && read::has_flag(&old, old_src, FURNACE_FLAG);
    if hidden && !flagged && onto_star {
        return Err(refused(
            id,
            Message::new("errors.reason.furnace_only")
                .arg("hidden", named_entity(&old, old_src, from))
                .arg("star", named_entity(&target, src, body)),
        ));
    }
    // A furnace on a star leaves the star's model as it is, so only its flag marks it there.
    let furnace = hidden || (flagged && body_is_star(s, &stored, from)?);
    let hides = furnace && !onto_star;

    let edit = plan.edit_record(doc, tied.anchor)?;
    edit.set_scalar(&[keys::PLANET], body.to_string())?;
    let at = point.unwrap_or(to_at);
    splice_coordinate(edit, at.0, at.1)?;
    unlink_body(
        plan,
        s,
        &[id],
        &[id],
        from,
        &mut Some(&mut *saved),
        Takes::Marks(marks),
    )?;
    let anchor = planet_statement(doc, body)?.ok_or(OpError::UnknownPlanet(body))?;
    saved.keep(doc, SavedTable::Planet, body, anchor)?;
    let edit = plan.edit_planet(doc, body, system)?;
    name_row(doc, edit, id)?;
    add_flags(edit, &carried, &place::planet::FLAGS)?;
    if hides && target_model.as_deref() != Some(FURNACE_ENTITY) {
        write_entity_name(edit, Some(FURNACE_ENTITY))?;
    }
    let moved = Message::new("ops.moved_megastructure")
        .arg("id", id.to_string())
        .arg("kind", &tied.kind)
        .arg("system", named(&s.graph, system))
        .arg("from", named_planet(s, from)?)
        .arg("to", named_planet(s, body)?);
    Ok(match point {
        Some(at) if !same_point(at, to_at) => Message::new("ops.standing_at")
            .arg("edit", moved)
            .arg("at", polar(at)),
        _ => moved,
    })
}

/// Stand row `tied`, which stays tied to `body`, at `at`: back at the body's point `home`, or
/// a point of its own. Say what moved.
fn beside(
    plan: &mut Plan,
    s: &Session,
    tied: &Tied,
    system: u32,
    body: u32,
    at: (f64, f64),
    home: (f64, f64),
) -> Result<Message, OpError> {
    let id = tied.id;
    let edit = plan.edit_record(&s.doc, tied.anchor)?;
    let from = read::coordinate(edit.entity()?, &edit.buf)
        .map_err(|reason| OpError::parse(ParseAt::Record, 0, reason))?;
    if same_point(from, at) {
        let unchanged = if same_point(at, home) {
            Message::new("errors.unchanged.megastructure_stands_at")
                .arg("body", named_planet(s, body)?)
        } else {
            Message::new("errors.unchanged.megastructure_stands_there")
        };
        return Err(OpError::unchanged(unchanged.arg("id", id.to_string())));
    }
    splice_coordinate(edit, at.0, at.1)?;
    let planet = named_planet(s, body)?;
    let moved = match same_point(at, home) {
        true => Message::new("ops.moved_megastructure_back"),
        false => Message::new("ops.moved_megastructure_tied")
            .arg("from", polar(from))
            .arg("to", polar(at)),
    };
    Ok(moved
        .arg("id", id.to_string())
        .arg("kind", &tied.kind)
        .arg("system", named(&s.graph, system))
        .arg("planet", planet))
}

/// The planet flags of the entity `node`, each with its date, in file order.
fn flags_of(node: &Node, src: &[u8]) -> Vec<(String, String)> {
    let Some(flags) = node.find(keys::FLAGS, src) else {
        return Vec::new();
    };
    flags
        .children()
        .iter()
        .filter_map(|flag| {
            Some((
                flag.key_str(src)?.to_owned(),
                flag.scalar_str(src)?.to_owned(),
            ))
        })
        .collect()
}

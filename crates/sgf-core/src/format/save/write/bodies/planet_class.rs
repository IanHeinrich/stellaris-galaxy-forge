//! A save planet's class: `planet_class` in its `planets.planet` entity, written as the game's
//! `change_pc` writes it. That effect also drops `entity_name` and `picture`, so the planet
//! takes its new class's model and landscape; it leaves `binary_flags` and everything else
//! alone. A built world whose own megastructure gives it a model takes that one, which the
//! caller names. The game recomputes the colony's habitability itself. `entity` picks one of the
//! class's numbered models, and an index the new class has no model for goes back to 0.
//!
//! A colony's districts belong to its class's district set. The caller says what each becomes in
//! another one, as the game's `convert_to` does: another type, or nothing, and then it goes with
//! its zone slots, zones and buildings. A queued one of a type that goes leaves the queue, since
//! the game would spend its cost on a district the class can't hold. The game drops the other
//! builds queued on what goes itself, and pays them back.

use crate::cst::Node;
use crate::document::Document;
use crate::emit::quoted;
use crate::entity::ColonyLoss;
use crate::format::save::read::colony::colony_of;
use crate::format::save::read::colony_loss::{Converted, Districts, Queued, dead_buildings};
use crate::format::save::read::megastructures::names_holder;
use crate::format::save::read::planet_entry::{
    PlanetEntry, named_entity, named_planet, refused_on,
};
use crate::format::save::write::bodies::body_model::write_entity_name;
use crate::format::save::write::bodies::planet_entry::write_class;
use crate::format::save::write::id_list::unlist;
use crate::format::save::write::lists;
use crate::format::save::write::table_rows::tombstone_all;
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{Form, check_text, counted, with_removed};
use crate::ops::{ClassChange, DistrictChange, Edit, OpError, Plan, PlanetClassRule, StarEdit};
use crate::projections::read;
use crate::session::Session;

/// Make planet `node`, whose edit is `edit`, a planet of class `to` with that class's own model
/// and landscape, as the game's `change_pc` leaves one.
pub(crate) fn write_own_look(
    edit: &mut Edit,
    node: &Node,
    src: &[u8],
    to: &PlanetClassRule,
) -> Result<(), OpError> {
    write_look(edit, node, src, to, None)
}

/// [`write_own_look`], but naming `model` in place of the class's own.
fn write_look(
    edit: &mut Edit,
    node: &Node,
    src: &[u8],
    to: &PlanetClassRule,
    model: Option<&str>,
) -> Result<(), OpError> {
    write_class(edit, &to.class)?;
    let entity = read::scalar_u32(node, keys::ENTITY, src);
    if entity.is_some_and(|entity| entity != 0 && entity >= to.models) {
        edit.set_scalar(&[keys::ENTITY], "0")?;
    }
    write_entity_name(edit, model)
}

/// A save planet's class, written as the game's `change_pc` writes one: `planet_class` becomes
/// `to`'s class, and `entity_name` and `picture` go, so the planet takes the new class's own model
/// and landscape, or `model` when there is one. `entity` becomes 0 when it is past the `models`
/// `to` has, and stays otherwise. `binary_flags`, deposits, modifiers and the colony stay as they
/// are, but for the colony's districts that `districts` names.
pub(crate) fn plan_set(
    plan: &mut Plan,
    s: &Session,
    id: u32,
    from: &PlanetClassRule,
    to: &PlanetClassRule,
    districts: &[DistrictChange],
    model: Option<&str>,
) -> Result<Message, OpError> {
    check_text("errors.what.planet_class", &to.class, Form::Bare)?;
    if let Some(model) = model {
        check_text("errors.what.planet_model", model, Form::Bare)?;
    }
    let PlanetEntry { node, src, system } = PlanetEntry::open_unless_star(s, id, StarEdit::Class)?;
    let class = read::text(&node, keys::PLANET_CLASS, src);
    if from.class != class {
        return Err(OpError::refused(
            Message::new("errors.op.planet_class_mismatch")
                .arg("body", named_entity(s, &node, src, id))
                .arg("class", class)
                .arg("from", &from.class),
        ));
    }
    if to.class == class {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.planet_class")
                .arg("body", named_entity(s, &node, src, id))
                .arg("class", class),
        ));
    }
    for rule in [from, to] {
        if rule.change == ClassChange::Never || s.star_classes().is_star_body(&rule.class) {
            return Err(OpError::refused(
                Message::new("errors.op.fixed_planet_class").arg("class", &rule.class),
            ));
        }
    }
    let built = match (&from.change, &to.change) {
        (ClassChange::Structure(old), ClassChange::Structure(new)) if old.same_shape(new) => true,
        (ClassChange::Structure(_), _) | (_, ClassChange::Structure(_)) => {
            return Err(OpError::refused(
                Message::new("errors.op.structure_shape")
                    .arg("class", class)
                    .arg("to", &to.class),
            ));
        }
        _ => false,
    };
    if names_holder(&s.doc, id, &node, src)? {
        return Err(refused_on(s, "errors.op.megastructure_class", id));
    }
    let colonised = colony_of(&s.doc, &node, src).is_some();
    if colonised
        && !built
        && let Some(rule) = [from, to]
            .into_iter()
            .find(|r| r.change != ClassChange::Any)
    {
        return Err(OpError::refused(
            Message::new("errors.op.colony_planet_class")
                .arg("body", named_entity(s, &node, src, id))
                .arg("class", &rule.class),
        ));
    }

    let edit = plan.edit_planet(&s.doc, id, system)?;
    write_look(edit, &node, src, to, model)?;
    let set = Message::new("ops.set_body_class")
        .arg("body", named_planet(s, id)?)
        .arg("old", &class)
        .arg("new", &to.class);
    let Some(held) = Districts::read(&s.doc, &node, src, districts)? else {
        return Ok(set);
    };
    write_districts(&held, plan, &s.doc)?;
    Ok(with_removed(set, losses(held.lost)))
}

/// What `lost` holds any of: "5 districts", "3 buildings".
fn losses(lost: ColonyLoss) -> Vec<Message> {
    counted(&[
        (lost.districts as usize, "counts.district"),
        (lost.buildings as usize, "counts.building"),
    ])
}

/// Convert and take the districts `held` says, with what stands on those that go.
fn write_districts(held: &Districts, plan: &mut Plan, doc: &Document) -> Result<(), OpError> {
    for Converted {
        district,
        to,
        level,
    } in &held.converted
    {
        check_text("errors.what.district_type", &to.kind, Form::Bare)?;
        if !to.ratio.is_finite() {
            return Err(OpError::NotFinite);
        }
        let edit = plan.edit_record(doc, *district)?;
        edit.set_scalar(&[keys::TYPE], quoted(&to.kind))?;
        if let Some(level) = level {
            edit.set_scalar(&[keys::LEVEL], level.to_string())?;
        }
    }
    if let Some(Queued { queue, items }) = &held.queued {
        tombstone_all(plan, doc, items)?;
        let ids: Vec<u32> = items.iter().map(|&(_, id, _)| id).collect();
        unlist(
            plan.edit_record(doc, *queue)?,
            &lists::other::QUEUE_ITEMS,
            &ids,
        )?;
    }
    if held.gone.is_empty() {
        return Ok(());
    }
    tombstone_all(plan, doc, &held.dead)?;
    let edit = plan.edit_record(doc, held.colony)?;
    unlist(edit, &lists::colony::DISTRICTS, &held.gone)?;
    let buildings = dead_buildings(&held.dead);
    unlist(edit, &lists::colony::BUILDINGS_CACHE, &buildings)?;
    Ok(())
}

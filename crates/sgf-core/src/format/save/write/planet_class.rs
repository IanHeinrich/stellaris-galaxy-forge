//! A save planet's class: `planet_class` in its `planets.planet` entity, written as the game's
//! `change_pc` writes it. That effect also drops `entity_name` and `picture`, so the planet
//! takes its new class's model and landscape; it leaves `binary_flags` and everything else
//! alone. The game recomputes the colony's habitability itself. `entity` picks one of the
//! class's numbered models, and an index the new class has no model for goes back to 0.

use crate::NULL_ID;
use crate::cst::Node;
use crate::format::save::write::megastructure_links::names_holder;
use crate::format::save::write::planet_entity::write_entity_name;
use crate::format::save::write::planet_entry::{
    PlanetEntry, named_entity, named_planet, write_class,
};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{Form, check_text};
use crate::ops::{
    ClassChange, Edit, Op, OpError, Plan, PlanetClassRule, PlanetLook, Planned, StarEdit,
};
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
    let held = look_of(node, src);
    write_look(edit, to, &held, &own_look(&held, to))
}

/// The model and landscape planet `node` has.
fn look_of(node: &Node, src: &[u8]) -> PlanetLook {
    PlanetLook {
        entity: read::scalar_u32(node, keys::ENTITY, src),
        entity_name: read::scalar(node, keys::ENTITY_NAME, src).map(str::to_owned),
        picture: read::scalar(node, keys::PICTURE, src).map(str::to_owned),
    }
}

/// What a planet that looked as `held` says takes with class `to`.
fn own_look(held: &PlanetLook, to: &PlanetClassRule) -> PlanetLook {
    PlanetLook {
        entity: held.entity.map(|e| if e < to.models { e } else { 0 }),
        entity_name: None,
        picture: None,
    }
}

/// Write class `to` and the look `wanted` over the look `held`.
fn write_look(
    edit: &mut Edit,
    to: &PlanetClassRule,
    held: &PlanetLook,
    wanted: &PlanetLook,
) -> Result<(), OpError> {
    write_class(edit, &to.class, wanted.picture.as_deref())?;
    if let Some(entity) = wanted.entity.filter(|&e| held.entity != Some(e)) {
        edit.set_scalar(&[keys::ENTITY], entity.to_string())?;
    }
    if held.entity_name != wanted.entity_name {
        write_entity_name(edit, wanted.entity_name.as_deref())?;
    }
    Ok(())
}

/// A save planet's class, written as the game's `change_pc` writes one: `planet_class` becomes
/// `to`'s class, and `entity_name` and `picture` go, so the planet takes the new class's own model
/// and landscape. `entity` becomes 0 when it is past the `models` `to` has, and stays otherwise.
/// `binary_flags`, deposits, modifiers and the colony stay as they are. `look`, when given, is
/// written in place of that model, index and landscape, and its index must be below the `models`
/// `to` has: it is what the inverse carries, so that undoing a change puts back the look the planet
/// had.
pub(crate) fn plan_set(
    plan: &mut Plan,
    s: &Session,
    id: u32,
    from: &PlanetClassRule,
    to: &PlanetClassRule,
    look: Option<&PlanetLook>,
) -> Result<Planned, OpError> {
    check_text("errors.what.planet_class", &to.class, Form::Bare)?;
    let PlanetEntry { node, src, system } = PlanetEntry::open_unless_star(s, id, StarEdit::Class)?;
    let class = read::text(&node, keys::PLANET_CLASS, src);
    if from.class != class {
        return Err(OpError::PlanetClassMismatch {
            body: id,
            class,
            from: from.class.clone(),
        });
    }
    if to.class == class {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.planet_class")
                .arg("body", named_entity(&node, src, id))
                .arg("class", class),
        ));
    }
    for rule in [from, to] {
        if rule.change == ClassChange::Never || s.star_classes().is_star_body(&rule.class) {
            return Err(OpError::FixedPlanetClass(rule.class.clone()));
        }
    }
    if names_holder(&s.doc, id, &node, src)? {
        return Err(OpError::MegastructureClass(id));
    }
    let colonised = read::scalar_u32(&node, keys::COLONY, src).is_some_and(|c| c != NULL_ID);
    if colonised
        && let Some(rule) = [from, to]
            .into_iter()
            .find(|r| r.change != ClassChange::Any)
    {
        return Err(OpError::ColonyPlanetClass {
            body: id,
            class: rule.class.clone(),
        });
    }

    let held = look_of(&node, src);
    let wanted = match look {
        Some(look) => {
            if let Some(name) = &look.entity_name {
                check_text("errors.what.planet_model", name, Form::Bare)?;
            }
            if let Some(picture) = &look.picture {
                check_text("errors.what.landscape", picture, Form::Bare)?;
            }
            look.clone()
        }
        None => own_look(&held, to),
    };
    let entity = wanted.entity.filter(|&e| held.entity != Some(e));
    if let Some(entity) = entity.filter(|&e| look.is_some() && e >= to.models) {
        return Err(OpError::PlanetModelIndex {
            body: id,
            entity,
            class: to.class.clone(),
            models: to.models,
        });
    }
    let edit = plan.edit_planet(&s.doc, id, system)?;
    write_look(edit, to, &held, &wanted)?;
    Ok(Planned {
        description: Message::new("ops.set_body_class")
            .arg("body", named_planet(s, id)?)
            .arg("old", &class)
            .arg("new", &to.class),
        inverse: Op::SetBodyClass {
            body: id,
            from: to.clone(),
            to: from.clone(),
            look: Some(held),
        },
    })
}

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

use crate::as_u32;
use crate::cst::Node;
use crate::document::Document;
use crate::emit::quoted;
use crate::entity::ColonyLoss;
use crate::format::save::planet_entity;
use crate::format::save::read::colony::colony_of;
use crate::format::save::read::megastructures::names_holder;
use crate::format::save::read::planet_entry::{
    PlanetEntry, named_entity, named_planet, refused_on,
};
use crate::format::save::read::table_rows::{Found, live, some_id, some_ids};
use crate::format::save::write::bodies::body_model::write_entity_name;
use crate::format::save::write::bodies::planet_entry::write_class;
use crate::format::save::write::id_list::{Emptied, unlist};
use crate::format::save::write::table_rows::tombstone_all;
use crate::format::save::write::teardown::district_records;
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{Form, check_text, with_removed};
use crate::ops::{
    ClassChange, ConvertedDistrict, DistrictChange, Edit, OpError, Plan, PlanetClassRule,
    SavedTable, StarEdit,
};
use crate::overlay::Anchor;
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
                .arg("body", named_entity(&node, src, id))
                .arg("class", class)
                .arg("from", &from.class),
        ));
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
                .arg("body", named_entity(&node, src, id))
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
    held.write(plan, &s.doc)?;
    Ok(with_removed(set, counted(held.lost)))
}

/// What `lost` holds any of: "5 districts", "3 buildings".
fn counted(lost: ColonyLoss) -> Vec<Message> {
    [
        ("counts.district", lost.districts),
        ("counts.building", lost.buildings),
    ]
    .into_iter()
    .filter(|&(_, n)| n > 0)
    .map(|(key, n)| Message::new(key).count(n as usize))
    .collect()
}

/// What the colony of planet `id` loses when its districts change as `districts` says; nothing
/// when it has none.
pub fn colony_loss(
    doc: &Document,
    id: u32,
    districts: &[DistrictChange],
) -> Result<ColonyLoss, OpError> {
    let (node, src) = planet_entity(doc, id)?;
    let held = Districts::read(doc, &node, src, districts)?;
    Ok(held.map_or_else(ColonyLoss::default, |held| held.lost))
}

/// A district that takes another type, and the level it has as one, if it says its level.
struct Converted<'a> {
    district: Anchor,
    to: &'a ConvertedDistrict,
    level: Option<u32>,
}

/// The districts queued in construction queue `queue` that a class change takes.
struct Queued {
    queue: Anchor,
    items: Vec<(SavedTable, u32, Anchor)>,
}

/// The districts of a colony that a class change converts or takes.
struct Districts<'a> {
    colony: Anchor,
    converted: Vec<Converted<'a>>,
    gone: Vec<u32>,
    queued: Option<Queued>,
    /// The ones that go and all that stands on them.
    dead: Vec<(SavedTable, u32, Anchor)>,
    lost: ColonyLoss,
}

impl<'a> Districts<'a> {
    /// The colony's on planet `planet`; `None` for one with no colony.
    fn read(
        doc: &Document,
        planet: &Node,
        planet_src: &[u8],
        changes: &'a [DistrictChange],
    ) -> Result<Option<Self>, OpError> {
        let Some(colony) = colony_of(doc, planet, planet_src) else {
            return Ok(None);
        };
        let Some(Found { anchor, node, src }) = live(doc, SavedTable::Colony, colony)? else {
            return Ok(None);
        };
        let queued = match some_id(planet, keys::BUILD_QUEUE, planet_src) {
            Some(queue) => queued_districts(doc, queue, changes)?,
            None => None,
        };
        let mut converted = Vec::new();
        let mut gone = Vec::new();
        let mut levels = 0;
        let mut kept = false;
        for id in some_ids(&node, keys::DISTRICTS, src) {
            let Some(district) = live(doc, SavedTable::District, id)? else {
                continue;
            };
            let kind = read::text(&district.node, keys::TYPE, district.src);
            let level = read::scalar_u32(&district.node, keys::LEVEL, district.src);
            match changes.iter().find(|change| change.from == kind) {
                Some(DistrictChange { to: None, .. }) => {
                    gone.push(id);
                    levels += level.unwrap_or(0);
                    continue;
                }
                Some(DistrictChange { to: Some(to), .. }) => {
                    let new = level.map(|level| to.level(level));
                    levels += level.unwrap_or(0).saturating_sub(new.unwrap_or(0));
                    converted.push(Converted {
                        district: district.anchor,
                        to,
                        level: new,
                    });
                }
                None => {}
            }
            kept = true;
        }
        let dead = district_records(doc, &gone)?;
        let lost = ColonyLoss {
            districts: levels,
            every_district: !gone.is_empty() && !kept,
            buildings: as_u32(dead_buildings(&dead).len()),
        };
        Ok(Some(Self {
            colony: anchor,
            converted,
            gone,
            queued,
            dead,
            lost,
        }))
    }

    fn write(&self, plan: &mut Plan, doc: &Document) -> Result<(), OpError> {
        for Converted {
            district,
            to,
            level,
        } in &self.converted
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
        if let Some(Queued { queue, items }) = &self.queued {
            tombstone_all(plan, doc, items)?;
            let ids: Vec<u32> = items.iter().map(|&(_, id, _)| id).collect();
            unlist(
                plan.edit_record(doc, *queue)?,
                keys::ITEMS,
                &ids,
                Emptied::Drop,
            )?;
        }
        if self.gone.is_empty() {
            return Ok(());
        }
        tombstone_all(plan, doc, &self.dead)?;
        let edit = plan.edit_record(doc, self.colony)?;
        unlist(edit, keys::DISTRICTS, &self.gone, Emptied::Keep)?;
        let buildings = dead_buildings(&self.dead);
        unlist(edit, keys::BUILDINGS_CACHE, &buildings, Emptied::Keep)?;
        Ok(())
    }
}

/// The live items of queue `queue` that build a district of a type `changes` takes; `None`
/// when it holds none.
fn queued_districts(
    doc: &Document,
    queue: u32,
    changes: &[DistrictChange],
) -> Result<Option<Queued>, OpError> {
    let Some(found) = live(doc, SavedTable::ConstructionQueue, queue)? else {
        return Ok(None);
    };
    let mut items = Vec::new();
    for id in some_ids(&found.node, keys::ITEMS, found.src) {
        let Some(item) = live(doc, SavedTable::ConstructionItem, id)? else {
            continue;
        };
        let Some(build) = item.node.find(keys::BUILDABLE_DISTRICT, item.src) else {
            continue;
        };
        let kind = read::text(build, keys::DISTRICT, item.src);
        if (changes.iter()).any(|change| change.to.is_none() && change.from == kind) {
            items.push((SavedTable::ConstructionItem, id, item.anchor));
        }
    }
    Ok((!items.is_empty()).then_some(Queued {
        queue: found.anchor,
        items,
    }))
}

fn dead_buildings(dead: &[(SavedTable, u32, Anchor)]) -> Vec<u32> {
    dead.iter()
        .filter(|(table, ..)| *table == SavedTable::Building)
        .map(|&(_, id, _)| id)
        .collect()
}

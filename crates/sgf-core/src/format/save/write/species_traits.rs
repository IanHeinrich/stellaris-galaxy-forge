//! `AddSpeciesTrait` and `RemoveSpeciesTrait`: the `traits` block of one `species_db` row.

use crate::document::Document;
use crate::emit::{Lines, inline, quoted};
use crate::entity::{EntityAddr, EntityKind};
use crate::format::save::write::place::{self, insert_key};
use crate::format::save::write::restore::{exact_inverse, live};
use crate::format::save::write::traits;
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{Form, check_text, named_entity, named_trait};
use crate::ops::{Edit, Op, OpError, Plan, Planned, SavedTable};
use crate::projections::read;
use crate::session::Session;

/// A trait a species gains, written last in the `traits` of its `species_db` row. The game keeps
/// the list as written and works out what its pops make and where they can live again within a
/// month.
pub(crate) fn plan_add(
    plan: &mut Plan,
    s: &Session,
    species: u32,
    added: &str,
) -> Result<Planned, OpError> {
    check_trait(added)?;
    let (edit, named) = open(plan, s, species)?;
    write_trait(edit, species, added)?;
    let description = Message::new("ops.gave_species_trait")
        .arg("species", named)
        .arg("trait", named_trait(&s.graph.names, added));
    let same = Op::RemoveSpeciesTrait {
        species,
        r#trait: added.to_owned(),
    };
    planned(&s.doc, edit, species, description, same, |edit| {
        drop_trait(edit, species, added)
    })
}

pub(crate) fn plan_remove(
    plan: &mut Plan,
    s: &Session,
    species: u32,
    removed: &str,
) -> Result<Planned, OpError> {
    check_trait(removed)?;
    let (edit, named) = open(plan, s, species)?;
    drop_trait(edit, species, removed)?;
    let description = Message::new("ops.removed_species_trait")
        .arg("species", named)
        .arg("trait", named_trait(&s.graph.names, removed));
    let same = Op::AddSpeciesTrait {
        species,
        r#trait: removed.to_owned(),
    };
    planned(&s.doc, edit, species, description, same, |edit| {
        write_trait(edit, species, removed)
    })
}

/// The edit for species `species`, and what a description calls it.
fn open<'p>(
    plan: &'p mut Plan,
    s: &Session,
    species: u32,
) -> Result<(&'p mut Edit, Message), OpError> {
    let found = live(&s.doc, SavedTable::Species, species)?.ok_or(OpError::UnknownEntity {
        table: SavedTable::Species,
        id: species,
    })?;
    let name = read::name(&found.node, found.src);
    let addr = EntityAddr::new(EntityKind::Species, species);
    let edit = plan.edit_record(&s.doc, found.anchor)?;
    Ok((edit, named_entity(&s.graph.names, &name, addr)))
}

fn planned(
    doc: &Document,
    edit: &Edit,
    species: u32,
    description: Message,
    same: Op,
    undo: impl FnOnce(&mut Edit) -> Result<(), OpError>,
) -> Result<Planned, OpError> {
    let row = (SavedTable::Species, species);
    let inverse = exact_inverse(doc, edit, row, &description, same, undo)?;
    Ok(Planned {
        description,
        inverse,
    })
}

fn check_trait(key: &str) -> Result<(), OpError> {
    check_text("errors.what.species_trait", key, Form::Bare)
}

/// Write trait `added` last in the species' `traits`, and the block where the row has none, as
/// the species of a paragon whose script gives it no traits.
fn write_trait(edit: &mut Edit, species: u32, added: &str) -> Result<(), OpError> {
    let held = traits::trait_lines(edit, &[keys::TRAITS], keys::TRAIT)?;
    if held.iter().any(|each| each.key == added) {
        let how = "errors.unchanged.species_trait_present";
        return Err(unchanged_trait(how, species, added));
    }
    if edit.entity()?.find(keys::TRAITS, &edit.buf).is_none() {
        return insert_key(edit, &[], &place::species::TRAITS, |indent| {
            let mut w = Lines::new(indent);
            w.open(0, keys::TRAITS);
            w.pair(1, keys::TRAIT, &quoted(added));
            w.close(0);
            inline(indent, &w.into_bytes())
        });
    }
    insert_key(edit, &[keys::TRAITS], &place::species::TRAIT, |_| {
        format!("{}={}", keys::TRAIT, quoted(added))
    })
}

/// Take every line naming trait `removed` out of the species' `traits`.
fn drop_trait(edit: &mut Edit, species: u32, removed: &str) -> Result<(), OpError> {
    match traits::drop_trait(edit, &[keys::TRAITS], keys::TRAIT, removed)? {
        true => Ok(()),
        false => {
            let how = "errors.unchanged.species_trait_absent";
            Err(unchanged_trait(how, species, removed))
        }
    }
}

fn unchanged_trait(how: &'static str, species: u32, key: &str) -> OpError {
    OpError::unchanged(
        Message::new(how)
            .arg("species", species.to_string())
            .arg("trait", key),
    )
}

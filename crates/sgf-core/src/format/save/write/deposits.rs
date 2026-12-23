//! `AddDeposit` and `RemoveDeposit`: one entry of the top-level `deposit` table
//! and its id in the `deposits` list of the planet holding it. Nothing else is written, on a
//! colony too: a station working a removed deposit is left standing, and the game itself
//! demolishes districts over a lowered cap, removes what needed the deposit and drops the
//! clearing of a removed blocker on the next month tick.
//!
//! A new entry takes a slot as [`super::add_system`] gives one, and its id goes last in
//! the planet's list, or in a list written last in the planet, where the game keeps it.
//! A removal leaves the entry's tombstone, `<id>=none`, and drops the list with its last
//! id: the game writes no empty `deposits`. A deposit added since the file was opened
//! gives its slot back instead, as [`super::remove_system`] does for a system's bodies.

use crate::document::Document;
use crate::emit::system::{DepositEntry, PLANET_HOLDER, deposit_entry};
use crate::entity::facts::planet::{self, PlanetFacts};
use crate::entity::views::EntityKind;
use crate::format::save::alloc::{self, SlotTable};
use crate::format::save::write::delete_pre_ftl::capital_planet;
use crate::format::save::write::id_list::{Emptied, append, unlist_in};
use crate::format::save::write::place;
use crate::format::save::write::planet_entry::named_planet;
use crate::format::save::write::shared::write_slot;
use crate::format::save::{entity_at, planet_entity, planet_system};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{Form, check_text};
use crate::ops::{Edit, Emitted, Op, OpError, Plan, Planned, Subject};
use crate::overlay::Anchor;
use crate::projections::read;
use crate::session::Session;

pub(crate) fn plan_add(
    plan: &mut Plan,
    s: &Session,
    planet: u32,
    kind: &str,
) -> Result<Planned, OpError> {
    let id = add_all(plan, &s.doc, planet, &[kind])?[0];
    Ok(Planned {
        description: Message::new("ops.added_deposit")
            .arg("deposit", kind)
            .arg("id", id.to_string())
            .arg("planet", named_planet(s, planet)?),
        inverse: Op::RemoveDeposit { deposit: id },
    })
}

/// Add a deposit of each of `kinds` to planet `planet`, last in its list in their order,
/// returning their ids.
pub(crate) fn add_all<T: AsRef<str>>(
    plan: &mut Plan,
    doc: &Document,
    planet: u32,
    kinds: &[T],
) -> Result<Vec<u32>, OpError> {
    if kinds.is_empty() {
        return Ok(Vec::new());
    }
    for kind in kinds {
        check_deposit_kind(kind.as_ref())?;
    }
    let (system, _) = planet_facts(doc, planet)?;
    let mut table = SlotTable::deposits(doc)?;
    let mut ids = Vec::new();
    for kind in kinds {
        let slot = table.take();
        let entry = DepositEntry {
            id: slot.id(),
            kind: kind.as_ref(),
            holder: planet,
        };
        ids.push(slot.id());
        let text = |indent: &[u8]| deposit_entry(indent, &entry);
        write_slot(plan, doc, slot, &mut table, Emitted::Record, text)?;
    }
    append(
        plan.edit_planet(doc, planet, system)?,
        &place::planet::DEPOSITS,
        &ids,
    )?;
    Ok(ids)
}

/// Add a deposit of each of `kinds` the capital of country `country` has none of to it, as
/// [`add_all`] does, returning their ids; none for an empire without a planet for a capital.
pub(crate) fn add_to_capital<T: AsRef<str>>(
    plan: &mut Plan,
    doc: &Document,
    country: u32,
    kinds: &[T],
) -> Result<Vec<u32>, OpError> {
    if kinds.is_empty() {
        return Ok(Vec::new());
    }
    let Some(capital) = capital_planet(doc, country)? else {
        return Ok(Vec::new());
    };
    let mut missing = Vec::new();
    for kind in kinds {
        if last_of_kind(doc, capital, kind.as_ref())?.is_none() {
            missing.push(kind);
        }
    }
    add_all(plan, doc, capital, &missing)
}

/// The inverse of an edit that added the deposits `added` beside what `rest` undoes: each
/// deposit's slot given back, last first, and then `rest`.
pub(crate) fn with_removals(added: &[u32], rest: Vec<Op>, description: Message) -> Op {
    let removals = added
        .iter()
        .rev()
        .map(|&deposit| Op::RemoveDeposit { deposit });
    let mut ops: Vec<Op> = removals.chain(rest).collect();
    match ops.len() {
        1 => ops.remove(0),
        _ => Op::Batch { description, ops },
    }
}

pub(crate) fn plan_remove(plan: &mut Plan, s: &Session, deposit: u32) -> Result<Planned, OpError> {
    let held = held(&s.doc, deposit)?;
    let planet = held.planet.ok_or(OpError::DepositNotOnPlanet(deposit))?;
    let (system, facts) = match planet_facts(&s.doc, planet) {
        Err(OpError::UnknownPlanet(_)) => Err(OpError::DepositNotOnPlanet(deposit)),
        found => found,
    }?;
    if !facts.deposits.contains(&deposit) {
        return Err(OpError::DepositNotOnPlanet(deposit));
    }
    free_entry(plan, &s.doc, deposit, held.anchor)?;
    unlist(plan.edit_planet(&s.doc, planet, system)?, deposit)?;
    Ok(Planned {
        description: Message::new("ops.removed_deposit")
            .arg("deposit", &held.kind)
            .arg("id", deposit.to_string())
            .arg("planet", named_planet(s, planet)?),
        inverse: Op::AddDeposit {
            body: planet,
            kind: held.kind,
        },
    })
}

/// The last deposit of type `kind` planet `planet` lists, when it lists one.
pub(crate) fn last_of_kind(
    doc: &Document,
    planet: u32,
    kind: &str,
) -> Result<Option<u32>, OpError> {
    let (_, facts) = planet_facts(doc, planet)?;
    for &id in facts.deposits.iter().rev() {
        if held(doc, id).is_ok_and(|held| held.kind == kind) {
            return Ok(Some(id));
        }
    }
    Ok(None)
}

/// A deposit type as the game names one: `d_minerals_3`.
pub(crate) fn check_deposit_kind(kind: &str) -> Result<(), OpError> {
    check_text("errors.what.deposit_type", kind, Form::Bare)
}

/// Planet `id`'s system and what its entry says.
fn planet_facts(doc: &Document, id: u32) -> Result<(u32, PlanetFacts), OpError> {
    let (node, src) = planet_entity(doc, id)?;
    let facts = planet::read(&node, src);
    Ok((planet_system(&node, src, id)?, facts))
}

/// A live deposit entry: where it stands, its type, and the planet holding it, `None` when
/// its holder is not a planet or it names none.
struct Held {
    anchor: Anchor,
    kind: String,
    planet: Option<u32>,
}

fn held(doc: &Document, id: u32) -> Result<Held, OpError> {
    let unknown = OpError::UnknownDeposit(id);
    let anchor = doc
        .added()
        .get(EntityKind::Deposit, id)
        .or_else(|| {
            let entity = doc.index().entity(keys::DEPOSIT, u64::from(id))?;
            Some(Anchor::Original(entity.stmt))
        })
        .ok_or(unknown)?;
    let subject = Subject::Record(anchor);
    let found = entity_at(doc, anchor).map_err(|e| subject.parse_error(e.offset, e.reason))?;
    // The slot may hold a tombstone, or another entity an add wrote in its place.
    let Some((node, buf)) =
        found.filter(|(node, buf)| node.key_str(buf) == Some(id.to_string().as_str()))
    else {
        return Err(OpError::UnknownDeposit(id));
    };
    let node = &node;
    let kind = read::scalar(node, keys::TYPE, buf)
        .ok_or_else(|| subject.parse_error(node.span().start, "the deposit has no type"))?;
    let planet = node
        .find(keys::DEPOSIT_HOLDER, buf)
        .filter(|holder| read::scalar(holder, keys::TYPE, buf) == Some(PLANET_HOLDER))
        .and_then(|holder| read::scalar_u32(holder, keys::ID, buf));
    Ok(Held {
        anchor,
        kind: kind.to_owned(),
        planet,
    })
}

/// Leave deposit `id`'s slot as the game leaves a removed one, or give back the slot an
/// add took.
fn free_entry(plan: &mut Plan, doc: &Document, id: u32, anchor: Anchor) -> Result<(), OpError> {
    let subject = Subject::Record(anchor);
    if doc.added().get(EntityKind::Deposit, id).is_none() {
        return plan.replace(doc, subject, anchor, alloc::tombstone(id).into_bytes());
    }
    let mut table = SlotTable::deposits(doc)?;
    table.free(plan, doc, subject, id, anchor)?;
    table.settle(plan, doc)?;
    Ok(())
}

/// Take `id` out of the planet's `deposits`, and the list with it when nothing else is
/// left in it.
fn unlist(edit: &mut Edit, id: u32) -> Result<(), OpError> {
    let block = edit
        .entity()?
        .find(keys::DEPOSITS, &edit.buf)
        .cloned()
        .ok_or(OpError::DepositNotOnPlanet(id))?;
    match unlist_in(edit, &block, &[id], Emptied::Drop) {
        0 => Err(OpError::DepositNotOnPlanet(id)),
        _ => Ok(()),
    }
}

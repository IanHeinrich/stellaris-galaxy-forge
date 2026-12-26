//! `AddDeposit` and `RemoveDeposit`: one entry of the top-level `deposit` table
//! and its id in the `deposits` list of the planet holding it. Nothing else is written, on a
//! colony too: a station working a removed deposit is left standing, and the game itself
//! demolishes districts over a lowered cap, removes what needed the deposit and drops the
//! clearing of a removed blocker on the next month tick.
//!
//! A new entry takes a slot as [`crate::format::save::write::map::add_system`] gives one, and its
//! id goes last in the planet's list, or in a list written last in the planet, where the game keeps
//! it. A removal leaves the entry's tombstone, `<id>=none`, and drops the list with its last
//! id: the game writes no empty `deposits`. A deposit added since the file was opened
//! gives its slot back instead, as [`crate::format::save::write::map::remove_system`] does for a
//! system's bodies.

use crate::document::Document;
use crate::emit::system::{DepositEntry, deposit_entry};
use crate::entity::facts::planet::{self, PlanetFacts};
use crate::entity::views::EntityKind;
use crate::format::save::alloc::{self, SlotTable};
use crate::format::save::read::planet_entry::named_planet;
use crate::format::save::read::pre_ftl::capital_planet;
use crate::format::save::reference::DEPOSIT_ON_PLANET;
use crate::format::save::write::id_list::{append, unlist};
use crate::format::save::write::lists;
use crate::format::save::write::shared::write_slot;
use crate::format::save::{entity_at, planet_entity, planet_system};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{Form, check_text};
use crate::ops::{Emitted, OpError, Plan, Subject};
use crate::overlay::Anchor;
use crate::projections::read;
use crate::session::Session;

pub(crate) fn plan_add(
    plan: &mut Plan,
    s: &Session,
    planet: u32,
    kind: &str,
) -> Result<Message, OpError> {
    let id = add_all(plan, &s.doc, planet, &[kind])?[0];
    Ok(Message::new("ops.added_deposit")
        .arg("deposit", kind)
        .arg("id", id.to_string())
        .arg("planet", named_planet(s, planet)?))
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
        ids.push(write_deposit(plan, doc, &mut table, kind.as_ref(), planet)?);
    }
    append(
        plan.edit_planet(doc, planet, system)?,
        &lists::planet::DEPOSITS,
        &ids,
    )?;
    Ok(ids)
}

/// Write a deposit of type `kind`, whose type the caller has checked, in the slot `table` gives
/// next. Planet `holder`, which it names, is to list the id returned.
pub(crate) fn write_deposit(
    plan: &mut Plan,
    doc: &Document,
    table: &mut SlotTable,
    kind: &str,
    holder: u32,
) -> Result<u32, OpError> {
    let slot = table.take();
    let id = slot.id();
    let holder_type = DEPOSIT_ON_PLANET.kind_in(doc);
    let entry = DepositEntry {
        id,
        kind,
        holder,
        holder_type: &holder_type,
    };
    write_slot(plan, doc, slot, table, Emitted::Record, |indent| {
        deposit_entry(indent, &entry)
    })?;
    Ok(id)
}

/// Add a deposit of each of `kinds` the capital of country `country` has none of to it, as
/// [`add_all`] does; none for an empire without a planet for a capital.
pub(crate) fn add_to_capital<T: AsRef<str>>(
    plan: &mut Plan,
    doc: &Document,
    country: u32,
    kinds: &[T],
) -> Result<(), OpError> {
    if kinds.is_empty() {
        return Ok(());
    }
    let Some(capital) = capital_planet(doc, country)? else {
        return Ok(());
    };
    let mut missing = Vec::new();
    for kind in kinds {
        if last_of_kind(doc, capital, kind.as_ref())?.is_none() {
            missing.push(kind);
        }
    }
    add_all(plan, doc, capital, &missing)?;
    Ok(())
}

pub(crate) fn plan_remove(plan: &mut Plan, s: &Session, deposit: u32) -> Result<Message, OpError> {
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
    let edit = plan.edit_planet(&s.doc, planet, system)?;
    if unlist(edit, &lists::planet::DEPOSITS, &[deposit])? == 0 {
        return Err(OpError::DepositNotOnPlanet(deposit));
    }
    Ok(Message::new("ops.removed_deposit")
        .arg("deposit", &held.kind)
        .arg("id", deposit.to_string())
        .arg("planet", named_planet(s, planet)?))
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
    let facts = planet::read(doc, &node, src);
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
    let holder_type = DEPOSIT_ON_PLANET.kind_in(doc);
    let planet = node
        .find(keys::DEPOSIT_HOLDER, buf)
        .filter(|holder| read::scalar(holder, keys::TYPE, buf) == Some(holder_type.as_str()))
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

//! What a megastructure's construction adds, written with the row by `AddMegastructure` and
//! taken back with it by `RemoveMegastructure`: timed modifiers on its system and the
//! system's bodies, deposits on those bodies, and variables its owner counts with.
//!
//! The caller says what, as the install's build chain gives it for the system; this module
//! only writes it. A modifier goes last in its entity's `timed_modifier`, a deposit as
//! `AddDeposit` writes one, and a variable the owner lacks in its place among the owner's
//! `variables`, which the game keeps sorted by name.

use std::collections::BTreeMap;

use crate::emit::system::{DepositEntry, deposit_entry};
use crate::entity::views::EntityKind;
use crate::format::save::added::{Table, row};
use crate::format::save::alloc::SlotTable;
use crate::format::save::write::id_list::{Emptied, append, items, statement, unlist};
use crate::format::save::write::megastructure_links;
use crate::format::save::write::place::{self, Place};
use crate::format::save::write::restore::tombstoned;
use crate::format::save::write::shared::write_slot;
use crate::format::save::write::timed_modifiers::{End, ItemEdit, set_items};
use crate::format::save::write::variables;
use crate::format::save::{planet_entity, planet_statement, planet_system};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::modifiers::{check_timed, listed_once};
use crate::ops::rules::{Form, check_text};
use crate::ops::{
    ConstructionDeposit, ConstructionModifier, Edit, Emitted, MegastructureConstruction,
    ModifierHost, OpError, Plan, RefusedStructure, Subject, VariableStep,
};
use crate::overlay::Anchor;
use crate::projections::read;
use crate::session::Session;

/// Refuse a construction the add cannot write as given.
pub(crate) fn check(
    s: &Session,
    kind: &str,
    system: u32,
    owner: Option<u32>,
    construction: &MegastructureConstruction,
) -> Result<(), OpError> {
    let refuse = megastructure_links::refuse(RefusedStructure::Type(kind.to_owned()));
    for item in &construction.modifiers {
        check_timed(&item.timed)?;
        if let ModifierHost::Body { body } = item.on {
            in_system(s, system, body)?;
        }
    }
    let hosted: Vec<(ModifierHost, &str)> = construction
        .modifiers
        .iter()
        .map(|item| (item.on, item.timed.modifier.as_str()))
        .collect();
    listed_once("errors.what.modifier", &hosted, |(_, modifier)| {
        (*modifier).to_owned()
    })?;
    for deposit in &construction.deposits {
        check_text("errors.what.deposit_type", &deposit.kind, Form::Bare)?;
        if !deleted(s, deposit.body)? {
            in_system(s, system, deposit.body)?;
        }
    }
    for raise in &construction.variables {
        check_text("errors.what.variable", &raise.variable, Form::Bare)?;
        if raise.by == 0 {
            return Err(refuse(
                Message::new("errors.reason.raised_by_zero").arg("variable", &raise.variable),
            ));
        }
        if owner.is_none() {
            return Err(refuse(
                Message::new("errors.reason.variable_needs_owner").arg("variable", &raise.variable),
            ));
        }
    }
    Ok(())
}

fn in_system(s: &Session, system: u32, body: u32) -> Result<(), OpError> {
    let (node, src) = planet_entity(&s.doc, body)?;
    if planet_system(&node, src, body)? != system {
        return Err(OpError::NotABody { body, system });
    }
    Ok(())
}

/// Whether body `body` is one the file held that a deletion has since left as `<id>=none`.
fn deleted(s: &Session, body: u32) -> Result<bool, OpError> {
    match planet_entity(&s.doc, body) {
        Ok(_) => Ok(false),
        Err(OpError::UnknownPlanet(_)) => Ok(planet_statement(&s.doc, body)?.is_some()),
        Err(e) => Err(e),
    }
}

/// Whether body `body` still stands in `system`: false once the save no longer holds it or
/// it stands elsewhere. A body the save cannot read is an error.
fn still_in(s: &Session, system: u32, body: u32) -> Result<bool, OpError> {
    match in_system(s, system, body) {
        Ok(()) => Ok(true),
        Err(OpError::UnknownPlanet(_) | OpError::NotABody { .. }) => Ok(false),
        Err(e) => Err(e),
    }
}

/// The modifiers of `construction`, by the entity they go on, each in the order listed.
fn by_host(
    construction: &MegastructureConstruction,
) -> BTreeMap<ModifierHost, Vec<&ConstructionModifier>> {
    let mut hosts: BTreeMap<ModifierHost, Vec<&ConstructionModifier>> = BTreeMap::new();
    for item in &construction.modifiers {
        hosts.entry(item.on).or_default().push(item);
    }
    hosts
}

/// Where a modifier on `host` goes when its entity has no `timed_modifier`.
fn timed_place(host: ModifierHost) -> &'static Place {
    match host {
        ModifierHost::System => &place::system::TIMED_MODIFIER,
        ModifierHost::Body { .. } => &place::planet::TIMED_MODIFIER,
    }
}

fn host_edit<'p>(
    plan: &'p mut Plan,
    s: &Session,
    system: u32,
    host: ModifierHost,
) -> Result<&'p mut Edit, OpError> {
    match host {
        ModifierHost::System => plan.edit(&s.doc, system),
        ModifierHost::Body { body } => plan.edit_planet(&s.doc, body, system),
    }
}

/// The modifiers the entity `edit` holds has in its `timed_modifier`.
fn held_modifiers(edit: &Edit) -> Result<Vec<String>, OpError> {
    Ok(read::timed_items(edit.entity()?, &edit.buf)
        .map(|item| read::text(item, keys::MODIFIER, &edit.buf))
        .collect())
}

/// `item` as an edit adding it last.
fn added(item: &ConstructionModifier) -> (&str, ItemEdit) {
    let add = ItemEdit::Add {
        at: End::Last,
        days: item.timed.written_days(),
    };
    (item.timed.modifier.as_str(), add)
}

/// Write `construction`'s modifiers on the system and its bodies; a body's go before
/// anything else the add writes there, as the game writes `timed_modifier` ahead of
/// `flags`.
pub(crate) fn write_modifiers(
    plan: &mut Plan,
    s: &Session,
    kind: &str,
    system: u32,
    construction: &MegastructureConstruction,
) -> Result<(), OpError> {
    for (host, items) in by_host(construction) {
        let edit = host_edit(plan, s, system, host)?;
        let held = held_modifiers(edit)?;
        if let Some(item) = items
            .iter()
            .find(|item| held.contains(&item.timed.modifier))
        {
            let held = match host {
                ModifierHost::System => Message::new("errors.reason.system_has_modifier"),
                ModifierHost::Body { body } => {
                    Message::new("errors.reason.planet_has_modifier").arg("body", body.to_string())
                }
            };
            return Err(megastructure_links::refuse(RefusedStructure::Type(
                kind.to_owned(),
            ))(held.arg("modifier", &item.timed.modifier)));
        }
        let adding: Vec<(&str, ItemEdit)> = items.into_iter().map(added).collect();
        set_items(edit, timed_place(host), &adding)?;
    }
    Ok(())
}

/// Change what the build of one type leaves in `system` and on `owner` for what another's
/// leaves: take back `going`, its deposits whoever wrote them, and write `coming`. A modifier
/// or deposit in both stays as it is, and a variable in both changes by the difference.
/// Returns what went and what came.
pub(crate) fn change(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    owner: Option<u32>,
    [going, coming]: [&MegastructureConstruction; 2],
) -> Result<[MegastructureConstruction; 2], OpError> {
    let stays = |item: &ConstructionModifier| {
        coming
            .modifiers
            .iter()
            .any(|new| new.on == item.on && new.timed.modifier == item.timed.modifier)
    };
    let mut took = held_there(plan, s, system, &going.modifiers, true)?;
    took.retain(|item| !stays(item));
    let wrote = held_there(plan, s, system, &coming.modifiers, false)?;
    swap_modifiers(plan, s, system, [&took, &wrote])?;
    let going_deposits = besides(&going.deposits, &coming.deposits);
    let coming_deposits = besides(&coming.deposits, &going.deposits);
    let taking = find_deposits(s, system, &going_deposits, Written::Ever)?;
    swap_deposits(plan, s, system, &taking, &coming_deposits)?;
    let mut lowered = Vec::new();
    let mut raised = Vec::new();
    if let Some(owner) = owner {
        let lowering = beyond(&going.variables, &coming.variables);
        raised = beyond(&coming.variables, &going.variables);
        if !lowering.is_empty() || !raised.is_empty() {
            lowered = variables::change(plan, s, owner, [&lowering, &raised])?;
        }
    }
    Ok([
        MegastructureConstruction {
            modifiers: took,
            deposits: taking.into_iter().map(|(d, _, _)| d.clone()).collect(),
            variables: lowered,
        },
        MegastructureConstruction {
            modifiers: wrote,
            deposits: coming_deposits,
            variables: raised,
        },
    ])
}

/// `deposits` without one for each alike in `others`.
fn besides(
    deposits: &[ConstructionDeposit],
    others: &[ConstructionDeposit],
) -> Vec<ConstructionDeposit> {
    let mut left = deposits.to_vec();
    for other in others {
        if let Some(at) = left.iter().position(|deposit| deposit == other) {
            left.remove(at);
        }
    }
    left
}

/// Take the modifiers `going` off their entities and put `coming` on, each entity's in one edit.
fn swap_modifiers(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    [going, coming]: [&[ConstructionModifier]; 2],
) -> Result<(), OpError> {
    let mut hosts: BTreeMap<ModifierHost, Vec<(&str, ItemEdit)>> = BTreeMap::new();
    for item in going {
        let edit = (item.timed.modifier.as_str(), ItemEdit::Remove);
        hosts.entry(item.on).or_default().push(edit);
    }
    for item in coming {
        hosts.entry(item.on).or_default().push(added(item));
    }
    for (host, items) in hosts {
        set_items(host_edit(plan, s, system, host)?, timed_place(host), &items)?;
    }
    Ok(())
}

/// Those of `modifiers` whose entity holds them now, or holds them not, as `held` says. One
/// whose body has left `system` is left out.
fn held_there(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    modifiers: &[ConstructionModifier],
    held: bool,
) -> Result<Vec<ConstructionModifier>, OpError> {
    let mut there = Vec::new();
    for item in modifiers {
        if let ModifierHost::Body { body } = item.on
            && !still_in(s, system, body)?
        {
            continue;
        }
        let holds = held_modifiers(host_edit(plan, s, system, item.on)?)?;
        if holds.contains(&item.timed.modifier) == held {
            there.push(item.clone());
        }
    }
    Ok(there)
}

/// What `steps` raises each variable by past what `others` does.
fn beyond(steps: &[VariableStep], others: &[VariableStep]) -> Vec<VariableStep> {
    let by = |name: &str| -> u32 {
        let of = others.iter().filter(|other| other.variable == name);
        of.map(|other| other.by).sum()
    };
    steps
        .iter()
        .map(|step| VariableStep {
            variable: step.variable.clone(),
            by: step.by.saturating_sub(by(&step.variable)),
        })
        .filter(|step| step.by > 0)
        .collect()
}

/// Write `construction`'s deposits and raise its variables on `owner`.
pub(crate) fn write_rest(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    owner: Option<u32>,
    construction: &MegastructureConstruction,
) -> Result<(), OpError> {
    swap_deposits(plan, s, system, &[], &construction.deposits)?;
    if let Some(owner) = owner
        && !construction.variables.is_empty()
    {
        variables::raise(plan.edit_country(&s.doc, owner)?, &construction.variables)?;
    }
    Ok(())
}

/// Take the deposits `going` out of the save and write `coming`, each planet's list changed in
/// one edit. An added deposit gives its slot back, and one of the file's leaves a tombstone.
fn swap_deposits(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    going: &[(&ConstructionDeposit, u32, Anchor)],
    coming: &[ConstructionDeposit],
) -> Result<(), OpError> {
    if going.is_empty() && coming.is_empty() {
        return Ok(());
    }
    let doc = &s.doc;
    let mut table = SlotTable::deposits(doc)?;
    let mut lists: BTreeMap<u32, [Vec<u32>; 2]> = BTreeMap::new();
    let mut freed = false;
    for &(deposit, id, anchor) in going.iter().rev() {
        let subject = Subject::Record(anchor);
        if doc.added().get(EntityKind::Deposit, id).is_some() {
            table.free(plan, doc, subject, id, anchor)?;
            freed = true;
        } else {
            plan.replace(doc, subject, anchor, tombstoned(doc, anchor, id)?)?;
        }
        if still_in(s, system, deposit.body)? {
            lists.entry(deposit.body).or_default()[0].push(id);
        }
    }
    for deposit in coming {
        let slot = table.take();
        let id = slot.id();
        let entry = DepositEntry {
            id,
            kind: &deposit.kind,
            holder: deposit.body,
        };
        write_slot(plan, doc, slot, &mut table, Emitted::Record, |indent| {
            deposit_entry(indent, &entry)
        })?;
        if !deleted(s, deposit.body)? {
            lists.entry(deposit.body).or_default()[1].push(id);
        }
    }
    if freed {
        table.settle(plan, doc)?;
    }
    for (body, [out, into]) in lists {
        relist(plan.edit_planet(doc, body, system)?, &out, &into)?;
    }
    Ok(())
}

/// Take `out` out of the planet's `deposits` and put `into` last there.
fn relist(edit: &mut Edit, out: &[u32], into: &[u32]) -> Result<(), OpError> {
    let block = edit.entity()?.find(keys::DEPOSITS, &edit.buf).cloned();
    let Some(block) = block.filter(|_| !out.is_empty() && !into.is_empty()) else {
        unlist(edit, keys::DEPOSITS, out, Emptied::Drop)?;
        return append(edit, &place::planet::DEPOSITS, into);
    };
    let mut ids: Vec<u32> = items(edit, &block).into_iter().map(|(id, _)| id).collect();
    ids.retain(|id| !out.contains(id));
    ids.extend(into);
    let text = statement(&edit.indent(block.span().start), keys::DEPOSITS, &ids);
    edit.bytes().replace_statement(block.span(), &text);
    Ok(())
}

/// Take back what `construction` wrote in `system` and on `owner`, as much of it as is still
/// there, and return that much.
pub(crate) fn take_back(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    owner: Option<u32>,
    construction: &MegastructureConstruction,
) -> Result<MegastructureConstruction, OpError> {
    let mut kept = MegastructureConstruction {
        modifiers: held_there(plan, s, system, &construction.modifiers, true)?,
        ..MegastructureConstruction::default()
    };
    swap_modifiers(plan, s, system, [&kept.modifiers, &[]])?;
    let deposits = find_deposits(s, system, &construction.deposits, Written::ThisSession)?;
    swap_deposits(plan, s, system, &deposits, &[])?;
    kept.deposits = deposits.into_iter().map(|(d, _, _)| d.clone()).collect();

    if let Some(owner) = owner
        && !construction.variables.is_empty()
    {
        kept.variables = variables::take_back(plan, s, owner, &construction.variables)?;
    }
    Ok(kept)
}

/// Which deposits [`find_deposits`] looks among.
#[derive(Clone, Copy, PartialEq)]
enum Written {
    ThisSession,
    Ever,
}

/// For each of `deposits`, a deposit of its type on its body, latest first taken, with its id
/// and slot; one no longer there is left out. A body deleted since leaves its added deposits
/// behind, so they are found by the holder they name.
fn find_deposits<'c>(
    s: &Session,
    system: u32,
    deposits: &'c [ConstructionDeposit],
    written: Written,
) -> Result<Vec<(&'c ConstructionDeposit, u32, Anchor)>, OpError> {
    let table = Table::Entity(EntityKind::Deposit);
    let mut taken: Vec<u32> = Vec::new();
    let mut found = Vec::new();
    for deposit in deposits {
        let ids = if still_in(s, system, deposit.body)? {
            let (node, src) = planet_entity(&s.doc, deposit.body)?;
            read::ids(&node, keys::DEPOSITS, src)
        } else {
            held_by(s, deposit.body)?
        };
        let mut pick = None;
        for id in ids.into_iter().rev() {
            let added = s.doc.added().get(table, id).is_some();
            if taken.contains(&id) || (written == Written::ThisSession && !added) {
                continue;
            }
            let Some(entry) = row(&s.doc, table, id)? else {
                continue;
            };
            if read::scalar(&entry.node, keys::TYPE, entry.src) == Some(deposit.kind.as_str()) {
                pick = Some((id, entry.anchor));
                break;
            }
        }
        if let Some((id, anchor)) = pick {
            taken.push(id);
            found.push((deposit, id, anchor));
        }
    }
    Ok(found)
}

/// The ids of the added deposits whose holder is planet `body`, lowest first.
fn held_by(s: &Session, body: u32) -> Result<Vec<u32>, OpError> {
    let table = Table::Entity(EntityKind::Deposit);
    let mut ids: Vec<u32> = s.doc.added().entries(table).map(|(id, _)| id).collect();
    ids.sort_unstable();
    let mut held = Vec::new();
    for id in ids {
        let Some(entry) = row(&s.doc, table, id)? else {
            continue;
        };
        let holder = entry
            .node
            .find(keys::DEPOSIT_HOLDER, entry.src)
            .and_then(|holder| read::scalar_u32(holder, keys::ID, entry.src));
        if holder == Some(body) {
            held.push(id);
        }
    }
    Ok(held)
}

/// The construction the add that wrote row `megastructure` this session gave it, and how
/// many of its effects it left out, as the document keeps them beside the row.
pub(crate) fn of_session(
    s: &Session,
    megastructure: u32,
) -> Option<(Option<MegastructureConstruction>, u32)> {
    let written = s.doc.added().written(megastructure)?;
    Some((written.construction.clone(), written.left_out))
}

//! The deposits a megastructure's construction gives the bodies of its system: written and
//! found again among those the bodies hold.

use std::collections::{BTreeMap, BTreeSet};

use crate::emit::system::{DepositEntry, deposit_entry};
use crate::entity::views::EntityKind;
use crate::format::save::added::{Table, row};
use crate::format::save::alloc::SlotTable;
use crate::format::save::planet_entity;
use crate::format::save::write::id_list::{Emptied, append, items, statement, unlist};
use crate::format::save::write::megastructures::construction::{deleted, still_in};
use crate::format::save::write::place;
use crate::format::save::write::shared::{FreedDeposits, write_slot};
use crate::format::save::write::table_rows::tombstoned;
use crate::keys;
use crate::ops::{ConstructionDeposit, Edit, Emitted, OpError, Plan, Subject};
use crate::overlay::Anchor;
use crate::projections::read;
use crate::session::Session;

/// Take the deposits `going` out of the save and write `coming`, each planet's list changed in
/// one edit. An added deposit gives its slot back, and one of the file's leaves a tombstone.
pub(crate) fn swap_deposits(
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

/// Take back `deposits`, those a construction of this session wrote in `system` and that are
/// still there, and return them. The caller settles `freed`.
pub(crate) fn take_back_deposits(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    deposits: &[ConstructionDeposit],
    freed: &mut FreedDeposits,
) -> Result<Vec<ConstructionDeposit>, OpError> {
    let mut taken = Vec::new();
    let mut lists: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    let among = Written::ThisSession { but: freed.ids() };
    for (deposit, id, anchor) in find_deposits(s, system, deposits, among)? {
        freed.free(plan, &s.doc, id, anchor)?;
        if still_in(s, system, deposit.body)? {
            lists.entry(deposit.body).or_default().push(id);
        }
        taken.push(deposit.clone());
    }
    for (body, out) in lists {
        relist(plan.edit_planet(&s.doc, body, system)?, &out, &[])?;
    }
    Ok(taken)
}

/// Which deposits [`find_deposits`] looks among.
#[derive(Clone, Copy)]
pub(crate) enum Written<'a> {
    /// Those added this session, less those of `but`.
    ThisSession {
        but: &'a BTreeSet<u32>,
    },
    Ever,
}

/// For each of `deposits`, a deposit of its type on its body, latest first taken, with its id
/// and slot; one no longer there is left out, and so is one whose body has left `system`. A body
/// deleted since leaves its added deposits behind, so they are found by the holder they name.
pub(crate) fn find_deposits<'c>(
    s: &Session,
    system: u32,
    deposits: &'c [ConstructionDeposit],
    written: Written<'_>,
) -> Result<Vec<(&'c ConstructionDeposit, u32, Anchor)>, OpError> {
    let table = Table::Entity(EntityKind::Deposit);
    let mut taken: Vec<u32> = Vec::new();
    let mut found = Vec::new();
    for deposit in deposits {
        let ids = if still_in(s, system, deposit.body)? {
            let (node, src) = planet_entity(&s.doc, deposit.body)?;
            read::ids(&node, keys::DEPOSITS, src)
        } else if deleted(s, deposit.body)? {
            held_by(s, deposit.body)?
        } else {
            continue;
        };
        let mut pick = None;
        for id in ids.into_iter().rev() {
            let among = match written {
                Written::ThisSession { but } => {
                    s.doc.added().get(table, id).is_some() && !but.contains(&id)
                }
                Written::Ever => true,
            };
            if taken.contains(&id) || !among {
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

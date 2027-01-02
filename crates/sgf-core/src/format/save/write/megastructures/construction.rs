//! What a megastructure's construction adds, written with the row by `AddMegastructure` and
//! taken back with it by `RemoveMegastructure`: timed modifiers on its system and the
//! system's bodies, deposits on those bodies, and variables its owner counts with.
//!
//! The caller says what, as the install's build chain gives it for the system; this module
//! only writes it. A modifier goes last in its entity's `timed_modifier`, a deposit as
//! `AddDeposit` writes one, and a variable the owner lacks in its place among the owner's
//! `variables`, which the game keeps sorted by name.

use std::collections::BTreeMap;

use crate::format::save::read::planet_entry::label_planet;
use crate::format::save::write::megastructures::construction_deposits::{
    Written, find_deposits, swap_deposits, take_back_deposits,
};
use crate::format::save::write::megastructures::megastructure_links;
use crate::format::save::write::place::{self, Place};
use crate::format::save::write::shared::{FreedDeposits, live_country};
use crate::format::save::write::table_rows::Gone;
use crate::format::save::write::timed_modifiers::{End, ItemEdit, set_items};
use crate::format::save::write::variables;
use crate::format::save::{planet_entity, planet_statement, planet_system};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::modifiers::{check_timed, listed_once};
use crate::ops::rules::{Form, check_text};
use crate::ops::{
    ConstructionDeposit, ConstructionModifier, Edit, MegastructureConstruction, ModifierHost,
    OpError, Plan, RefusedStructure, VariableStep,
};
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
pub(crate) fn deleted(s: &Session, body: u32) -> Result<bool, OpError> {
    match planet_entity(&s.doc, body) {
        Ok(_) => Ok(false),
        Err(OpError::UnknownPlanet(_)) => Ok(planet_statement(&s.doc, body)?.is_some()),
        Err(e) => Err(e),
    }
}

/// Whether body `body` still stands in `system`: false once the save no longer holds it or
/// it stands elsewhere. A body the save cannot read is an error.
pub(crate) fn still_in(s: &Session, system: u32, body: u32) -> Result<bool, OpError> {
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
                ModifierHost::Body { body } => Message::new("errors.reason.planet_has_modifier")
                    .arg("body", label_planet(s, body)),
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
pub(crate) fn change(
    plan: &mut Plan,
    s: &Session,
    system: u32,
    owner: Option<u32>,
    [going, coming]: [&MegastructureConstruction; 2],
) -> Result<(), OpError> {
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
    if let Some(owner) = owner {
        let lowering = beyond(&going.variables, &coming.variables);
        let raising = beyond(&coming.variables, &going.variables);
        if !lowering.is_empty() || !raising.is_empty() {
            variables::change(plan, s, owner, [&lowering, &raising])?;
        }
    }
    Ok(())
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
        variables::raise(live_country(plan, &s.doc, owner)?, &construction.variables)?;
    }
    Ok(())
}

/// What a row's construction wrote, with the row's system and owner.
pub(crate) type Built = (u32, Option<u32>, MegastructureConstruction);

/// Take back what the constructions `built` wrote in their systems and on their owners, as much
/// of it as is still there and `gone` does not take whole, and return that much. The caller
/// settles `freed`.
pub(crate) fn take_back(
    plan: &mut Plan,
    s: &Session,
    built: &[Built],
    gone: Gone,
    freed: &mut FreedDeposits,
) -> Result<MegastructureConstruction, OpError> {
    // One entity is edited once whatever the number of rows that wrote on it.
    let mut systems: BTreeMap<u32, MegastructureConstruction> = BTreeMap::new();
    let mut owners: BTreeMap<u32, Vec<VariableStep>> = BTreeMap::new();
    for (system, owner, construction) in built {
        let (system, owner) = (*system, *owner);
        let all = systems.entry(system).or_default();
        for item in &construction.modifiers {
            let stays = match item.on {
                ModifierHost::System => gone.systems.contains(&system),
                ModifierHost::Body { body } => gone.planets.contains(&body),
            };
            if !stays && !all.modifiers.contains(item) {
                all.modifiers.push(item.clone());
            }
        }
        let deposits = construction.deposits.iter();
        let left = deposits.filter(|deposit| !gone.planets.contains(&deposit.body));
        all.deposits.extend(left.cloned());
        let Some(owner) = owner else {
            continue;
        };
        for step in &construction.variables {
            let steps = owners.entry(owner).or_default();
            match steps.iter_mut().find(|s| s.variable == step.variable) {
                Some(held) => held.by = held.by.saturating_add(step.by),
                None => steps.push(step.clone()),
            }
        }
    }
    let mut kept = MegastructureConstruction::default();
    for (&system, all) in &systems {
        let modifiers = held_there(plan, s, system, &all.modifiers, true)?;
        swap_modifiers(plan, s, system, [&modifiers, &[]])?;
        kept.modifiers.extend(modifiers);
        (kept.deposits).extend(take_back_deposits(plan, s, system, &all.deposits, freed)?);
    }
    for (owner, steps) in owners {
        kept.variables
            .extend(variables::take_back(plan, s, owner, &steps)?);
    }
    Ok(kept)
}

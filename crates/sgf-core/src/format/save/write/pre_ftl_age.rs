//! `SetPreFtlAge`: a pre-FTL country moved to another age, as the game's
//! `set_pre_ftl_age_effect` leaves it but for the buildings it draws anew. The country holds
//! its age twice, as its `preftl_age` and as a flag of the same name, which the game's scripts
//! read, so the two are always written together.

use crate::cst::Node;
use crate::document::Document;
use crate::format::save::write::delete_pre_ftl::capital_planet;
use crate::format::save::write::deposits;
use crate::format::save::write::flag;
use crate::format::save::write::flags::{replace_flags, today};
use crate::format::save::write::government::write_government;
use crate::format::save::write::place;
use crate::format::save::write::planet_entry::write_quoted;
use crate::format::save::write::restore::{Found, Saved, country_edit, live};
use crate::format::save::write::teardown::some_ids;
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{Form, check_text, named_country};
use crate::ops::{Op, OpError, Plan, Planned, PreFtlAgeStart, SavedTable, TECH_PROGRESS_SITUATION};
use crate::projections::read;
use crate::session::Session;

/// A pre-FTL country's age, as the game's `set_pre_ftl_age_effect` leaves one, its new buildings
/// aside: the country's `preftl_age` and the flag named after it, in place of the old age's flag
/// and `start.cleared_flags`, with `start.flags`, each dated the save's date; the government's
/// `type`, authority and civics; the emblem, background and first two colours of its flag; and
/// `start.deposits` on the planet of its capital. Each `pre_ftl_tech_progress_situation` the
/// country lists starts again in place, at no progress and with no flags, so it keeps the one
/// situation it has; one with none gets none. Without a `start`, for an age the install does not
/// know, the field, the age's flag and the situation are written alone. A part the country lacks,
/// such as a government, is passed over. The capital's buildings and jobs stay the old age's until
/// the game sets the next one, and the colony's designation is the game's to change on the next
/// month.
pub(crate) fn plan_set(
    plan: &mut Plan,
    s: &Session,
    country: u32,
    age: &str,
    name: Option<&str>,
    start: &PreFtlAgeStart,
) -> Result<Planned, OpError> {
    const FLAG: &str = "errors.what.flag";
    check_text("errors.what.pre_ftl_age", age, Form::Bare)?;
    for flag in start.cleared_flags.iter().chain(&start.flags) {
        check_text(FLAG, flag, Form::Bare)?;
    }
    let doc = &s.doc;
    let found = live(doc, SavedTable::Country, country)?.ok_or(OpError::UnknownCountry(country))?;
    let (node, src) = (&found.node, found.src);
    let old = read::scalar(node, keys::PREFTL_AGE, src);
    let held = node.find(keys::FLAGS, src);
    let has = |flag: &str| held.is_some_and(|held| held.find(flag, src).is_some());
    let other_age = |flag: &str| {
        flag != age && (Some(flag) == old || start.cleared_flags.iter().any(|f| f == flag))
    };
    let others = start
        .cleared_flags
        .iter()
        .any(|flag| other_age(flag) && has(flag));
    if old == Some(age) && has(age) && !others {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.pre_ftl_age")
                .arg("empire", named_country(&s.graph, country))
                .arg("age", name.unwrap_or(age)),
        ));
    }

    let mut saved = Saved::default();
    let date = today(doc)?.hours().to_string();
    let edit = country_edit(plan, doc, &mut saved, country)?;
    write_quoted(edit, &place::country::PREFTL_AGE, Some(age))?;
    let mut set: Vec<(&str, String)> = Vec::new();
    for flag in std::iter::once(age).chain(start.flags.iter().map(String::as_str)) {
        if !set.iter().any(|(name, _)| *name == flag) {
            set.push((flag, date.clone()));
        }
    }
    let gone = |flag: &str| other_age(flag) || set.iter().any(|(name, _)| *name == flag);
    replace_flags(edit, gone, &set, &place::country::FLAGS)?;
    if let Some(government) = &start.government {
        write_government(edit, government)?;
    }
    let emblem = match &start.flag {
        Some(new) if node.find(keys::FLAG, src).is_some() => flag::write(plan, s, country, new)?,
        _ => None,
    };
    restart(plan, doc, &mut saved, &progress(doc, node, src)?)?;
    let homeworld = match start.deposits.is_empty() {
        true => None,
        false => capital_planet(doc, country)?,
    };
    let added = match homeworld {
        Some(planet) => deposits::add_all(plan, doc, planet, &start.deposits)?,
        None => Vec::new(),
    };

    let description = match name {
        Some(name) => Message::new("ops.set_pre_ftl_age.named").arg("age", name),
        None => Message::new("ops.set_pre_ftl_age.key").arg("age", age),
    }
    .arg("empire", named_country(&s.graph, country));
    let undone = Message::new("ops.undid").arg("edit", description.clone());
    let mut undo = Vec::new();
    // The save's `meta` holds the player's flag too, which no whole entity writes back.
    if let Some(flag) = emblem.filter(|_| s.graph.player_country == Some(country)) {
        undo.push(Op::SetEmpireFlag { country, flag });
    }
    undo.push(saved.undoing(&description));
    Ok(Planned {
        inverse: deposits::with_removals(&added, undo, undone),
        description,
    })
}

/// Whether country `country` has the situation that moves it to its next age.
pub(crate) fn progresses(doc: &Document, country: u32) -> Result<bool, OpError> {
    let found = live(doc, SavedTable::Country, country)?.ok_or(OpError::UnknownCountry(country))?;
    Ok(!progress(doc, &found.node, found.src)?.is_empty())
}

/// The situations of the country `node` that move it to its next age.
fn progress<'d>(
    doc: &'d Document,
    node: &Node,
    src: &[u8],
) -> Result<Vec<(u32, Found<'d>)>, OpError> {
    let running = node
        .find(keys::EVENTS, src)
        .map_or_else(Vec::new, |events| some_ids(events, keys::SITUATIONS, src));
    let mut progress = Vec::new();
    for id in running {
        if let Some(found) = live(doc, SavedTable::Situation, id)?
            && read::scalar(&found.node, keys::TYPE, found.src) == Some(TECH_PROGRESS_SITUATION)
        {
            progress.push((id, found));
        }
    }
    Ok(progress)
}

/// Start each of `situations` again.
fn restart(
    plan: &mut Plan,
    doc: &Document,
    saved: &mut Saved,
    situations: &[(u32, Found<'_>)],
) -> Result<(), OpError> {
    for (id, found) in situations {
        saved.keep(doc, SavedTable::Situation, *id, found.anchor)?;
        let edit = plan.edit_record(doc, found.anchor)?;
        for child in found.node.children() {
            match child.key_str(found.src) {
                Some(keys::PROGRESS | keys::LAST_MONTH_PROGRESS) => {
                    if let Some(value) = child.scalar_span() {
                        edit.replace_span(value, "0");
                    }
                }
                Some(keys::FLAGS | keys::VARIABLES) => {
                    edit.bytes().remove_statement(child.span());
                }
                _ => {}
            }
        }
    }
    Ok(())
}

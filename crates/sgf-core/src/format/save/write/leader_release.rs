//! Taking leaders out of everything their empires have them do. What the game itself leaves
//! naming a leader who is gone is left here too: saved event targets, the scopes of events under
//! way, the logs of finished dig sites, rifts and first contacts, and a country's own
//! `saved_leaders`.

use std::collections::BTreeSet;

use memchr::memmem;

use crate::NULL_ID;
use crate::cst::Node;
use crate::document::Document;
use crate::entity::facts::paragon::{EventStory, event_story};
use crate::format::save::write::flags;
use crate::format::save::write::fleet_teardown::{explored, stop_exploring};
use crate::format::save::write::id_list::{
    Emptied, drop_statements_naming, items, own_id, unlist, unlist_in,
};
use crate::format::save::write::leaders::{Leave, unassign};
use crate::format::save::write::move_fleet::bring_back;
use crate::format::save::write::pending_event;
use crate::format::save::write::restore::{
    Found, IdLines, Saved, country_edit, live, live_where, locate,
};
use crate::format::save::write::teardown::some_id;
use crate::keys;
use crate::ops::{Edit, OpError, Plan, SavedTable};
use crate::projections::read;
use crate::session::Session;

/// The `status` of a first contact an envoy is at work on.
const IN_PROGRESS: &str = "in_progress";

/// What a leader leaves with.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Going {
    /// Their ship, army or colony stays, and so does the fleet they explore a rift with.
    Alone,
    /// The caller takes what they are posted to, and its fleet leaves the rift.
    WithPost,
}

type LeavePost = fn(&mut Plan, &Document, &mut Saved, &[u32]) -> Result<(), OpError>;

/// Each `location.type` of an envoy or an advocate, and what takes them out of the lists there.
const APPOINTMENTS: [(&str, LeavePost); 7] = [
    ("empire", leave_embassies),
    ("spy_network", leave_spy_networks),
    ("first_contact_system", leave_contacts),
    ("shroud", leave_patrons),
    ("federation", leave_federations),
    ("galactic_community", leave_community),
    ("ideology", leave_ideologies),
];

/// Take `leaders`, each with their country, out of the leaders, the offices and the posts the
/// country has them in. Both ends of a council seat go, and of a post at a ship, an army or a
/// colony that stays; the `location` of one of the [`APPOINTMENTS`] is the caller's.
pub(crate) fn release(
    plan: &mut Plan,
    s: &Session,
    saved: &mut Saved,
    leaders: &[(u32, Option<u32>)],
    going: Going,
) -> Result<(), OpError> {
    let doc = &s.doc;
    let ids: Vec<u32> = leaders.iter().map(|&(id, _)| id).collect();
    let countries: BTreeSet<u32> = leaders.iter().filter_map(|&(_, country)| country).collect();
    for country in countries {
        let theirs = leaders.iter().filter(|&&(_, c)| c == Some(country));
        let theirs: Vec<u32> = theirs.map(|&(id, _)| id).collect();
        let edit = country_edit(plan, doc, saved, country)?;
        leave_country(edit, &theirs)?;
        leave_stories(edit, doc, &theirs)?;
    }
    let leave = Leave {
        posting: going == Going::Alone,
        council: true,
    };
    unassign(plan, s, saved, &ids, leave)?;
    for (_, leave) in APPOINTMENTS {
        leave(plan, doc, saved, &ids)?;
    }
    match going {
        Going::Alone => leave_rifts(plan, s, saved, &ids),
        Going::WithPost => Ok(()),
    }
}

/// Write the null id over each of `leaders` in the top-level `saved_leaders`, by which scripts find one:
/// what every 4.x save read has there for a leader who is gone.
pub(crate) fn forget_saved(
    plan: &mut Plan,
    doc: &Document,
    saved: &mut Saved,
    leaders: &[u32],
) -> Result<(), OpError> {
    let table = SavedTable::SavedLeaders;
    let Some(anchor) = locate(doc, table, 0)? else {
        return Ok(());
    };
    let edit = plan.edit_record(doc, anchor)?;
    let named: Vec<_> = edit
        .entity()?
        .children()
        .iter()
        .filter(|line| own_id(line, &edit.buf).is_some_and(|id| leaders.contains(&id)))
        .filter_map(Node::scalar_span)
        .collect();
    if named.is_empty() {
        return Ok(());
    }
    saved.keep(doc, table, 0, anchor)?;
    for span in named {
        edit.replace_span(span, NULL_ID.to_string());
    }
    Ok(())
}

/// Take the leaders off the country's `owned_leaders`, its `ruler` and its `heir`. On the first
/// day the heir takes over, or the game makes a new ruler.
fn leave_country(edit: &mut Edit, leaders: &[u32]) -> Result<(), OpError> {
    unlist(edit, keys::OWNED_LEADERS, leaders, Emptied::Keep)?;
    let country = edit.entity()?.clone();
    drop_statements_naming(edit, &country, keys::RULER, leaders, own_id);
    if let Some(government) = country.find(keys::GOVERNMENT, &edit.buf) {
        drop_statements_naming(edit, government, keys::HEIR, leaders, own_id);
    }
    Ok(())
}

/// Take the event that starts the story of one of the leaders off the country while it waits, as it
/// would fire for someone who is gone, with the flag the hire set beside it. A story under way
/// loses the flag alone, when the game would take it off for a leader who died.
fn leave_stories(edit: &mut Edit, doc: &Document, leaders: &[u32]) -> Result<(), OpError> {
    for &leader in leaders {
        let Some(story) = story_of(doc, leader)? else {
            continue;
        };
        if pending_event::take_out(edit, story.event)? || story.flag_ends_with_them {
            flags::drop_flags(edit, |flag| flag == story.country_flag)?;
        }
    }
    Ok(())
}

/// The story an add starts of leader `leader`, whichever way they joined.
pub(crate) fn story_of(
    doc: &Document,
    leader: u32,
) -> Result<Option<&'static EventStory>, OpError> {
    let found = live(doc, SavedTable::Leader, leader)?;
    Ok(found.and_then(|leader| {
        let flags: Vec<&str> = read::flags(&leader.node, leader.src).collect();
        event_story(&flags)
    }))
}

/// Take the envoys out of the `foreign_envoys` of every country's relations.
fn leave_embassies(
    plan: &mut Plan,
    doc: &Document,
    saved: &mut Saved,
    envoys: &[u32],
) -> Result<(), OpError> {
    let hosts = live_where(
        doc,
        SavedTable::Country,
        Some(doc.index()),
        keys::COUNTRY,
        |bytes| listed(bytes, keys::FOREIGN_ENVOYS, envoys),
        |_, _| true,
    )?;
    for (country, _) in hosts {
        let edit = country_edit(plan, doc, saved, country)?;
        let src = &edit.buf;
        let relations = edit.entity()?.find(keys::RELATIONS_MANAGER, src);
        let lists: Vec<Node> = relations
            .into_iter()
            .flat_map(|manager| manager.find_all(keys::RELATION, src))
            .filter_map(|relation| relation.find(keys::FOREIGN_ENVOYS, src).cloned())
            .collect();
        for list in lists {
            unlist_in(edit, &list, envoys, Emptied::Drop);
        }
    }
    Ok(())
}

fn leave_spy_networks(
    plan: &mut Plan,
    doc: &Document,
    saved: &mut Saved,
    envoys: &[u32],
) -> Result<(), OpError> {
    let table = SavedTable::SpyNetwork;
    for (id, network) in led(doc, table, keys::SPY_NETWORKS, None, envoys)? {
        saved.keep(doc, table, id, network.anchor)?;
        let edit = plan.edit_record(doc, network.anchor)?;
        drop_statements_naming(edit, &network.node, keys::LEADER, envoys, own_id);
    }
    Ok(())
}

/// Write the null id over an envoy in each first contact still under way, as one that waits for
/// an envoy has. One that is over keeps its leader, whoever is gone since.
fn leave_contacts(
    plan: &mut Plan,
    doc: &Document,
    saved: &mut Saved,
    envoys: &[u32],
) -> Result<(), OpError> {
    let table = SavedTable::FirstContact;
    let section = Some(keys::FIRST_CONTACTS);
    for (id, contact) in led(doc, table, keys::CONTACTS, section, envoys)? {
        if read::scalar(&contact.node, keys::STATUS, contact.src) != Some(IN_PROGRESS) {
            continue;
        }
        saved.keep(doc, table, id, contact.anchor)?;
        plan.edit_record(doc, contact.anchor)?
            .set_scalar(&[keys::LEADER], NULL_ID.to_string())?;
    }
    Ok(())
}

/// Write the null id over an envoy in each shroud patron's `leaders`, whose places are fixed.
fn leave_patrons(
    plan: &mut Plan,
    doc: &Document,
    saved: &mut Saved,
    envoys: &[u32],
) -> Result<(), OpError> {
    let table = SavedTable::PatronRelation;
    let patrons = live_where(
        doc,
        table,
        Some(doc.index()),
        keys::PATRON_RELATIONS,
        |bytes| listed(bytes, keys::LEADERS, envoys),
        |patron, src| {
            let held = read::ids(patron, keys::LEADERS, src);
            held.iter().any(|id| envoys.contains(id))
        },
    )?;
    for (id, patron) in patrons {
        saved.keep(doc, table, id, patron.anchor)?;
        let edit = plan.edit_record(doc, patron.anchor)?;
        let Some(list) = edit.entity()?.find(keys::LEADERS, &edit.buf).cloned() else {
            continue;
        };
        for (held, span) in items(edit, &list) {
            if envoys.contains(&held) {
                edit.replace_span(span, NULL_ID.to_string());
            }
        }
    }
    Ok(())
}

fn leave_federations(
    plan: &mut Plan,
    doc: &Document,
    saved: &mut Saved,
    envoys: &[u32],
) -> Result<(), OpError> {
    let table = SavedTable::Federation;
    let federations = live_where(
        doc,
        table,
        Some(doc.index()),
        keys::FEDERATION,
        |bytes| listed(bytes, keys::ENVOY, envoys),
        |_, _| true,
    )?;
    for (id, federation) in federations {
        let progression = federation
            .node
            .find(keys::FEDERATION_PROGRESSION, federation.src);
        let list = progression.and_then(|p| p.find(keys::ENVOY, federation.src));
        if let Some(list) = list {
            saved.keep(doc, table, id, federation.anchor)?;
            let edit = plan.edit_record(doc, federation.anchor)?;
            unlist_in(edit, list, envoys, Emptied::Drop);
        }
    }
    Ok(())
}

fn leave_community(
    plan: &mut Plan,
    doc: &Document,
    saved: &mut Saved,
    envoys: &[u32],
) -> Result<(), OpError> {
    let table = SavedTable::GalacticCommunity;
    if let Some(anchor) = locate(doc, table, 0)?
        && listed(doc.current(anchor)?, keys::EMISSARIES, envoys)
    {
        saved.keep(doc, table, 0, anchor)?;
        let edit = plan.edit_record(doc, anchor)?;
        unlist(edit, keys::EMISSARIES, envoys, Emptied::Drop)?;
    }
    Ok(())
}

/// Take the leaders out of the `advocates` of each ideology.
fn leave_ideologies(
    plan: &mut Plan,
    doc: &Document,
    saved: &mut Saved,
    leaders: &[u32],
) -> Result<(), OpError> {
    let table = SavedTable::Ideology;
    let ideologies = live_where(
        doc,
        table,
        doc.inner_index(keys::IDEOLOGIES)?,
        keys::IDEOLOGIES,
        |bytes| listed(bytes, keys::ADVOCATES, leaders),
        |_, _| true,
    )?;
    for (id, ideology) in ideologies {
        saved.keep(doc, table, id, ideology.anchor)?;
        let edit = plan.edit_record(doc, ideology.anchor)?;
        unlist(edit, keys::ADVOCATES, leaders, Emptied::Drop)?;
    }
    Ok(())
}

/// Leave each astral rift one of the leaders is exploring as one whose explorer left it halfway:
/// it keeps its progress and waits for another, and the fleet comes back.
fn leave_rifts(
    plan: &mut Plan,
    s: &Session,
    saved: &mut Saved,
    leaders: &[u32],
) -> Result<(), OpError> {
    let doc = &s.doc;
    let table = SavedTable::AstralRift;
    let section = Some(keys::ASTRAL_RIFTS);
    for (id, rift) in led(doc, table, keys::RIFTS, section, leaders)? {
        if !explored(&rift.node, rift.src) {
            continue;
        }
        saved.keep(doc, table, id, rift.anchor)?;
        let edit = plan.edit_record(doc, rift.anchor)?;
        edit.set_scalar(&[keys::EXPLORER_FLEET], NULL_ID.to_string())?;
        stop_exploring(edit)?;
        if let Some(fleet) = some_id(&rift.node, keys::EXPLORER_FLEET, rift.src) {
            bring_back(plan, s, saved, fleet, None)?;
        }
    }
    Ok(())
}

/// The rows of `table` whose `leader` is one of `leaders`, standing under `key` at the top level or in
/// the block `section`.
fn led<'d>(
    doc: &'d Document,
    table: SavedTable,
    key: &str,
    section: Option<&'static str>,
    leaders: &[u32],
) -> Result<Vec<(u32, Found<'d>)>, OpError> {
    let index = match section {
        Some(section) => doc.inner_index(section)?,
        None => Some(doc.index()),
    };
    let lines = IdLines::new(keys::LEADER, leaders);
    live_where(
        doc,
        table,
        index,
        key,
        |bytes| lines.found_in(bytes),
        |row, src| some_id(row, keys::LEADER, src).is_some_and(|id| leaders.contains(&id)),
    )
}

/// Whether a list `key` in `bytes`, at any depth, holds one of `ids`: what passes over a row before it
/// is parsed.
fn listed(bytes: &[u8], key: &str, ids: &[u32]) -> bool {
    let ids: Vec<String> = ids.iter().map(u32::to_string).collect();
    memmem::find_iter(bytes, format!("\t{key}=").as_bytes()).any(|at| {
        let list = &bytes[at..];
        let end = memchr::memchr(b'}', list).unwrap_or(list.len());
        list[..end]
            .split(u8::is_ascii_whitespace)
            .any(|item| ids.iter().any(|id| item == id.as_bytes()))
    })
}

#[cfg(test)]
mod tests {
    use super::APPOINTMENTS;
    use crate::entity::views::EntityKind;
    use crate::format::save::added::{Table, rows};
    use crate::format::save::write::leaders::is_post;
    use crate::keys;
    use crate::projections::read;
    use crate::session::Session;

    /// A game update that gives leaders a new kind of post fails here, and the post then needs
    /// a way out in [`APPOINTMENTS`].
    #[test]
    fn every_post_a_sample_leader_has_is_one_they_can_leave() {
        for sample in ["4.4-early", "4.5-day-one", "4.6-day-one"] {
            let path = format!("{}/../../testdata/{sample}.sav", env!("CARGO_MANIFEST_DIR"));
            let session = Session::open(&path).expect("the sample");
            let leaders = rows(&session.doc, Table::Entity(EntityKind::Leader)).expect("parses");
            let mut posted = 0;
            for leader in leaders {
                let Some(location) = leader.node.find(keys::LOCATION, leader.src) else {
                    continue;
                };
                let kind = read::scalar(location, keys::TYPE, leader.src).expect("its type");
                let known = is_post(location, leader.src)
                    || APPOINTMENTS
                        .iter()
                        .any(|&(appointment, _)| appointment == kind);
                assert!(known, "{sample}: leader {} is at a {kind}", leader.id);
                posted += 1;
            }
            assert!(posted > 0, "{sample}");
        }
    }
}

//! A leader who goes as the game takes one whose ship or country is gone: a tombstone in
//! `leaders`, out of the country's `owned_leaders`, and off any council position. And one
//! who only leaves a post.

use crate::Span;
use crate::cst::Node;
use crate::document::Document;
use crate::format::save::write::id_list::{Emptied, drop_statements_naming, own_id, unlist};
use crate::format::save::write::restore::{
    IdLines, Saved, country_edit, live, live_where, locate, tombstone_all,
};
use crate::format::save::write::teardown::some_id;
use crate::keys;
use crate::ops::{OpError, Plan, SavedTable};
use crate::overlay::Anchor;
use crate::projections::read;
use crate::session::Session;

/// Each kind of posting: its `location.type`, the table of what the leader is posted to, that
/// table's section, and the key that names the leader there.
const POSTINGS: [(&str, SavedTable, &str, &str); 3] = [
    ("planet", SavedTable::Colony, keys::COLONY, keys::GOVERNOR),
    ("army", SavedTable::Army, keys::ARMY, keys::LEADER),
    ("ship", SavedTable::Ship, keys::SHIPS, keys::LEADER),
];

/// The leaders the save holds among `ids`, each with its statement and its `country`.
pub(crate) fn leaders(
    doc: &Document,
    ids: &[u32],
) -> Result<Vec<(u32, Anchor, Option<u32>)>, OpError> {
    let mut found = Vec::new();
    for &id in ids {
        if let Some(leader) = live(doc, SavedTable::Leader, id)? {
            let country = some_id(&leader.node, keys::COUNTRY, leader.src);
            found.push((id, leader.anchor, country));
        }
    }
    Ok(found)
}

/// Tombstone each of `leaders`, take it out of its country's `owned_leaders` and take its
/// `leader` line off each council position naming it.
pub(crate) fn drop_leaders(
    plan: &mut Plan,
    s: &Session,
    saved: &mut Saved,
    leaders: &[(u32, Anchor, Option<u32>)],
) -> Result<(), OpError> {
    let doc = &s.doc;
    let dead: Vec<_> = leaders
        .iter()
        .map(|&(id, anchor, _)| (SavedTable::Leader, id, anchor))
        .collect();
    tombstone_all(plan, doc, saved, &dead)?;
    let mut countries: Vec<u32> = leaders.iter().filter_map(|&(_, _, c)| c).collect();
    countries.sort_unstable();
    countries.dedup();
    for country in countries {
        let ids: Vec<u32> = leaders
            .iter()
            .filter(|&&(_, _, c)| c == Some(country))
            .map(|&(id, _, _)| id)
            .collect();
        let edit = country_edit(plan, doc, saved, country)?;
        unlist(edit, keys::OWNED_LEADERS, &ids, Emptied::Keep)?;
    }
    let ids: Vec<u32> = leaders.iter().map(|&(id, _, _)| id).collect();
    leave_council(plan, doc, saved, &ids)
}

/// Which posts [`unassign`] takes a leader off.
#[derive(Clone, Copy)]
pub(crate) struct Leave {
    /// The colony the leader governs, or the army or ship they command.
    pub(crate) posting: bool,
    /// The council seat the leader holds.
    pub(crate) council: bool,
}

/// Take `leaders`, who stay with their country, off the posts `leave` names, both where the
/// post names the leader and where the leader names the post. An idle leader has neither a
/// `location` nor a `council_location`.
pub(crate) fn unassign(
    plan: &mut Plan,
    s: &Session,
    saved: &mut Saved,
    leaders: &[u32],
    leave: Leave,
) -> Result<(), OpError> {
    let doc = &s.doc;
    if leave.posting {
        for (_, table, section, key) in POSTINGS {
            let lines = IdLines::new(key, leaders);
            let named = |bytes: &[u8]| lines.found_in(bytes);
            let holds = |node: &Node, src: &[u8]| {
                some_id(node, key, src).is_some_and(|id| leaders.contains(&id))
            };
            for (id, post) in live_where(doc, table, Some(doc.index()), section, named, holds)? {
                saved.keep(doc, table, id, post.anchor)?;
                let edit = plan.edit_record(doc, post.anchor)?;
                let held = edit.entity()?.clone();
                drop_statements_naming(edit, &held, key, leaders, own_id);
            }
        }
    }
    if leave.council {
        leave_council(plan, doc, saved, leaders)?;
    }
    for &id in leaders {
        let Some(leader) = live(doc, SavedTable::Leader, id)? else {
            continue;
        };
        let posted = |location: &&Node| {
            let kind = read::text(location, keys::TYPE, leader.src);
            POSTINGS.iter().any(|&(posting, ..)| posting == kind)
        };
        let posting = leader.node.find(keys::LOCATION, leader.src);
        let seat = leader.node.find(keys::COUNCIL_LOCATION, leader.src);
        let gone: Vec<Span> = [
            posting.filter(posted).filter(|_| leave.posting),
            seat.filter(|_| leave.council),
        ]
        .into_iter()
        .flatten()
        .map(Node::span)
        .collect();
        if gone.is_empty() {
            continue;
        }
        saved.keep(doc, SavedTable::Leader, id, leader.anchor)?;
        let edit = plan.edit_record(doc, leader.anchor)?;
        for span in gone {
            edit.bytes().remove_statement(span);
        }
    }
    Ok(())
}

/// Take the `leader` line naming one of `leaders` off each council position, as the game
/// leaves a seat whose leader is gone.
fn leave_council(
    plan: &mut Plan,
    doc: &Document,
    saved: &mut Saved,
    leaders: &[u32],
) -> Result<(), OpError> {
    let Some(inner) = doc.inner_index(keys::COUNCIL_POSITIONS)? else {
        return Ok(());
    };
    let lines = IdLines::new(keys::LEADER, leaders);
    let src = doc.original();
    let seated: Vec<u32> = inner
        .entities(keys::COUNCIL_POSITIONS)
        .iter()
        .filter(|seat| {
            let bytes = seat.stmt.slice(src);
            lines.found_in(bytes)
        })
        .filter_map(|seat| u32::try_from(seat.id).ok())
        .collect();
    for id in seated {
        let Some(anchor) = locate(doc, SavedTable::CouncilPosition, id)? else {
            continue;
        };
        saved.keep(doc, SavedTable::CouncilPosition, id, anchor)?;
        let edit = plan.edit_record(doc, anchor)?;
        let seat = edit.entity()?.clone();
        drop_statements_naming(edit, &seat, keys::LEADER, leaders, own_id);
    }
    Ok(())
}

/// The leaders of the ships `ships`.
pub(crate) fn ship_leaders(doc: &Document, ships: &[u32]) -> Result<Vec<u32>, OpError> {
    let mut ids = Vec::new();
    for &ship in ships {
        if let Some(found) = live(doc, SavedTable::Ship, ship)? {
            ids.extend(some_id(&found.node, keys::LEADER, found.src));
        }
    }
    Ok(ids)
}

#[cfg(test)]
mod tests {
    use super::{Leave, unassign};
    use crate::format::save::write::restore::{Saved, live};
    use crate::message::Message;
    use crate::ops::{Op, Plan, SavedTable, spliced};
    use crate::session::Session;

    const SAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/4.4-early.sav");

    /// Three leaders with a council seat each: who governs a colony, who commands an army and who
    /// commands a ship.
    #[test]
    fn a_leader_leaves_the_posts_named_and_no_other() {
        let session = Session::open(SAMPLE).expect("the sample");
        let doc = &session.doc;
        for (leader, table, post, line) in [
            (90, SavedTable::Colony, 14, "\t\tgovernor=90\n"),
            (88, SavedTable::Army, 0, "\t\tleader=88\n"),
            (654_311_427, SavedTable::Ship, 15, "\t\tleader=654311427\n"),
        ] {
            let text = |table, id| {
                let found = live(doc, table, id).expect("parses").expect("in the save");
                String::from_utf8_lossy(found.src).into_owned()
            };
            let was = text(SavedTable::Leader, leader);
            let without = |text: &str, key: &str| {
                let start = text.find(&format!("\t\t{key}=\n")).expect("the block");
                let end = start + text[start..].find("\n\t\t}\n").expect("its close") + 5;
                format!("{}{}", &text[..start], &text[end..])
            };
            let block = &was[was.find("\t\tcouncil_location=").expect("a seat")..];
            let seat = id_in(block);
            assert!(text(table, post).contains(line), "{table:?}");
            for (posting, council) in [(true, false), (false, true), (true, true)] {
                let mut plan = Plan::new();
                let mut saved = Saved::default();
                let leave = Leave { posting, council };
                unassign(&mut plan, &session, &mut saved, &[leader], leave).expect("plans");
                let Op::RestoreEntities { entities, .. } =
                    saved.inverse(Message::new("ops.undo_of"))
                else {
                    panic!("not a restore");
                };
                let mut written = Vec::new();
                for entity in &entities {
                    let anchor = live(doc, entity.table, entity.id)
                        .expect("parses")
                        .expect("in the save")
                        .anchor;
                    let edit = plan.edit_record(doc, anchor).expect("an edit");
                    let bytes = spliced(&edit.buf, edit.splices.clone()).expect("no overlap");
                    let now = String::from_utf8(bytes).expect("text");
                    written.push(((entity.table, entity.id), entity.text.clone(), now));
                }
                let mut left = was.clone();
                if posting {
                    left = without(&left, "location");
                }
                if council {
                    left = without(&left, "council_location");
                }
                let mut expected = Vec::new();
                if posting {
                    let was = text(table, post);
                    expected.push(((table, post), was.clone(), was.replacen(line, "", 1)));
                }
                if council {
                    let was = text(SavedTable::CouncilPosition, seat);
                    let line = format!("\t\t\tleader={leader}\n");
                    let now = was.replacen(&line, "", 1);
                    assert_ne!(now, was);
                    expected.push(((SavedTable::CouncilPosition, seat), was, now));
                }
                expected.push(((SavedTable::Leader, leader), was.clone(), left));
                expected.sort();
                written.sort();
                assert_eq!(written, expected, "{table:?} {posting} {council}");
            }
        }
    }

    /// The `id` a `council_location` block names.
    fn id_in(block: &str) -> u32 {
        let id = block.split("id=").nth(1).expect("an id");
        let id = id.split_whitespace().next().expect("a number");
        id.parse().expect("a number")
    }
}

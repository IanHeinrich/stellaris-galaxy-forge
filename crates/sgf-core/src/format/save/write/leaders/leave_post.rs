//! A leader who goes as the game takes one whose ship or country is gone, and one who only
//! leaves a post.

use crate::Span;
use crate::cst::Node;
use crate::document::Document;
use crate::format::save::loaded::loaded_rows;
use crate::format::save::read::table_rows::{IdLines, live, live_where, locate, some_id};
use crate::format::save::searched;
use crate::format::save::write::id_list::{drop_statements_naming, own_id};
use crate::format::save::write::leaders::leader_release::{Going, forget_saved, release};
use crate::format::save::write::table_rows::tombstone_all;
use crate::keys;
use crate::ops::{OpError, Plan};
use crate::overlay::Anchor;
use crate::projections::read;
use crate::session::Session;
use crate::validate::links::Table;

/// Each kind of posting: its `location.type`, the table of what the leader is posted to and the
/// key that names the leader there.
const POSTINGS: [(&str, Table, &str); 3] = [
    ("planet", Table::Colony, keys::GOVERNOR),
    ("army", Table::Army, keys::LEADER),
    ("ship", Table::Ship, keys::LEADER),
];

/// The leaders the save holds among `ids`, each with its statement and its `country`.
pub(crate) fn leaders(
    doc: &Document,
    ids: &[u32],
) -> Result<Vec<(u32, Anchor, Option<u32>)>, OpError> {
    let mut found = Vec::new();
    for &id in ids {
        if let Some(leader) = live(doc, Table::Leader, id)? {
            let country = some_id(&leader.node, keys::COUNTRY, leader.src);
            found.push((id, leader.anchor, country));
        }
    }
    Ok(found)
}

/// Take each of `leaders`, who go with the ship, army or country they serve, out of what
/// names them, and leave their tombstones. Their post is the caller's.
pub(crate) fn drop_leaders(
    plan: &mut Plan,
    s: &Session,
    leaders: &[(u32, Anchor, Option<u32>)],
) -> Result<(), OpError> {
    if leaders.is_empty() {
        return Ok(());
    }
    let (going, dead): (Vec<_>, Vec<_>) = leaders
        .iter()
        .map(|&(id, anchor, country)| ((id, country), (Table::Leader, id, anchor)))
        .unzip();
    release(plan, s, &going, Going::WithPost)?;
    let ids: Vec<u32> = leaders.iter().map(|&(id, _, _)| id).collect();
    forget_saved(plan, &s.doc, &ids)?;
    tombstone_all(plan, &s.doc, &dead)
}

/// Which posts [`unassign`] takes a leader off.
#[derive(Clone, Copy)]
pub(crate) struct Leave {
    /// The colony the leader governs, or the army or ship they command.
    pub(crate) posting: bool,
    /// The council seat the leader holds.
    pub(crate) council: bool,
}

impl Leave {
    /// The posting alone.
    pub(crate) const POSTING: Self = Self {
        posting: true,
        council: false,
    };
}

/// Take `leaders`, who stay with their country, off the posts `leave` names, both where the
/// post names the leader and where the leader names the post. An idle leader has neither a
/// `location` nor a `council_location`.
pub(crate) fn unassign(
    plan: &mut Plan,
    s: &Session,
    leaders: &[u32],
    leave: Leave,
) -> Result<(), OpError> {
    let doc = &s.doc;
    if leave.posting {
        for (_, table, key) in POSTINGS {
            let lines = IdLines::new(key, leaders);
            let named = |bytes: &[u8]| lines.found_in(bytes);
            let holds = |node: &Node, src: &[u8]| {
                some_id(node, key, src).is_some_and(|id| leaders.contains(&id))
            };
            for (_, post) in live_where(doc, table, named, holds)? {
                let edit = plan.edit_record(doc, post.anchor)?;
                let held = edit.entity()?.clone();
                drop_statements_naming(edit, &held, key, leaders, own_id);
            }
        }
    }
    if leave.council {
        leave_council(plan, doc, leaders)?;
    }
    leave_places(plan, doc, leaders, leave)
}

/// Have `leaders` name none of the posts `leave` names. A colony or an army that goes takes its
/// own line with it, and the game leaves the `governor` of any other colony a freed leader has.
pub(crate) fn leave_places(
    plan: &mut Plan,
    doc: &Document,
    leaders: &[u32],
    leave: Leave,
) -> Result<(), OpError> {
    for &id in leaders {
        let Some(leader) = live(doc, Table::Leader, id)? else {
            continue;
        };
        let posted = |location: &&Node| is_post(location, leader.src);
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
        let edit = plan.edit_record(doc, leader.anchor)?;
        for span in gone {
            // Two colonies that go can have the same governor.
            if !edit.taken(span) {
                edit.bytes().remove_statement(span);
            }
        }
    }
    Ok(())
}

/// Whether the leader's `location` is a post [`unassign`] takes them off, not an envoy's.
pub(crate) fn is_post(location: &Node, src: &[u8]) -> bool {
    let kind = read::scalar(location, keys::TYPE, src);
    POSTINGS.iter().any(|&(posting, ..)| Some(posting) == kind)
}

/// Take the `leader` line naming one of `leaders` off each council position, as the game
/// leaves a seat whose leader is gone.
fn leave_council(plan: &mut Plan, doc: &Document, leaders: &[u32]) -> Result<(), OpError> {
    searched::note(Table::CouncilPosition);
    let lines = IdLines::new(keys::LEADER, leaders);
    let src = doc.original();
    let seated: Vec<u32> = loaded_rows(doc, Table::CouncilPosition)?
        .iter()
        .filter(|seat| lines.found_in(seat.stmt.slice(src)))
        .filter_map(|seat| u32::try_from(seat.id).ok())
        .collect();
    for id in seated {
        let Some(anchor) = locate(doc, Table::CouncilPosition, id)? else {
            continue;
        };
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
        if let Some(found) = live(doc, Table::Ship, ship)? {
            ids.extend(some_id(&found.node, keys::LEADER, found.src));
        }
    }
    Ok(ids)
}

#[cfg(test)]
mod tests {
    use super::{Leave, unassign};
    use crate::format::save::read::table_rows::live;
    use crate::message::Message;
    use crate::ops::{Op, Plan};
    use crate::overlay::Anchor;
    use crate::session::Session;
    use crate::validate::links::Table;

    const SAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/4.4-early.sav");

    /// Three leaders with a council seat each: who governs a colony, who commands an army and who
    /// commands a ship.
    #[test]
    fn a_leader_leaves_the_posts_named_and_no_other() {
        let session = Session::open(SAMPLE).expect("the sample");
        let doc = &session.doc;
        for (leader, table, post, line) in [
            (90, Table::Colony, 14, "\t\tgovernor=90\n"),
            (88, Table::Army, 0, "\t\tleader=88\n"),
            (654_311_427, Table::Ship, 15, "\t\tleader=654311427\n"),
        ] {
            let row = |table, id| live(doc, table, id).expect("parses").expect("in the save");
            let text = |table, id| String::from_utf8_lossy(row(table, id).src).into_owned();
            let at = |table, id| row(table, id).anchor;
            let was = text(Table::Leader, leader);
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
                let leave = Leave { posting, council };
                unassign(&mut plan, &session, &[leader], leave).expect("plans");
                let mut edited = session.clone();
                let op = Op::RemoveLeader { leader };
                plan.commit(&mut edited, op, Message::new("ops.removed"))
                    .expect("commits");
                let written: Vec<(Anchor, String)> = (edited.doc.overlay().slots())
                    .map(|(at, bytes)| (at, String::from_utf8_lossy(bytes).into_owned()))
                    .collect();
                let mut left = was.clone();
                if posting {
                    left = without(&left, "location");
                }
                if council {
                    left = without(&left, "council_location");
                }
                let mut expected = Vec::new();
                if posting {
                    let now = text(table, post).replacen(line, "", 1);
                    expected.push((at(table, post), now));
                }
                if council {
                    let was = text(Table::CouncilPosition, seat);
                    let line = format!("\t\t\tleader={leader}\n");
                    let now = was.replacen(&line, "", 1);
                    assert_ne!(now, was);
                    expected.push((at(Table::CouncilPosition, seat), now));
                }
                expected.push((at(Table::Leader, leader), left));
                expected.sort();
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

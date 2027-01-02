//! Custom connections: the `painted_galaxy_fe_custom_connection` star flags in a
//! system's `effect` block that Paint a Galaxy lays a fallen empire's hyperlanes by.

use std::collections::BTreeSet;

use super::flags::rewrite_flags;
use crate::format::scenario::fe_link::{self, MOST_IDS, flags, is_link_flag};
use crate::message::Message;
use crate::ops::rules::{each_once, named, refused_at, systems};
use crate::ops::{OpError, Plan};
use crate::projections::galaxy::FeLinkFlags;
use crate::projections::galaxy::SystemNode;
use crate::session::Session;

pub(super) fn set_links(
    plan: &mut Plan,
    s: &Session,
    anchor: u32,
    linked: &[u32],
) -> Result<Message, OpError> {
    let system = s
        .graph
        .systems
        .get(&anchor)
        .ok_or(OpError::UnknownSystem(anchor))?;
    if system.fe_zone.is_none() {
        return Err(refused_at(&s.graph, "errors.op.fe_link_no_zone", anchor));
    }
    let mut wanted: BTreeSet<u32> = BTreeSet::new();
    for &id in linked {
        if id == anchor {
            return Err(refused_at(&s.graph, "errors.op.fe_link_self", id));
        }
        if !s.graph.systems.contains_key(&id) {
            return Err(OpError::UnknownSystem(id));
        }
        wanted.insert(id);
    }
    // The mod stops at the first id an anchor carries, so an anchor keeps the one it has.
    let id = match (system.fe_link.id, wanted.is_empty()) {
        (Some(n), _) => Some(n),
        (None, true) => None,
        (None, false) => Some(
            fe_link::next_free_id(&s.graph)
                .ok_or_else(|| OpError::refused(Message::new("errors.op.fe_link_ids_exhausted")))?,
        ),
    };
    let description = match wanted.len() {
        0 => Message::new("ops.fe_zone_links_nearest"),
        n => Message::new("ops.linked_fe_zone").arg("systems", systems(n)),
    }
    .arg("system", named(&s.graph, system.id));
    let mut by_id: Vec<&SystemNode> = s.graph.systems.values().collect();
    by_id.sort_unstable_by_key(|other| other.id);
    for other in by_id {
        let mut link = other.fe_link.clone();
        if other.id == anchor {
            link.custom = !wanted.is_empty();
            link.id = id.filter(|_| !wanted.is_empty());
        }
        if let Some(n) = id {
            link.to.retain(|&m| m != n);
            if wanted.contains(&other.id) {
                link.to.push(n);
                link.to.sort_unstable();
            }
        }
        if link != other.fe_link {
            write_flags(plan, s, other.id, &link)?;
        }
    }
    Ok(description)
}

pub(super) fn set_flags(
    plan: &mut Plan,
    s: &Session,
    entries: &[(u32, FeLinkFlags)],
) -> Result<Message, OpError> {
    each_once(entries, |&(id, _)| id)?;
    for (_, link) in entries {
        if let Some(n) = link
            .id
            .into_iter()
            .chain(link.to.iter().copied())
            .find(|&n| n >= MOST_IDS)
        {
            return Err(OpError::refused(
                Message::new("errors.op.fe_link_id_out_of_range")
                    .arg("id", n.to_string())
                    .arg("most", MOST_IDS.to_string()),
            ));
        }
    }
    for (id, link) in entries {
        if !s.graph.systems.contains_key(id) {
            return Err(OpError::UnknownSystem(*id));
        }
        write_flags(plan, s, *id, link)?;
    }
    Ok(Message::new("ops.set_fe_links").arg("systems", systems(entries.len())))
}

fn write_flags(plan: &mut Plan, s: &Session, id: u32, link: &FeLinkFlags) -> Result<(), OpError> {
    let edit = plan.edit(&s.doc, id)?;
    rewrite_flags(edit, |flag, _| is_link_flag(flag), &flags(link))
}

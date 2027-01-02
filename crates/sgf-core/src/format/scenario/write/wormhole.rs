//! Wormhole pairs: the `painted_galaxy_wormhole_<n>` star flag both ends of a pair carry
//! in their `effect` block, with `empire_cluster` beside it.

use super::flags::rewrite_flags;
use crate::format::scenario::paint::{EMPIRE_CLUSTER, WORMHOLE_FLAG_PREFIX, is_wormhole_flag};
use crate::message::Message;
use crate::ops::rules::{each_once, named, systems};
use crate::ops::{OpError, Plan};
use crate::session::Session;

pub(super) fn set_pair(
    plan: &mut Plan,
    s: &Session,
    a: u32,
    b: u32,
    pair: Option<u32>,
) -> Result<Message, OpError> {
    if a == b {
        return Err(OpError::WormholeSelf(named(&s.graph, a)));
    }
    for id in [a, b] {
        if !s.graph.systems.contains_key(&id) {
            return Err(OpError::UnknownSystem(id));
        }
    }
    if let Some(n) = pair
        && s.graph
            .systems
            .values()
            .any(|other| other.id != a && other.id != b && other.wormhole_pair == Some(n))
    {
        return Err(OpError::refused(
            Message::new("errors.op.wormhole_pair_in_use").arg("pair", n.to_string()),
        ));
    }
    let description = match pair {
        Some(n) => Message::new("ops.joined_wormhole_pair").arg("pair", n.to_string()),
        None => Message::new("ops.removed_wormhole_pair_from"),
    }
    .arg("a", named(&s.graph, a))
    .arg("b", named(&s.graph, b));
    for id in [a, b] {
        write_end(plan, s, id, pair)?;
    }
    Ok(description)
}

pub(super) fn set_ends(
    plan: &mut Plan,
    s: &Session,
    entries: &[(u32, Option<u32>)],
) -> Result<Message, OpError> {
    each_once(entries, |&(id, _)| id)?;
    for (id, pair) in entries {
        if !s.graph.systems.contains_key(id) {
            return Err(OpError::UnknownSystem(*id));
        }
        write_end(plan, s, *id, *pair)?;
    }
    Ok(Message::new("ops.set_wormhole_pairs").arg("systems", systems(entries.len())))
}

/// Take every wormhole flag off `id`, with the `empire_cluster` standing right after
/// each, and write the pair's two flags at the end of the block.
fn write_end(plan: &mut Plan, s: &Session, id: u32, pair: Option<u32>) -> Result<(), OpError> {
    let edit = plan.edit(&s.doc, id)?;
    let new_flags: Vec<String> = pair
        .into_iter()
        .flat_map(|n| [flag(n), EMPIRE_CLUSTER.to_owned()])
        .collect();
    rewrite_flags(edit, paired, &new_flags)
}

/// A wormhole flag, or the `empire_cluster` written right after one.
fn paired(flag: &str, before: Option<&str>) -> bool {
    is_wormhole_flag(flag) || (flag == EMPIRE_CLUSTER && before.is_some_and(is_wormhole_flag))
}

fn flag(pair: u32) -> String {
    format!("{WORMHOLE_FLAG_PREFIX}{pair}")
}

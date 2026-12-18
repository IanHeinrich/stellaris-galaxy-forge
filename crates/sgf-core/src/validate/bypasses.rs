//! A save's bypasses that share a slot with one the game wrote, which an editor before
//! 0.27.4 numbered so: the game crashes while it loads the save. A wormhole pair is
//! renumbered, and a megastructure whose bypass the editor deletes is deleted and added
//! again.

use std::collections::BTreeSet;

use super::{Issue, IssueCode};
use crate::document::Document;
use crate::format::save::galaxy::bypasses::{SharedSlot, shared_slots};
use crate::format::save::write::megastructure_links::{DELETED_BYPASS_KINDS, GATEWAY, RELAY};
use crate::format::save::write::wormhole::WORMHOLE;
use crate::message::Message;
use crate::ops::rules::named;
use crate::projections::galaxy::GalaxyGraph;

/// One issue per wormhole pair with an end in a shared slot, its ends in id order, and one
/// per other bypass in a shared slot.
pub(crate) fn shared_bypass_slots(doc: &Document, g: &GalaxyGraph) -> Vec<Issue> {
    let Ok(shared) = shared_slots(doc, &g.systems) else {
        return Vec::new();
    };
    let mut pairs: BTreeSet<(u32, u32)> = BTreeSet::new();
    let mut issues = Vec::new();
    for bypass in &shared {
        if let Some((a, b)) = pair(bypass) {
            if pairs.insert((a.min(b), a.max(b))) {
                issues.push(Issue::new(
                    IssueCode::BypassSlotShared,
                    Message::new("validation.bypass_pair_shared")
                        .arg("a", named(g, a))
                        .arg("b", named(g, b)),
                    vec![a, b],
                ));
            }
            continue;
        }
        let shared = match bypass.kind.as_str() {
            WORMHOLE => "validation.bypass_shared.wormhole",
            GATEWAY => "validation.bypass_shared.gateway",
            RELAY => "validation.bypass_shared.relay",
            _ => "validation.bypass_shared.bypass",
        };
        let fix = match DELETED_BYPASS_KINDS.contains(&bypass.kind.as_str()) {
            true => "validation.bypass_fix.readd",
            false => "validation.bypass_fix.none",
        };
        let (message, systems) = match bypass.system {
            Some(system) => (
                Message::new(shared).arg("system", named(g, system)),
                vec![system],
            ),
            None => (
                Message::new("validation.bypass_id_shared").arg("id", bypass.id.to_string()),
                Vec::new(),
            ),
        };
        let message = message.arg("fix", Message::new(fix));
        issues.push(Issue::new(IssueCode::BypassSlotShared, message, systems));
    }
    issues
}

/// The systems of a wormhole's two ends, the end with the lower bypass first.
fn pair(bypass: &SharedSlot) -> Option<(u32, u32)> {
    if bypass.kind != WORMHOLE {
        return None;
    }
    let (system, partner, linked_to) = (bypass.system?, bypass.partner?, bypass.linked_to?);
    Some(match bypass.id < linked_to {
        true => (system, partner),
        false => (partner, system),
    })
}

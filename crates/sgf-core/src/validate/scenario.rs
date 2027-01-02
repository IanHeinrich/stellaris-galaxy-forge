//! The checks on what the game itself reads from a scenario: its marauder clans, the
//! space it builds the L-Cluster in, the systems it rolls beside a seat, the `effect`
//! blocks it ignores and the positions the editor cannot work out.

use std::collections::BTreeSet;

use super::{Issue, IssueCode, Severity};
use crate::format::scenario::header_counts::is_seat;
use crate::format::scenario::marauder;
use crate::guides::Guide;
use crate::message::{Message, MessageList};
use crate::ops::rules::fe_zone::label;
use crate::prepare::CLEAR_JUMPS;
use crate::projections::galaxy::marauder::MarauderRole;
use crate::projections::galaxy::{GalaxyGraph, SystemNode};

/// What the marauder initializers say against each other: one home per clan, and a raid
/// base beside its clan's home, else the mod adds nothing there.
pub(super) fn marauders(g: &GalaxyGraph, issues: &mut Vec<Issue>) {
    for (clan, homes) in marauder::homes(g) {
        if homes.len() < 2 {
            continue;
        }
        let names: Vec<String> = homes
            .iter()
            .filter_map(|id| g.systems.get(id))
            .map(|system| label(g, system))
            .collect();
        let duplicate = match homes.len() {
            2 => Message::new("validation.marauder_home_twice"),
            n => Message::new("validation.marauder_homes").count(n),
        };
        issues.push(Issue::new(
            IssueCode::MarauderHomeDuplicate,
            duplicate
                .arg("clan", clan.to_string())
                .arg("homes", MessageList::and(names)),
            homes,
        ));
    }
    let mut bases: Vec<(&SystemNode, u8)> = g
        .systems
        .values()
        .filter_map(|system| match system.marauder {
            Some(MarauderRole::Base(clan)) => Some((system, clan)),
            _ => None,
        })
        .collect();
    bases.sort_unstable_by_key(|(base, _)| base.id);
    for (base, clan) in bases {
        let beside_home =
            !marauder::neighbours_with_role(g, base, MarauderRole::Home(clan)).is_empty();
        if !beside_home {
            issues.push(Issue::new(
                IssueCode::MarauderBaseOrphan,
                Message::new("validation.marauder_base_orphan")
                    .arg("base", label(g, base))
                    .arg("clan", clan.to_string()),
                vec![base.id],
            ));
        }
    }
    marauders_bases_missing(g, issues);
}

/// Every marauder clan home with fewer than two raid bases of its clan hyperlaned to
/// it: a clan is its home and two bases beside it, and nothing adds the missing ones.
fn marauders_bases_missing(g: &GalaxyGraph, issues: &mut Vec<Issue>) {
    for (clan, homes) in marauder::homes(g) {
        for id in homes {
            let Some(home) = g.systems.get(&id) else {
                continue;
            };
            let bases = marauder::neighbours_with_role(g, home, MarauderRole::Base(clan));
            if bases.len() >= 2 {
                continue;
            }
            // A save from an older game can hold a clan with one base, and it runs; only a
            // home with none is worth more than a note.
            let (missing, severity) = match bases.len() {
                0 => ("validation.marauder_no_bases", Severity::Warning),
                1 => ("validation.marauder_one_base", Severity::Info),
                _ => unreachable!("fewer than two"),
            };
            let mut issue = Issue::new(
                IssueCode::MarauderBasesMissing,
                Message::new(missing)
                    .arg("home", label(g, home))
                    .arg("clan", clan.to_string()),
                vec![home.id],
            );
            issue.severity = severity;
            issues.push(issue);
        }
    }
}

/// Every system inside the circle the game builds the L-Cluster in.
pub(super) fn l_cluster(g: &GalaxyGraph, issues: &mut Vec<Issue>) {
    let guide = Guide::l_cluster();
    for system in g.systems.values() {
        if guide.contains(system.x, system.y) {
            issues.push(Issue::new(
                IssueCode::LClusterSystem,
                Message::new("validation.l_cluster_system").arg("system", label(g, system)),
                vec![system.id],
            ));
        }
    }
}

/// Every system with no initializer within [`CLEAR_JUMPS`] hyperlane jumps of a seat, in
/// one note. The game rolls them after the map is built, so no flag keeps a capital clear.
/// Wormholes are not jumps.
pub(super) fn rolled_near_seats(g: &GalaxyGraph, issues: &mut Vec<Issue>) {
    let seats: BTreeSet<u32> = g
        .systems
        .values()
        .filter(|s| is_seat(s))
        .map(|s| s.id)
        .collect();
    let mut rolled: Vec<&SystemNode> = g
        .within_jumps(&seats, CLEAR_JUMPS)
        .difference(&seats)
        .filter_map(|id| g.systems.get(id))
        .filter(|system| system.initializer.is_empty())
        .collect();
    if rolled.is_empty() {
        return;
    }
    rolled.sort_unstable_by_key(|system| system.id);
    let names: Vec<String> = rolled.iter().map(|system| label(g, system)).collect();
    issues.push(Issue::new(
        IssueCode::RolledNearSeat,
        Message::new("validation.rolled_near_seat")
            .count(CLEAR_JUMPS)
            .arg("systems", MessageList::and(names)),
        rolled.iter().map(|system| system.id).collect(),
    ));
}

/// Every system with more than one `effect` block, of which the game runs only the last.
pub(super) fn duplicate_effects(g: &GalaxyGraph, issues: &mut Vec<Issue>) {
    for system in g.systems.values().filter(|s| s.effect_blocks > 1) {
        issues.push(Issue::new(
            IssueCode::DuplicateSystemEffect,
            Message::new("validation.duplicate_system_effect")
                .arg("system", label(g, system))
                .count(system.effect_blocks as usize),
            vec![system.id],
        ));
    }
}

/// Every system and nebula with an axis or a radius that gives no number, naming what the file writes.
pub(super) fn unread_positions(g: &GalaxyGraph, issues: &mut Vec<Issue>) {
    for system in g.systems.values() {
        let Some(text) = &system.position_unread else {
            continue;
        };
        issues.push(Issue::new(
            IssueCode::PositionUnread,
            Message::new("validation.position_unread")
                .arg("system", label(g, system))
                .arg("text", text),
            vec![system.id],
        ));
    }
    for nebula in &g.nebulae {
        let Some(text) = &nebula.unread else {
            continue;
        };
        issues.push(Issue::new(
            IssueCode::PositionUnread,
            Message::new("validation.nebula_unread")
                .arg("nebula", g.shown_name(&nebula.name))
                .arg("text", text),
            Vec::new(),
        ));
    }
}

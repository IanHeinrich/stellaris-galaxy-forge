//! The checks on what Paint a Galaxy reads: its fallen empire zones, its seats and the
//! custom connections between them.

use std::collections::BTreeMap;

use super::{Issue, IssueCode};
use crate::format::scenario::fe_link::LINK_REACH;
use crate::format::scenario::fe_zone;
use crate::format::scenario::header_counts::{HeaderMismatch, for_graph, header_mismatch, is_seat};
use crate::format::scenario::marauder;
use crate::message::{Message, MessageList};
use crate::ops::rules::fe_zone::label;
use crate::projections::galaxy::{GalaxyGraph, PaintSpawnKind, SpawnScript, SystemNode};

/// Every fallen empire zone's ring must hold no system, its centre must lie on the map
/// and no two rings may share space. A save's systems anchor no zone, so this finds
/// nothing there.
pub(super) fn fe_zones(g: &GalaxyGraph, issues: &mut Vec<Issue>) {
    let mut anchors: Vec<(&SystemNode, (f64, f64), bool)> = g
        .systems
        .values()
        .filter_map(|system| {
            let zone = system.fe_zone.as_ref()?;
            let centre = fe_zone::centre((system.x, system.y), zone);
            Some((system, centre, !zone.preferred && !system.fe_link.custom))
        })
        .collect();
    anchors.sort_unstable_by_key(|(anchor, _, _)| anchor.id);
    for (i, &(anchor, centre, automatic)) in anchors.iter().enumerate() {
        let obstacles = fe_zone::obstacles(g, anchor.id, centre);
        if obstacles.off_map {
            issues.push(Issue::new(
                IssueCode::FeZoneOffMap,
                Message::new("validation.fe_zone_off_map").arg("anchor", label(g, anchor)),
                vec![anchor.id],
            ));
        }
        for blocker in obstacles.blockers {
            issues.push(Issue::new(
                IssueCode::FeZoneBlocked,
                Message::new(match automatic {
                    true => "validation.fe_zone_blocked_automatic",
                    false => "validation.fe_zone_blocked",
                })
                .arg("anchor", label(g, anchor))
                .arg("blocker", label(g, blocker)),
                vec![anchor.id, blocker.id],
            ));
        }
        for &(other, other_centre, other_automatic) in &anchors[i + 1..] {
            if fe_zone::overlaps(centre, other_centre) {
                issues.push(Issue::new(
                    IssueCode::FeZoneOverlap,
                    Message::new(match automatic || other_automatic {
                        true => "validation.fe_zone_overlap_automatic",
                        false => "validation.fe_zone_overlap",
                    })
                    .arg("anchor", label(g, anchor))
                    .arg("other", label(g, other)),
                    vec![anchor.id, other.id],
                ));
            }
        }
    }
}

/// `n` of what the plural message `key` counts.
fn counted(key: &'static str, n: u32) -> Message {
    Message::new(key).arg("n", n)
}

/// What Paint a Galaxy's seats say against each other and against the header: the
/// header's counts must fit the seats, one letter and Sol reserve one seat each, the
/// player's marker is on one seat, and a Sol seat and the Sol initializer go together.
/// A map with no scripted seat is not the mod's, so none of this applies to it.
pub(super) fn seats(g: &GalaxyGraph, issues: &mut Vec<Issue>) {
    let mut seated: Vec<&SystemNode> = g
        .systems
        .values()
        .filter(|system| system.spawn_script.is_some())
        .collect();
    if seated.is_empty() {
        return;
    }
    seated.sort_unstable_by_key(|system| system.id);
    let (seats, zones, clans) = for_graph(g);
    let message = header_mismatch(g, seats, zones, clans).map(|mismatch| match mismatch {
        HeaderMismatch::Empires { allowed } => Message::new("validation.header_empires")
            .arg("empires", counted("counts.empire", allowed))
            .arg("seats", counted("counts.seat", seats.seats)),
        HeaderMismatch::FallenEmpires { allowed } => {
            Message::new("validation.header_fallen_empires")
                .arg("empires", counted("counts.fallen_empire", allowed))
                .arg("zones", counted("counts.fallen_empire_zone", zones))
        }
        HeaderMismatch::Marauders { allowed } => Message::new("validation.header_marauders")
            .arg("marauders", counted("counts.marauder_clan", allowed))
            .arg("homes", counted("counts.clan_home", clans)),
    });
    if let Some(message) = message {
        issues.push(Issue::new(
            IssueCode::HeaderEmpireCount,
            message,
            Vec::new(),
        ));
    }
    let mut holders: BTreeMap<String, Vec<u32>> = BTreeMap::new();
    let mut players = Vec::new();
    for system in &seated {
        let Some(SpawnScript::PaintAGalaxy { kind, player, .. }) = &system.spawn_script else {
            continue;
        };
        match kind {
            PaintSpawnKind::Reserved(letter) => {
                holders.entry(letter.clone()).or_default().push(system.id);
            }
            PaintSpawnKind::Sol => holders.entry("Sol".to_owned()).or_default().push(system.id),
            PaintSpawnKind::Enabled | PaintSpawnKind::Preferred => {}
        }
        if *player {
            players.push(system.id);
        }
    }
    for (letter, systems) in holders {
        if systems.len() < 2 {
            continue;
        }
        issues.push(Issue::new(
            IssueCode::SeatLetterDuplicate,
            Message::new("validation.seat_letter_duplicate")
                .arg("letter", capitalised(&letter))
                .count(systems.len()),
            systems,
        ));
    }
    if players.len() > 1 {
        issues.push(Issue::new(
            IssueCode::PlayerSeatDuplicate,
            Message::new("validation.player_seat_duplicate").count(players.len()),
            players,
        ));
    }
    marauders_near_seats(g, issues);
}

/// Every marauder clan home standing within reach of a seat, which its raids hit first.
fn marauders_near_seats(g: &GalaxyGraph, issues: &mut Vec<Issue>) {
    let mut seats: Vec<&SystemNode> = g.systems.values().filter(|s| is_seat(s)).collect();
    seats.sort_unstable_by_key(|seat| seat.id);
    for (clan, homes) in marauder::homes(g) {
        for id in homes {
            let Some(home) = g.systems.get(&id) else {
                continue;
            };
            for seat in &seats {
                if seat.id != home.id && marauder::near_seat((home.x, home.y), (seat.x, seat.y)) {
                    issues.push(Issue::new(
                        IssueCode::MarauderNearSeat,
                        Message::new("validation.marauder_near_seat")
                            .arg("clan", clan.to_string())
                            .arg("home", label(g, home))
                            .arg("clearance", marauder::SEAT_CLEARANCE.to_string())
                            .arg("seat", label(g, seat)),
                        vec![home.id, seat.id],
                    ));
                }
            }
        }
    }
}

/// A painted scenario with systems but no automatic zones leaves the game only the rings
/// placed by hand, however many fallen empires it was asked for.
pub(super) fn automatic_zones(g: &GalaxyGraph, issues: &mut Vec<Issue>) {
    let painted = g
        .systems
        .values()
        .any(|system| system.spawn_script.is_some() || system.fe_zone.is_some());
    let zoned = g.systems.values().any(|system| system.fe_zone.is_some());
    if painted && !zoned {
        issues.push(Issue::new(
            IssueCode::FeZoneNoAutomatic,
            Message::new("validation.fe_zone_no_automatic"),
            Vec::new(),
        ));
    }
}

/// What the custom connections say against the zones: an anchor that takes them needs
/// an id some system links to, a link needs an anchor that takes its id, one id goes
/// to one anchor, and a link from beyond the mod's own reach is worth a look.
pub(super) fn fe_links(g: &GalaxyGraph, issues: &mut Vec<Issue>) {
    let mut systems: Vec<&SystemNode> = g.systems.values().collect();
    systems.sort_unstable_by_key(|system| system.id);
    let mut takers: BTreeMap<u8, Vec<&SystemNode>> = BTreeMap::new();
    for system in &systems {
        if system.fe_link.custom
            && system.fe_zone.is_some()
            && let Some(n) = system.fe_link.id
        {
            takers.entry(n).or_default().push(system);
        }
    }
    for anchor in systems.iter().filter(|system| system.fe_link.custom) {
        if anchor.fe_zone.is_none() {
            issues.push(Issue::new(
                IssueCode::FeLinkIsolated,
                Message::new("validation.fe_link_no_zone").arg("anchor", label(g, anchor)),
                vec![anchor.id],
            ));
            continue;
        }
        let linked = anchor
            .fe_link
            .id
            .is_some_and(|n| systems.iter().any(|system| system.fe_link.to.contains(&n)));
        if !linked {
            issues.push(Issue::new(
                IssueCode::FeLinkIsolated,
                Message::new("validation.fe_link_unlinked").arg("anchor", label(g, anchor)),
                vec![anchor.id],
            ));
        }
    }
    for (n, anchors) in takers.iter().filter(|(_, anchors)| anchors.len() > 1) {
        for anchor in anchors {
            let others: Vec<&&SystemNode> = anchors
                .iter()
                .filter(|other| other.id != anchor.id)
                .collect();
            let names: Vec<String> = others.iter().map(|other| label(g, other)).collect();
            let mut involved = vec![anchor.id];
            involved.extend(others.iter().map(|other| other.id));
            issues.push(Issue::new(
                IssueCode::FeLinkShared,
                Message::new("validation.fe_link_shared")
                    .arg("anchor", label(g, anchor))
                    .arg("id", n.to_string())
                    .arg("others", MessageList::and(names)),
                involved,
            ));
        }
    }
    for system in &systems {
        for n in &system.fe_link.to {
            let Some(anchors) = takers.get(n) else {
                issues.push(Issue::new(
                    IssueCode::FeLinkDangling,
                    Message::new("validation.fe_link_dangling")
                        .arg("system", label(g, system))
                        .arg("id", n.to_string()),
                    vec![system.id],
                ));
                continue;
            };
            for anchor in anchors {
                let zone = anchor.fe_zone.as_ref().expect("a taker anchors a zone");
                let centre = fe_zone::centre((anchor.x, anchor.y), zone);
                let d = fe_zone::distance(centre, (system.x, system.y));
                if d > LINK_REACH {
                    issues.push(Issue::new(
                        IssueCode::FeLinkFar,
                        Message::new("validation.fe_link_far")
                            .arg("system", label(g, system))
                            .arg("distance", format!("{d:.0}")),
                        vec![system.id, anchor.id],
                    ));
                }
            }
        }
    }
}

/// `a` as `A` and `alpha` as `Alpha`, as the Reserved Spawns traits spell them.
fn capitalised(name: &str) -> String {
    let mut chars = name.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

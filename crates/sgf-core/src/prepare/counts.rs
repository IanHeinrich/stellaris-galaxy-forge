//! Which of a scenario's header counts follow what a batch leaves on the map.

use std::collections::{BTreeMap, BTreeSet};

use super::plan::Plan;
use super::seats::seat_counts_after;
use super::{PrepareChoice, PrepareRow};
use crate::as_u32;
use crate::format::scenario::header_counts::fallen_count;
use crate::keys::scenario as keys;
use crate::ops::Op;
use crate::projections::galaxy::GalaxyGraph;
use crate::projections::galaxy::marauder::{self, MarauderRole};

/// The fallen empire zones and the marauder clans the map holds once `ops` apply.
struct Counted {
    zones: u32,
    clans: u32,
}

impl Counted {
    fn after(graph: &GalaxyGraph, ops: &[Op]) -> Self {
        let mut zoned = BTreeMap::new();
        let mut roles = BTreeMap::new();
        for op in ops {
            match op {
                Op::SetFeZone { system, zone } => {
                    zoned.insert(*system, zone.is_some());
                }
                Op::SetInitializer {
                    system,
                    initializer,
                } => {
                    roles.insert(*system, initializer.as_deref().and_then(marauder::role));
                }
                _ => {}
            }
        }
        let systems = graph.systems.values();
        let zones = systems
            .clone()
            .filter(|s| zoned.get(&s.id).copied().unwrap_or(s.fe_zone.is_some()))
            .count();
        let clans: BTreeSet<u8> = systems
            .filter_map(|s| match roles.get(&s.id).copied().unwrap_or(s.marauder) {
                Some(MarauderRole::Home(clan)) => Some(clan),
                _ => None,
            })
            .collect();
        Self {
            zones: as_u32(zones),
            clans: as_u32(clans.len()),
        }
    }
}

/// The header keys that bring the fallen empire and marauder counts down to what the map
/// holds once `ops` apply, for each of the two the ops change. A default above what is
/// left comes down to it and one below stays; a max follows the map exactly where the
/// dialect sizes it by the map, and comes down to it elsewhere. Only Paint a Galaxy states
/// fallen empire zones. When the game rolls the marauder clans, their max opens to the
/// clans the game knows and their default stays, down to that many, so the in-game setting
/// decides how many spawn. Under New random seats the empire default comes down to the seats
/// any empire may take among the seats drawn, as the kinds move with them. Keys the header
/// lacks or does not state as a whole number are left alone.
pub(super) fn header_counts(plan: &Plan<'_>, ops: &[Op]) -> Option<Op> {
    let Plan { profile, graph, .. } = *plan;
    let was = Counted::after(graph, &[]);
    let now = Counted::after(graph, ops);
    let held = |key| graph.header_count(key);
    let clamp = |key: &'static str, to: u32| held(key).filter(|&n| n > to).map(|_| (key, to));
    let max = |key: &'static str, to: u32| {
        let capped = |n: u32| match profile.exact_maxes() {
            true => to,
            false => n.min(to),
        };
        held(key)
            .filter(|&n| capped(n) != n)
            .map(|n| (key, capped(n)))
    };
    let mut entries = Vec::new();
    if now.zones != was.zones {
        let fallen = fallen_count(now.zones);
        entries.extend([
            max(keys::FALLEN_EMPIRE_MAX, fallen),
            clamp(keys::FALLEN_EMPIRE_DEFAULT, fallen),
        ]);
    }
    if plan.chosen(PrepareRow::MarauderClans) == PrepareChoice::GameDecides {
        let known = u32::from(marauder::CLANS);
        entries.extend([
            clamp(keys::MARAUDER_EMPIRE_DEFAULT, known),
            held(keys::MARAUDER_EMPIRE_MAX)
                .filter(|&n| n != known)
                .map(|_| (keys::MARAUDER_EMPIRE_MAX, known)),
        ]);
    } else if now.clans != was.clans {
        entries.extend([
            clamp(keys::MARAUDER_EMPIRE_DEFAULT, now.clans),
            max(keys::MARAUDER_EMPIRE_MAX, now.clans),
        ]);
    }
    if plan.chosen(PrepareRow::EmpireSeats) == PrepareChoice::RandomSeats {
        let seats = seat_counts_after(graph, ops);
        entries.push(clamp(keys::NUM_EMPIRE_DEFAULT, seats.safe()));
    }
    let entries: Vec<(String, String)> = entries
        .into_iter()
        .flatten()
        .map(|(key, n)| (key.to_owned(), n.to_string()))
        .collect();
    (!entries.is_empty()).then_some(Op::SetHeaderKeys { entries })
}

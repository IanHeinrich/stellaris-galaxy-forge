//! The marauder clans a map places by initializer. A clan is one system carrying the
//! game's `marauder_N_1` initializer, whose `init_effect` creates the clan's country and
//! flags the system `marauder_capital_N`; its two raid bases carry `marauder_N_2` and
//! `marauder_N_3`. In a random galaxy the home spawns the bases beside itself; in a
//! static one Paint a Galaxy adds them on day one beside any home with no
//! `marauder_system` neighbour. The game knows three clans and no more.

use std::collections::{BTreeMap, BTreeSet};

use crate::format::scenario::fe_zone;
use crate::projections::galaxy::marauder::MarauderRole;
pub use crate::projections::galaxy::marauder::{CLANS, role};
use crate::projections::galaxy::{Galaxy, SystemNode};

/// How close to a seat a clan's home may stand before its raids hit that empire first.
pub(crate) const SEAT_CLEARANCE: f64 = 30.0;

/// Clan → the systems carrying its home, ascending; a clan with none is absent.
pub fn homes(galaxy: &Galaxy) -> BTreeMap<u8, Vec<u32>> {
    let mut homes: BTreeMap<u8, Vec<u32>> = BTreeMap::new();
    for system in galaxy.systems.values() {
        if let Some(MarauderRole::Home(clan)) = system.marauder {
            homes.entry(clan).or_default().push(system.id);
        }
    }
    for ids in homes.values_mut() {
        ids.sort_unstable();
    }
    homes
}

/// How many clans have at least one home on the map.
pub fn clan_count(galaxy: &Galaxy) -> u32 {
    clans(galaxy.systems.values().map(|system| system.marauder))
}

/// How many clans have a home among `roles`, one for each system.
pub(crate) fn clans(roles: impl IntoIterator<Item = Option<MarauderRole>>) -> u32 {
    let clans: BTreeSet<u8> = roles
        .into_iter()
        .filter_map(|role| match role {
            Some(MarauderRole::Home(clan)) => Some(clan),
            _ => None,
        })
        .collect();
    crate::as_u32(clans.len())
}

/// Whether a home at `home` stands within [`SEAT_CLEARANCE`] of a seat at `seat`.
pub(crate) fn near_seat(home: (f64, f64), seat: (f64, f64)) -> bool {
    fe_zone::distance(home, seat) < SEAT_CLEARANCE
}

/// The systems hyperlaned to `system` that carry `role`, ascending by id.
pub(crate) fn neighbours_with_role(
    galaxy: &Galaxy,
    system: &SystemNode,
    role: MarauderRole,
) -> Vec<u32> {
    let mut ids: Vec<u32> = system
        .lanes
        .iter()
        .filter(|lane| {
            galaxy
                .systems
                .get(&lane.to)
                .is_some_and(|other| other.marauder == Some(role))
        })
        .map(|lane| lane.to)
        .collect();
    ids.sort_unstable();
    ids
}

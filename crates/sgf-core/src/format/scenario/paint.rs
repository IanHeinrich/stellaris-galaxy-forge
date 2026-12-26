//! Paint a Galaxy's dialect of a scenario: the one place that knows its names.
//!
//! A wormhole pair is `set_star_flag = painted_galaxy_wormhole_<n>` on both of its
//! ends, with `empire_cluster` beside it to keep empires off them; the mod joins the
//! two systems carrying one number at game start.

pub mod script;

use std::collections::BTreeMap;

use memchr::memmem;

use crate::projections::galaxy::{BypassLink, Galaxy};
use crate::rng::unit;

/// What every spawn script, star flag and initializer of the mod's dialect starts with.
const PREFIX: &str = "painted_galaxy_";
/// The phrase in the header comment Forge writes on a profile export.
pub(crate) const HEADER_NOTE: &str = "for the Paint a Galaxy mod";
/// The mod's random-list initializer for an empty system near a spawn.
pub(crate) const RL_BASIC: &str = "painted_galaxy_rl_basic";
/// What each of the mod's random lists of ordinary starts is named with.
const RANDOM_LIST_PREFIX: &str = "painted_galaxy_rl_";
/// The star flag a system given [`RL_BASIC`] carries, so the mod knows it chose it.
pub(crate) const AUTOMATIC_INITIALIZER_FLAG: &str = "painted_galaxy_automatic_initializer";
/// The star flag both ends of the n-th wormhole pair carry, `n` appended.
pub(crate) const WORMHOLE_FLAG_PREFIX: &str = "painted_galaxy_wormhole_";
/// The star flag beside it that keeps an empire from spawning on the pair.
pub const EMPIRE_CLUSTER: &str = "empire_cluster";
/// The game's own initializer for Sol, the one a Sol seat is meant to stand on.
pub const SOL_INITIALIZER: &str = "sol_system_initializer";
/// The mod's Steam Workshop item.
pub const WORKSHOP_ID: &str = "3532904115";

/// The game's random empire starts, which Paint a Galaxy gives a seat: the mod's homeworld
/// fix runs only on a system whose initializer sets `empire_home_system`, before any
/// effect the scenario writes.
pub(crate) const RANDOM_EMPIRE_STARTS: [&str; 6] = [
    "random_empire_init_01",
    "random_empire_init_02",
    "random_empire_init_03",
    "random_empire_init_04",
    "random_empire_init_05",
    "random_empire_init_06",
];

/// The random empire start a seat on system `id` is given when nothing draws one: a draw
/// from the id alone, so neighbouring ids land independently.
pub fn random_empire_start(id: u32) -> &'static str {
    random_empire_start_at(unit(0, id))
}

/// The random empire start `unit`, in `[0, 1)`, falls on, each as likely as the next.
pub(crate) fn random_empire_start_at(unit: f64) -> &'static str {
    let at = (unit * RANDOM_EMPIRE_STARTS.len() as f64) as usize;
    RANDOM_EMPIRE_STARTS[at.min(RANDOM_EMPIRE_STARTS.len() - 1)]
}

/// The pair number of the first `painted_galaxy_wormhole_<n>` among `flags`.
pub fn wormhole_pair<'a>(flags: impl Iterator<Item = &'a str>) -> Option<u32> {
    flags.filter_map(wormhole_pair_of).next()
}

/// The pair number a star flag names, `None` for any other flag.
pub fn wormhole_pair_of(flag: &str) -> Option<u32> {
    flag.strip_prefix(WORMHOLE_FLAG_PREFIX)?.parse().ok()
}

/// Whether `initializer` is one of the mod's random lists, which draw an ordinary start.
pub fn is_random_list(initializer: &str) -> bool {
    initializer.starts_with(RANDOM_LIST_PREFIX)
}

/// Whether a star flag names a wormhole pair.
pub(crate) fn is_wormhole_flag(flag: &str) -> bool {
    flag.starts_with(WORMHOLE_FLAG_PREFIX)
}

/// Every pair whose number stands on exactly two systems, as the links the map draws,
/// lower id first and ascending by number. A number on one system or on three is no
/// pair the mod can join.
pub fn wormhole_pairs(galaxy: &Galaxy) -> Vec<BypassLink> {
    let mut ends: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for system in galaxy.systems.values() {
        if let Some(pair) = system.wormhole_pair {
            ends.entry(pair).or_default().push(system.id);
        }
    }
    ends.into_values()
        .filter_map(|mut ids| {
            ids.sort_unstable();
            match ids[..] {
                [a, b] => Some(BypassLink::Wormhole { a, b }),
                _ => None,
            }
        })
        .collect()
}

/// Whether `bytes` carry the mod's dialect anywhere, or Forge's header for the mod.
pub fn is_painted(bytes: &[u8]) -> bool {
    has_dialect(bytes) || has_header_note(bytes)
}

/// Whether `bytes` carry the mod's dialect anywhere.
pub(crate) fn has_dialect(bytes: &[u8]) -> bool {
    memmem::find(bytes, PREFIX.as_bytes()).is_some()
}

/// Whether `bytes` carry the header comment Forge writes on a profile export.
pub(crate) fn has_header_note(bytes: &[u8]) -> bool {
    memmem::find(bytes, HEADER_NOTE.as_bytes()).is_some()
}

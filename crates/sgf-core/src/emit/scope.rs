//! The scope a save keeps beside an event chain or an event to come.

use super::Lines;
use crate::NULL_ID;
use crate::keys;
use crate::rng;

/// The lines at `depth` of a scope that is country `country` alone. `salt` tells one such scope
/// of the country from another.
pub(crate) fn country_scope(w: &mut Lines, depth: usize, country: u32, salt: &str) {
    w.pair(depth, keys::TYPE, keys::COUNTRY);
    w.pair(depth, keys::ID, &country.to_string());
    w.pair(depth, keys::OPENER_ID, &NULL_ID.to_string());
    w.pair(
        depth,
        keys::RANDOM,
        &format!("{{ 0 {} }}", seed(country, salt)),
    );
    w.pair(depth, keys::RANDOM_ALLOWED, "yes");
}

/// The scope's random seed, which the game draws afresh for each scope it saves: one fixed
/// by the country and the salt, so the op writes the same bytes each time.
fn seed(country: u32, salt: &str) -> u32 {
    let folded = salt.bytes().fold(u64::from(country), |acc, byte| {
        rng::mix(acc ^ u64::from(byte))
    });
    (rng::mix(folded) >> 32) as u32
}

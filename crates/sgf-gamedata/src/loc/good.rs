//! Whether a modifier's amount is good or bad, which the game shows in green or red. It keeps that
//! in its code for all but its scripted modifiers, so it is told here by the modifier's name.

use crate::loc::modifiers::modifier_amount;

/// Parts of the names of modifiers that are better lower.
const LOWER_IS_GOOD: [&str; 20] = [
    "upkeep",
    "cost",
    "crime",
    "empire_size",
    "penalty",
    "malus",
    "loss",
    "taken",
    "usage",
    "cooldown",
    "windup",
    "_time_mult",
    "emergency_ftl",
    "devastation",
    "negative_",
    "threat",
    "_fee",
    "exhaustion",
    "logistics",
    "planet_orbital_bombardment_damage",
];

/// Parts of the names of modifiers that are good or bad by what a player is after.
const EITHER: [&str; 7] = [
    "collateral",
    "debris",
    "attraction",
    "ethics_shift",
    "pop_damage",
    "size_damage_factor",
    "species_weight",
];

/// Whether `key` by `value` is good for who has it; `None` where that depends, or for no change.
fn is_good(key: &str, value: f64) -> Option<bool> {
    let has = |parts: &[&str]| parts.iter().any(|part| key.contains(part));
    if value == 0.0 || has(&EITHER) {
        return None;
    }
    Some((value < 0.0) == has(&LOWER_IS_GOOD))
}

/// [`modifier_amount`] in the game's markup for green where it is good and for red where it is bad.
pub(crate) fn coloured_amount(key: &str, value: f64) -> String {
    let amount = modifier_amount(key, value);
    match is_good(key, value) {
        Some(true) => format!("§G{amount}§!"),
        Some(false) => format!("§R{amount}§!"),
        None => amount,
    }
}

#[cfg(test)]
mod tests {
    use super::coloured_amount;

    #[test]
    fn an_amount_is_green_where_it_is_good_and_red_where_it_is_bad() {
        for (key, value, shown) in [
            ("pop_happiness", 0.05, "§G+5%§!"),
            ("pop_happiness", -0.05, "§R-5%§!"),
            ("planet_researchers_upkeep_mult", 0.1, "§R+10%§!"),
            ("leaders_upkeep_mult", -0.05, "§G-5%§!"),
            ("planet_orbital_bombardment_damage", -0.1, "§G-10%§!"),
            ("army_collateral_damage_mult", -0.35, "-35%"),
        ] {
            assert_eq!(coloured_amount(key, value), shown, "{key}");
        }
    }
}

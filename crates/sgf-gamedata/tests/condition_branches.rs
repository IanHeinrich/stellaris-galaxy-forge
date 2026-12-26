//! A trigger's `if`, `else_if` and `else`: the branch whose limit holds is what the trigger
//! asks, and an `if` no branch of which is taken asks nothing.

use crate::common;

use sgf_gamedata::GameData;
use sgf_gamedata::condition::{Condition, Subject};

/// A planet with the flags `yes`, without the flags `no`, on a class of `set`, holding `deposit`.
/// Any other condition is unknown to it.
struct Planet<'a> {
    gd: &'a GameData,
    set: &'a str,
    deposit: Option<&'a str>,
}

impl Subject for Planet<'_> {
    fn leaf(&self, leaf: &Condition) -> Option<bool> {
        match leaf {
            Condition::PlanetFlag(flag) => match flag.as_str() {
                "yes" => Some(true),
                "no" => Some(false),
                _ => None,
            },
            Condition::DistrictSet(set) => Some(set == self.set),
            Condition::HasDeposit(deposit) => Some(self.deposit == Some(deposit)),
            _ => None,
        }
    }

    fn triggers(&self) -> Option<&sgf_gamedata::registries::scripted_triggers::ScriptedTriggers> {
        Some(&self.gd.scripted_triggers)
    }
}

/// What a trigger of `text` answers, `$x` in it standing for `has_planet_flag = x`.
fn answer(text: &str) -> Option<bool> {
    let text = text.replace('$', "has_planet_flag = ");
    let file = format!("fx = {{ {text} }}\n");
    let (_dir, gd) = common::hand_written(&[("common/scripted_triggers/fx.txt", &file)]);
    let planet = Planet {
        gd: &gd,
        set: "standard",
        deposit: None,
    };
    let trigger = gd.scripted_triggers.get("fx").expect("fx");
    trigger.condition.evaluate(&planet)
}

#[test]
fn a_limit_that_holds_asks_its_own_branch_alone() {
    assert_eq!(
        answer("if = { limit = { $yes } $yes } else = { $no }"),
        Some(true)
    );
    assert_eq!(
        answer("if = { limit = { $yes } $no } else = { $yes }"),
        Some(false)
    );
    assert_eq!(
        answer("if = { limit = { $yes } $maybe } else = { $yes }"),
        None
    );
}

#[test]
fn a_limit_that_fails_falls_through_to_the_next_branch() {
    let chain = |second: &str, last: &str| {
        answer(&format!(
            "if = {{ limit = {{ $no }} $maybe }} else_if = {{ limit = {{ {second} }} $yes }} \
             else_if = {{ limit = {{ $no }} $no }} else = {{ {last} }}"
        ))
    };
    assert_eq!(chain("$yes", "$no"), Some(true));
    assert_eq!(chain("$no", "$no"), Some(false));
    assert_eq!(chain("$no", "$yes"), Some(true));
    assert_eq!(chain("$no", "$maybe"), None);
}

#[test]
fn an_if_with_no_else_whose_limit_fails_asks_nothing() {
    assert_eq!(answer("if = { limit = { $no } $no }"), Some(true));
    assert_eq!(answer("if = { limit = { $no } $no } $no"), Some(false));
    assert_eq!(
        answer("if = { limit = { $no } $no } else_if = { limit = { $no } $no }"),
        Some(true)
    );
}

#[test]
fn an_unknown_limit_leaves_it_unknown_unless_every_branch_agrees() {
    let branches = |own: &str, other: &str| {
        answer(&format!(
            "if = {{ limit = {{ $maybe }} {own} }} else = {{ {other} }}"
        ))
    };
    assert_eq!(branches("$yes", "$no"), None);
    assert_eq!(branches("$no", "$yes"), None);
    assert_eq!(branches("$yes", "$maybe"), None);
    assert_eq!(branches("$yes", "$yes"), Some(true));
    assert_eq!(branches("$no", "$no"), Some(false));
    assert_eq!(answer("if = { limit = { $maybe } $yes }"), Some(true));
    assert_eq!(answer("if = { limit = { $maybe } $no }"), None);
}

#[test]
fn a_branch_a_known_limit_rules_out_has_no_say_in_what_the_others_agree_on() {
    assert_eq!(
        answer(
            "if = { limit = { $no } $no } else_if = { limit = { $maybe } $yes } \
             else_if = { limit = { $no } $no } else = { $yes }"
        ),
        Some(true)
    );
}

#[test]
fn an_if_stands_among_the_other_conditions_of_its_block() {
    assert_eq!(
        answer("OR = { $no if = { limit = { $yes } $yes } }"),
        Some(true)
    );
    assert_eq!(
        answer("NOT = { if = { limit = { $yes } $yes } else = { $no } }"),
        Some(false)
    );
    let two = "if = { limit = { $yes } $yes } if = { limit = { $yes } $no } else = { $yes }";
    assert_eq!(answer(two), Some(false));
    assert_eq!(answer("$yes else = { $yes }"), None);
}

/// A habitat's rare crystals are its system's mining stations', which a planet's deposits don't
/// say; any other planet's are one of its own deposits.
#[test]
fn the_games_rare_crystal_trigger_is_judged_by_the_planets_deposits() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    let trigger = gd.scripted_triggers.get("has_rare_crystals_deposit");
    let trigger = &trigger.expect("the game's trigger").condition;
    let holds = |set, deposit| trigger.evaluate(&Planet { gd, set, deposit });
    assert_eq!(holds("standard", Some("d_crystal_reef")), Some(true));
    assert_eq!(holds("standard", Some("d_dust_desert")), Some(false));
    assert_eq!(holds("standard", None), Some(false));
    assert_eq!(holds("habitat", Some("d_crystal_reef")), None);
    assert_eq!(holds("habitat", None), None);
}

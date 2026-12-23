//! What a hire leaves on the empire for the leader's traits and events to count by, read from
//! throwaway scripts.

use sgf_core::ops::ScriptVariable;
use sgf_gamedata::paragons::ParagonRefusal;

use crate::paragons::{PLAIN, added, install, only, refusal, window};

fn variables(held: &[(&str, f64)]) -> Vec<ScriptVariable> {
    let one = |&(name, value): &(&str, f64)| ScriptVariable {
        name: name.to_owned(),
        value,
    };
    held.iter().map(one).collect()
}

/// The flags set beside a variable are written, as what counts by it looks for them; one set on a
/// condition is said instead.
#[test]
fn a_hire_that_sets_a_variable_brings_it_and_its_flags() {
    let hire = "
		set_country_flag = hired_ada
		set_variable = { which = oath value = 1 }
		set_variable = { which = debt value = -2.5 }
		if = { limit = { is_ai = yes } set_country_flag = ada_of_an_ai }
";
    let (_dir, gd) = install(&window("fx.1", "ada", PLAIN, "", hire));
    let views = gd.paragon_views();
    let (read, _, left_out) = added(only(&views, "ada"));
    assert_eq!(read.variables, variables(&[("oath", 1.0), ("debt", -2.5)]));
    assert_eq!(read.country_flags, ["hired_ada"]);
    assert_eq!(left_out, ["set_country_flag ada_of_an_ai"]);
}

/// Ada, whose window does `window` to the empire and whose hire does `hire`.
fn offer(window_does: &str, hire: &str) -> String {
    let met = "set_global_flag = ada_met";
    window("fx.1", "ada", PLAIN, "", hire).replace(met, &format!("{met}\n\t\t{window_does}"))
}

#[test]
fn a_variable_the_window_sets_is_the_hires_too() {
    let sets = |value: u8| format!("set_variable = {{ which = trophies value = {value} }}");
    for (window_does, hire, value) in [(sets(0), "", 0.0), (sets(0), &*sets(2), 2.0)] {
        let (_dir, gd) = install(&offer(&window_does, hire));
        let views = gd.paragon_views();
        let (read, ..) = added(only(&views, "ada"));
        assert_eq!(read.variables, variables(&[("trophies", value)]));
    }
}

/// What it leaves then depends on the game, which an add can't tell.
#[test]
fn a_variable_changed_any_other_way_is_refused() {
    let set = "set_variable = { which = oath value = 1 }";
    let changes = [
        "if = { limit = { is_ai = yes } set_variable = { which = oath value = 0 } }",
        "random_list = { 1 = { set_variable = { which = oath value = 0 } } 1 = { } }",
        "set_variable = { which = oath value = value:other }",
        "set_variable = { which = oath value = trigger:num_pops }",
        "change_variable = { which = oath value = 1 }",
        "subtract_variable = { which = oath value = 1 }",
        "multiply_variable = { which = oath value = 2 }",
        "divide_variable = { which = oath value = 2 }",
        "round_variable = oath",
        "clear_variable = oath",
        "export_trigger_value_to_variable = { trigger = num_pops variable = oath }",
        "owner = { change_variable = { which = other value = 1 } }",
    ];
    for change in changes {
        let both = format!("{set} {change}");
        for (window_does, hire) in [(&*both, ""), ("", &*both), (set, change), (change, set)] {
            let (_dir, gd) = install(&offer(window_does, hire));
            let views = gd.paragon_views();
            let reason = refusal(only(&views, "ada"));
            assert_eq!(
                reason,
                Some(ParagonRefusal::State),
                "{window_does} / {hire}"
            );
        }
    }
}

/// A flag may say a story runs, which an add doesn't start.
#[test]
fn the_flags_of_a_hire_that_starts_a_story_stay_out() {
    let hire = "
		set_country_flag = hired_ada
		set_variable = { which = oath value = 1 }
		begin_event_chain = { event_chain = tale target = root }
";
    let (_dir, gd) = install(&window("fx.1", "ada", PLAIN, "", hire));
    let views = gd.paragon_views();
    let (read, _, left_out) = added(only(&views, "ada"));
    assert_eq!(read.variables, variables(&[("oath", 1.0)]));
    assert!(read.country_flags.is_empty());
    assert!(left_out.contains(&"set_country_flag hired_ada".to_owned()));
}

#[test]
fn a_deposit_on_the_capital_comes_with_them() {
    let scopes = [
        "capital_scope = { add_deposit = d_hall }",
        "random_owned_colony = { limit = { is_capital = yes } add_deposit = d_hall }",
        "every_owned_planet = { limit = { is_capital = yes } add_deposit = d_hall }",
    ];
    for hire in scopes {
        let (_dir, gd) = install(&window("fx.1", "ada", PLAIN, "", hire));
        let views = gd.paragon_views();
        let (read, _, left_out) = added(only(&views, "ada"));
        assert_eq!(read.capital_deposits, ["d_hall"], "{hire}");
        assert!(left_out.is_empty(), "{left_out:?}");
    }
}

/// The game's scripts mark a leader for a day to get a trait past a restriction, which leaves
/// nothing for an add to miss. A longer flag is said.
#[test]
fn a_flag_that_lasts_a_day_goes_unsaid() {
    let timed = |days: u8| format!("set_timed_leader_flag = {{ flag = eager days = {days} }}");
    for (days, said) in [(1, vec![]), (30, vec!["set_timed_leader_flag eager"])] {
        let (_dir, gd) = install(&window("fx.1", "ada", PLAIN, &timed(days), ""));
        let views = gd.paragon_views();
        let (_, _, left_out) = added(only(&views, "ada"));
        assert_eq!(left_out, said, "{days} days");
    }
}

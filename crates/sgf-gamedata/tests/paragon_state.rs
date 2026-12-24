//! What a hire leaves on the empire for the leader's traits and events to count by, read from
//! throwaway scripts.

use std::collections::{BTreeMap, BTreeSet};

use sgf_core::ops::ScriptVariable;
use sgf_core::views::leader_roster::NewParagon;
use sgf_gamedata::paragons::{ParagonOffer, ParagonRefusal};

use crate::common;
use crate::paragons::{PLAIN, added, install, install_anomalies, only, refusal, window};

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

/// Ada, made in event `fx.1`, which does `makes` first, and hired in `fx.2`.
fn made_before(makes: &str) -> String {
    format!(
        "
country_event = {{
	id = fx.1
	immediate = {{ {makes} }}
	option = {{
		create_species = {{ class = NOR portrait = face }}
		create_leader = {{
			class = scientist
			tier = tier_known
			species = last_created_species
			name = ada
			custom_description = ada_desc
			randomize_traits = no
			effect = {{ save_event_target_as = found }}
		}}
		country_event = {{ id = fx.2 }}
	}}
}}
country_event = {{
	id = fx.2
	option = {{
		tag = hire_leader
		clone_leader = {{ target = event_target:found }}
	}}
}}
"
    )
}

/// What the event that makes them always leaves is written, and the rest is said.
#[test]
fn what_the_event_before_the_hire_leaves_is_written_or_said() {
    let makes = "
		set_global_flag = met_ada
		set_global_flag = brief
		remove_global_flag = brief
		capital_scope = { add_deposit = d_hall }
		random_system_planet = { add_deposit = d_wreck }
		set_country_flag = saw_ada
		if = { limit = { is_ai = yes } set_global_flag = ai_met_ada }
";
    let (_dir, gd) = install(&made_before(makes));
    let views = gd.paragon_views();
    let (read, _, left_out) = added(only(&views, "ada"));
    assert_eq!(read.global_flags, ["met_ada"]);
    assert_eq!(read.capital_deposits, ["d_hall"]);
    assert_eq!(
        left_out,
        [
            "add_deposit d_wreck",
            "set_global_flag ai_met_ada behind a condition",
            "set_country_flag saw_ada",
        ]
    );
}

/// The window itself is such an event too.
#[test]
fn what_the_window_leaves_is_written_or_said() {
    let does = "set_global_flag = saw_window random_system_planet = { add_deposit = d_wreck }";
    let (_dir, gd) = install(&offer(does, ""));
    let views = gd.paragon_views();
    let (read, _, left_out) = added(only(&views, "ada"));
    assert_eq!(read.global_flags, ["ada_met", "saw_window"]);
    assert_eq!(left_out, ["add_deposit d_wreck"]);
}

/// An event some way before the hire sets the flag it looks for not to be set, and another that
/// nothing on the way looks for.
#[test]
fn a_flag_that_closes_the_way_to_the_window_is_written() {
    let way = "
country_event = {
	id = fx.3
	trigger = { NOT = { has_global_flag = ada_came } }
	immediate = { if = {
		limit = { is_ai = no }
		set_global_flag = ada_came
		set_global_flag = busy
		country_event = { id = fx.4 days = 1 }
	} }
}
country_event = { id = fx.4 option = { country_event = { id = fx.1 } } }
";
    let (_dir, gd) = install(&(window("fx.1", "ada", PLAIN, "", "") + way));
    let views = gd.paragon_views();
    let (read, _, left_out) = added(only(&views, "ada"));
    assert_eq!(read.global_flags, ["ada_met", "ada_came"]);
    assert!(left_out.is_empty(), "{left_out:?}");
}

/// The way's flag is gone once the leader is hired, so the event may offer them again.
#[test]
fn a_flag_on_the_way_that_the_hire_takes_back_is_not_written() {
    let way = "
country_event = {
	id = fx.3
	trigger = { NOT = { has_global_flag = ada_came } }
	immediate = { set_global_flag = ada_came country_event = { id = fx.1 days = 1 } }
}
";
    let takes = "remove_global_flag = ada_came";
    let sets = "set_global_flag = ada_came";
    let cases = [
        (String::new(), &["ada_met", "ada_came"][..]),
        (takes.to_owned(), &["ada_met"]),
        (format!("{sets} {takes}"), &["ada_met"]),
        (format!("{takes} {sets}"), &["ada_met", "ada_came"]),
    ];
    for (hire, flags) in cases {
        let (_dir, gd) = install(&(window("fx.1", "ada", PLAIN, "", &hire) + way));
        let views = gd.paragon_views();
        let (read, _, left_out) = added(only(&views, "ada"));
        assert_eq!(read.global_flags, flags, "{hire}");
        assert!(left_out.is_empty(), "{hire}: {left_out:?}");
    }
}

/// The hire takes on a copy, whom the template's target doesn't name. The target goes to the copy
/// where a script looks for nobody to have it.
#[test]
fn a_target_that_stops_a_second_offer_is_kept() {
    let made = made_before("").replace("save_event_target_as", "save_global_event_target_as");
    let anomaly = |guard: &str| {
        format!(
            "POD = {{ spawn_chance = {{ modifier = {{ add = 3 {guard} }} }} on_success = fx.1 }}"
        )
    };
    let cases = [
        ("NOT = { exists = event_target:found }", Some("found")),
        (
            "NOR = { is_ai = yes exists = event_target:found }",
            Some("found"),
        ),
        ("exists = event_target:found", None),
        ("NOT = { exists = event_target:other }", None),
        ("", None),
    ];
    for (guard, target) in cases {
        let (_dir, gd) = install_anomalies(&made, &anomaly(guard));
        let views = gd.paragon_views();
        let version = only(&views, "ada");
        let (read, ..) = added(version);
        assert_eq!(read.event_target.as_deref(), target, "{guard}");
        assert_eq!(version.hints.event_target, None, "{guard}");
    }
}

/// Whether `text` holds `sought` as whole words.
fn names(text: &str, sought: &str) -> bool {
    text.match_indices(sought).any(|(at, _)| {
        let rest = &text[at + sought.len()..];
        !rest.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
    })
}

/// Whether the scripts look for global flag `flag`, by name or as the parameter the renowned
/// leaders' share.
fn flag_sought(scripts: &str, flag: &str) -> bool {
    names(scripts, &format!("has_global_flag = {flag}"))
        || names(scripts, "has_global_flag = $LEADER_ID$")
            && (names(scripts, &format!("LEADER_ID = {flag}"))
                || names(scripts, &format!("LEADER_ID|{flag}")))
}

/// Each writes a flag or target the scripts look for before they offer the leader again, but for
/// those named here, whom the dig, rift, anomaly or story that brings them never looks for.
#[test]
fn the_installs_paragons_are_not_offered_again() {
    let Some(gd) = common::INSTALL.as_ref() else {
        return;
    };
    const OFFERED_AGAIN: [&str; 7] = [
        "NAME_Apostate",
        "NAME_Baol_leader",
        "NAME_CaptainNess",
        "NAME_Caretaker",
        "NAME_Formless_leader",
        "NAME_Oracle",
        "NAME_leader_sidni",
    ];
    let mut scripts = String::new();
    for dir in ["events", "common"] {
        for file in gd.layout.files_in(dir) {
            scripts += &String::from_utf8_lossy(&std::fs::read(file).expect("a script"));
            scripts.push('\n');
        }
    }
    let mut again = BTreeSet::new();
    let mut markers = BTreeMap::new();
    for view in &gd.paragon_views() {
        for version in &view.versions {
            let ParagonOffer::Add { paragon, .. } = &version.offer else {
                continue;
            };
            let NewParagon {
                global_flags,
                event_target,
                ..
            } = &**paragon;
            let kept_out = |target: &String| {
                names(
                    &scripts,
                    &format!("NOT = {{ exists = event_target:{target}"),
                )
            };
            if !global_flags.iter().any(|flag| flag_sought(&scripts, flag))
                && !event_target.as_ref().is_some_and(kept_out)
            {
                again.insert(view.key.clone());
            }
            markers.insert(
                view.key.clone(),
                (global_flags.clone(), event_target.clone()),
            );
        }
    }
    let expected: BTreeSet<String> = OFFERED_AGAIN.map(str::to_owned).into();
    let marked = |key: &str| {
        let (flags, target) = &markers[key];
        (flags.join(" "), target.clone().unwrap_or_default())
    };
    let one = |flags: &str, target: &str| (flags.to_owned(), target.to_owned());
    assert_eq!(marked("NAME_Tuborek"), one("met_tuborek", ""));
    assert_eq!(marked("NAME_Mercedes"), one("mercedes_spawned", ""));
    assert_eq!(marked("NAME_survivalist_scru"), one("", "survivalist_scru"));
    assert_eq!(again, expected);
}

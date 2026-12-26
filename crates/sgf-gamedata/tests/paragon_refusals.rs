//! Why a paragon the scripts hire is left out of the ones to add.

use sgf_gamedata::empires::paragons::ParagonRefusal;

use crate::paragons::{PLAIN, install, install_with, only, refusal, window};

#[test]
fn each_reason_comes_from_what_the_script_does() {
    let hiring = |name: &str, hire: &str| window(&format!("fx.{name}"), name, PLAIN, "", hire);
    let beast = "
country_event = {
	id = fx.beast
	immediate = { sgf_beasts = { SPECIES = NOR NAME = beast } }
	option = {
		tag = hire_leader
		create_fleet = { effect = {
			set_owner = root
			create_ship = { name = Reach }
			assign_leader = event_target:beast_target
		} }
	}
}
country_event = {
	id = fx.either
	immediate = {
		random_list = {
			50 = { sgf_beasts = { SPECIES = NOR NAME = either } }
			50 = {
				create_species = {
					class = HID
					portrait = other
					effect = { save_event_target_as = beast_species }
				}
				create_leader = {
					class = commander
					tier = tier_known
					species = event_target:beast_species
					name = either
					custom_description = either_desc
					randomize_traits = no
					set_age = 39
					effect = { save_global_event_target_as = either_target }
				}
			}
		}
	}
	option = {
		tag = hire_leader
		event_target:either_target = { set_owner = root }
	}
}
country_event = {
	id = fx.torn
	immediate = {
		if = {
			limit = { is_ai = yes }
			sgf_beasts = { SPECIES = NOR NAME = torn }
		}
		else = { sgf_beasts = { SPECIES = HID NAME = torn } }
	}
	option = {
		tag = hire_leader
		event_target:torn_target = { set_owner = root }
	}
}
country_event = {
	id = fx.guest
	immediate = { create_leader = {
		class = official
		tier = tier_known
		species = event_target:someone_elses
		name = guest
		custom_description = guest_desc
		randomize_traits = no
		effect = { save_event_target_as = guest_target }
	} }
	option = {
		tag = hire_leader
		event_target:guest_target = { set_owner = root }
	}
}
";
    let events = [
        hiring("adding", "change_variable = { which = tally value = 1 }"),
        hiring(
            "copying",
            "set_variable = { which = tally value = value:other }",
        ),
        hiring(
            "maybe",
            "if = { limit = { is_ai = no } set_variable = { which = tally value = 1 } }",
        ),
        hiring("digging", "random_owned_planet = { add_deposit = d_pit }"),
        hiring(
            "homely",
            "random_owned_planet = { limit = { is_capital = no } add_deposit = d_pit }",
        ),
        window("fx.rolled", "rolled", PLAIN, "add_trait = random_trait", ""),
        beast.to_owned(),
    ];
    let (_dir, gd) = install(&events.concat());
    let views = gd.paragon_views();
    for (key, reason) in [
        ("adding", ParagonRefusal::State),
        ("copying", ParagonRefusal::State),
        ("maybe", ParagonRefusal::State),
        ("digging", ParagonRefusal::State),
        ("homely", ParagonRefusal::State),
        ("rolled", ParagonRefusal::Unreadable),
        ("beast", ParagonRefusal::Ship),
        ("either", ParagonRefusal::LooksVary),
        ("torn", ParagonRefusal::LooksVary),
        ("guest", ParagonRefusal::Unreadable),
        ("turncoat", ParagonRefusal::ChangesForm),
    ] {
        assert_eq!(refusal(only(&views, key)), Some(reason), "{key}");
    }
    assert_eq!(views.len(), 11);
}

#[test]
fn what_only_some_games_do_to_a_leader_leaves_them_unread() {
    let maybe = |effect: &str| format!("if = {{ limit = {{ is_ai = yes }} {effect} }}");
    let offer = |id, name, made: &str, hire: &str| window(id, name, PLAIN, made, hire);
    let clone = "clone_leader = { target = event_target:offered tier = tier_plain }";
    let once_let_go = offer("fx.4", "let_go", "", "").replace(
        "remove_global_flag = let_go_met",
        &maybe("remove_global_flag = let_go_met"),
    );
    let events = [
        offer("fx.1", "flagged", "", &maybe("set_global_flag = seen")),
        offer(
            "fx.2",
            "cleared",
            "",
            &maybe("remove_global_flag = cleared_met"),
        ),
        offer(
            "fx.3",
            "named",
            &maybe("save_global_event_target_as = her"),
            "",
        ),
        once_let_go,
        offer("fx.5", "raised", "", &maybe(clone)),
        offer("fx.6", "skilled", "add_skill = { min = 1 max = 3 }", ""),
        offer("fx.7", "aged", "set_age = old", ""),
    ];
    let (_dir, gd) = install(&events.concat());
    let views = gd.paragon_views();
    for key in ["flagged", "cleared", "named", "let_go", "skilled", "aged"] {
        let reason = refusal(only(&views, key));
        assert_eq!(reason, Some(ParagonRefusal::Unreadable), "{key}");
    }
    assert!(!views.iter().any(|view| view.key == "raised"));
}

/// An event makes a leader and another hires them, `options` and `between` coming before that.
fn in_two_events(options: &str, between: &str) -> Option<ParagonRefusal> {
    let events = format!(
        "
country_event = {{
	id = fx.1
	immediate = {{
		sgf_beasts = {{ SPECIES = NOR NAME = beast }}
		event_target:beast_target = {{ add_trait = tame }}
	}}
	{options}
}}
{between}
country_event = {{
	id = fx.3
	option = {{
		tag = hire_leader
		event_target:beast_target = {{ set_owner = root }}
	}}
}}
"
    );
    let (_dir, gd) = install(&events);
    let views = gd.paragon_views();
    refusal(only(&views, "beast"))
}

#[test]
fn what_one_answer_or_a_later_event_does_to_a_leader_leaves_them_unread() {
    let unread = Some(ParagonRefusal::Unreadable);
    let feed = "event_target:beast_target = { add_trait = fed }";
    let answers = |first: &str, second: &str| {
        format!(
            "option = {{ {first} country_event = {{ id = fx.3 }} }}
	option = {{ {second} country_event = {{ id = fx.3 }} }}"
        )
    };
    assert_eq!(in_two_events(&answers("", ""), ""), None);
    assert_eq!(in_two_events(&answers(feed, ""), ""), unread);
    assert_eq!(in_two_events(&answers("", feed), ""), unread);

    let on = "option = { country_event = { id = fx.2 } }";
    let between = |does: &str| {
        format!(
            "country_event = {{ id = fx.2 immediate = {{ {does} }}
	option = {{ country_event = {{ id = fx.3 }} }} }}"
        )
    };
    assert_eq!(in_two_events(on, &between("")), None);
    assert_eq!(in_two_events(on, &between(feed)), unread);
}

/// Followed to the walk's eighth call, either would run ten million statements and more.
#[test]
fn effects_that_call_each_other_or_too_many_others_end() {
    let ten = |call: &str| format!("10 = {{ {call} = yes }} ").repeat(10);
    let mut effects = format!(
        "sgf_ping = {{ sgf_beasts = {{ SPECIES = NOR NAME = $NAME$ }} random_list = {{ {} }} }}
sgf_pong = {{ random_list = {{ {} }} }}
sgf_wide_7 = {{ add_unity = 1 }}
",
        ten("sgf_pong"),
        ten("sgf_ping"),
    );
    for level in 0..7 {
        let next = ten(&format!("sgf_wide_{}", level + 1));
        effects += &format!("sgf_wide_{level} = {{ random_list = {{ {next} }} }}\n");
    }
    let event = |id: &str, makes: &str, name: &str| {
        format!(
            "country_event = {{
	id = {id}
	immediate = {{ {makes} }}
	option = {{ tag = hire_leader event_target:{name}_target = {{ set_owner = root }} }}
}}
"
        )
    };
    let events = [
        event("fx.1", "sgf_ping = { NAME = looped }", "looped"),
        event(
            "fx.2",
            "sgf_beasts = { SPECIES = NOR NAME = lost } sgf_wide_0 = yes",
            "lost",
        ),
    ];
    let (_dir, gd) = install_with(&events.concat(), &effects);
    let views = gd.paragon_views();
    assert_eq!(refusal(only(&views, "looped")), None);
    let lost = refusal(only(&views, "lost"));
    assert_eq!(lost, Some(ParagonRefusal::Unreadable));
}

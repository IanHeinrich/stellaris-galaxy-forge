//! The paragons whose hiring starts a story: they can be added without it, and nothing written
//! says that it runs.

use sgf_core::views::leader_roster::ParagonStory;
use sgf_gamedata::empires::paragons::{ParagonOffer, ParagonRefusal, ParagonVersion};

use crate::paragons::{PLAIN, added, install, install_with, only, refusal, window};

fn story(version: &ParagonVersion) -> bool {
    match version.offer {
        ParagonOffer::Add { story, .. } => {
            assert!([ParagonStory::None, ParagonStory::NotStarted].contains(&story));
            story == ParagonStory::NotStarted
        }
        ref offer => panic!("{offer:?}"),
    }
}

fn hiring(name: &str, hire: &str) -> String {
    window(&format!("fx.{name}"), name, PLAIN, "", hire)
}

const TALE: &str = "
country_event = { id = fx.70 option = { name = OK } }
country_event = {
	id = fx.71
	hide_window = yes
	immediate = { set_country_flag = reward_ready }
}
";

#[test]
fn a_story_is_told_and_any_refusal_wins_over_it() {
    let tale = "country_event = { id = fx.70 }";
    let events = [
        hiring("told", tale),
        hiring("promised", "country_event = { id = fx.71 days = 90 }"),
        hiring("sent", "enable_special_project = { name = SENT }"),
        hiring("quiet", "country_event = { id = fx.71 }"),
        hiring(
            "aboard",
            &format!("{tale} create_ship = {{ name = Reach }}"),
        ),
        hiring(
            "counting",
            &format!("{tale} change_variable = {{ which = tally value = 1 }}"),
        ),
        window(
            "fx.rolled",
            "rolled",
            PLAIN,
            "add_trait = random_trait",
            tale,
        ),
        // Whoever can be added whole is, whichever event comes first.
        window("fx.1", "twice", PLAIN, "", tale),
        window("fx.2", "twice", PLAIN, "", ""),
        TALE.to_owned(),
    ];
    let (_dir, gd) = install(&events.concat());
    let views = gd.paragon_views();
    for (key, starts) in [
        ("told", true),
        ("promised", true),
        ("sent", true),
        ("quiet", false),
        ("twice", false),
    ] {
        assert_eq!(story(only(&views, key)), starts, "{key}");
    }
    for (key, reason) in [
        ("aboard", ParagonRefusal::Ship),
        ("counting", ParagonRefusal::State),
        ("rolled", ParagonRefusal::Unreadable),
    ] {
        assert_eq!(refusal(only(&views, key)), Some(reason), "{key}");
    }
}

/// A flag of the empire, or one of the galaxy or the leader that nothing about the offer reads,
/// may say that the story runs, as may a target that names anything but the leader, so none is
/// written.
#[test]
fn nothing_added_says_the_story_runs() {
    let hire = "
		set_country_flag = tale_begun
		set_global_flag = tale_running
		event_target:ada_target = { set_leader_flag = on_a_quest set_leader_flag = is_hardy }
		if = { limit = { is_ai = no } set_global_flag = tale_of_a_player }
		save_global_event_target_as = tale_teller
		capital_scope = { save_global_event_target_as = tale_place }
		begin_event_chain = { event_chain = tale target = root }
		country_event = { id = fx.71 }
";
    // One other leaders are given too says what kind they are.
    let bob = hiring(
        "bob",
        "event_target:bob_target = { set_leader_flag = is_hardy }",
    );
    let (_dir, gd) = install(&(hiring("ada", hire) + &bob + TALE));
    let views = gd.paragon_views();
    let version = only(&views, "ada");
    assert!(story(version));
    let (read, _, left_out) = added(version);
    assert!(read.country_flags.is_empty(), "{:?}", read.country_flags);
    assert_eq!(read.event_target.as_deref(), Some("ada_target"));
    assert_eq!(read.global_flags, ["ada_met"]);
    assert_eq!(read.flags, ["in_window", "ada_target", "is_hardy"]);
    assert_eq!(
        left_out,
        [
            "set_country_flag reward_ready",
            "set_country_flag tale_begun",
            "set_global_flag tale_running",
            "set_global_flag tale_of_a_player behind a condition",
            "set_leader_flag on_a_quest",
        ]
    );
}

/// The offer looks for `ada`'s flag through a scripted trigger, for `bob`'s in the event that
/// hires him, for `cy`'s in the option and for `dot`'s on the leaders of the empire.
#[test]
fn a_flag_that_keeps_someone_from_being_offered_again_is_written() {
    let hiring = |name: &str, more: &str| {
        let set = format!("set_global_flag = {name}_taken begin_event_chain = {{ {more} }}");
        self::hiring(name, &set)
    };
    let bob = hiring("bob", "").replacen(
        "immediate",
        "trigger = { NOR = { has_global_flag = bob_taken is_ai = yes } }
	immediate",
        1,
    );
    let cy = hiring("cy", "").replacen(
        "allow = { is_gestalt = no }",
        "trigger = { NOT = { has_global_flag = cy_taken } }",
        1,
    );
    let dot = self::hiring(
        "dot",
        "event_target:dot_target = { set_leader_flag = dot_here } begin_event_chain = { }",
    );
    let offers = "
country_event = {
	id = fx.60
	immediate = {
		if = {
			limit = { NOT = { any_owned_leader = { has_leader_flag = dot_here } } }
			country_event = fx.dot
		}
		if = {
			limit = { NOT = { has_global_flag = eve_taken } }
			set_country_flag = looked
		}
		if = {
			limit = { has_global_flag = eve_taken }
			sgf_offer = { WINDOW = fx.eve }
		}
		random_list = {
			1 = {
				modifier = { factor = 0 can_take_ada = no }
				sgf_offer = { WINDOW = fx.ada }
			}
			1 = { country_event = { id = fx.bob } }
		}
	}
}
";
    let events = [
        hiring("ada", ""),
        bob,
        cy,
        dot,
        hiring("eve", ""),
        offers.to_owned(),
    ];
    let effects = "sgf_offer = { country_event = { id = $WINDOW$ } }\n";
    let (_dir, gd) = install_with(&events.concat(), effects);
    let views = gd.paragon_views();
    for name in ["ada", "bob", "cy"] {
        let (read, _, left_out) = added(only(&views, name));
        let flags = [format!("{name}_met"), format!("{name}_taken")];
        assert_eq!(read.global_flags, flags, "{name}");
        assert!(left_out.is_empty(), "{name}: {left_out:?}");
    }
    let (read, _, left_out) = added(only(&views, "dot"));
    assert_eq!(read.flags, ["in_window", "dot_target", "dot_here"]);
    assert!(left_out.is_empty(), "{left_out:?}");
    let (read, _, left_out) = added(only(&views, "eve"));
    assert_eq!(read.global_flags, ["eve_met"]);
    assert_eq!(left_out, ["set_global_flag eve_taken"]);
}

/// What the event a hire fires does is refused as it would be of the option.
#[test]
fn a_story_whose_event_does_what_is_refused_is_refused() {
    let event = |kind: &str, id: &str, does: &str| {
        format!("{kind} = {{ id = {id} immediate = {{ {does} }} option = {{ name = OK }} }}\n")
    };
    let fires = |name: &str| hiring(name, &format!("country_event = {{ id = fx.of_{name} }}"));
    let told = |name: &str, does: &str| {
        fires(name) + &event("country_event", &format!("fx.of_{name}"), does)
    };
    let to_leader = |name: &str, does: &str| {
        let fire = format!(
            "event_target:{name}_target = {{ leader_event = {{ id = fx.of_{name} days = 5 }} }}"
        );
        hiring(name, &fire) + &event("leader_event", &format!("fx.of_{name}"), does)
    };
    let events = [
        told("aboard", "create_fleet = { effect = { set_owner = root } }"),
        told("relayed", "country_event = { id = fx.relay }"),
        event(
            "country_event",
            "fx.relay",
            "create_ship = { name = Reach }",
        ),
        told("counting", "set_variable = { which = tally value = 1 }"),
        to_leader("schooled", "add_trait = leader_trait_wise"),
        to_leader("flagged", "set_leader_flag = is_wise"),
        to_leader("tallied", "set_variable = { which = tally value = 1 }"),
        // Nothing here is refused, and an event that fires itself is read once.
        told(
            "sent",
            "begin_event_chain = { } set_global_flag = tale_running
			event_target:sent_target = { save_global_event_target_as = tale_teller }
			country_event = { id = fx.of_sent }
			country_event = { id = fx.relay days = 100 }",
        ),
    ];
    let (_dir, gd) = install(&events.concat());
    let views = gd.paragon_views();
    for (key, reason) in [
        ("aboard", ParagonRefusal::Ship),
        ("relayed", ParagonRefusal::Ship),
        ("counting", ParagonRefusal::State),
        ("tallied", ParagonRefusal::State),
        ("schooled", ParagonRefusal::Unreadable),
        ("flagged", ParagonRefusal::Unreadable),
    ] {
        assert_eq!(refusal(only(&views, key)), Some(reason), "{key}");
    }
    let sent = only(&views, "sent");
    assert!(story(sent));
    let (read, ..) = added(sent);
    assert_eq!(read.event_target.as_deref(), Some("sent_target"));
    assert_eq!(read.global_flags, ["sent_met"]);
}

#[test]
fn a_flag_the_story_keeps_is_told_from_what_else_an_add_lacks() {
    let flag = "set_country_flag = has_them";
    let tale = "begin_event_chain = { }";
    for (hire, more) in [
        (
            format!("{tale} {flag} set_global_flag = tale_running"),
            false,
        ),
        (format!("{tale} {flag} paint_it = blue"), true),
        (flag.to_owned(), true),
        (tale.to_owned(), false),
    ] {
        let (_dir, gd) = install(&hiring("ada", &hire));
        let ParagonOffer::Add {
            does_more,
            rolls_traits,
            ..
        } = only(&gd.paragon_views(), "ada").offer
        else {
            panic!("ada is refused");
        };
        assert_eq!(does_more, more, "{hire}");
        assert!(!rolls_traits, "{hire}");
    }
}

#[test]
fn a_story_that_would_start_halfway_is_kept_from_it() {
    let made = "add_trait = leader_trait_legendary_far_from_home";
    let keides = |hire: &str| window("fx.1", "keides", PLAIN, made, hire);
    let visited = [
        "leader_visited_1st_system",
        "leader_visited_2nd_system",
        "leader_visited_3rd_system",
    ];
    let found = "frozen_legendary_leader_found";
    for (hire, country, global) in [
        (
            "country_event = { id = fx.70 }",
            &visited[..],
            &["keides_met", found][..],
        ),
        ("", &[], &["keides_met"]),
    ] {
        let (_dir, gd) = install(&(keides(hire) + TALE));
        let views = gd.paragon_views();
        let (read, ..) = added(only(&views, "keides"));
        assert_eq!(read.country_flags, country, "{hire}");
        assert_eq!(read.global_flags, global, "{hire}");
    }
}

#[test]
fn a_class_of_an_older_version_is_the_one_that_replaces_it() {
    let of = |id: &str, name: &str, class: &str| {
        window(id, name, &PLAIN.replace("official", class), "", "")
    };
    let events = [
        of("fx.1", "ada", "admiral"),
        of("fx.2", "bob", "general"),
        of("fx.3", "cy", "jester"),
    ];
    let (_dir, gd) = install(&events.concat());
    let views = gd.paragon_views();
    for key in ["ada", "bob"] {
        let version = only(&views, key);
        assert_eq!(version.class, "commander", "{key}");
        assert_eq!(added(version).0.class, "commander", "{key}");
    }
    let cy = only(&views, "cy");
    assert_eq!(cy.class, "jester");
    assert_eq!(refusal(cy), Some(ParagonRefusal::Unreadable));
}

/// What the script fixes is written, and what the game rolls or picks is left out.
#[test]
fn traits_rolled_beside_fixed_ones_and_an_ethic_that_varies_are_left_out() {
    let made = |id: &str, name: &str, fixed: &str| {
        format!(
            "country_event = {{
	id = {id}
	immediate = {{
		create_species = {{ class = NOR portrait = face effect = {{ save_event_target_as = its_species }} }}
		create_leader = {{
			class = scientist
			tier = tier_known
			species = event_target:its_species
			name = {name}
			custom_description = {name}_desc
			background_ethic = ethic_pacifist
			effect = {{ save_global_event_target_as = {name}_target {fixed} }}
		}}
	}}
	option = {{
		tag = hire_leader
		event_target:{name}_target = {{ set_owner = root }}
		switch = {{
			trigger = has_global_flag
			raised_kind = {{ event_target:{name}_target = {{ change_background_ethic = ethic_xenophile }} }}
			raised_proud = {{ event_target:{name}_target = {{ change_background_ethic = ethic_xenophobe }} }}
		}}
	}}
}}
"
        )
    };
    let events = [
        made("fx.1", "ada", "add_trait = far_from_home"),
        made("fx.2", "bob", ""),
        made("fx.3", "cy", "add_trait = subclass_fx"),
    ];
    let (_dir, gd) = install(&events.concat());
    let views = gd.paragon_views();
    let (read, _, left_out) = added(only(&views, "ada"));
    assert_eq!(read.traits, ["far_from_home"]);
    assert_eq!(read.ethic, None);
    assert_eq!(
        left_out,
        [
            "change_background_ethic ethic_xenophile behind a condition",
            "change_background_ethic ethic_xenophobe behind a condition",
        ]
    );
    let ParagonOffer::Add { rolls_traits, .. } = only(&views, "ada").offer else {
        panic!("ada is refused");
    };
    assert!(rolls_traits);
    // A subclass says no more of them than their class does.
    for rolled in ["bob", "cy"] {
        let reason = refusal(only(&views, rolled));
        assert_eq!(reason, Some(ParagonRefusal::Unreadable), "{rolled}");
    }
}

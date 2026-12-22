//! The paragons whose hiring starts a story: they can be added without it, and nothing written
//! says that it runs.

use sgf_gamedata::paragons::{ParagonOffer, ParagonRefusal, ParagonVersion};

use crate::paragons::{PLAIN, added, install, only, refusal, window};

fn story(version: &ParagonVersion) -> bool {
    match version.offer {
        ParagonOffer::Add { story, .. } => story,
        ParagonOffer::Refused { reason } => panic!("refused: {reason:?}"),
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
            &format!("{tale} set_variable = {{ which = tally value = 1 }}"),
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

/// A flag on the empire or a target that names anything but the leader may say that the story
/// runs, so neither is written.
#[test]
fn nothing_added_says_the_story_runs() {
    let hire = "
		set_country_flag = tale_begun
		save_global_event_target_as = tale_teller
		capital_scope = { save_global_event_target_as = tale_place }
		begin_event_chain = { event_chain = tale target = root }
		country_event = { id = fx.71 }
";
    let (_dir, gd) = install(&(hiring("ada", hire) + TALE));
    let views = gd.paragon_views();
    let version = only(&views, "ada");
    assert!(story(version));
    let (read, _, left_out) = added(version);
    assert!(read.country_flags.is_empty(), "{:?}", read.country_flags);
    assert_eq!(read.event_target.as_deref(), Some("ada_target"));
    assert_eq!(read.global_flags, ["ada_met"]);
    assert_eq!(read.flags, ["in_window", "ada_target"]);
    assert_eq!(
        left_out,
        [
            "set_country_flag reward_ready",
            "set_country_flag tale_begun"
        ]
    );
}

#[test]
fn a_story_that_would_start_halfway_is_kept_from_it() {
    let tale = "country_event = { id = fx.70 }";
    for (hire, flags) in [
        (
            tale,
            &[
                "leader_visited_1st_system",
                "leader_visited_2nd_system",
                "leader_visited_3rd_system",
            ][..],
        ),
        ("", &[]),
    ] {
        let (_dir, gd) = install(&(hiring("NAME_Exakeides", hire) + TALE));
        let views = gd.paragon_views();
        let (read, ..) = added(only(&views, "NAME_Exakeides"));
        assert_eq!(read.country_flags, flags, "{hire}");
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
            "randomize_traits",
        ]
    );
    let bob = refusal(only(&views, "bob"));
    assert_eq!(bob, Some(ParagonRefusal::Unreadable));
}
